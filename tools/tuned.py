# tuned.py BAND_DIR : measures in another way than samples.py how high every note of the packed band sounds, and says which are off
import json, os, subprocess, sys
import numpy as np
d = sys.argv[1]; t = json.load(open(os.path.join(d, 'band.json'))); R = t['rate']
x = np.frombuffer(subprocess.run(['ffmpeg', '-v', 'error', '-i', os.path.join(d, 'band.mp3'), '-f', 'f32le', '-ac', '1', '-ar', str(R), '-'], capture_output=True).stdout, np.float32).astype(np.float64)
shift = int(np.argmax(np.abs(x[:int(.2 * R)]))) - int(.05 * R); bad = 0
for name, notes in t['notes'].items():
    if name in ('cymbal', 'triangle', 'shaker', 'snare', 'snareroll', 'drum', 'crash', 'swell', 'timpani', 'roll', 'glock'): continue
    line = []
    for c in notes:
        if c[0] is None: line.append('NO PITCH'); bad += 1; continue
        a = int((c[1] + (.6 if len(c) > 3 else .06)) * R) + shift; y = x[a:a + int(min(.5, c[2] * .5) * R)]; y = y - y.mean(); n = len(y) * 2
        # Autocorrelation: the shortest time after which the wave repeats itself almost perfectly.
        s = np.fft.rfft(y, n); r = np.fft.irfft(s * np.conj(s), n)[:len(y)]; r /= r[0]; r *= len(y) / np.maximum(len(y) - np.arange(len(y)), 1); want = R / (440 * 2 ** ((c[0] - 69) / 12))
        lo, hi = int(R / 4500), min(int(R / 28), len(y) // 2); i = lo
        while i < hi and r[i] > 0: i += 1
        top = r[i:hi].max(); k = i + int(np.argmax(r[i:hi] > top * .90))
        while k + 1 < hi and r[k + 1] > r[k]: k += 1
        q = (r[k - 1] - r[k + 1]) / (2 * (r[k - 1] - 2 * r[k] + r[k + 1]) + 1e-12); got = 69 + 12 * np.log2(R / (k + q) / 440); off = got - c[0]; line.append('%.1f:%+.2f' % (c[0], off)); bad += abs(off) > .35
    print(name.ljust(10), ' '.join(line))
print('off', bad)
