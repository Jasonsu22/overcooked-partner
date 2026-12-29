"""Local addition: lets XiaoZhi direct the Overcooked 2 chef on this Mac (chef-agent remote, 127.0.0.1:48921)."""

import time

from . import trace
from .register import ask_chef, enabled, pass_on_words, register_kitchen_tools

on_answer = None  # set by the answer guard: (route, answer) -> None
_own = ("", 0.0)


def own_start(word: str) -> None:
    """Remember that the app, not the player, is about to say the wake word."""
    global _own
    _own = (word, time.monotonic())


def is_own_start(text: str) -> bool:
    return bool(_own[0]) and text.strip(" ，。,.!！") == _own[0] and time.monotonic() - _own[1] < 6


__all__ = ["ask_chef", "enabled", "is_own_start", "own_start", "pass_on_words", "register_kitchen_tools"]
