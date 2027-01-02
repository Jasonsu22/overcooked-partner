<p align="center">
  <img src="art/logo.svg" width="96" alt="Overcooked Partner">
</p>

<h1 align="center">Overcooked Partner</h1>

<p align="center">
  <b>没人在线，也有人陪你做菜。</b><br>
  Mac 版《胡闹厨房 2》的 AI 搭档：他当二号厨师，一边做菜一边和你聊天。
</p>

<p align="center">
  <a href="README.en.md">English</a> · <strong>中文</strong>
</p>

**要解决的问题：**《胡闹厨房 2》是给两个人玩的，一半的乐趣在于互相喊来喊去。一个人玩，就只能默默操作两个厨师。这个模组给你一个搭档：他做他那一半，听你的指挥，米饭快糊了会喊你，每次都轮到他洗碗还会抱怨。

<p align="center">
  <img src="https://img.shields.io/badge/macOS-Apple%20芯片-555555?style=flat-square&logo=apple&logoColor=white" alt="Apple 芯片的 Mac">
  <img src="https://img.shields.io/badge/游戏-Steam%20版胡闹厨房%202-F16E22?style=flat-square" alt="Steam 版《胡闹厨房 2》">
  <img src="https://img.shields.io/badge/语言-中文%20%7C%20English-2E9E5B?style=flat-square" alt="会说中文和英文">
  <img src="https://img.shields.io/badge/厨师-Rust-555555?style=flat-square&logo=rust&logoColor=white" alt="厨师程序用 Rust 编写">
  <img src="https://img.shields.io/badge/许可-MIT-2E9E5B?style=flat-square" alt="MIT 许可">
</p>

## ⚡ 快速开始

