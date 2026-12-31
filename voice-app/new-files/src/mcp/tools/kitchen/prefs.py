"""Local addition: what the player set in the game window (partner.json in the game folder). Read again whenever the file changes, so it works at once."""

import json
import os
from pathlib import Path

FILE = Path(os.environ.get("PARTNER_FILE", str(Path.home() / "Games/Overcooked2-Mod/partner.json")))
DEFAULT = {"talk": 1, "mood": 1, "call_me": "", "speech": 0}
MOODS = (
    "语气温和友好，少开玩笑，不要撩玩家。",
    "爱开玩笑、爱撒娇、有情绪，可以善意地调侃玩家，但不要撩玩家。",
    "爱开玩笑、爱撒娇、有情绪，也可以轻巧地撩一句，点到为止，不说露骨的话。",
)
PATIENCE = (3.0, 0.8, 0.45)  # how long he lets it stay quiet: rarely, normal, often
_seen: tuple = (None, dict(DEFAULT))


def get() -> dict:
    global _seen
    try:
        stamp = FILE.stat().st_mtime_ns
        if stamp != _seen[0]:
            raw = json.loads(FILE.read_text(encoding="utf-8"))
            _seen = (stamp, {k: raw[k] if isinstance(raw.get(k), type(v)) else v for k, v in DEFAULT.items()})
    except (OSError, ValueError, AttributeError):
        return _seen[1]
    return _seen[1]


def _level(name: str, options: tuple):
    return options[min(max(get()[name], 0), len(options) - 1)]


def patience() -> float:
    return _level("talk", PATIENCE)


def style() -> str:
    p = get()
    call = "".join(c for c in p["call_me"] if c.isalnum() or c in " ·-")[:16].strip()
    return (
        "用“我”说一句短的口语，像一起打游戏的老朋友，每次换个说法；少提问，不讲长故事。"
        + _level("mood", MOODS)
        + (f"偶尔叫玩家“{call}”。" if call else "")
        + ("这位玩家说英语：全部用英语说，食材名也说英语。" if p["speech"] == 1 else "食材名说中文，不要念英文。")
        + "doing 里的事还没做完，不要说已经做好了。"
    )
