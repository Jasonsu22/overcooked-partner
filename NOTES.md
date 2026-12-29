# Overcooked! 2 modded copy (27 Dec 2026)
Local copy for the voice-partner project. The Steam install is not modified.

- **Play with voice: `./play.sh`.** Game only: `./start.sh` (opens Steam and waits for sign-in; without Steam the game hangs on the title page). Rebuild the mod: `statelink/build.sh`.
- `statelink/StateLink.cs`: mod. Sends one JSON object per line on 127.0.0.1:48920, about 27-30 per second.
  Chefs every message; stations, crates and items every 6th.
- BepInEx 5.4.23.6 macOS universal, sha256 2e711e21f6570da964fce4654b1976500dbe043f61778bce0008500078564638. Works under Rosetta.

## Measured (M5, two sushi/tutorial kitchens)
- Positions line up with the screen for both chefs, crates, pots, boards and serving hatch: `test-tools/positions-check.png`
- Key event to movement in the feed: 22-26 ms (4 presses)

## Watch out
- This copy has its own saves in `saves/`. `save-backup-before-mod/` holds the Steam saves from before the mod.
- Main menu: the first arrow press sometimes only highlights an item, sometimes moves. Always check the highlight before pressing Space.
- System-level keys (menus) only reach the game while it is in front. Agent input through the mod works in the background.

## Agent (Rust, `agent/`)
`agent/target/release/chef-agent map | probe | fetch Cucumber,Rice [count] [--tidy]`, `fetch all` uses every reachable crate.
It drives player Two through the mod: walks the live floor map, waits until the game highlights the target, then presses.
Start a two-player sushi round: `python3 test-tools/startround.py` (needs Pillow).

Results 27 Dec 2026:
- s_sushi_1_3: cucumber 8/8; mixed 6/10 (rice failed when the partner stood in the spot needed); after the fix rice 6/6.
- s_sushi_4_1 (road): cucumber 5/8. Failures came after the chef was hit by a car.
- Other app in front in 35 of 35 checks while fetches ran.
The later build (respawn flag, floor map fix) ran without mod errors on 28 Dec, but no chef was knocked out in that run.
Known gap: the chef does not look out for cars. The planned 20-in-a-row test was not done.

## Voice (28 Dec 2026, local only, no talking back)
`voice/mic` (Apple echo cancelling) -> `voice/listen.py` (Silero speech detection, Qwen3-ASR 0.6B) -> `chef-agent play` (rules in `agent/src/words.rs`).
- Text ready about 0.35-0.43 s after the end of speech; chef moves 0.19-0.27 s later. English and Chinese.
- Tested in s_sushi_4_5 with computer-made voices: fetch, stop mid-task, two languages. Jason's own voice tested live in s_mine_5_3 the same day, mostly Chinese: 5 of 5 requests heard as an item were delivered in 2.9-7.3 s. Text ready 0.38-0.92 s after speech.
- "停" is often written as "听" by the recogniser, so "听一下" alone counts as stop.
- Items not in the kitchen are refused. Add words in `ITEMS` in words.rs.
- Sound-alikes the recogniser writes: 鸡肉 -> 肌肉, 土豆 -> 地图 (mapped in words.rs). "再拿一个" repeats the last item. Cooking requests are answered with "can only fetch".
- Only one program can read the game feed at a time: do not run feed.py while the agent plays.
- The lobby starter can land in another theme than Sushi City (it chose a mine kitchen once).