1. **安装：**运行安装脚本。它把模组装进游戏的一份*副本*，不会改动你的 Steam 游戏。[全部安装方式 ↓](#-安装)
   ```bash
   git clone https://github.com/Jasonsu22/overcooked-partner.git && cd overcooked-partner
   ./install.sh --check     # 只列出缺什么，不做任何改动
   ./install.sh
   ```
2. **连接声音，只需一次：**双击 `~/Games/Overcooked2-Mod` 里的 **Start Overcooked with AI**，点右上角的 **AI 搭档**，打开他，然后按 **连接小智** 那一页操作。[详细步骤 ↓](#-连接小智他的声音)
3. **开玩：**点一个厨房。你是一号厨师，他是二号。直接说话就行。

想了解原理或自己修改？请看[开发者](#-开发者)。

**你能得到什么**

- 👨‍🍳 **能独立完成整单的搭档：**拿、切、煮、上菜、洗碗
- 🗣️ **边玩边聊**，中文英文都行
- 🙋 **你说什么他就做什么**，手上的活也不停
- 💬 **他会主动开口：**报情况、讲笑话、请你帮忙，你不说话时还会来问你
- 🎛️ **游戏里自带窗口**，选厨房、聊天、改设置
- 🔒 **做决定全在本机完成**，只有语音聊天需要联网

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="art/hero-zh-dark.svg">
    <img src="art/hero-zh-light.svg" width="760" alt="你和 AI 厨师一起做菜、一起聊天">
  </picture>
</p>

## ✨ 他会做什么

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>👨‍🍳 真的会做菜</h3>
      煮、煎、烤、和面糊、装盘、上菜、洗碗都会。他直接从运行中的游戏读取厨房的状态，不需要看屏幕。
    </td>
    <td width="50%" valign="top">
      <h3>🙋 听你指挥</h3>
      “给我黄瓜。”“你去洗碗。”“先做鱼的。”清楚的要求会直接交给厨师，不用等云端。没有哪句话会让他停下来不玩。
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🤝 懂得配合</h3>
      他看得到你手里拿着什么，不抢你在做的事，会接着完成你做到一半的活。你在另一边时，他会把食材放到你够得着的地方。
    </td>
    <td valign="top">
      <h3>💬 主动说话</h3>
      上了菜会欢呼，会请你帮忙，会逗你，一局结束会说说感受。你好一会儿不说话，他会来问你，或者撒娇说你把他忘了。
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🔥 应付突发情况</h3>
      快糊的锅、着火、掉下去、汽车、传送带、木筏，还有在两个房间之间移动的台面。
    </td>
    <td valign="top">
      <h3>🧠 有记性</h3>
      你的喜好、谁负责什么、你纠正过的事、每个厨房的最高分，下一局都还记得。
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🎭 性格你来选</h3>
      温和、嘴贫、爱撩，或者你自己写。还能设置他多久说一次话、说什么语言、怎么叫你。
    </td>
    <td valign="top">
      <h3>📝 带名字的字幕</h3>
      你和他说的话都显示在屏幕下方，在游戏的任何画面都有。
    </td>
  </tr>
</table>

<p align="center">
  <img src="art/window-play.jpg" width="720" alt="游戏里的窗口，列出可以选的厨房"><br>
  <sub>游戏里的窗口。右上角的按钮可以切换到英文。</sub>
</p>

## 🚀 安装

**你需要：**一台 Apple 芯片的 Mac、Steam 版《胡闹厨房 2》、大约 9 GB 空闲空间。想让他说话，还需要一个免费的 [xiaozhi.me](https://xiaozhi.me) 账号。

目前只在一台电脑上安装过（MacBook Air M5，24 GB，macOS 27）。

### 用安装脚本

```bash
./install.sh --check
./install.sh
```

`--check` 会列出缺少的工具和获取方法。安装脚本会：

1. 把游戏和你的存档复制到 `~/Games/Overcooked2-Mod`；
2. 下载模组加载器 BepInEx 5.4.23.6，并用固定的校验值核对；
3. 编译并放好模组、厨师程序和辅助应用；
4. 装好固定版本的语音程序 py-xiaozhi，并加上我们的改动。

重复运行是安全的，`git pull` 之后也用它来更新。`./install.sh --help` 会列出 `--game`、`--to`、`--no-voice` 等选项。想全部删除，删掉 `~/Games/Overcooked2-Mod` 即可。

### 让你的 AI 助手来装

把这段话发给它：

> 请从这个仓库安装 Overcooked partner。先运行 `./install.sh --check`，把它标为 MISSING 的东西装好，每次下载前先问我。然后运行 `./install.sh`，再运行 `./install.sh --check`，直到退出码为 0。不要改动 Steam 文件夹里的任何东西。可以开始游戏时告诉我，登录 xiaozhi.me 由我自己来。

脚本输出的每一行都以 `ok`、`MISSING`、`STOPPED` 或 `...` 开头。退出码为 0 表示全部就绪。

<details>
<summary><b>手动安装</b></summary>

1. 新建一个文件夹，例如 `~/Games/Overcooked2-Mod`，把 `Overcooked2.app` 复制进去。在 Steam 里：右键点游戏 → 管理 → 浏览本地文件。
2. 从 [BepInEx 发布页](https://github.com/BepInEx/BepInEx/releases/tag/v5.4.23.6)下载 `BepInEx_macos_universal_5.4.23.6.zip`，解压到这个文件夹，让 `BepInEx/` 和 `run_bepinex.sh` 与游戏放在一起。
3. 在 `run_bepinex.sh` 里设置 `executable_name="Overcooked2.app"` 和 `archpreference="x86_64"`，然后运行 `chmod +x run_bepinex.sh`。
4. 新建文件 `steam_appid.txt`，里面只写一行 `728880`。
5. 把本仓库的文件夹按*使用时的名称*（见[表格](#-开发者)）复制到游戏文件夹，`scripts/` 里的脚本和 `kitchens.txt` 放在最上层。
6. 编译三个部分：
   ```bash
   mkdir -p BepInEx/plugins
   statelink/build.sh                                  # 模组：BepInEx/plugins/StateLink.dll
   partner-app/build.sh                                # Overcooked Partner.app
   cd agent && cargo test && cargo build --release     # 厨师程序
   ```
7. 需要语音的话，在游戏文件夹里：
   ```bash
   git clone https://github.com/huangjunsen0406/py-xiaozhi.git voice-app
   cd voice-app && git checkout 4dba539fb19ad5bab21180f932be6a0114a6aacd
   git apply /path/to/overcooked-partner/voice-app/changes.patch
   cp -R /path/to/overcooked-partner/voice-app/new-files/. .
   uv sync --no-dev --python 3.12
   ```
8. 用 `./start.sh` 启动游戏。右上角出现橙色的 **AI 搭档** 按钮，就说明模组装好了。

</details>

## 🎙 连接小智，他的声音

小智是一个免费的云端服务，负责听你说话，也替他说话。它没有公开的接口让程序替你登录或添加设备，所以这一步要在网站上完成，每台电脑一次。游戏里的窗口也会显示同样的步骤。

1. 按 **`` ` ``**（数字 1 左边的键）或 **F8** 打开窗口，点 **打开他**。macOS 询问时，允许使用麦克风。
2. **连接小智** 那一页会出现六位验证码。点 **复制验证码并打开 xiaozhi.me**，然后登录。
3. 点右上角的 **添加设备**（Add Device），输入验证码，确认添加。还没有智能体？点旁边的小箭头 → **新建智能体**（Create Agent）。
4. 回到游戏，几秒内会自动连接。

### 选择或修改他的性格（系统提示词）

1. 在 **连接小智** 那一页选 *温和*、*嘴贫* 或 *爱撩*，下面会显示全文。
2. 想修改，就点 **用文本编辑打开**，改完保存。你的版本会保存为 *我自己写的*。
3. 点 **复制并打开 xiaozhi.me**。在网页上：你的智能体 → **配置**（Configure）→ **角色**（Role）。打开 **角色介绍**（Role Introduction）旁边的 **自定义**（Customize），换成新的文字，点 **保存**（Save）。
4. 同一页的 **角色音色**（Voice Role）可以换他的语言和声音。改完后，在游戏里把他关闭再打开。

## 🎮 玩和聊

| 窗口的页面 | 用来做什么 |
| --- | --- |
| **开玩** | 选厨房。*适合你们俩* 里是他拿手的。 |
| **聊天** | 对话记录。可以打字、开关麦克风、打断他。 |
| **设置** | 他主要负责什么、你自己做什么、性格、多久说一次话、字幕。 |
| **连接小智** | 第一次使用的验证码，和他的性格文字。 |
| **模型** | 帮他做决定的本机小模型。 |

<p align="center">
  <img src="art/window-settings.jpg" width="640" alt="窗口的设置页">
</p>

| 你想要 | 可以这样说 |
| --- | --- |
| 食材或盘子 | 给我黄瓜 · 来两只虾 · grab some rice |
| 切好的食材 | 切一下黄瓜 |
| 他马上做某件事 | 洗个碗 · 上菜吧 |
| 他一直负责某件事 | 你负责洗碗 |
| 先做某种订单 | 先做鱼的 |
| 自己来做 | 我喜欢自己上菜 · 洗碗我来 |
| 纠正他 | 不对，我要的是鱼 |
| 让他记住 | 记住，我最爱吃虾 |
| 再玩一局 | 再来一局 |

他认得 36 种食材和物品的名字，中文英文都可以。

### 他玩得怎么样

下面是**两个电脑厨师**打完整局的最好成绩。换成你当一号厨师，分数会不一样。

| 厨房 | 最高分 | 星级 |
| --- | --- | --- |
| 卷饼（矿洞 2-5） | 1037 | ⭐⭐⭐⭐ |
| 海鲜意面（热气球 2-3） | 642 | ⭐⭐⭐ |
| 两个房间的意面（热气球 2-2） | 536 | ⭐⭐⭐ |
| 激流 2-1 | 496 | ⭐⭐⭐ |
| 有汽车的马路（寿司 4-1） | 456 | ⭐⭐ |

有 11 个厨房标为适合你们俩。我们测试过的 56 个厨房里，有 20 个他最近一局没有得分，主要是魔法、太空、夏日和中秋的厨房。窗口里会标出难的厨房。

<details>
<summary><b>常见问题</b></summary>

**会改动我的 Steam 游戏吗？**不会。模组装在副本里，存档也是单独的一份。

**要花钱吗？**模组免费，以 MIT 许可开源。你需要自己拥有《胡闹厨房 2》。xiaozhi.me 的账号目前是免费的。

**不要语音也能玩吗？**可以。在设置里关掉语音，或者安装时加 `--no-voice`，他就安静地做菜。

**能和朋友联机吗？**这个模组是给一台 Mac 上的单局设计的，没有测试过联机。

**他把自己的声音或游戏音乐当成我在说话。**在“系统设置 → 隐私与安全性 → 录屏与系统录音”里允许 *Overcooked Partner*。这样他就知道哪些声音是扬声器放出来的，会忽略它们。不会录下任何内容。

**他听不清我说话。**声音大一点，或者把游戏调小一点，尤其是他自己正在说话的时候。戴耳机就完全没有回声。

**他话太多，或者太少。**设置 → *主动说话*，马上生效。

**游戏停在标题画面。**先登录 Steam，再重新启动。

**游戏问屏幕边缘的设置。**按空格键，只会问第一次。

**没有橙色按钮。**看看 `BepInEx/LogOutput.log`。没有这个文件，说明 BepInEx 没有启动，请检查手动安装的第 3 步。

**厨房打开了，但他站着不动。**在窗口里打开他。详情见 `partner.log`。

**他会做菜，但不说话。**在 系统设置 → 隐私与安全性 → 麦克风 里允许 *Overcooked Partner*。

**“你的游戏里没有这个厨房”。**它属于你没有购买的扩展包。

</details>

## 🔧 开发者

```
游戏 ──(模组，每秒约 30 次)──> 厨师：规则 ──> 本机模型 ──> 双手 ──> 游戏
                                  ^  |
                        你的话、  |  |   他在做什么、
                        工具调用  |  v   刚发生了什么
              你 <──(语音)──> 小智（云端）
```

| 部分 | 负责什么 | 速度 |
| --- | --- | --- |
| **规则** | 列出现在所有合理的动作并打分，紧急情况优先。 | 即时 |
| **本机模型** | 在分数相近的动作里选一个，趁当前动作还没做完就先想好。0.45 秒内没有回答，就由规则决定。 | 约 0.25 到 0.4 秒 |
| **技能** | 走过去、面向台面、等游戏高亮后再按键。 | 每秒检查 30 次 |
| **小智** | 把你的话变成要求，把他的消息变成语音，从不直接操作厨师。 | 约一秒或更久 |

<details>
<summary><b>仓库里有什么</b></summary>

| 文件夹 | 内容 | 使用时的名称 |
| --- | --- | --- |
| `install.sh` | 把所有东西装进游戏副本 | – |
| `game-mod/` | C# 模组：`StateLink.cs`（状态和输入）、`PartnerUI.cs`（窗口）、编译脚本 | `statelink/` |
| `chef/` | Rust 厨师程序，以及运行 Qwen 的 `pick.py` | `agent/` |
| `partner-app/` | 辅助应用：启动厨师和语音，申请麦克风权限 | `partner-app/` |
| `voice-app/` | 对 py-xiaozhi 的改动：`changes.patch`、`new-files/`、测试 | `voice-app/`，和 py-xiaozhi 一起 |
| `characters/` | 写好的小智性格，中文和英文 | `characters/` |
| `kitchens.txt` | 厨房的名称，以及他玩得怎么样 | 最上层 |
| `dashboard/` | 实时页面，显示各部分之间传递的内容 | `dash/` |
| `scripts/` | 启动和测试脚本 | 最上层 |
| `test-tools/` | 开局、录制、报告 | `test-tools/` |
| `voice/` | 早期的纯本机语音 | `voice/` |
| `art/`、`video/` | 本页的图片，以及讲解视频 | – |
| `NOTES.md` | 工作笔记（英文）：发现、测量、未完成的事 | `README.md` |

厨师程序的每个文件：

| 文件 | 作用 |
| --- | --- |
| `brain.rs` | 规则：现在哪些动作合理，各值多少分 |
| `play.rs` | 循环：选择、行动、再看一眼；也处理你的要求 |
| `skills.rs` | 走路、拿、放、切、扔、灭火 |
| `nav.rs` | 在地面地图上找最短的路 |
| `game.rs` | 和模组的连接；移动的台面和上菜口 |
| `plan.rs` | 两个人的共同计划，以及你那一半做完没有 |
| `crew.rs` | 他请你做什么，有什么可聊 |
| `words.rs` | 把中英文句子变成任务 |
| `remote.rs` | 来自语音程序的命令；简单厨房的列表 |
| `memory.rs` | 两局之间记住的东西 |
| `llm.rs` | 询问本机模型，没有模型时也能工作 |
| `trace.rs` | 实时页面背后的日志 |

仓库里没有：游戏本身、BepInEx、Python 环境、模型、录像、声音样本、他的记忆和任何账号设置。

</details>

<details>
<summary><b>本机模型</b></summary>

**模型** 那一页可以选：

- **只用规则：**不需要模型，不占额外内存。
- **Ollama：**安装 [Ollama](https://ollama.com/download) 并打开一次，你的模型会自动列出来，小模型可以一键下载。这部分只用替身测试过，还没有用真正的 Ollama 测试。
- **内置 Qwen 3.5 4B：**只有 `voice/.venv`（含 `mlx-lm`）和模型 `mlx-community/Qwen3.5-4B-MLX-4bit` 都在时才会列出，约占 3 GB 内存。

每次决定不到半秒，所以小模型最合适。在我们的测试里，Qwen 约有 18% 的动作和规则选得不一样。

</details>

<details>
<summary><b>编译和测试</b></summary>

你需要苹果的命令行工具（`xcode-select --install`）、[Rust](https://rustup.rs)、[.NET SDK](https://dotnet.microsoft.com/download) 和 [uv](https://docs.astral.sh/uv/)。以下命令在游戏文件夹里运行。

```bash
cd agent && cargo test                   # 123 项测试，不需要游戏
cd agent && cargo build --release        # 只在没有比赛时运行
statelink/build.sh                       # 模组，之后要重启游戏
partner-app/build.sh                     # 辅助应用
```

语音测试不需要麦克风。在 py-xiaozhi 文件夹里运行，`CASES` 是 `voice-app/tests/answer_guard_cases.py` 的路径：

```bash
.venv/bin/python $CASES old              # 回答
.venv/bin/python $CASES new              # 他什么时候主动开口
```

| 脚本 | 作用 |
| --- | --- |
| `together.sh [厨房]` | 不用窗口，从终端开玩 |
| `duo.sh 秒数 厨房` | 两个电脑厨师打一局 |
| `survey.sh 秒数 厨房...` | 依次玩多个厨房，每个一行结果 |
| `versus.sh 局数 秒数 "部分" 厨房...` | 新旧做法轮流对比 |
| `ab.sh 局数 厨房:秒数...` | 只用规则、模型选相近动作、模型主导，三种对比 |
| `test-tools/kitchens.py` | 每个厨房的最好成绩和星级标准 |

最后四个会读写 `/Volumes/Portable-SSD/Overcooked2-Agent/recordings`，没有这块硬盘就改一下路径。`CHEF_OLD=部分,部分` 可以单独关掉某些新做法来对比，名称就是源码里的 `new("...")`。

</details>

<details>
<summary><b>接口</b></summary>

全部只在本机监听（127.0.0.1），每条消息一行。

| 端口 | 谁 | 内容 |
| --- | --- | --- |
| 48920 | 模组 | 以 JSON 发送厨房状态，接收操作 |
| 48921 | 厨师 | 每行一个 JSON 命令，一个 JSON 回答 |
| 48922 | 语音 | 状态、验证码和对话；接受 `mic`、`say`、`hush`、`quit` |
| 48930 | 实时页面 | 网页，由 `together.sh` 启动 |

```
Two 0.000 -1.000 1 0 0                          发给 48920：厨师、摇杆 x、摇杆 y、拿、用、冲刺
level s_sushi_1_2                               发给 48920：打开一个厨房
{"cmd": "fetch", "item": "黄瓜", "count": 1}     发给 48921
```

</details>

<details>
<summary><b>数据存在哪里</b></summary>

| 内容 | 在游戏文件夹里的位置 |
| --- | --- |
| 窗口里的设置 | `partner.json` |
| 他记住的东西 | `memory.json` |
| 你自己写的性格 | `characters/mine.md` |
| 这份副本的存档 | `saves/` |
| 和小智的连接 | `voice-data/`；如果你自己装了 py-xiaozhi，则在 `~/Games/py-xiaozhi-data` |
| 日志 | `partner.log`、`BepInEx/LogOutput.log` |

</details>

## 🙏 致谢

| 项目 | 用来做什么 |
| --- | --- |
| [py-xiaozhi](https://github.com/huangjunsen0406/py-xiaozhi)（MIT） | 语音程序，我们的改动在 `voice-app/` |
| [小智](https://github.com/78/xiaozhi-esp32)（MIT） | 公开的语音协议，以及 xiaozhi.me 的服务 |
| [BepInEx](https://github.com/BepInEx/BepInEx)（LGPL-2.1） | 把模组加载进游戏 |
| [MLX](https://github.com/ml-explore/mlx)（MIT） | 在 Apple 芯片上运行 Qwen |
| [Qwen](https://github.com/QwenLM) | 内置的决策模型 |

《胡闹厨房 2》由 Ghost Town Games 和 Team17 制作。这是一个玩家自制项目，仓库里没有任何游戏文件。

## 🔒 隐私

打开语音时，你说的话和简短的战况会发送到 xiaozhi.me。游戏状态、所有决定、本机模型和他的记忆都留在你的 Mac 上。模组安装语音程序时，会关掉它控制其他应用、使用摄像头、截图和全局快捷键的功能。

## 📄 许可

[MIT](LICENSE)。Copyright 2026 Jason Su。

- `voice-app/` 里的改动基于 py-xiaozhi，它有自己的 [MIT 许可](voice-app/LICENSE-py-xiaozhi)。
- 截图中是《胡闹厨房 2》的画面。游戏和它的图像归制作方所有，不在本许可范围内。
