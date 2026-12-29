"""Local addition: what passes between the player, XiaoZhi's cloud and the chef, for the dashboard. One JSON line each, only on this Mac."""

import json
import os
import time
from pathlib import Path

FILE = Path(os.environ.get("KITCHEN_TRACE", str(Path.home() / "Games/Overcooked2-Mod/dash/voice.jsonl")))
_out = None


def send(src: str, dst: str, kind: str, text: str, **more) -> None:
    global _out
    if os.environ.get("XIAOZHI_GAME") != "1" or "KITCHEN_PORT" in os.environ:
        return
    try:
        if _out is None or _out.tell() > 4_000_000:
            FILE.parent.mkdir(exist_ok=True)
            _out = FILE.open("w", encoding="utf-8")
        row = {"t": int(time.time() * 1000), "from": src, "to": dst, "kind": kind, "text": text, "more": more}
        _out.write(json.dumps(row, ensure_ascii=False) + "\n")
        _out.flush()
    except OSError:
        pass
