"""The view behind the game window: same calls as the terminal and desktop views."""

import asyncio
import os
from typing import TYPE_CHECKING, Optional

from src.core.event_bus import EventBus, Events
from src.i18n import t
from src.logging import get_logger
from src.ui.shared.event_emitter import safe_emit

from .link import link

if TYPE_CHECKING:
    from src.core.task_manager import TaskManager

logger = get_logger()


class GameViewManager:
    def __init__(self, event_bus: EventBus, task_manager: Optional["TaskManager"] = None):
        self._bus, self._tasks = event_bus, task_manager
        self._loop: asyncio.AbstractEventLoop | None = None
        self._over: asyncio.Event | None = None
        self._was_connected = False

    async def start(self, mode: str = "game") -> None:
        self._loop, self._over = asyncio.get_running_loop(), asyncio.Event()
        link.on_command = self._command
        await link.open()
        link.show(state="on", code="", message="")
        if os.environ.get("XIAOZHI_TALK") == "1":
            await asyncio.sleep(2.5)  # until the sound device is ready
            self._emit(Events.UI_AUTO_START)
        await self._over.wait()

    async def close(self) -> None:
        link.on_command = None
        if self._over:
            self._over.set()

    def _command(self, ask: dict) -> None:
        cmd = ask.get("cmd")
        if cmd == "mic":
            self._emit(Events.UI_AUTO_START)
        elif cmd == "hush":
            self._emit(Events.UI_ABORT_REQUEST)
        elif cmd == "say" and str(ask.get("text") or "").strip():
            self._emit(Events.UI_SEND_TEXT, {"text": str(ask["text"]).strip()[:300]})
        elif cmd == "quit":
            self._emit(Events.UI_QUIT_REQUEST)

    def _emit(self, event: str, data=None) -> None:
        safe_emit(self._bus, event, data, task_manager=self._tasks, loop=self._loop, source=type(self).__name__)

    def add_chat_line(self, who: str, text: str) -> None:
        link.line(who, text)

    def set_status(self, status: str, connected: bool = True) -> None:
        link.show(message=status, mic=connected and status != t("main.status.idle"))

    def set_auto_mode(self, auto_mode: bool) -> None:
        pass  # the status line already says whether he is listening

    def set_emotion(self, emotion: str) -> None:
        link.show(mood=emotion)

    def set_chat_text(self, text: str) -> None: ...

    def set_media_line(self, text: str) -> None: ...

    def set_button_text(self, text: str) -> None: ...
