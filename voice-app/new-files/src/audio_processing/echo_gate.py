"""Local addition: while the speakers play, lets the microphone through only when somebody in the room is speaking.

The echo remover needs a moment to learn the room, and small pieces of the agent's own words slip out until then.
What it removes well is echo; what it leaves nearly untouched is a person. That difference is what the gate looks at.
"""

import re
from collections import deque

import numpy as np

PLAYING, TAIL = 0.002, 0.3  # the speakers play when the reference is louder than this, and the room rings on a little
LEFT, LOUD = 0.5, 0.008  # a person: over half of the sound is left after echo removal (-6 dB), and it is not faint (-42 dB)
KEEP, KEEP_LOUD = 0.2, 0.004  # the same for a sentence that has already begun
OPEN_AFTER, STAY = 0.12, 0.6  # seconds of that before the gate opens, and how long it stays open afterwards
LOOK_BACK = 0.12  # everything is passed on this much later, so that a word is let through from its beginning
LEARNED, GIVE_UP = 1.0, 6.0  # seconds of well removed echo that prove it has learned; without proof the gate gives in

ON_THE_HEAD = re.compile(r"head(phone|set)|earphone|earpod|airpod|buds|beats|耳机", re.I)  # no echo there


class EchoGate:
    def __init__(self) -> None:
        self.enabled = True
        self.tail = self.hold = self.person = self.learned = self.played = 0.0
        self.before = self.after = 0.0
        self.line: deque[tuple[np.ndarray, bool]] = deque()  # sound waiting, and whether it may pass
        self.shut = 0.0  # seconds held back, for the log

    @property
    def ready(self) -> bool:
        return self.learned >= LEARNED or self.played >= GIVE_UP

    def __call__(self, before: np.ndarray, after: np.ndarray, reference: float) -> np.ndarray:
        """before and after echo removal, the same moment; reference is the loudness (RMS) of what the speakers played."""
        if not self.enabled:
            return after
        dt = len(after) / 16000
        self.tail = TAIL if reference > PLAYING else max(0.0, self.tail - dt)
        self.before += (float(np.mean(before * before)) - self.before) * 0.5
        self.after += (float(np.mean(after * after)) - self.after) * 0.5
        self.hold = max(0.0, self.hold - dt)
        if self.tail <= 0:  # nothing plays: everything passes
            self.person, may = 0.0, True
        else:
            b, a = self.before**0.5, self.after**0.5
            if reference > PLAYING:
                self.played += dt
                if b > 0.002 and a < 0.25 * b:
                    self.learned += dt
            here = self.ready and a > LOUD and a > LEFT * b
            self.person = self.person + dt if here else max(0.0, self.person - 2 * dt)
            if self.hold > 0 and a > KEEP_LOUD and a > KEEP * b:
                self.hold = STAY  # once it is a person, the rest of the sentence passes more easily
            if self.person >= OPEN_AFTER - 1e-6:
                self.hold, self.person = STAY, OPEN_AFTER
                self.line = deque((x, True) for x, _ in self.line)
            may = self.hold > 0
        self.line.append((after, may))
        if len(self.line) <= round(LOOK_BACK / dt):
            return np.zeros_like(after)
        x, may = self.line.popleft()
        if may:
            return x
        self.shut += dt
        return np.zeros_like(x)
