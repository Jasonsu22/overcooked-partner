"""The agent's own words coming back through the microphone, recognised by the text: the last net after the echo remover and the gate."""

import time
from collections import deque
from difflib import SequenceMatcher

RECENT = 8.0  # seconds; an echo is understood soon after it was spoken
ENOUGH, SAME = 5, 0.85  # shorter sentences may be the player repeating a word, and that must be heard

_spoken: deque[tuple[float, str]] = deque(maxlen=12)


def _plain(text: str) -> str:
    return "".join(c for c in text.lower() if c.isalnum())


def spoke(text: str) -> None:
    if t := _plain(text):
        _spoken.append((time.monotonic(), t))


def is_echo(text: str) -> bool:
    heard, now = _plain(text), time.monotonic()
    said = "".join(t for at, t in _spoken if now - at < RECENT)
    if len(heard) < ENOUGH or not said:
        return False
    blocks = SequenceMatcher(None, said, heard, autojunk=False).get_matching_blocks()
    return sum(b.size for b in blocks if b.size >= 3) >= SAME * len(heard)
