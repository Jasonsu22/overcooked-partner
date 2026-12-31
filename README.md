# Overcooked partner

A computer partner for **Overcooked! 2** on the Mac. He plays the second chef by himself, listens to you while you play, and talks back: jokes, complaints, requests ("你去上菜，我洗碗！").

You play chef 1 as usual. Chef 2 reads the state of the kitchen straight from the running game, so he never has to look at the screen.

- [What he can do](#what-he-can-do)
- [How it works](#how-it-works)
- [Playing](#playing)
- [Talking to him](#talking-to-him)
- [How well he plays](#how-well-he-plays)
- [What is in this repository](#what-is-in-this-repository)
- [Setting it up again](#setting-it-up-again)
- [Working on it](#working-on-it)
- [Interfaces](#interfaces)
- [Privacy](#privacy)
- [Known limits](#known-limits)

## What he can do

- **Cook whole orders:** fetch, chop, boil, fry, bake, mix batter, plate up, serve, wash up.
- **Work with you:** he sees what you carry and where you stand, leaves work you have taken on, finishes jobs you left half done, and puts things within your reach when you are on the other side.
- **Follow requests** in Chinese or English while he keeps cooking. No word makes him stop playing.
- **Deal with trouble:** burning food, fires, blocked ways, falls, cars, conveyor belts, rafts and counters that travel between two rooms.
- **Talk by himself:** he starts conversations in quiet moments, asks you for help when he needs it, and reacts when a round ends.
- **Remember** between rounds: your wishes, who does which job, corrections, and the best score in each kitchen.

## How it works

```
the game ──(mod, about 30 times a second)──> chef: rules ──> Qwen ──> hands ──> the game
                                                 ^  |
                                your words,      |  |   what he is doing,
                                tool calls       |  v   what just happened
                      you <──(voice)──> 小智 (XiaoZhi, online)
```

There are four parts:

1. **The mod** (C#, BepInEx) runs inside the game. It sends the kitchen as text: chefs, stations, food, pots, orders, score and a map of the floor. It also takes stick and button input for a chef, so the game can stay in the background.
2. **The chef** (Rust) decides and acts. After every action he looks at the kitchen again and starts fresh, so new orders, your moves and moving floors are simply part of the next look.
3. **Qwen** (a small language model on the Mac) chooses between moves.
4. **小智** (a cloud voice agent, [XiaoZhi](https://xiaozhi.me)) hears you and does the talking.

### Who decides what

| Part | Its job | How fast |
|---|---|---|
| **Rules** (`brain.rs`) | List every move that makes sense now and give each a value. Emergencies such as burning food come first. | instant |
| **Qwen** (`pick.py`) | Picks among moves the rules rate about the same. It is asked about the *next* move while the current one is still running, so he does not stand and think. No answer within 0.45 s: the rules decide. | about a quarter of a second |
| **Skills** (`skills.rs`) | Walk there, face the station, wait until the game highlights it, press. Every message re-checks the real position. | 30 times a second |
| **小智** | Turns your sentences into requests and his news into speech. He never steers the chef's hands. | cloud, about a second or more |

The rules are the same for every kitchen: none of them names a particular one. In the tests Qwen chose a different move than the rules in about 18 % of the moves (308 of 1751).

### Things he learned the hard way

- **Two chefs, one pot:** just before he drops something in, he checks whether you were faster or put in something that no longer fits. A mix that no order needs goes into the bin.
- **Two rooms:** he throws food to floor you can reach, sends plates over on counters that travel, and counts what already lies on your side.
- **Moving floors:** he learns the rhythm in which the way to the serving hatch opens, and picks up a finished plate just before it does.
- **Going in circles:** when he has made the same move twice for nothing, he does something else.

## Playing

You need the setup below once. After that:

```bash
./together.sh                  # a random easy kitchen, with 小智
./together.sh s_mine_2_5       # a certain kitchen
./together.sh --rules          # without Qwen, saves about 3 GB of memory
```

This opens Steam and the game if needed, starts a two-player round, puts the chef on chef 2, opens the dashboard and then the voice chat. **q + Return** ends the chat and his chef.

Say **再来一局** for another round. He then picks one of eleven kitchens he plays well, never the same twice in a row:

| Name for `together.sh` | Kitchen |
|---|---|
| `s_sushi_1_1`, `s_sushi_1_2`, `s_sushi_1_3`, `s_sushi_1_4` | Sushi 1 to 4 |
| `s_balloon_1_5` | Tomato pasta |
| `s_mine_2_4`, `s_mine_2_5` | Burritos |
| `s_chinatown_1_1`, `s_chinatown_1_4`, `s_chinatown_1_7` | Chinatown 1 (fruit platters), 4 (hot pots) and 7 (both) |
| `s_lunar_1_4` | Lunar New Year 4 (fruit platters) |

All names are in `scripts/levels.txt`. Only kitchens your own Steam account owns can be opened.

**Dashboard:** <http://127.0.0.1:48930> shows live what passes between you, 小智, the rules, Qwen and the game.

## Talking to him

Clear requests go straight from speech recognition to the chef, without waiting for the cloud model. Everything else goes through 小智, who calls one of twelve tools.

| You want | Say, for example | Tool |
|---|---|---|
| Food or a plate | 给我黄瓜 · 来两只虾 · grab some rice | `kitchen.fetch` |
| Something chopped | 切一下黄瓜 | `kitchen.chop` |
| A job right now | 洗个碗 · 上菜吧 | `kitchen.now` |
| A standing job | 你负责洗碗 | `kitchen.strategy` |
| Certain orders first | 先做鱼的 | `kitchen.strategy` |
| To do something yourself | 我喜欢自己上菜 · 洗碗我来 | `kitchen.strategy` |
| To correct him | 不对，我要的是鱼 | `kitchen.correct` |
| Him to drop a request | 不用了 | `kitchen.cancel_order` |
| His hands empty | 放下 | `kitchen.put_down` |
| Him to remember | 记住，我最爱吃虾 | `kitchen.remember` |
| To ask what he remembers | 你还记得吗？ · 最高分多少？ | `kitchen.memory` |
| To ask how it is going | 现在怎么样？ | `kitchen.status` |
| Another round | 开始游戏 · 再来一局 | `kitchen.start_round` |

The twelfth tool, `kitchen.chat`, is how he starts talking by himself.

He knows 36 foods and things by name, in both languages:

> 饼皮 · 玉米 · 黄瓜 · 米饭 · 虾 · 海苔 · 鱼 · 生菜 · 番茄 · 洋葱 · 蘑菇 · 土豆 · 胡萝卜 · 芝士 · 鸡蛋 · 鸡肉 · 牛肉 · 面包 · 面粉 · 意面 · 盘子 · 葡萄 · 桃子 · 橙子 · 草莓 · 西瓜 · 干果 · 白菜 · 香肠 · 面团 · 巧克力 · 蜂蜜 · 棉花糖 · 牛奶 · 香草 · 冰块

His character is a text on xiaozhi.me: cheeky, a little spoiled, lightly flirtatious, short sentences, few questions. A copy is in `voice/role/`.

## How well he plays

Best results of **two computer chefs** playing a full game together. With a person as chef 1 the score will differ.

| Kitchen | Best score | Stars | Limits for 1 / 2 / 3 / 4 stars |
|---|---|---|---|
| Burritos, `s_mine_2_5` | 1037 | 4 | 240 / 340 / 460 / 1000 |
| Seafood pasta, `s_balloon_2_3` | 642 | 3 | 260 / 360 / 480 / 1050 |
| Pasta in two rooms, `s_balloon_2_2` | 536 | 3 | 220 / 300 / 400 / 700 |
| Rapids, `s_rapids_2_1` | 496 | 3 | 160 / 240 / 320 / 820 |
| Road with cars, `s_sushi_4_1` | 456 | 2 | 260 / 340 / 460 / 1000 |

In rounds of only 100 seconds he already passes the three-star limit in `s_sushi_1_2` (1032), `s_sushi_1_4` (468) and `s_balloon_1_5` (348).

Of 56 kitchens with recordings (30 December 2026), 36 scored in their latest round and 20 did not; see [Known limits](#known-limits). Scores vary from round to round by one or two dishes, so a single round proves little.

## What is in this repository

| Folder | What it is | Name when in use |
|---|---|---|
| `game-mod/` | The mod `StateLink.cs` and its build script | `statelink/` |
| `chef/` | The chef in Rust, and `pick.py`, which runs Qwen | `agent/` |
| `voice-app/` | Our changes to [py-xiaozhi](https://github.com/huangjunsen0406/py-xiaozhi) (MIT, commit `4dba539`): `changes.patch`, `new-files/` and tests | inside the py-xiaozhi folder |
| `voice/` | An earlier voice that runs fully on the Mac, and 小智's character texts | `voice/` |
| `dashboard/` | The live page | `dash/` |
| `scripts/` | Start and test scripts | at the top of the game folder |
| `test-tools/` | Starting rounds, recording, reports | `test-tools/` |
| `video/` | The explanation video, made with Swift and Blender | separate |
| `NOTES.md` | Working notes: findings, measurements, what is still open | `README.md` |

The chef's source, file by file:

| File | Job |
|---|---|
| `brain.rs` | The rules: which moves make sense now, and what each is worth |
| `play.rs` | The loop: choose, act, look again; also your requests |
| `skills.rs` | Walking, picking up, putting down, chopping, throwing, putting out fires |
| `nav.rs` | Shortest way on the floor map |
| `game.rs` | Connection to the mod; travelling counters and moving hatches |
| `plan.rs` | One plan for both players: your half, his half, and whether yours is done |
| `crew.rs` | What he asks of you, and what there is to talk about |
| `words.rs` | Sentences to tasks, Chinese and English |
| `remote.rs` | Commands from the voice app; the list of easy kitchens |
| `memory.rs` | What he remembers between rounds (`memory.json`) |
| `llm.rs` | Asking Qwen, and doing without it |
| `trace.rs` | The log behind the dashboard |

**Not in the repository:** the game, BepInEx, the Python environment, the models, recordings, voice samples, his memory and any account settings.

## Setting it up again

This was built on a MacBook Air with an M5 and 24 GB of memory, macOS 27. It has not been tried on another computer, so take the steps as a guide.

**You need**

- Overcooked! 2 on Steam, signed in while you play. Without Steam the game hangs on its title page.
- [BepInEx](https://github.com/BepInEx/BepInEx) 5.4.23.6 for macOS. The game runs under Rosetta.
- Rust (used here: 1.99) and the .NET SDK (10.0).
- Python 3.13 with `mlx` and `mlx-lm` for Qwen, and the model `mlx-community/Qwen3.5-4B-MLX-4bit` in the Hugging Face cache.
- py-xiaozhi with its own Python environment, and an account on xiaozhi.me.

**Steps**

1. Make a folder, for example `~/Games/Overcooked2-Mod`, and copy `Overcooked2.app` from Steam into it. The Steam installation itself is never changed.
2. Unpack BepInEx into that folder. In `run_bepinex.sh`, set `executable_name="Overcooked2.app"` and `archpreference="x86_64"`. Put the game's Steam number, `728880`, into a file named `steam_appid.txt`.
3. Copy the folders of this repository there under their names *when in use* (table above), and the scripts to the top.
4. Put the Python environment for Qwen in `voice/.venv`.
5. Build the mod and the chef:
   ```bash
   statelink/build.sh
   cd agent && cargo test && cargo build --release
   ```
6. Get py-xiaozhi at commit `4dba539` in `~/Games/py-xiaozhi`, apply `changes.patch`, copy `new-files/` over it and set up its environment as its own instructions say. Its settings go in `~/Games/py-xiaozhi-data`.
7. Put `scripts/xiaozhi.sh` at `~/Games/xiaozhi.sh`. It chooses the microphone by name ("MacBook Air Microphone"); change that on another Mac.
8. Pair the device on xiaozhi.me and paste the character text from `voice/role/role-new.md` there.
9. Run `./start.sh` to see whether the game opens, then `./together.sh`.

The long test scripts write to `/Volumes/Portable-SSD/Overcooked2-Agent/recordings`. Change that path if you have no such disk.

## Working on it

```bash
cd agent && cargo test         # 121 tests, no game needed
```

Build the installed chef with `cargo build --release` only while no round is running.

| Script | What it does |
|---|---|
| `duo.sh SECONDS KITCHEN` | Two computer chefs play one round |
| `survey.sh SECONDS KITCHEN...` | Several kitchens in turn, one result line each |
| `versus.sh ROUNDS SECONDS "PARTS" KITCHEN...` | Old and new behaviour take turns in the same kitchens |
| `ab.sh ROUNDS KITCHEN:SECONDS...` | Rules alone, Qwen between similar moves, Qwen leading |
| `test-tools/kitchens.py` | Every kitchen with latest and best score, full games and star limits |
| `test-tools/dump.sh KITCHEN...` | Saves the floor map and stations of a kitchen for study |

These open and close the game by themselves. `survey.sh` and `versus.sh` stop when they notice that somebody is playing.

**Switches** (environment variables)

- `CHEF_LLM`: unset = rules only, `1` = Qwen between similar moves (what `together.sh` uses), `lead` = Qwen among everything possible.
- `CHEF_OLD=part,part`: turns single newer behaviours off, to compare them. The names stand in the source as `new("...")`.

## Interfaces

Everything listens on this Mac only (127.0.0.1), one line per message.

**48920, the mod.** Sends JSON about 30 times a second: `scene`, `elapsed`, `score`, `orders`, `chefs`; stations and items (`entities`) every sixth message; the floor map (`nav`) every few seconds, more often where the floor moves. It takes:

```
Two 0.000 -1.000 1 0 0      chef, stick x, stick y, pick up, use, dash
level s_sushi_1_2           open a kitchen from the menu
```

**48921, the chef** (`chef-agent remote`). One JSON command per line, one JSON answer:

```
{"cmd": "fetch", "item": "黄瓜", "count": 1}
{"cmd": "strategy", "duty": "wash"}
{"cmd": "status"}
```

**48930, the dashboard.** A web page.

## Privacy

- **Leaves the Mac:** while the voice chat is open, your voice goes to xiaozhi.me, and so do the short game reports 小智 needs to talk about the round.
- **Stays on the Mac:** the game state, every decision, Qwen, the memory and the dashboard.
- App control, camera and screenshots of py-xiaozhi are switched off when it is started by `xiaozhi.sh`.

## Known limits

- **No points yet in 20 kitchens:**
  - all five Wizard kitchens (stairs, and ovens across a gap)
  - both Space kitchens
  - four of the five Summer kitchens (drinks, rafts that must be steered, a sauce switched by a floor plate)
  - three Moon Festival kitchens, two festive ones (one needs a cannon), and `s_rapids_4_2A`, `s_sushi_5_1`, `s_chinatown_1_5`, `s_lunar_1_5`
- Two festive horde kitchens (`s_festivemashup_1_2`, `s_festivemashup_1_4`) have no round clock, so he never starts there.
- Platforms that a chef has to steer are not handled.
- Many of the food words have only been checked by tests, not yet with a real voice.
- Without an internet connection there is no 小智. The local voice in `voice/` is not joined with the current chef.

What was tried, measured and thrown away is in [NOTES.md](NOTES.md).

---

A private hobby project. Overcooked! 2 belongs to its makers; none of its files are in here. py-xiaozhi is MIT-licensed.
