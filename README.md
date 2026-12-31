<p align="center">
  <img src="art/logo.svg" width="96" alt="Overcooked Partner">
</p>

<h1 align="center">Overcooked Partner</h1>

<p align="center">
  <b>Someone to cook with, even when nobody is online.</b><br>
  An AI chef for Overcooked! 2 on the Mac who plays the second player and talks to you while he does it.
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">中文</a>
</p>

**The problem:** Overcooked! 2 is made for two, and half the fun is shouting at each other. Alone, you steer two chefs in silence. This mod gives you a partner: he cooks his half, does what you ask, warns you when the rice burns, and complains when it is always him who washes up.

<p align="center">
  <img src="https://img.shields.io/badge/macOS-Apple%20silicon-555555?style=flat-square&logo=apple&logoColor=white" alt="macOS on Apple silicon">
  <img src="https://img.shields.io/badge/game-Overcooked!%202%20on%20Steam-F16E22?style=flat-square" alt="Overcooked! 2 on Steam">
  <img src="https://img.shields.io/badge/speaks-中文%20%7C%20English-2E9E5B?style=flat-square" alt="Speaks Chinese and English">
  <img src="https://img.shields.io/badge/chef-Rust-555555?style=flat-square&logo=rust&logoColor=white" alt="The chef is written in Rust">
  <img src="https://img.shields.io/badge/license-MIT-2E9E5B?style=flat-square" alt="MIT License">
</p>

## ⚡ Quick start