## Autoplay (28 Dec 2026)
`./play.sh`: chef 2 cooks on his own (`agent/src/brain.rs`), your voice goes first. "stop"/停 pauses him, "continue"/继续 resumes.
`./duo.sh 230`: test with the planner on both chefs (`--as-one`), then `test-tools/report.py` for score, knock-outs and idle time.
The planner keeps no script: before every action it compares each order's recipe tree with plates, pots, boards and crates. No AI model; the only model is Qwen3-ASR for speech.
Rounds with both chefs on the planner: s_sushi_1_1 1320, s_sushi_1_2 1584 (idle 2 s and 10 s of 150 s, no knock-outs), s_sushi_4_1 (road) 210 at best and falling to 150 late, before orphaned plates were cleared.
Mod 0.5 sends belts (tile, speed), cars (position, speed) and refreshes stations every 3rd message.
NOT CONFIRMED: belt tiles from the mod in a belt kitchen (s_sushi_1_4), raft sailing (MovingPlatform4), fires (not handled), kitchens outside Sushi City, a round with Jason as chef 1 on the final version.
Menus need the game in front: `test-tools/startround.py` brings it forward and retries.

## Tricky kitchens (28 Dec 2026, planner on both chefs)
| Kitchen | Before | Now |
|---|---|---|
| s_sushi_1_4 moving belts | 169 at 150 s | see "belts, last run" below |
| MovingPlatform4 raft | -150, stranded | 438 full round, no falls; chefs idle 128 s and 90 s of 240 s |
| s_sushi_4_1 road with cars | 210 best | 434 full round, no knock-outs |
| Fire drill on the raft (firedrill.sh) | spread to 11 things | out in 18.5 s, 4 things burnt |
Belts, last run: 441 at 109 s; stopped before the end of the round at Jason's request.

- Pick a kitchen: `./duo.sh 230 s_sushi_1_4` or `test-tools/startround.py --level NAME`; names in `levels.txt` (only packs this Steam account owns). Menus are done by the mod: 35 s from closed to playing, in the background.
- `test-tools/snap.py` prints the live kitchen as a text map; use it first when a chef does something odd. `test-tools/watch.sh`, `report.py`, `firedrill.sh KITCHEN`.
- Raft rules: each half of the raft faces one shore; load what cannot be finished here; do not leave food on the heat; nobody walks while it moves.
- NEXT: less waiting in the raft kitchen; the two chefs still sometimes start the same job; other themes untested; a round with Jason as chef 1 on this version.

## XiaoZhi as chef 2 (29 Dec 2026)
`./together.sh [kitchen]`: game + round + `chef-agent remote` + voice chat (online, free xiaozhi.me). q + Return ends the chat and his chef. Log: `together.log`.
- `agent/src/remote.rs`: JSON lines on 127.0.0.1:48921 (heard, fetch, stop, continue, put_down, start, status).
- XiaoZhi side: `~/Games/py-xiaozhi/src/mcp/tools/kitchen/`, on only with XIAOZHI_GAME=1. Short requests go to the chef straight from the recognised text; the cloud model's own call for the same item within 10 s is ignored.
- Tested: 5/5 typed requests picked the right tool against a stand-in chef (1.0-2.5 s), 2/2 against the real game; 6/6 deliveries in 1.5-4.4 s (s_sushi_1_1, nobody steering chef 1); new round 15 s after asking.
- NOT tested: Jason speaking during a round, game sound with speakers. He cannot speak up by himself about fires or orders.

### Always an answer (29 Dec 2026, voice app side)
`~/Games/py-xiaozhi/src/plugins/answer_guard.py`, lines in `~/Games/py-xiaozhi-data/clips/` (`make.py` remakes them with the local Qwen voice).
- No speech 9 s after a sentence, or the server ends the turn silently: a prepared line. Late real answers replace it.
- The server hangs up after a quiet spell: reopened while a round runs or within 3 minutes of the last sentence, not after "bye", and not after r.
- Chef refuses or fails: said aloud, and the cloud model is told not to claim it is done. Tool `kitchen.correct` for "不对，我要的是鱼".
- Checked: 16/16 simulated cases, 91 of the app's own tests, 5/5 typed cloud requests. NOT tested: Jason's voice, a real dropped connection.

