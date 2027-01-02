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
- Console: this Mac is the second agent, device `py-xiaozhi`. The first agent belongs to another project: leave it alone.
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
- The Mac's disk filled up on 29 Dec (memory swapped to disk: game + model + another app's server). Recordings and test builds now go to /Volumes/Portable-SSD/Overcooked2-Agent.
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
- 29 Dec, 09:20: "wait when the partner stands in the way" (experiments/waiting-fix/skills.rs) did not help in five kitchens, one 100 s round each, before -> with it: pasta 267 -> 276, pasta 2 88 -> 0, fruit 258 -> 251, burrito 351 -> 263, nuggets 141 -> 144. Taken out again. Recordings: survey-before-29dec (before), survey (with it). Tests stopped by Jason; balloon_2_2, chinatown_1_2, 1_3, mine_2_5, sushi_1_4 not compared yet.

## 29 Dec, 23:35 (kitchen tests continued)
- Pasta 2 (s_balloon_2_3) and Pizza 2 (s_balloon_2_2): the counters slide while you cook, so they are hard maps. Not in the easy list. (s_balloon_1_5 moves too, but he scores there.)
- Burrito: both chefs carried rice to the same pot although a second empty one stood beside it (3 of 3 times), and the later one pressed at the full pot for 5-8 s. The waiting fix made that more frequent, which is why it scored lower.
- New in brain.rs/skills.rs: `mate_fills` (takes the other pot), `overtaken` (turns back when the target was filled or taken on the way), PRESSES (gives up after 5 presses without effect), QUEUE (a busy station is no reason to give up from across the room; waits 0.7 s in all when close).
- CHEF_OLD=changed,queue,pots switches these off, for comparing. `versus.sh ROUNDS SECONDS PARTS KITCHEN...` lets old and new take turns; recordings/versus on the portable disk. Source before this: experiments/agent-src-29dec-2330.
- survey.sh and versus.sh: the "someone is playing" check only matches the real programs now.

## 30 Dec, 00:30 (result of the comparison)
- Old and new took turns, 3 rounds of 100 s each, with Qwen: Burrito 322 -> 394, Fruit 281 -> 319, Sushi 2 848 -> 879 (means). New was higher in 6 of 9 pairs, equal in 3, never lower; +10% overall. New version stays installed.
- What helped is QUEUE (not giving up on a busy station): "is blocked" 148 -> 25 times. The full-pot check never fired in these 9 rounds, so that mistake is real but rare (correction to the note above).
- Still open, seen in the new version: (a) both chefs bring something to the same plate and stand nose to nose for ~4 s; (b) with dirty plates in hand he stands still 2-3 s at the far end because the partner is at the sink, instead of walking there.
- First tries, one round each: Burrito 2 (s_mine_2_5) 442, but crates and counters shift back and forth; steamer kitchen (s_chinatown_1_3) 85 with a fire; hot pot (s_chinatown_1_2) 0: both chefs put noodles into the same pot, no order fits, it burns and he cannot empty a floor pot; Pizza/Pasta (s_balloon_2_2) 0, both stand still ("nowhere to throw from").
- Easy list unchanged.

## 30 Dec, 01:05 (the two remaining pauses)
- `face_to_face`: with both chefs' hands full they stop up to 2.08 apart, the old "nose to nose" limit was 1.6; now 2.3 in that case. `offer`: with full hands he sets out for a busy station that is more than 3 away (-3 points) instead of waiting where he stands; at the sink and the hatch he then waits up to 2 s (`queue`). Switches: CHEF_OLD=far,nose.
- 9 pairs, old -> new (means): Burrito 355 -> 393, Fruit 292 -> 326, Sushi 2 909 -> 909. New higher in 6, equal in 1, lower in 2; +5% overall, which is within the normal ups and downs. Standing with dirty plates far from the sink: 0.4 s per round -> 0. All pauses with full hands together: unchanged, 2.8 vs 2.9 s per round. Nose to nose with four full hands did not happen in either version, so that part is not proven in the game.
- Kept installed. Earlier comparison: recordings/versus-queue-29dec.

