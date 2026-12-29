"""Generate original, seamless seasonal ambience and a short interface tone."""
import math
import random
import struct
import wave
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "assets" / "audio"
OUT.mkdir(parents=True, exist_ok=True)
RATE = 22050


def write(name, samples):
    with wave.open(str(OUT / name), "wb") as audio:
        audio.setparams((1, 2, RATE, 0, "NONE", "not compressed"))
        audio.writeframes(b"".join(struct.pack("<h", max(-32768, min(32767, int(x * 32767)))) for x in samples))


for season, base in zip(("spring", "summer", "autumn", "winter"), (73, 61, 49, 41)):
    rng = random.Random(base)
    length = RATE * 8
    # Integer cycles over the loop keep the tonal layer continuous.
    harmonics = [(round(base * ratio * 8), amplitude) for ratio, amplitude in
                 ((1, .075), (1.5, .035), (2.01, .015), (3.02, .009))]
    noise = [rng.uniform(-1, 1) for _ in range(length)]
    for _ in range(4):
        noise = [(noise[i-1] + 2*noise[i] + noise[(i+1) % length]) / 4 for i in range(length)]
    samples = []
    for i in range(length):
        phase = i / length
        swell = .72 + .2 * math.sin(2*math.pi*phase*3)
        tone = sum(a * math.sin(2*math.pi*c*phase) for c, a in harmonics)
        samples.append((tone + noise[i]*.12) * swell)
    write(season + ".wav", samples)
write("intervention.wav", (.12 * math.sin(2*math.pi*540*i/RATE) *
      math.sin(math.pi*i/(RATE//3))**2 for i in range(RATE//3)))
# Two soft, separated notes signal a rising blight burden.
write("alert.wav", (
    .09 * math.sin(2 * math.pi * (440 if i < RATE // 3 else 330) * i / RATE)
    * math.sin(math.pi * (i % (RATE // 3)) / (RATE // 3)) ** 2
    for i in range(2 * (RATE // 3))
))