## XiaoZhi partner (29 Dec 2026)
Rust makes every move; XiaoZhi (cloud, xiaozhi.me) listens, talks, and sets jobs. Start: `./together.sh [kitchen]`.
- Link: `chef-agent remote` listens on 127.0.0.1:48921 (`agent/src/remote.rs`); XiaoZhi's tools are in `~/Games/py-xiaozhi/src/mcp/tools/kitchen/register.py`.
- Tools: fetch, correct ("不对，我要黄瓜"), strategy (duty / first / leave), remember, memory, status, stop, continue, put_down, start_round.
- `memory.json` (this Mac only): standing jobs, notes, corrections, and per kitchen: rounds, best score, burnt, fires, `care` 0-3 (rises after a round with burnt food; he returns to the stove earlier). Delete the file to forget everything.
- Live tests with typed sentences: `test-tools/xiaozhi_says.py`. XiaoZhi's server refuses long typed text ("Detect is only for wake words"), so he cannot be fed kitchen descriptions.
- Decision test, 5 easy situations x 3 orders: local Qwen3.5-4B 15/15, median 253 ms (`test-tools/local_decides.py`). Not connected to the chef.
- Console: this Mac is the second agent, device `py-xiaozhi`. The first agent is `amo-pillow`.
- Two sessions share this game: `duo.sh` stops every process called chef-agent. Check `pgrep -fl chef-agent` first.

### Raft kitchen, 29 Dec: new sailing rules tried and taken out
Two planners on MovingPlatform4, full rounds of 240 s. Earlier rules: 438 (28 Dec), 392 (29 Dec, put back). A 346 on 29 Dec is not clean: a chef of the other session took over chef 2 for up to 29 s. New rules (leave while food cooks, sail back for it, load the raft as a job, send it to a stranded partner): 209, then 6 for the last version.
They start faster (3 orders and 232 points by 56 s, against 1 order and 85), then collapse. Causes seen: food burnt while away, then fire; in the last version both chefs lifted a plate to "plate up" and put it back on the raft for over a minute (hands_full freight rule against cook()).
Source kept in `experiments/raft-rules-29dec/`. Retry: fix that loop first, then compare whole rounds, not the first minute.
`waits.py [folder]` shows waiting by reason and every raft crossing.

## Local model decides, XiaoZhi talks (29 Dec 2026)
- `./together.sh [--rules] [kitchen]`: rules list the possible moves (`brain::choices`), Qwen3.5-4B on this Mac picks one (`agent/pick.py`, `src/llm.rs`), XiaoZhi talks as if he were playing. No answer within 450 ms, or an emergency: the rules decide.
- s_sushi_1_2, two planners, one round each: 1400 with the model on chef 2, 1400 with rules only. First 25 choices: 17 differed from the rules, 7 too late, 244 ms average.
- More tools: chop ("切一下黄瓜"), chat (doing, just_did, event, event_id, ask_player). status now holds the whole kitchen in words.
- Getting stuck while walking marks that floor cell as blocked for the rest of the round (`Game::walls`); found in s_sushi_1_3, where the strip by the street is not walkable.
- Jason's first real round with his own voice: 313 in s_sushi_1_3.
- The Mac's disk filled up on 29 Dec (memory swapped to disk: game + model + the another app server). Recordings and test builds now go to /Volumes/Portable-SSD/Overcooked2-Agent.
- `survey.sh SECONDS KITCHEN...` plays unseen kitchens unattended; one line each.

### He starts talking by himself (29 Dec 2026, voice app side)
In `answer_guard.py` (`start_talking`): in a round, mic on, after 20-25 s of quiet or on a new `event_id` from `{"cmd":"chat"}`, never within 5 s of anyone speaking. It sends only the normal wake word; the cloud then calls `kitchen.chat`. "安静一点" hushes him, "陪我聊聊天" lets him talk again.
Tests off the game: `KITCHEN_PORT=48999` points the voice app at a stand-in chef. NOT tested: with a real microphone, and in a live round.
Events: fire, a lost order, round start and round over are said after 5 s of quiet, a served dish only after 12 s. The result is said even though the round has just ended.

