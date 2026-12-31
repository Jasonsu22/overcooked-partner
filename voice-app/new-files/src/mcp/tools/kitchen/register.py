from __future__ import annotations

import asyncio
import json
import os
import random
import time
from collections.abc import Callable

from src.logging import get_logger
from src.mcp.tooling import McpTool, Property, PropertyList, PropertyType

from . import prefs, trace

logger = get_logger()
NEVER = "不要问玩家累不累、困不困、要不要休息，也不要说玩家声音低落；不要像客服一样问“还需要什么”。"
PORT = int(os.environ.get("KITCHEN_PORT", "48921"))  # another port keeps tests away from a running game
HONEST = {
    True: "我已经听到、正要去做，还没做完。用“我”简短答应一句，不要说已经做好了。",
    False: "没有办到。如实告诉玩家没办成和原因，不要说已经去做了。",
}


def enabled() -> bool:
    return os.environ.get("XIAOZHI_GAME") == "1"


async def ask_chef(timeout: float = 1.5, **ask) -> dict:
    async def go():
        r, w = await asyncio.open_connection("127.0.0.1", PORT)
        try:
            w.write((json.dumps(ask, ensure_ascii=False) + "\n").encode())
            await w.drain()
            return json.loads(await r.readline())
        finally:
            w.close()

    try:
        return await asyncio.wait_for(go(), timeout)
    except (OSError, ValueError, asyncio.TimeoutError):
        return {"ok": False, "why": "the game or the chef program is not running"}


LONG_QUIET = 22.0
POKE = (  # the player has not said a word for a while: get him talking
    "玩家好一会儿没说话了。问他一个轻松的小问题，比如今天过得怎么样、晚上想吃什么。",
    "玩家好一会儿没理你了。假装委屈，问他是不是只顾着做菜把你忘了。",
    "玩家一直没说话。猜一猜他在想什么，猜得离谱一点，再问猜对没有。",
    "玩家好一会儿没出声。问他要不要换个分工，或者现在最需要你帮什么。",
    "玩家太安静了。跟他打个小赌，比如谁先端出下一盘，问他敢不敢。",
    "玩家很久没说话了。出一个跟吃有关的二选一，问他选哪个。",
)
PLAIN = {"joke", "joke2", "tease", "tease2", "cheer", "spoil", "spoil2", "doing", "see", "life", "goal", "talk", "idle"}
_pokes = [random.randrange(len(POKE)), 0]


def poke(plan: str, quiet: float) -> str | None:
    """Every other time, when nothing more important is going on: a question or a bit of sulking instead of a remark."""
    if quiet < LONG_QUIET or plan not in PLAIN:
        _pokes[1] = 0 if quiet < LONG_QUIET else _pokes[1]
        return None
    _pokes[1] += 1
    if _pokes[1] % 2 == 0:
        return None
    _pokes[0] += 1
    return POKE[_pokes[0] % len(POKE)] + "只说一句。"


_tasks: set = set()


def _report(route: str, answer: dict) -> None:
    from src.mcp.tools import kitchen

    if kitchen.on_answer:
        kitchen.on_answer(route, answer)


def pass_on_words(text: str, note: Callable[[str], None] | None = None) -> None:
    """Send recognised speech straight to the chef, without waiting for the cloud model to decide."""

    async def go():
        a = await ask_chef(cmd="heard", text=text)
        _report("speech", a)
        if a.get("ok"):
            logger.info("chef acts on speech: %s", a.get("did"))
            if note:
                note(f"chef: {a.get('did')}")

    try:
        t = asyncio.get_running_loop().create_task(go())
    except RuntimeError:
        return
    _tasks.add(t)
    t.add_done_callback(_tasks.discard)


