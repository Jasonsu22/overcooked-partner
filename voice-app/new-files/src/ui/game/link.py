"""One line of JSON per message on 127.0.0.1:48922. The mod draws what it gets here and sends what is pressed.

Out: {"state": "starting|code|connecting|on|failed", "code": "123456", "message": "...", "mic": true, "mood": "...", "lines": ["you|...", "ai|...", "note|..."]}
In:  {"cmd": "mic"} | {"cmd": "say", "text": "..."} | {"cmd": "hush"} | {"cmd": "quit"}
A connection that sends anything but JSON objects is closed at once, so a web page cannot talk its way in.
"""

import asyncio
import json
import os
from collections import deque
from collections.abc import Callable

from src.logging import get_logger

logger = get_logger()
PORT = int(os.environ.get("XIAOZHI_GAME_PORT", "48922"))
KEEP = 60


class GameLink:
    def __init__(self) -> None:
        self.view = {"state": "starting", "code": "", "message": "", "mic": False, "mood": "neutral"}
        self.lines: deque[str] = deque(maxlen=KEEP)
        self.on_command: Callable[[dict], None] | None = None
        self._writers: set[asyncio.StreamWriter] = set()
        self._server: asyncio.Server | None = None

    async def open(self) -> None:
        if self._server is None:
            self._server = await asyncio.start_server(self._serve, "127.0.0.1", PORT)
            logger.info("game window: listening on 127.0.0.1:%s", PORT)

    def show(self, **changes) -> None:
        if any(self.view.get(k) != v for k, v in changes.items()):
            self.view.update(changes)
            self._send()

    def line(self, who: str, text: str) -> None:
        self.lines.append(f"{who}|{text.strip()}")
        self._send()

    def _packet(self) -> bytes:
        return (json.dumps({**self.view, "lines": list(self.lines)}, ensure_ascii=False) + "\n").encode()

    def _send(self) -> None:
        data = self._packet()
        for w in list(self._writers):
            if w.is_closing() or w.transport.get_write_buffer_size() > 1_000_000:
                self._writers.discard(w)
                w.close()
            else:
                w.write(data)

    async def _serve(self, r: asyncio.StreamReader, w: asyncio.StreamWriter) -> None:
        self._writers.add(w)
        try:
            w.write(self._packet())
            while line := await r.readline():
                try:
                    ask = json.loads(line)
                    if not isinstance(ask, dict):
                        break
                except ValueError:
                    break
                if self.on_command:
                    self.on_command(ask)
                elif ask.get("cmd") == "quit":  # still waiting for the code
                    logger.info("closed from the game while starting")
                    os._exit(0)
        except (OSError, ValueError):  # gone, or a line without end
            pass
        finally:
            self._writers.discard(w)
            w.close()


link = GameLink()