## Dashboard, teamwork, look-ahead (29 Dec 2026, night)
- **Dashboard:** http://127.0.0.1:48930 (`dash/serve.py`, started by `together.sh`). Live diagram, latest decision, who decided, what 小智 is told to say, every message. Reads `dash/chef.jsonl` (`src/trace.rs`) and `dash/voice.jsonl` (py-xiaozhi `kitchen/trace.py`). Local only; it contains what the player said.
- **Teamwork (`src/crew.rs`):** the chef program decides what 小智 talks about, the cloud only words it. Asks the player for what the kitchen needs, keeps the chef off that job for 16 s, then thanks him or takes over. Otherwise: cheer, what I am doing, goal, "which order first?", 12 small-talk topics, least recently used first. Gate: every 100 points.
- **Orders:** "洗个碗", "上菜" act at once (Task::Now), also inside a long sentence; "我来洗" keeps the chef off that job. In Jason's round these had been ignored, and the model had overruled a job he had given.
- **Look-ahead:** while a move is under way the model is already asked about the next one (`brain::after`); the answer is used only if that move is still possible.
- **CHEF_LLM:** unset = rules, 1 = model between similar moves (default in together.sh), lead = model among everything possible. `ab.sh` compares the three; results in recordings/ab/ab-results.txt on the portable disk.
- New maps (75-100 s each, first try): 6 of 14 scored. Added since: floor from the game's own collision rules (hot pot 0 -> 130, then 65), stairs, throwing (range about 7.4), conveyors, buttons, fast map refresh where the floor moves, giving up on spots where he got stuck or fell. Still 0: summer, festive, wizard_5_5, wonderland, moonfestival, rapids, space; wizard_3_1 needs longer rounds.
- **Shared plan (`src/plan.rs`):** the rules list pairs (player's job + chef's own move + what the chef does afterwards), Qwen picks one, 小智 asks for the player's half, the kitchen shows when it is done, then the chef gives the other half priority (15 s, or 32 s when it has to cook first). Not done in 16 s: he does it himself and replans. The `helper` command is a stand-in player that does what is asked, except every third time.
- **小智's role on xiaozhi.me** (changed 29 Dec with Jason's yes): agent "Overcook" (device py-xiaozhi, this Mac), Role > Customize on: game partner. Switching Customize off shows the preset "来自台湾的知心朋友" again. Examples work better on this model than prohibitions. The agent list changes order; go by the name and the device.

## Paused 29 Dec, 04:20
- Raft (MovingPlatform4), rules only, full rounds: loading chopped meat 496; plus crossing while rice cooks 487; plus "stay while the partner needs the raft" fell into a pick-up/put-down loop (126). Loop fixed (a plate in hand serves any order it fits; `circling` guard), not yet played for a full round.
- First comparison (rules / model / model leads): s_sushi_1_2 1400/1492/1400, s_sushi_1_3 527/28/56 (spoiled: both chefs stuck face to face, fixed by `give_way`), s_balloon_1_5 507/261/313. Rematch not run.
- Not replayed since their fixes: wonderland, festive, space (mixing), moonfestival. Open: stairs (wizard_3_1 hatch, wizard_5_5), summer floats and sauces, hot pot pick-ups.
- NEXT: raft full round, rematch, those kitchens. `queue5.sh` in the session scratchpad did this in order.