def register_kitchen_tools(add_tool: Callable[[McpTool], None]) -> None:
    def tool(cmd: str):
        async def run(args: dict) -> str:
            began = time.monotonic()
            a = await ask_chef(cmd=cmd, **args)
            trace.send("xiaozhi", "link", "tool", cmd, args=args, ok=a.get("ok"), did=a.get("did"), why=a.get("why"), ms=int((time.monotonic() - began) * 1000))
            _report("tool", a)
            if cmd != "status" or not a.get("ok"):
                a["tell_player"] = HONEST[bool(a.get("ok"))]
                if a.get("ok") and args.get("duty") == "wash":
                    a["tell_player"] = "先撒娇抱怨一句又是你洗碗，再乖乖答应。还没洗完，不要说已经洗好了。"
            return json.dumps(a, ensure_ascii=False)

        return run

    async def chat(_args: dict) -> str:
        a = await ask_chef(cmd="turn")  # the chef program sees the kitchen and says what is worth talking about
        _report("chat", a)
        from src.mcp.tools import kitchen

        if how := poke(str(a.get("plan")), kitchen.player_quiet):
            a["plan"], a["how_to_speak"] = "poke", how
            trace.send("link", "xiaozhi", "turn", how, plan="poke")
        a["style"] = prefs.style() + NEVER
        return json.dumps(a, ensure_ascii=False)

    none = PropertyList([])
    for t in (
        McpTool(
            "kitchen.chat",
            "玩家只说“你好小智”、没有别的内容时，必须先调用：说明你们正一起玩《胡闹厨房2》，轮到你主动开口。"
            "返回的 how_to_speak 是这次该说什么（加油、分工、请玩家帮忙、道谢、闲聊），照着它的意思用自己的话说一句短的，不要打招呼，不要问“怎么啦”。" + NEVER,
            none,
            chat,
        ),
        McpTool(
            "kitchen.fetch",
            "你正在和玩家一起玩《胡闹厨房2》，游戏里的另一个角色就是你自己，说话永远用“我”，不要说“厨师”“模型”“系统”。" + NEVER + "玩家要食材或盘子时调用（如“帮我拿个黄瓜”），你会拿到玩家旁边的台子上。"
            "参数: item - 食材名, count - 数量(1-4)。成功后只简短答应一句，如“好嘞，黄瓜马上到”。",
            PropertyList(
                [
                    Property("item", PropertyType.STRING),
                    Property("count", PropertyType.INTEGER, default_value=1, min_value=1, max_value=4),
                ]
            ),
            tool("fetch"),
        ),
        McpTool(
            "kitchen.status",
            "查看当前这局《胡闹厨房2》的实时情况：得分、订单、我(chef)正在做什么、手里拿着什么、有没有着火；kitchen 里有每个订单还缺什么、每口锅还要多久和多久会糊、干净和脏盘子数、已切好的菜。玩家问该做什么时，根据这些给一个建议。"
            "玩家问游戏情况或你在干嘛时必须先调用，不要编造。用一两句口语回答，活泼一点，食材名说中文。chef_is 是你正在做、还没做完的事；只有 just_did 里的才是做完的，没做完的不要说已经做好了。",
            none,
            tool("status"),
        ),
        McpTool(
            "kitchen.strategy",
            "玩家给你分工或定策略时调用，一直有效直到改变。duty - 你主要负责什么：cook(煮/煎) chop(切菜) wash(洗碗) serve(装盘上菜)，none 表示不固定；"
            "first - 优先做含哪种食材的订单，如“鱼”，none 表示取消优先。没提到的参数留空字符串。"
            "例：“你负责洗碗”→duty=wash；“先做鱼的”→first=鱼；“随便你”→duty=none, first=none, leave=none。"
            "leave - 玩家想自己做、你不要碰的工作(同 duty 的取值)，如“我喜欢自己上菜”“洗碗我来”→leave=serve/wash。会一直记到下一局。",
            PropertyList(
                [
                    Property("duty", PropertyType.STRING, default_value=""),
                    Property("first", PropertyType.STRING, default_value=""),
                    Property("leave", PropertyType.STRING, default_value=""),
                ]
            ),
            tool("strategy"),
        ),
        McpTool(
            "kitchen.correct",
            "玩家说你弄错了时调用，如“不对”“不是这个”“我要的是鱼”。会放弃刚才的事，改拿正确的东西。"
            "item - 玩家真正要的食材，没说就留空字符串，然后问玩家要什么。先认个错，再简短回答。",
            PropertyList([Property("item", PropertyType.STRING, default_value="")]),
            tool("correct"),
        ),
        McpTool(
            "kitchen.chop",
            "玩家让你切某种食材时调用，如“切一下黄瓜”。你会去拿、切好，留在砧板上。只是要食材、不用切时用 kitchen.fetch。参数: item - 食材名。",
            PropertyList([Property("item", PropertyType.STRING)]),
            tool("chop"),
        ),
        McpTool(
            "kitchen.now",
            "玩家让你马上干某种活时必须调用，如“洗个碗”“上菜吧”“快去洗盘子”。不调用就等于没去做，不要只答应。参数: duty - wash(洗碗) serve(上菜) chop(切菜) cook(煮)。",
            PropertyList([Property("duty", PropertyType.STRING)]),
            tool("now"),
        ),
        McpTool(
            "kitchen.remember",
            "玩家让你记住喜好或教你东西时调用，如“记住，我最爱吃虾”。如果说的是谁做哪种工作，改用 kitchen.strategy。text - 用一句话写下要记住的内容。下一局也会记得。",
            PropertyList([Property("text", PropertyType.STRING)]),
            tool("remember"),
        ),
        McpTool(
            "kitchen.memory",
            "查看你记得的东西：玩家说过的喜好、分工、最近的纠正、各厨房的最好成绩和烧糊次数。玩家问你记不记得、上次怎样、最高分时先调用，不要编造。",
            none,
            tool("memory"),
        ),
        McpTool("kitchen.cancel_order", "只在玩家明确说刚才让你做的那件事不用做了时调用。你会放下那件事，继续做别的菜。你在游戏里永远不会停手，也不要说你停下来了。", none, tool("stop")),
        McpTool("kitchen.put_down", "玩家让你把手里的东西放下时调用。", none, tool("put_down")),
        McpTool("kitchen.start_round", "玩家说开始游戏、再来一局、下一局时调用，会开始新的一局。", none, tool("start")),
    ):
        add_tool(t)