1. **Install:** run the installer. It puts the mod into a *copy* of your game; your Steam game is never changed. [All ways to install ↓](#-install)
   ```bash
   git clone https://github.com/Jasonsu22/overcooked-partner.git && cd overcooked-partner
   ./install.sh --check     # says what is missing, changes nothing
   ./install.sh
   ```
2. **Connect his voice once:** double-click **Start Overcooked with AI** in `~/Games/Overcooked2-Mod`, press **AI partner** at the top right, switch him on and follow the page **Connect 小智**. [Step by step ↓](#-connect-小智-his-voice)
3. **Play:** click a kitchen. You are chef 1, he is chef 2. Just talk.

Want to know how it works, or change it? See [For developers](#-for-developers).

**What you get**

- 👨‍🍳 **A partner who cooks whole orders:** fetching, chopping, cooking, serving, washing up
- 🗣️ **Real conversation** while you play, in Chinese or English
- 🙋 **He does what you ask** and keeps cooking meanwhile
- 💬 **He speaks up himself:** news, jokes, requests, and questions when you go quiet
- 🎛️ **A window inside the game** for kitchens, chat and settings
- 🔒 **Decisions stay on your Mac;** only the voice chat goes online

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="art/hero-en-dark.svg">
    <img src="art/hero-en-light.svg" width="760" alt="You and an AI chef cook together and talk to each other">
  </picture>
</p>

## ✨ What he does

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>👨‍🍳 Cooks for real</h3>
      Boils, fries, bakes, mixes batter, plates up, serves and washes. He reads the kitchen straight from the running game, so he never has to look at the screen.
    </td>
    <td width="50%" valign="top">
      <h3>🙋 Follows requests</h3>
      "Grab me a cucumber." "You wash up." "Fish orders first." Clear requests go straight to the chef without waiting for the cloud. No word makes him stop playing.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🤝 Works with you</h3>
      He sees what you carry, leaves work you have taken on, finishes what you left half done, and puts food within your reach when you are on the other side.
    </td>
    <td valign="top">
      <h3>💬 Talks by himself</h3>
      He cheers when a dish goes out, asks for help, teases, and reacts when the round ends. Stay quiet for a while and he asks you something or sulks.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🔥 Handles trouble</h3>
      Burning food, fires, falls, cars, conveyor belts, rafts, and counters that travel between two rooms.
    </td>
    <td valign="top">
      <h3>🧠 Remembers</h3>
      Your wishes, who does which job, your corrections, and the best score in each kitchen, from one round to the next.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🎭 A character you choose</h3>
      Friendly, cheeky or flirty, or your own text. Set how often he talks, his language, and what he calls you.
    </td>
    <td valign="top">
      <h3>📝 Subtitles with names</h3>
      What you and he said appears at the bottom of the screen, everywhere in the game.
    </td>
  </tr>
</table>

<p align="center">
  <img src="art/window-play.jpg" width="720" alt="The window in the game with a list of kitchens"><br>
  <sub>The window in the game, here in Chinese. The button at the top right switches to English.</sub>
</p>

## 🚀 Install

**You need** a Mac with Apple silicon, Overcooked! 2 on Steam, about 9 GB of free space, and a free account on [xiaozhi.me](https://xiaozhi.me) for the voice.

So far this has been installed on one computer only (MacBook Air M5, 24 GB, macOS 27).

### With the installer

```bash
./install.sh --check
./install.sh
```

`--check` names every missing tool and how to get it. The installer then

1. copies the game and your saved progress to `~/Games/Overcooked2-Mod`,
2. downloads the mod loader BepInEx 5.4.23.6 and checks it against a fixed checksum,
3. builds and places the mod, the chef and the helper app,
4. sets up the voice app py-xiaozhi in a fixed version, with our changes.

Running it again is safe, and is also how you update after a `git pull`. `./install.sh --help` lists the options, such as `--game`, `--to` and `--no-voice`. To remove everything, delete `~/Games/Overcooked2-Mod`.

### With your AI agent

Give it this:

> Install the Overcooked partner from this repository. Run `./install.sh --check` and install whatever it reports as MISSING, asking me before each download. Then run `./install.sh` and `./install.sh --check` again until it ends with exit code 0. Do not change anything in the Steam folder. Tell me when I can start the game, and leave signing in to xiaozhi.me to me.

Every line the script prints starts with `ok`, `MISSING`, `STOPPED` or `...`. Exit code 0 means everything is in place.

<details>
<summary><b>By hand</b></summary>

1. Make a folder, for example `~/Games/Overcooked2-Mod`, and copy `Overcooked2.app` into it. In Steam: right click on the game → Manage → Browse local files.
2. Download `BepInEx_macos_universal_5.4.23.6.zip` from the [BepInEx releases](https://github.com/BepInEx/BepInEx/releases/tag/v5.4.23.6) and unpack it there, so that `BepInEx/` and `run_bepinex.sh` lie next to the game.
3. In `run_bepinex.sh` set `executable_name="Overcooked2.app"` and `archpreference="x86_64"`, then `chmod +x run_bepinex.sh`.
4. Create a file `steam_appid.txt` with the single line `728880`.
5. Copy the folders of this repository into the game folder under their names *when in use* ([table](#-for-developers)), and the scripts from `scripts/` and `kitchens.txt` to the top.
6. Build the three parts:
   ```bash
   mkdir -p BepInEx/plugins
   statelink/build.sh                                  # the mod: BepInEx/plugins/StateLink.dll
   partner-app/build.sh                                # Overcooked Partner.app
   cd agent && cargo test && cargo build --release     # the chef
   ```
7. For the voice, inside the game folder:
   ```bash
   git clone https://github.com/huangjunsen0406/py-xiaozhi.git voice-app
   cd voice-app && git checkout 4dba539fb19ad5bab21180f932be6a0114a6aacd
   git apply /path/to/overcooked-partner/voice-app/changes.patch
   cp -R /path/to/overcooked-partner/voice-app/new-files/. .
   uv sync --no-dev --python 3.12
   ```
8. Start the game with `./start.sh`. If the orange button **AI partner** shows at the top right, the mod is in.

</details>

## 🎙 Connect 小智, his voice

小智 (XiaoZhi) is a free cloud service that hears you and speaks for him. It has no public way for a program to sign in or add a device, so you do this part on its website, once per computer. The window in the game shows the same steps.

1. Open the window with **`` ` ``** (left of the 1) or **F8** and press **Switch him on**. Allow the microphone when macOS asks.
2. The page **Connect 小智** shows a code of six digits. Press **Copy code and open xiaozhi.me** and sign in.
3. Press **Add Device** (添加设备) at the top right, enter the code, press **Add**. No agent yet? Use the small arrow beside it → **Create Agent** (新建智能体).
4. Go back to the game. He connects by himself within a few seconds.

### Choose or change his character (the system prompt)

1. On the page **Connect 小智** choose *Friendly*, *Cheeky* or *Flirty*. The text is shown below it.
2. To change it, press **Edit in TextEdit** and save. Your version is kept as *My own*.
3. Press **Copy and open xiaozhi.me**. There: your agent → **Configure** (配置) → **Role** (角色). Switch on **Customize** (自定义) beside **Role Introduction** (角色介绍), replace the text, press **Save** (保存).
4. **Voice Role** (角色音色) on the same page sets his language and voice. Then switch him off and on in the game.

## 🎮 Play and talk

| Page of the window | What it is for |
| --- | --- |
| **Play** | Choose a kitchen. *Good for the two of you* lists the ones he plays well. |
| **Talk** | The conversation. Type instead of speaking, switch the microphone, interrupt him. |
| **Settings** | His main job, what you do yourself, his character, how often he talks, subtitles. |
| **Connect 小智** | The code for the first time, and his character text. |
| **Model** | The small local model that helps him decide. |

<p align="center">
  <img src="art/window-settings.jpg" width="640" alt="The settings page of the window">
</p>

| You want | Say, for example |
| --- | --- |
| Food or a plate | 给我黄瓜 · 来两只虾 · grab some rice |
| Something chopped | 切一下黄瓜 |
| A job right now | 洗个碗 · 上菜吧 |
| A standing job | 你负责洗碗 |
| Certain orders first | 先做鱼的 |
| To do something yourself | 我喜欢自己上菜 · 洗碗我来 |
| To correct him | 不对，我要的是鱼 |
| Him to remember something | 记住，我最爱吃虾 |
| Another round | 再来一局 |

He knows 36 foods and things by name, in both languages.

### How well he plays

These are the best results of **two computer chefs** in a full game. With you as chef 1 the score will differ.

| Kitchen | Best score | Stars |
| --- | --- | --- |
| Burritos (Mine 2-5) | 1037 | ⭐⭐⭐⭐ |
| Seafood pasta (Balloon 2-3) | 642 | ⭐⭐⭐ |
| Pasta in two rooms (Balloon 2-2) | 536 | ⭐⭐⭐ |
| Rapids 2-1 | 496 | ⭐⭐⭐ |
| Road with cars (Sushi 4-1) | 456 | ⭐⭐ |

Eleven kitchens are marked as good for the two of you. In 20 of the 56 kitchens we tested he scored nothing in his latest round, mostly Wizard, Space, Summer and Moon Festival; the window marks the hard ones.

<details>
<summary><b>FAQ</b></summary>

**Does it change my Steam game?** No. The mod lives in a copy, with its own copy of your saved progress.

**What does it cost?** The mod is free and open source under the MIT license. You need your own Overcooked! 2. A xiaozhi.me account is free at the time of writing.

**Can I play without the voice?** Yes. Switch the voice off in Settings, or install with `--no-voice`. He then cooks in silence.

**Can I play online with friends?** This mod is made for a round on one Mac. Playing online with it has not been tested.

**He answers his own voice, or the game's music.** Allow *Overcooked Partner* under System Settings → Privacy & Security → Screen & System Audio Recording. He then knows what comes from the speakers and ignores it. Nothing is recorded.

**He does not hear me well.** Speak up a little or turn the game down, above all when he is talking himself. With headphones there is no echo at all.

**He talks too much, or too little.** Settings → *Talks by himself*. It works at once.

**The game stays on its title page.** Sign in to Steam, then start again.

**The game asks about the edges of the screen.** Press Space. It asks only the first time.

**There is no orange button.** Look at `BepInEx/LogOutput.log`. Without that file BepInEx did not start: check step 3 of the manual install.

**The kitchen opens, but he stands still.** Switch him on in the window. Details are in `partner.log`.

**He cooks, but does not talk.** Allow the microphone for *Overcooked Partner* in System Settings → Privacy & Security → Microphone.

**"Your game does not offer this kitchen."** It belongs to an add-on you do not own.

</details>

## 🔧 For developers

```
the game ──(mod, about 30 times a second)──> chef: rules ──> local model ──> hands ──> the game
                                                 ^  |
                                your words,      |  |   what he is doing,
                                tool calls       |  v   what just happened
                      you <──(voice)──> 小智 (online)
```

| Part | Its job | How fast |
| --- | --- | --- |
| **Rules** | List every move that makes sense now and give each a value. Emergencies come first. | instant |
| **Local model** | Picks among moves the rules rate about the same, while the current move is still running. No answer within 0.45 s: the rules decide. | about 0.25 to 0.4 s |
| **Skills** | Walk there, face the station, wait until the game highlights it, press. | 30 checks a second |
| **小智** | Turns your sentences into requests, and his news into speech. Never steers the chef's hands. | about a second or more |

<details>
<summary><b>What is in this repository</b></summary>

| Folder | What it is | Name when in use |
| --- | --- | --- |
| `install.sh` | Puts everything into a copy of the game | – |
| `game-mod/` | The mod in C#: `StateLink.cs` (state and input), `PartnerUI.cs` (the window), build script | `statelink/` |
| `chef/` | The chef in Rust, and `pick.py`, which runs Qwen | `agent/` |
| `partner-app/` | The helper app: starts chef and voice, asks for the microphone | `partner-app/` |
| `voice-app/` | Our changes to py-xiaozhi: `changes.patch`, `new-files/`, tests | `voice-app/`, with py-xiaozhi |
| `characters/` | Ready characters for 小智, in Chinese and English | `characters/` |
| `kitchens.txt` | The kitchens with plain names, and how well he does in them | at the top |
| `dashboard/` | A live page of what goes between the parts | `dash/` |
| `scripts/` | Start and test scripts | at the top |
| `test-tools/` | Starting rounds, recording, reports | `test-tools/` |
| `voice/` | An earlier voice that runs fully on the Mac | `voice/` |
| `art/`, `video/` | Pictures for this page, and the explanation video | – |
| `NOTES.md` | Working notes: findings, measurements, what is still open | `README.md` |

The chef, file by file:

| File | Job |
| --- | --- |
| `brain.rs` | The rules: which moves make sense now, and what each is worth |
| `play.rs` | The loop: choose, act, look again; also your requests |
| `skills.rs` | Walking, picking up, putting down, chopping, throwing, putting out fires |
| `nav.rs` | Shortest way on the floor map |
| `game.rs` | Connection to the mod; travelling counters and moving hatches |
| `plan.rs` | One plan for both players, and whether your half is done |
| `crew.rs` | What he asks of you, and what there is to talk about |
| `words.rs` | Sentences to tasks, Chinese and English |
| `remote.rs` | Commands from the voice app; the list of easy kitchens |
| `memory.rs` | What he remembers between rounds |
| `llm.rs` | Asking the local model, and doing without it |
| `trace.rs` | The log behind the dashboard |

Not in the repository: the game, BepInEx, Python environments, models, recordings, voice samples, his memory and any account settings.

</details>

<details>
<summary><b>Local models</b></summary>

The page **Model** offers

- **Rules only:** no model, no extra memory.
- **Ollama:** install [Ollama](https://ollama.com/download) and open it once. Your models show up by themselves, and small ones can be downloaded with a button. This was tested with a stand-in, not yet with a real Ollama.
- **Qwen 3.5 4B, built in:** listed only if `voice/.venv` with `mlx-lm` and the model `mlx-community/Qwen3.5-4B-MLX-4bit` are there. It uses about 3 GB of memory.

He has less than half a second per decision, so small models suit best. In our tests Qwen chose a different move than the rules in about 18 % of the moves.

</details>

<details>
<summary><b>Build and test</b></summary>

You need Apple's command line tools (`xcode-select --install`), [Rust](https://rustup.rs), the [.NET SDK](https://dotnet.microsoft.com/download) and [uv](https://docs.astral.sh/uv/). The commands run in the game folder.

```bash
cd agent && cargo test                   # 123 tests, no game needed
cd agent && cargo build --release        # only while no round is running
statelink/build.sh                       # the mod; restart the game afterwards
partner-app/build.sh                     # the helper app
```

The voice cases need no microphone. From the py-xiaozhi folder, with `CASES` as the path to `voice-app/tests/answer_guard_cases.py`:

```bash
.venv/bin/python $CASES old              # answers
.venv/bin/python $CASES new              # when he starts talking by himself
```

| Script | What it does |
| --- | --- |
| `together.sh [KITCHEN]` | Plays from the terminal instead of the window |
| `duo.sh SECONDS KITCHEN` | Two computer chefs play one round |
| `survey.sh SECONDS KITCHEN...` | Several kitchens in turn, one result line each |
| `versus.sh ROUNDS SECONDS "PARTS" KITCHEN...` | Old and new behaviour take turns |
| `ab.sh ROUNDS KITCHEN:SECONDS...` | Rules alone, model between similar moves, model leading |
| `test-tools/kitchens.py` | Every kitchen with its best scores and star limits |

The last four write to or read from `/Volumes/Portable-SSD/Overcooked2-Agent/recordings`; change that path if you have no such disk. `CHEF_OLD=part,part` turns single newer behaviours off, to compare them; the names stand in the source as `new("...")`.

</details>

<details>
<summary><b>Interfaces</b></summary>

Everything listens on this Mac only (127.0.0.1), one line per message.

| Port | Who | What |
| --- | --- | --- |
| 48920 | the mod | Sends the kitchen as JSON, takes input |
| 48921 | the chef | One JSON command per line, one JSON answer |
| 48922 | the voice | Its state, the code and the conversation; takes `mic`, `say`, `hush`, `quit` |
| 48930 | the dashboard | A web page; started by `together.sh` |

```
Two 0.000 -1.000 1 0 0                          to 48920: chef, stick x, stick y, pick up, use, dash
level s_sushi_1_2                               to 48920: open a kitchen
{"cmd": "fetch", "item": "黄瓜", "count": 1}     to 48921
```

</details>

<details>
<summary><b>Where things are stored</b></summary>

| What | Where in the game folder |
| --- | --- |
| Settings from the window | `partner.json` |
| What he remembers | `memory.json` |
| Your own character text | `characters/mine.md` |
| Saved progress of this copy | `saves/` |
| Connection to 小智 | `voice-data/`, or `~/Games/py-xiaozhi-data` if you set up py-xiaozhi yourself |
| Logs | `partner.log`, `BepInEx/LogOutput.log` |

</details>

## 🙏 Acknowledgements

| Project | What we use it for |
| --- | --- |
| [py-xiaozhi](https://github.com/huangjunsen0406/py-xiaozhi) (MIT) | The voice app. Our changes are in `voice-app/`. |
| [XiaoZhi](https://github.com/78/xiaozhi-esp32) (MIT) | The open voice protocol, and the service at xiaozhi.me |
| [BepInEx](https://github.com/BepInEx/BepInEx) (LGPL-2.1) | Loads the mod into the game |
| [MLX](https://github.com/ml-explore/mlx) (MIT) | Runs Qwen on Apple silicon |
| [Qwen](https://github.com/QwenLM) | The built-in decision model |

Overcooked! 2 is by Ghost Town Games and Team17. This is a fan project; none of the game's files are in this repository.

## 🔒 Privacy

While the voice is on, your speech and short reports about the round go to xiaozhi.me. The state of the game, every decision, the local model and his memory stay on your Mac. When the mod sets up the voice app, it switches off its control over other apps, its camera, its screenshots and its global hotkeys.

## 📄 License

[MIT](LICENSE). Copyright 2026 Jason Su.

- The changes in `voice-app/` build on py-xiaozhi, which is under its own [MIT license](voice-app/LICENSE-py-xiaozhi).
- The screenshots show Overcooked! 2. The game and its pictures belong to their makers and are not covered by this license.
