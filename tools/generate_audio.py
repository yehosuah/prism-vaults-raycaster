#!/usr/bin/env python3
"""Genera musica y efectos CC0 originales para que el repositorio sea autocontenido."""

from __future__ import annotations

import math
import random
import struct
import wave
from pathlib import Path

RATE = 22_050
OUT = Path(__file__).resolve().parents[1] / "assets" / "audio"


def write(name: str, duration: float, synth) -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    frames = bytearray()
    for i in range(int(RATE * duration)):
        t = i / RATE
        sample = max(-1.0, min(1.0, synth(t)))
        frames.extend(struct.pack("<h", int(sample * 32767)))
    with wave.open(str(OUT / name), "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(RATE)
        wav.writeframes(frames)


def music(t: float) -> float:
    bpm = 112
    beat = t * bpm / 60
    chords = [
        (220.00, 261.63, 329.63),
        (174.61, 220.00, 261.63),
        (196.00, 246.94, 293.66),
        (164.81, 207.65, 246.94),
    ]
    chord = chords[int(beat // 4) % len(chords)]
    pad = sum(math.sin(2 * math.pi * f * t) for f in chord) / 3
    bass_f = chord[0] / 2
    bass = math.sin(2 * math.pi * bass_f * t) * (0.45 + 0.55 * math.exp(-4 * (beat % 1)))
    melody_notes = [440.0, 523.25, 659.25, 523.25, 392.0, 493.88, 587.33, 493.88]
    melody_f = melody_notes[int(beat * 2) % len(melody_notes)]
    local = (beat * 2) % 1
    melody = math.sin(2 * math.pi * melody_f * t) * math.exp(-3.5 * local)
    kick = math.sin(2 * math.pi * (70 - 35 * (beat % 1)) * t) * math.exp(-9 * (beat % 1))
    return pad * 0.16 + bass * 0.18 + melody * 0.10 + kick * 0.12


def collect(t: float) -> float:
    freq = 520 + 1050 * t
    return math.sin(2 * math.pi * freq * t) * math.exp(-5 * t) * 0.55


def step(t: float) -> float:
    rng = random.Random(int(t * RATE) * 92821)
    return (rng.random() * 2 - 1) * math.exp(-32 * t) * 0.30


def victory(t: float) -> float:
    notes = [261.63, 329.63, 392.0, 523.25, 659.25]
    idx = min(len(notes) - 1, int(t / 0.22))
    local = t - idx * 0.22
    return math.sin(2 * math.pi * notes[idx] * t) * math.exp(-2.2 * local) * 0.42


def menu(t: float) -> float:
    return math.sin(2 * math.pi * (330 + 90 * t) * t) * math.exp(-18 * t) * 0.35


if __name__ == "__main__":
    write("prism_theme.wav", 17.142857, music)  # 8 compases; loop exacto a 112 BPM
    write("collect.wav", 0.55, collect)
    write("step.wav", 0.16, step)
    write("victory.wav", 1.35, victory)
    write("menu.wav", 0.18, menu)
