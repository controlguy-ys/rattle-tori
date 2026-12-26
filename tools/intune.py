# intune.py MP3 [..] : how much of what sounds in a recorded theme belongs to the notes that are written there (see intune.mjs), and which note names sound that nobody plays
import json, subprocess, sys
import numpy as np
R = 22050; N = 8192; NAMES = 'C C# D D# E F F# G G# A A# B'.split()
for f in sys.argv[1:]:
    ev = json.load(open(f + '.json')); x = np.frombuffer(subprocess.run(['ffmpeg', '-v', 'error', '-i', f, '-f', 'f32le', '-ac', '1', '-ar', str(R), '-'], capture_output=True).stdout, np.float32).astype(float); t0 = 0.0; best = None
    hz = np.fft.rfftfreq(N * 2, 1 / R); ok = (hz > 90) & (hz < 1500); m = 69 + 12 * np.log2(np.maximum(hz, 1) / 440); pc = np.round(m).astype(int) % 12; near = np.abs(m - np.round(m)) < .35
    frames = []
    for i in range(0, len(x) - N, N // 2):
        s = np.abs(np.fft.rfft(x[i:i + N] * np.hanning(N), N * 2)) ** 2; frames.append((i / R, s))
    for lag in np.arange(-.1, .7, .05):
        good = all_ = 0; alien = np.zeros(12)
        for t, s in frames[4:]:
            a, b = t - lag, t - lag + N / R; on = {e[2] % 12 for e in ev if e[0] < b - .05 and e[0] + e[1] + .5 > a}; on |= {(p + 7) % 12 for p in on}
            if not on: continue
            c = np.bincount(pc[ok & near], s[ok & near], 12); c = c / max(c.sum(), 1e-9); g = sum(c[p] for p in on); good += g; all_ += 1
            for p in range(12):
                if p not in on: alien[p] += c[p]
        r = good / max(all_, 1)
        if best is None or r > best[0]: best = (r, lag, alien / max(all_, 1))
    r, lag, alien = best; k = np.argsort(-alien)[:3]; print(f, 'belongs %.1f%%' % (r * 100), 'lag %.2f' % lag, 'strange:', ' '.join('%s %.1f%%' % (NAMES[i], alien[i] * 100) for i in k))
