"""Original winter Foley. Run with the Python standard library only."""
import math
import random
import struct
import wave
from pathlib import Path

folder = Path(__file__).resolve().parents[1] / 'Assets' / 'audio'
folder.mkdir(exist_ok=True)
rate = 48000
random.seed(98)
flakes = random.Random(1998)


class Sound:
    def __init__(self, duration):
        self.samples = [0.] * int(duration * rate)

    def layer(self, at, duration, level, freq, attack=.008, decay=2., noise=False, highpass=70, rng=random):
        # A two-pole filtered noise band for fabric, compressed powder and air.
        # Solid contacts use short resonances, without arcade pitch sweeps.
        start = int(at * rate)
        low = smooth = base = 0.
        k = 1 - math.exp(-math.tau * freq / rate)
        hp = 1 - math.exp(-math.tau * highpass / rate)
        for i in range(min(int(duration * rate), len(self.samples) - start)):
            t = i / rate
            env = min(t / attack, 1.) ** 1.4 * (1. - t / duration) ** decay
            if noise:
                low += k * (rng.uniform(-1, 1) - low)
                smooth += k * (low - smooth)
                base += hp * (smooth - base)
                sample = (smooth - base) * 3 / math.sqrt(k)
            else:
                sample = math.sin(math.tau * freq * t)
            self.samples[start + i] += sample * env * level
        return self

    def brush(self, at, duration, level, band, attack=.012):
        return self.layer(at, duration, level, band, attack, 1.6, True)

    def powder(self, at, scale):
        self.brush(at, .26, .26 * scale, 390)
        for _ in range(22):
            delay = random.triangular(0, .17, .032)
            self.brush(at + delay, random.uniform(.014, .06), .065 * scale, random.uniform(800, 3600), .004)
        return self

    def compress(self, at, length, level):
        # A soft push, then uneven pockets of crust giving way under pressure.
        self.layer(at, length, level*.48, 620, length*.21, 1.65, True, 175, flakes)
        self.layer(at, length, level*.14, 4150, length*.29, 1.3, True, 1350, flakes)
        for _ in range(8):
            cluster = at + length*flakes.triangular(.02, .72, .24)
            band = flakes.uniform(1200, 3600)
            for _ in range(9):
                delay = flakes.uniform(0, .027)
                self.layer(cluster+delay, flakes.uniform(.009, .039), level*flakes.uniform(.035, .12),
                           band, flakes.uniform(.003, .007), 1.7, True, 550, flakes)
        return self

    def write(self, name, peak=.45):
        gain = 32767 * peak / max(map(abs, self.samples))
        pcm = bytearray()
        for i, v in enumerate(self.samples):
            pcm.extend(struct.pack('<h', int(v * gain * min(1., (len(self.samples) - i) / 180))))
        with wave.open(str(folder / (name + '.wav')), 'wb') as f:
            f.setparams((1, 2, rate, 0, 'NONE', 'NONE'))
            f.writeframes(pcm)


def contact(key, tail, peak):
    s = Sound(.47).powder(0, .24).brush(.07, .27, .045, 730, .055)
    s.compress(0, .26 if key.startswith('step') else .19, .45)
    s.compress(tail, .46-tail, .35).write(key, peak)

contact('step', .095, .29)
contact('land', .064, .39)
contact('snow', .042, .34)
contact('hit', .023, .39)
Sound(.29).brush(0, .23, .29, 740).layer(.02, .13, .095, 258).brush(.045, .18, .1, 2300).write('ice', .34)
Sound(.78).brush(0, .76, .12, 1650, .11).brush(.09, .6, .09, 510, .07).compress(0, .71, .31).write('slide', .29)
Sound(.42).powder(0, .22).brush(.03, .38, .09, 850, .075).compress(.01, .4, .45).write('jump', .29)
Sound(.64).powder(0, .22).brush(.16, .43, .08, 870, .09).compress(0, .37, .39).compress(.39, .245, .46).powder(.39, .2).write('fill', .32)
for i in range(8):
    length = [.32, .25, .21, .46, .42, .34, .55, .4][i]
    s = Sound(length + .13)
    if i != 7:
        s.layer(.004, length * .56, .28, [134, 168, 193, 91, 123, 156, 88][i])
        s.brush(0, .09, .12, 1440).brush(.034, length, .32, 370 + 43 * i)
        s.layer(length * .51, .085, .09, 212 + i * 18)
    else:
        s.brush(0, .38, .14, 850, .09).brush(.06, .23, .1, 1650, .04).compress(.03, .32, .35)
    s.powder(.008, .24 if i == 7 else .6).write('gear' + str(i), .32 if i == 7 else .47)

# Quiet wood and glass accents. Different partials decay independently.
def chime(key, notes, length, peak):
    s = Sound(length)
    for at, hz in notes:
        tail = length - at
        for multiple, amp in [(1., .34), (1.002, .14), (2.68, .06), (3.81, .02)]:
            s.layer(at, tail / multiple ** .47, amp, hz * multiple, min(.024, tail * .08), 2.8)
        s.brush(at, .12, .047, 1100, .007)
    s.write(key, peak)


for i, hz in enumerate([294, 392, 330, 440, 349, 494]):
    chime('kind' + str(i), [(0, hz)], .36, .23)
chime('cold', [(0, 494), (.105, 740)], .73, .24)
chime('lemon', [(0, 330), (.13, 247)], .6, .23)
chime('glass', [(0, 660), (.043, 880)], .43, .3)
chime('click', [(0, 370)], .14, .2)
chime('confirm', [(0, 587)], .19, .29)
chime('start', [(0, 294), (.16, 440), (.33, 587)], 1.35, .37)
chime('end', [(0, 440), (.2, 370), (.43, 220), (.45, 294)], 2.24, .38)
wind = Sound(12.)
for at, length, band in [(0, 12, 270), (2, 6, 480), (6.2, 5.8, 320)]:
    wind.layer(at, length, .24, band, 1.7, 1.1, True, 44)
wind.write('wind', .115)
for i, delay in enumerate([.067, .136, .112], 1):
    contact('step'+str(i), delay, .29)

# Mechanical release, selector and case reel.
s=Sound(.86).layer(.002,.25,.38,93).layer(.012,.13,.15,184)
s.brush(0,.085,.23,2350,.002).brush(.03,.54,.31,450).powder(.025,.55)
s.brush(.43,.11,.14,1430,.003).layer(.5,.18,.08,355).write("gear8",.54)
Sound(.07).layer(0,.048,.12,760,.001).brush(.001,.036,.13,2650,.001).write("detent",.14)
chime("unseal",[(0,392),(.085,587),(.19,784),(.23,988)],1.2,.30)
chime("rare",[(0,392),(.085,587),(.19,784),(.28,988),(.4,1175),(.48,1568)],1.68,.34)
