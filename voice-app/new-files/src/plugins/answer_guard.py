"""Local addition: every finished sentence gets a spoken answer.

- The cloud sends no speech after hearing a sentence: he picks the conversation up again in the next quiet moment, in his own voice.
- The connection closes (the server hangs up after a quiet spell) while the player is still in a round: open it again.
- During a round he starts talking by himself in quiet moments, by the normal wake word only; kitchen.chat tells him what is going on.
- The chef refuses or fails: he says so himself, because the cloud model may already have promised it.
- Prepared lines in another voice are left only for a lost connection, when he cannot speak.
"""

import asyncio
import os
import random
import re
import time
import wave
from pathlib import Path

import numpy as np

from src.core.event_bus import Events
from src.logging import get_logger
from src.mcp.tools import kitchen
from src.mcp.tools.kitchen import prefs
from src.plugins.base import Plugin

logger = get_logger()
ANSWER_WITHIN = 9.0  # the slowest normal answer measured took 4.4 s
GRACE = 4.0  # after the server ends a turn without speech; it also does that when the player talks over him
TALKED_RECENTLY = 180.0
OVER_AFTER, OVER_ANYWAY = 1.0, 2.0  # the end of a round: this long after the last sentence, and at most this much longer because of noise
QUIET_FIRST = 2.5  # never start within this long after anyone spoke
BETWEEN_ROUNDS = 6  # with no round running he starts this often, each time after a longer quiet, until the player says something
CHAT_AFTER = (4.5, 6.5)  # Jason wants him talkative
CHAT_POLL = 2.0
SMALL_NEWS_AFTER = 3.0  # a served dish can wait; fire, a lost order or the end of a round cannot
URGENT = re.compile(r"fire|burn|over|started|milestone|teamwork|request failed|no answer yet|ran out|expired|lost", re.I)
NOISE_AFTER = 8.0  # sound without a pause and without one understood sentence is noise, not a player
HUSH = re.compile(r"安静|别说话|不要说话|少说|闭嘴|别吵|be quiet|stop talking|shut up", re.I)
TALK = re.compile(r"可以说话|说话吧|聊聊天|陪我聊|you can talk", re.I)
BYE = re.compile(r"再见|拜拜|晚安|\bbye\b", re.I)


class Turn:
    def __init__(self, own: bool = False) -> None:
        self.at = time.monotonic()
        self.own = own  # he started it himself
        self.started = self.answered = self.tool = False
        self.did = self.refused = None
        self.timer = None


