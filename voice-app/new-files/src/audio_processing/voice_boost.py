"""Local addition: raises quiet speech to a normal level before it is sent. Off when the built-in speakers play, so echo is not raised too."""

import time
from collections import deque

import numpy as np

STEP, KEEP = 0.1, 100  # the room is remembered in tenths of a second, for ten seconds
TARGET, MAX_GAIN = 0.09, 20.0  # speech level aimed for (RMS), and at most +26 dB


class VoiceBoost:
    def __init__(self, enabled: bool):
        self.enabled, self.gain, self.floor, self.voice, self.n, self.peak = enabled, 4.0, 1e-4, None, 0, 0.0
        self.recent, self.last_voice = 0.0, 0.0  # seconds of voice lately, and when someone last spoke
        self.room: deque[float] = deque(maxlen=KEEP)  # how loud it has been here lately, music from the speakers included
        self.sum, self.len, self.usual = 0.0, 0, 0.0

    def __call__(self, x: np.ndarray) -> np.ndarray:
        rms = float(np.sqrt(np.mean(x * x))) if len(x) else 0.0
        self.peak = max(self.peak, rms)
        if not len(x):
            return x
        self.floor = min(self.floor * 1.002 + 1e-9, max(rms, 1e-5)) if rms > self.floor else 0.9 * self.floor + 0.1 * max(rms, 1e-5)
        loud, dt = rms > max(self.floor * 3, 3e-4), len(x) / 16000
        self.sum, self.len = self.sum + float(np.sum(x * x)), self.len + len(x)
        if self.len >= STEP * 16000:
            self.room.append((self.sum / self.len) ** 0.5)
            self.sum, self.len = 0.0, 0
            self.usual = sorted(self.room)[int(len(self.room) * 0.7)]
        # the game's music is loud all the time; a player who speaks up stands out from it
        speaks = loud and rms > 2.2 * self.usual
        self.recent = min(1.0, self.recent + dt) if speaks else max(0.0, self.recent - dt / 2)
        if self.recent > 0.2:  # a click or a key press is shorter
            self.last_voice = time.monotonic()
        if not self.enabled:
            return x
        if loud:  # someone is speaking: follow the voice, not the room
            self.voice = rms if self.voice is None else self.voice + (rms - self.voice) * (0.3 if rms > self.voice else 0.03)
            want = min(MAX_GAIN, max(1.0, TARGET / self.voice))
            self.gain += (want - self.gain) * (0.5 if want < self.gain else 0.1)
        y = x * self.gain
        return (0.95 * np.tanh(y / 0.95)).astype(x.dtype)

    def report(self) -> str:
        p, self.peak = self.peak, 0.0
        return f"loudest {20 * np.log10(p + 1e-7):.0f} dB, boost x{self.gain if self.enabled else 1:.1f}"