## 30 Dec, 01:30 (emptied pot)
- `overtaken` also turns back when the partner has just emptied or taken the pot (switch: CHEF_OLD=emptied). Before: he pressed at the empty pot for 1.1-1.5 s, 12 times in 9 rounds.
- 4 pairs (Burrito, Sushi 2; 2 rounds each per version), without -> with: pressing without effect 2.5 -> 0.3 s per round; score 650 -> 646, so no visible gain in points. Burrito 361/361 -> 436/266: the 266 round missed its fourth delivery, the check did not fire there. Kept.
- Scores in 100 s rounds move in steps of one delivery (about 90 points): small gains cannot be seen in them. Longer rounds would show more.
- Tried so far: 25 of 64 kitchens (levels.txt). Good: s_sushi_1_1..1_4, s_balloon_1_5, s_chinatown_1_1, s_mine_2_4, s_mine_2_5. Whether to try the other 39 is Jason's decision.

## 30 Dec, 02:35 (all kitchens; written, not yet proven)
- Shared causes behind kitchens without points: (1) the chefs are separated and he only threw AT the partner, out of range ("nowhere to throw from"): wizard_3_3, balloon_2_2, mine_2_6, rapids_3_5. New `landing`: throws to floor the partner can reach. (2) both chefs put the same ingredient into one bowl or pot, which spoils it: wizard_school_3_4, chinatown_1_2, 1_3. New `mate_brings`/`still`/`soon` in brain.rs, `overtaken` in skills.rs. Switches: CHEF_OLD=landing,double.
- Not touched: platforms that must be steered (MovingPlatform2, 3, 5), chinatown_1_5 (two islands with conveyors), wizard_3_2 (pizza trays never get into the oven).

## 30 Dec, 03:45 (all kitchens played once)
- s_festivemashup_1_2 and 1_4 are horde levels (waves against a castle, no round clock): the chef never starts there. Skip.
- "moving x/y" in sort39.py counted food; count only things with holds_id/gives/serve/heat (moving.py). Chinatown 1_7, 1_4, 1_2, 1_3 and Lunar 1_4 have no moving stations.
- With `landing` and `double`: chinatown_1_2 0 -> 133, rapids_3_5 0 -> 93, chinatown_1_3 85 -> 170 (one round each); mine_2_6 238 -> 181, 175. `comes_back`: an item thrown twice within 30 s goes onto a counter.
- New good ones, two rounds each: chinatown_1_7 429/418, lunar_1_4 366/336, chinatown_1_4 261/258, lunar_1_2 229/246.

## 30 Dec, 04:15 (easy kitchens checked)
- s_balloon_1_5 (tomato pasta, not pizza), all of tonight's changes off/on, 3 rounds each: 226 -> 248. Fruit, `landing,double` off/on: 300 -> 304. Not worse; the low single rounds before (248, 198) were normal ups and downs.
- Fires (2 of 3 new rounds in balloon_1_5, 1 in mine_2_4; the causes are old): washing was not interrupted by a burning pot, and after a failed rescue the pot was ignored for 5 s. New: `food_burning` ends the washing, rescue tries again after 1 s. Switch: CHEF_OLD=rescue. Source before: experiments/agent-src-30dec-0410.
- Added to LEVELS with Jason's OK: s_chinatown_1_7, s_lunar_1_4, s_chinatown_1_4 (10 easy kitchens now).

## 30 Dec, 04:12 (s_balloon_2_2)
- He cooks: three full plates by 58 s in the round with throwing, none served. The hatch is at x=1, the stoves at x=16-23. Four counters at z=5 shuttle between x=2-6 and x=15-20: they are the ferry for plates. Idea, not built: remember counters that have been reachable for both chefs at different times, and use them in hand_over and for finished plates.
- The game's own numbering may differ from the scene names (levels.txt lists s_balloon_2_3 before s_balloon_2_2).
- 04:16: built (`Ferries` in game.rs sets Entity.ferry; brain.rs mate_gets, ferry_here, "bring you X to serve", "send a clean plate over"; switch CHEF_OLD=ferry). The four counters stop about 6 s on each side and need about 12 s to cross. Source before: experiments/agent-src-30dec-0440.