class AnswerGuardPlugin(Plugin):
    name = "answer_guard"
    requires = ["audio"]

    def __init__(self) -> None:
        super().__init__()
        self.turn: Turn | None = None
        self.codec = None
        self.clips: dict[str, np.ndarray] = {}
        self.tasks: set = set()
        self.live = False  # the player wants the microphone on
        self.idle_since = 0.0
        self.heard_at, self.began = 0.0, time.monotonic()
        self.said_bye = False
        self.resuming = False
        self.in_round = False
        self.over_since = None
        self.between, self.between_heard = 0, 0.0
        self.last_request = self.failures = None
        self.spoke_at = 0.0
        self.hushed = False
        self.voice_since = None
        self.event_seen = None
        self.silent_starts = 0

    # ---- life cycle
    async def setup(self, ctx, cmd) -> None:
        await super().setup(ctx, cmd)
        folder = Path(os.environ.get("XIAOZHI_DATA_DIR", ".")) / "clips"
        for f in folder.glob("*.wav"):
            with wave.open(str(f)) as w:
                a = np.frombuffer(w.readframes(w.getnframes()), "<i2").astype(np.float32) / 32768
                n = int(len(a) * ctx.audio_config.OUTPUT_SAMPLE_RATE / w.getframerate())
            self.clips[f.stem] = np.interp(np.linspace(0, len(a) - 1, n), np.arange(len(a)), a).astype(np.float32)
        for event, handler in self._routes():
            ctx.event_bus.on(event, handler)
        kitchen.on_answer = self.chef_answered

    def _routes(self):
        return (
            (Events.INCOMING_JSON, self.on_json),
            (Events.AUDIO_CODEC_CHANGED, self.on_codec),
            (Events.AUDIO_CHANNEL_CLOSED, self.on_closed),
            (Events.NETWORK_ERROR, self.on_closed),
            (Events.UI_ABORT_REQUEST, self.on_player_button),
            (Events.UI_AUTO_START, self.on_player_button),
        )

    async def start(self) -> None:
        await super().start()
        if kitchen.enabled():
            self._run(self.watch_chef())
            self._run(self.start_talking())

    async def stop(self) -> None:
        await super().stop()
        kitchen.on_answer = None
        for event, handler in self._routes():
            self._ctx.event_bus.off(event, handler)
        for t in list(self.tasks):
            t.cancel()
        await asyncio.gather(*self.tasks, return_exceptions=True)

    def _run(self, coro):
        t = asyncio.get_running_loop().create_task(coro)
        self.tasks.add(t)
        t.add_done_callback(self.tasks.discard)
        return t

    # ---- speaking
    async def on_codec(self, codec=None) -> None:
        self.codec = codec

    async def note(self, text: str) -> None:
        await self._ctx.event_bus.emit(Events.SESSION_MESSAGE, {"type": "alert", "message": text})

    async def say(self, clip: str, note: str) -> None:
        for _ in range(80):  # do not talk over his own answer
            if not self._ctx.is_speaking():
                break
            await asyncio.sleep(0.1)
        logger.info("answer guard says: %s", clip)
        await self.note(note)
        if self.codec is not None and clip in self.clips:
            await self.codec.write_notification_pcm(self.clips[clip])

    async def bring_up(self, what: str) -> None:
        """Hand it to the chef program as news: he takes the next quiet moment and says it himself."""
        await self.note(what)
        if self.in_round:
            await kitchen.ask_chef(cmd="note", text=what)

    # ---- every sentence gets an answer
    async def on_json(self, m) -> None:
        if not isinstance(m, dict):
            return
        kind, state, text = m.get("type"), m.get("state"), (m.get("text") or "").strip()
        if kind == "stt" and text:
            if kitchen.is_own_start(text):
                return  # the server repeats the wake word we sent
            if kitchen.is_only_sound(text):  # music: no answer to that, and it is not the player talking
                logger.info("only a sound, nobody spoke: %s", ascii(text))
                self._run(self._cmd.abort_speaking())
                return
            if kitchen.is_echo(text):  # his own words from the speakers
                logger.info("his own echo, nobody spoke: %s", ascii(text))
                self._run(self._cmd.abort_speaking())
                return
            self.end_turn()
            if HUSH.search(text) or TALK.search(text):
                self.hushed = not TALK.search(text)
            self.heard_at, self.said_bye = time.monotonic(), bool(BYE.search(text))
            self.turn = turn = Turn()
            turn.timer = self._run(self.expect_answer(turn, ANSWER_WITHIN))
            return
        turn = self.turn
        if turn is None or kind != "tts":
            return
        if state == "start":
            turn.started = True
        elif state == "sentence_start" and text.startswith("%"):
            turn.tool = True
        elif state == "sentence_start" and any(c.isalnum() for c in text):
            if not turn.answered:
                turn.answered = True
                self.silent_starts = 0
                logger.info("answered %.1f s after the sentence was understood", time.monotonic() - turn.at)
                if turn.timer:
                    turn.timer.cancel()
                if self.codec is not None:
                    await self.codec.clear_notification_queue()  # the real answer wins over a prepared line
        elif state == "stop" and turn.started:
            if not turn.answered:
                if turn.timer:
                    turn.timer.cancel()
                turn.timer = self._run(self.expect_answer(turn, GRACE))
            elif turn.refused and not turn.tool:  # he answered without knowing that the chef cannot do it
                why, turn.refused = turn.refused, None
                self._run(self.bring_up(f"request failed: {why}"))

    async def expect_answer(self, turn: Turn, wait: float) -> None:
        await asyncio.sleep(wait)
        if turn is not self.turn or turn.answered:
            return
        self.turn = None
        if turn.own:  # nobody asked anything, so no excuse is needed
            self.silent_starts += 1
            logger.warning("he did not take his turn to talk")
            return
        logger.warning("no spoken answer %.1f s after a sentence", time.monotonic() - turn.at)
        if turn.did:
            await self.note(f"chef: {turn.did}")  # the chef is on it, and the player sees that
        elif turn.refused:
            await self.bring_up(f"request failed: {turn.refused}")
        else:
            await self.bring_up("no answer yet")

    def end_turn(self) -> None:
        if self.turn and self.turn.timer:
            self.turn.timer.cancel()
        self.turn = None

    async def on_player_button(self, _=None) -> None:
        self.end_turn()  # stopping him on purpose needs no answer

    # ---- the connection
    async def on_device_state_changed(self, state) -> None:
        from src.constants.constants import DeviceState

        if state in (DeviceState.LISTENING, DeviceState.SPEAKING):
            self.live = True
        elif self.live:
            self.live, self.idle_since = False, time.monotonic()

    async def on_closed(self, _=None) -> None:
        # the session turns idle for the same event, just before or after us
        was_live = self.live or time.monotonic() - self.idle_since < 0.5
        if not self._started or not was_live or self.resuming or self.said_bye:
            return
        waiting = self.turn is not None and not self.turn.answered
        self.end_turn()
        if self.in_round or time.monotonic() - self.heard_at < TALKED_RECENTLY:
            self.resuming = True
            self._run(self.resume(waiting))

    async def resume(self, waiting: bool) -> None:
        try:
            if waiting:
                await self.say("lost", "The connection dropped. Reconnecting...")
            for pause in (0.5, 2, 4, 8, 15):
                await asyncio.sleep(pause)
                if self._ctx.is_listening() or await self._cmd.start_auto_conversation():
                    logger.info("connection reopened")
                    if waiting:
                        await self.note("Connected again. Please say it once more.")
                    return
            await self.say("offline", "Could not reconnect. Press r to try again.")
        except Exception as e:
            logger.error("reconnecting failed: %s", e, exc_info=True)
        finally:
            self.resuming = False

    # ---- talking by himself
    def someone_spoke_at(self) -> float:
        voice = getattr(getattr(self.codec, "_boost", None), "last_voice", 0.0)
        now = time.monotonic()
        if now - voice > 1.5:
            self.voice_since = None
        elif self.voice_since is None:
            self.voice_since = now
        elif now - self.voice_since > NOISE_AFTER and self.heard_at < self.voice_since:
            voice = 0.0  # "voice" without a break and without one sentence is noise
        return max(self.heard_at, self.spoke_at, now - QUIET_FIRST + 1.0 if now - voice < 1.0 else 0.0)

    async def start_talking(self) -> None:
        wait, asked_at, state = random.uniform(*CHAT_AFTER), 0.0, {}
        self.spoke_at = time.monotonic()
        while True:
            await asyncio.sleep(0.25)
            now = time.monotonic()
            if self._ctx.is_speaking():
                self.spoke_at = now
                continue
            if now - asked_at >= CHAT_POLL:
                asked_at = now
                state = await kitchen.ask_chef(cmd="chat")
                kitchen.player_quiet = now - self.heard_at if self.heard_at else now - self.began
                now = time.monotonic()
                if self.event_seen is None and state.get("ok"):
                    self.event_seen = state.get("event_id") if not state.get("event") else -1
            news = bool(state.get("event")) and state.get("event_id") != self.event_seen
            # the result comes when the round has just ended, so news counts then too
            if state.get("in_round") or self.between_heard != self.heard_at:
                self.between, self.between_heard = 0, self.heard_at
            between = bool(state.get("ok")) and not state.get("in_round") and self.between < BETWEEN_ROUNDS
            if not (state.get("ok") and (state.get("in_round") or news or between) and self.live and self._ctx.is_audio_channel_opened()):
                continue
            if self.hushed or self.said_bye or self.resuming or self.turn and not self.turn.answered:
                continue
            quiet = now - self.someone_spoke_at()
            # the round has just ended: that cannot wait for the music on the results screen to stop
            if news and "round is over" in (state.get("event") or ""):
                if self.over_since is None:
                    self.over_since = now
                since = now - max(self.heard_at, self.spoke_at)
                if since < OVER_AFTER or quiet < QUIET_FIRST and now - self.over_since < OVER_ANYWAY:
                    continue
                quiet = max(quiet, QUIET_FIRST)
            else:
                self.over_since = None
            due = QUIET_FIRST if URGENT.search(state.get("event") or "") else SMALL_NEWS_AFTER
            if quiet < QUIET_FIRST or not (news and quiet >= due or quiet > wait * prefs.patience() * (1 + self.between)) or self.silent_starts >= 2 and quiet < 20:
                continue
            word = self._ctx.get_config().get_config("WAKE_WORD_OPTIONS.WAKE_WORD", "你好小智")
            from src.constants.constants import ListeningMode

            if not state.get("in_round") and not news:
                self.between += 1
            self.event_seen, wait = state.get("event_id"), random.uniform(*CHAT_AFTER)
            self.end_turn()
            self.turn = turn = Turn(own=True)
            self.spoke_at = now
            kitchen.own_start(word)
            kitchen.trace.send("link", "xiaozhi", "wake", state.get("event") if news else f"quiet for {quiet:.0f} s", news=news)
            logger.info("he starts talking: %s", "something happened" if news else f"quiet for {quiet:.0f} s")
            if await self._cmd.send_user_text(word, ListeningMode.REALTIME):
                if turn is self.turn:
                    turn.timer = self._run(self.expect_answer(turn, ANSWER_WITHIN))
            elif turn is self.turn:
                self.turn = None

    # ---- the chef
    def chef_answered(self, route: str, answer: dict) -> None:
        turn = self.turn
        if turn is None or turn.own:
            return
        if route in ("tool", "chat"):
            turn.tool = True
        if route == "chat":
            return
        if answer.get("ok"):
            turn.did = answer.get("did")
        elif answer.get("why"):
            turn.refused = answer["why"]

    async def watch_chef(self) -> None:
        while True:
            await asyncio.sleep(0.5)
            s = await kitchen.ask_chef(cmd="status")
            self.in_round = bool(s.get("ok") and s.get("in_round"))
            if not s.get("ok"):
                continue
            last, count = s.get("last_request") or "", s.get("requests_failed")
            if self.last_request is not None:
                failed = count > (self.failures or 0) if count is not None else last != self.last_request
                if failed and last.startswith("failed") and "stopped" not in last:
                    self._run(self.bring_up("request failed: " + last.removeprefix("failed: ")))
            self.last_request, self.failures = last, count