## 29 Dec, 05:00
- Second voice: it was the voice app's own prepared lines (answer_guard.py), 18 times in one round, also when Jason simply talked over 小智 (the server ends the turn without speech). Now those become news (`note` command of the chef program) and 小智 says them himself; prepared lines only when the connection is lost. GRACE 4 s. Replay of the real conversation: 13 false alarms before, 0 after.
- Raft with "stay while the partner needs the raft": 329. New: `mate_stuck` + cargo aboard -> sail at once (play.rs `deliver`). Not measured yet when this was written.
- No rice for pots that stand on no stove; no finished dish for a partner who cannot serve it (pizza loop).
- Hot dog kitchen: the sauce machine is a PlacementItemSpawner: hold the plate up to it; `button_Condiments` switches ketchup/mustard. Hot pots on the floor cannot be lifted: solid on the map, plate first.
- Backup of the source before this: experiments/agent-src-29dec-0500.
- 04:55: tests stopped, Mac disk at 1.2 GB (swap 6.6 GB; the game plus the Qwen model need about 5 GB). Rematch so far, 1 round each on s_sushi_1_3: rules 463, Qwen between similar moves 569; "Qwen leads" and the other kitchens not played. Newest chef binary is installed (95 tests pass), raft/hot dog/hot pot fixes NOT yet played. Resume with queue6.sh, queue7.sh and ab.sh once there is space (10 GB is comfortable).
- 05:15: this folder now LIVES ON THE PORTABLE SSD (Overcooked2-Agent/Overcooked2-Mod); ~/Games/Overcooked2-Mod is a link. The SSD must be connected to play the modded game.

## 29 Dec, 05:35 (after Jason's raft round, -20 points)
- Chopped steak stayed on the right shore: `leave: Cook` ("锅我来") also blocked "load Meat onto the raft to cook". Leaving a job to the player no longer blocks what is brought FOR him. The last free place on the raft is kept for stove food; loose duplicates come off.
- "把切好的牛肉给我" across the water: skills.rs `fetch` now chops first, makes room, loads and sails. Not yet tried in the game.
- Raft no longer sails back and forth for nothing (`crossed`), and sails for a stuck partner only after loading something (`loaded`).
- End of round = the clock stands still for 1.2 s (`time_is_up`), not the scene change ~15-20 s later. The voice app announces it at once, in spite of music. Between rounds he keeps chatting: up to 4 times, less and less often, until the player speaks.
- Second voice: 0 times in that round. Source before this: experiments/agent-src-29dec-0525.
- No word stops the chef any more (Jason: "do not put the agent to stop"): stop/wait/算了 only drop the order he is on; the kitchen.stop and kitchen.continue tools are gone, kitchen.cancel_order replaces them. "回来/过来/别走" brings the raft over (Task::Raft).

## 29 Dec, 05:50 (after Jason's sushi round, 421 points)
- "你去接，我去洗": sentence parts are read one by one; the player's half is never an order. "你去洗碗" with no dirty plates is kept for 60 s (`wash_later`). Standing jobs end when the kitchen changes (`plan_kitchen` in memory.json).
- Pots: rescue counts the way there (`burns_in`); if a plate waits and there is time, he plates it instead of carrying the pot to a counter.
- What he is doing is reported as NOT done yet; only just_did is done.
- Talk (Jason: more talkative, jokes, teasing, acting spoiled; few questions, no stories): starts after 5-7 s of quiet, topics in crew.rs JOKES/SPOILED/LIFE, warns when a pot is about to burn.
- Live check on s_sushi_1_3 with a stand-in for Jason (test-tools style, no microphone): 629, nothing burnt. Backups: experiments/agent-src-29dec-0545, experiments/answer_guard-0545.py.
- Paused by Jason 29 Dec after the 05:55 sushi round (log: recordings/jason-sushi-round2.log).
- "再来一局" now picks only easy kitchens (LEVELS in remote.rs), never the same twice in a row.
- 29 Dec 06:30: game was drawing at 2880x1800; start.sh now opens it at 1440x900 (backup experiments/start-0628.sh). AgentWechat (closed at Jason's request) had used >1.5 cores and 5.4 GB.
- 29 Dec: new role on xiaozhi.me for "Overcook" (joking, teasing, lightly flirting friend), saved with Jason's yes. Text: voice/role/role-new.md, previous: voice/role/role-old-2026-12-29.md. Needs a fresh start of the voice app.