## 30 Dec, 04:45
- Rescue fix, 6 pairs (balloon_1_5, mine_2_4): 290 -> 308; fires 2 -> 1, pots within 2 s of burning 4 -> 1. Kept.
- balloon_1_5: wedged for ~20 s in 2 of 6 new and once in an old round (pushing at a spot that lets nobody through). In kitchens with a moving floor `wall` did nothing; now such a spot is closed for 4 s (`soft` in game.rs, switch CHEF_OLD=soft).

## 30 Dec, 04:55 (the ferry works)
- s_balloon_2_2: 0 in every round before, now 393 in 150 s. Two reasons why he did not use the counters at first: the floor map ends 1.8 before them (normal reach 1.45), and floor on the far side (the guests' room) counted as the place to stand. `Nav::reach` adds floor up to 1.95 away for counters that slide. Two of the four counters can be reached from both sides, so two plates per visit (every 36 s).
- s_balloon_2_3: 150 in one round (88 and 0 before).

## 30 Dec, 05:15 (stars and level numbers)
- StateLink now also writes stars.txt (star limits for two players and the level label, read from the game's own list). Previous mod: experiments/StateLink-before-stars.{cs,dll}.
- ATTENTION: the map's numbers are the labels, not the scene names. World 2: 2-1 s_rapids_2_1, 2-2 = s_balloon_2_3 (seafood pasta, stars 260/360/480, 4th 1050), 2-3 = s_balloon_2_2 (split kitchen with the ferry, 220/300/400, 4th 700), 2-4 mine_2_4, 2-5 mine_2_5, 2-6 mine_2_6.
- Second ferry round 323 in 150 s. mine_2_6 348 (best before 238) and mine_5_3 189 in 100 s with the ferry skill, one round each. balloon_1_5 `soft`: old wedged 20.7 s and 10.6 s in two of three rounds, new never in two; scores 270/267/201 vs 210/264.

## 30 Dec, 05:35 (full games, 210 s)
- s_balloon_2_2 (two rooms, 2-3 on the map): 522, 363, 536. Three stars at 400.
- s_balloon_2_3 (seafood pasta, 2-2 on the map), before the change below: first full game 624. Three stars at 480.
- Full games of s_balloon_2_3 without the timing: 624, 464, 386, 539.
- s_balloon_2_3: the way from the stoves to the hatch is open for 35 s, then every 22 s twice for 3 s. `Gate` in game.rs learns the rhythm; brain.rs picks a finished plate up <=5 s before it opens and otherwise cooks on; skills.rs waits at the edge. Switch CHEF_OLD=gate. Source before: experiments/agent-src-30dec-0530.

## 30 Dec, 05:50 (words)
- words.rs: 17 more foods (fruit, tortilla, corn, bok choy, pepperoni, dough, chocolate, honey, marshmallow, milk, vanilla, ice...) and names for kinds of dishes. 面条/香肠 mean whatever this kitchen has. In the source; installed with the next build after the 44-kitchen run.
- s_balloon_2_3 full game WITH the timing (`gate`): 642, 8 dishes, no lost order (one game). Without: 624, 464, 386, 539 (mean 503). Kept; the comparison was cut short because Jason wanted the other maps.

## 30 Dec, 06:30 (stopped by Jason; 18 of 44 kitchens replayed, 100 s each)
- before -> now: rapids_2_1 0 -> 353, sushi_4_1 (road) 347, mine_2_5 442 -> 370, mine_4_6 258 -> 263, balloon_6_4 125 -> 233, balloon_5_2 68 -> 133, rapids_3_5 93 -> 93, sushi_5_1 193 -> 85, mine_4_3 130 -> 68, sushi_4_5 25. Still 0: all five wizard kitchens, space_6_2, space_6_5, rapids_4_2A.
- NEXT when Jason says so: the other 26 (chinatown_1_2, 1_3, 1_5, 1_6, lunar_1_1, 1_2, 1_3, 1_5, wonderland, festive 1_1, 1_3, 1_5, summer, moonfestival); mine_4_3 and sushi_5_1 again (lower than before); full games of rapids_2_1, sushi_4_1, mine_2_5. The list is in the session scratchpad rest2.sh.
- Installed: the version with `gate`, `soft`, ferry and the 36 food words. Backup: experiments/agent-src-30dec-0630.

### 30 Dec, morning: the rest of the 44 kitchens, bowls, pots, reach
- Replay of all 44 kitchens finished (100 s): 17 above their earlier best, 19 the same (18 of them 0), 8 lower.
- Full games: s_mine_2_5 1037 (star limits 240/340/460, 4th 1000), s_rapids_2_1 496 in 140 s (160/240/320, 4th 820), s_sushi_4_1 456 in 180 s (260/340/460).
- `CHEF_OLD=bowls`: `soon` counts the partner's food only where it belongs; bowls that went round half full take the rest, spoiled ones nothing. Cakes (s_sushi_5_1): old 0, 85, new 0, 0, so no gain shown; they mostly wait there.
- `CHEF_OLD=clash`: `Game.recipes` (learn/fits) remembers what belongs in one pot; `clashes` turns back when the partner made the pot unfit meanwhile; `wrong_mix` empties such a pot. Unit tests only, not yet seen in a game.
- `CHEF_OLD=nowhere`: dirty plates and spoiled or burnt pots are only picked up when the sink or bin can be reached (`leads`), dirty plates can be handed over.
- `CHEF_OLD=half`: a cooked pot that still lacks something takes the rest where it stands off the heat.
- `CHEF_OLD=back`: `Nav::reach` allows 1.45-1.65 when no floor lies closer. Opens the hatch of s_wonderland_1_4, s_Summer_1_3, s_festivemashup_1_5, the ovens of s_wizard_3_2, a counter in s_wizard_3_3.
- StateLink: floor map margin 5 steps instead of 3 (second hot pot of s_chinatown_1_2 was off the map). Before: experiments/StateLink-margin3.{cs,dll}.
- Known, not touched: s_wizard_5_5 has a floating staircase of separate slabs that moves; the map stops at the gaps. s_summer_1_4 switches its sauce with a pressure plate in the floor of the other room.
- Result of `back` (100 s, one round each): s_wonderland_1_4 0 -> 148. No points still in s_Summer_1_3 (raft has to be steered over), s_festivemashup_1_5 (cannon), s_wizard_3_2 (the ovens stand on islands no chef can walk to, so the reach rule was not the cause), s_wizard_3_3 (two burgers finished but not served).
- `nowhere`/`half`: s_festivemashup_1_1 68 -> 312, s_wonderland_1_1 45 -> 93, s_wonderland_1_3 113 -> 96. Wider map: s_chinatown_1_2 133 -> 201, both pots used.
- Easy kitchens after these changes: sushi_1_2 1032, chinatown_1_1 288, mine_2_4 358, balloon_1_5 270, chinatown_1_7 392, lunar_1_4 388.
- `CHEF_OLD=sent`: with the plate on the partner's side, `still_to_send` leaves out what is on it, lies there or rides there.

### 30 Dec, 11:20: all kitchens, where things stand
- `python3 test-tools/kitchens.py` lists every kitchen with its latest and best 100 s score, full games and star limits (needs the portable disk).
- With `sent` (one round each): moonfestival_1_4 0 -> 116, chinatown_1_6 96 -> 133, lunar_1_1 130 -> 130, chinatown_1_1 285, mine_2_6 348 -> 226, rapids_3_5 93 -> 45. The last two went down without a loop or a stuck chef in the logs; old and new have not taken turns there.
- Still no points in the latest round: 20 kitchens (all wizard, both space, rapids_4_2A, summer 1_2-1_5, moonfestival 1_2, 1_3, 1_5, lunar_1_5, chinatown_1_5, festive 1_3 and 1_5, sushi_5_1).
- Installed: all of the above, 121 tests pass. Source backup: experiments/agent-src-30dec-1120. Not pushed to GitHub.
- NEXT ideas: Jason's OK for new kitchens in LEVELS (mine_2_5, rapids_2_1, balloon_2_2, balloon_2_3, sushi_4_1, lunar_1_2, festivemashup_1_1); s_wizard_3_3 finishes burgers but does not serve them.
- LEVELS: s_mine_2_5 (Burrito 2-5) added with Jason's OK, 30 Dec; eleven kitchens now. The others stay out until Jason says so.

## 30 Dec, evening: a window in the game, installer, Ollama
- `statelink/PartnerUI.cs`: window (` or F8, orange button), pages Play, Talk, Settings, Connect 小智, Model; Chinese and English. Settings in `partner.json`. Tests: `test-tools/window.py 0..4|-1|on|off`.
- `partner-app/`: "Overcooked Partner.app" starts chef and voice, asks for the microphone, ends both with the game or when switched off. Log: `partner.log`.
- Voice app: new mode `--mode game` (src/ui/game), 127.0.0.1:48922. First-time setup tested against a stand-in cloud (code, wait, connect). `prefs.py` reads partner.json: character, how often he talks, name, language.
- xiaozhi.me: no public API to sign in, add a device or set the character, so the window guides through the website. Names read there on 30 Dec, nothing changed.
- `CHEF_MODEL=ollama:NAME` (llm.rs). Tested with a stand-in; Ollama is not installed on this Mac. Remote command `health`.
- Installer: overcooked-partner/install.sh, tested in fresh folders (now deleted). A first start asks about the screen edges; the mod now tries the menu again every 12 s.
- NOT tested: the window with the real microphone and 小智, a second computer, a real Ollama. Before all this: experiments/before-gui.

## 30 Dec, 22:25: first round with the real voice through the window (Jason: "it works")
- He stayed silent for a minute at a time: the game's music (-37 to -46 dB at the microphone) counted as somebody talking, until NOISE_AFTER (60 s). `voice_boost.py` now compares with the usual loudness of the last 10 s; NOISE_AFTER 8 s; CHAT_AFTER 4.5-6.5 s; talk level x0.8 normal, x0.45 often. After 22 s without a word from the player every other turn asks or sulks (`poke` in register.py).
- "你: 。" in the chat: music recognised as notes (very likely: he answered "你这一串音符"). Lines without a letter or digit are ignored and his answer to them is cut off.
- pick.py had grown to 17 GB (MLX keeps freed buffers) and filled the internal disk with swap. Now `mx.set_cache_limit` and `clear_cache`: 2.9 GB after 100 decisions.
- Subtitles with names (我/小智), two lines, everywhere in the game, 8 s.
- voice-app/tests: 36 cases pass. NOT yet heard in the game: all of the above.

## 31 Dec: his own voice came back as Jason's (speakers, no earphones)
- Cause: the echo remover (WebRTC in py-xiaozhi) compared only with his own voice and needs 1-2 s of it to learn the room; pieces got out meanwhile. The game's music was not compared at all.
- Now compared with all the Mac plays (`AEC reference system`, Core Audio tap in libs/system_loopback; audio_codec.py chooses it on macOS, `XIAOZHI_ECHO=self` for the old way). Without the permission macOS gives silence, noticed after 0.6 s of his voice: back to the old way.
- `src/audio_processing/echo_gate.py`: while the speakers play, only a sound that echo removal leaves mostly untouched passes (0.12 s look-back). Off for earphones (by device name). `kitchen/echo.py`: a sentence that repeats his last 8 s is ignored.
- Measured on this Mac, speakers: his voice alone at 75 % volume 0.0 %, with game sound at 45 % 0.2 % got through; a second voice mixed in over both 82 % and understood but for a word or two. Apple's own voice processing let some of his words through at 19 %.
- Costs about 0.2 s more before he answers. 36 voice cases pass. Helper app rebuilt with NSAudioCaptureUsageDescription (macOS asks once). Tried with 小智 in the terminal over the speakers (Jason: "it works"). NOT tested: in the game, where macOS must give the helper app its permission. Before: experiments/before-echo.
