# samples.py PLAN.json RAW_DIR OUT_DIR : makes one small file of all recordings, and a table of where each begins, how high it sounds and where it may go on in a circle
import json, os, subprocess, sys
import numpy as np
plan, raw, out = json.load(open(sys.argv[1])), sys.argv[2], sys.argv[3]
R = 32000
# seconds to keep, whether it goes on for as long as a note is held, how loud, and the notes to leave out by distance
KIND = {
 'harp': (3.2, 0, .20, 4), 'piano': (3.4, 0, .17, 6), 'pizz': (.9, 0, .20, 4), 'pizzlow': (1.2, 0, .22, 5), 'spic': (.6, 0, .20, 4), 'spiclow': (.7, 0, .22, 5), 'glock': (2.2, 0, .13, 4), 'timpani': (2.0, 0, .24, 1),
 'flute': (2.7, 1, .12, 4), 'oboe': (2.4, 1, .11, 4), 'clarinet': (2.6, 1, .12, 5), 'horn': (2.4, 1, .12, 3), 'violins': (3.0, 1, .11, 4), 'violas': (3.0, 1, .11, 5), 'celli': (3.0, 1, .12, 5), 'bass': (2.6, 1, .13, 6), 'bassoon': (2.2, 1, .12, 6), 'ocarina': (2.4, 1, .12, 3), 'recorder': (2.4, 1, .12, 4),
 'trumpet': (2.3, 1, .12, 3), 'trombone': (2.3, 1, .12, 3), 'tuba': (2.2, 1, .13, 5), 'trumpets': (.6, 0, .17, 3), 'trombones': (.7, 0, .17, 3), 'horns': (.7, 0, .17, 3), 'drum': (1.9, 0, .26, 0), 'snare': (.5, 0, .13, 0), 'snareroll': (2.2, 0, .10, 0), 'crash': (3.2, 0, .13, 0), 'swell': (3.4, 0, .10, 0), 'roll': (2.6, 1, .16, 1),
 'triangle': (1.6, 0, .07, 0), 'cymbal': (3.6, 0, .10, 0), 'shaker': (.3, 0, .06, 0) }
def load(f):
    b = subprocess.run(['ffmpeg', '-v', 'error', '-i', f, '-f', 'f32le', '-ac', '1', '-ar', str(R), '-'], capture_output=True).stdout
    return np.frombuffer(b, np.float32).astype(np.float64)
def pitch(x, guess):
    n = 1 << 16; a = x[int(.12 * R):int(.12 * R) + n]
    if len(a) < 4000: a = x[:n]
    s = np.abs(np.fft.rfft(a * np.hanning(len(a)), n * 2)); hz = R / (n * 2); best = (0, None)
    for m in np.arange(guess - 14, guess + 26, .05):
        f = 440 * 2 ** ((m - 69) / 12)
        if f < 24 or f > 5000: continue
        e = 0
        for h in range(1, 9):
            i = int(round(f * h / hz)); w = max(1, int(f * h * .004 / hz))
            if i + w < len(s): e += np.log1p(s[max(0, i - w):i + w + 1].max() * 40) / h ** .35
        # An octave too low finds every second partial empty.
        i2 = int(round(f * 1.5 / hz)); w = max(1, int(f * .01 / hz)); e -= .0 if i2 + w >= len(s) else 0
        odd = sum(s[max(0, int(round(f * h / hz)) - 2):int(round(f * h / hz)) + 3].max() for h in (1, 3, 5) if int(round(f * 5 / hz)) + 3 < len(s)); even = sum(s[max(0, int(round(f * h / hz)) - 2):int(round(f * h / hz)) + 3].max() for h in (2, 4, 6) if int(round(f * 6 / hz)) + 3 < len(s))
        if even > 0 and odd < even * .06: e *= .7
        if e > best[0]: best = (e, m)
    return best[1]
clips = []
for f in plan:
    secs, held, loud, gap = KIND[f['name']]; x = load(os.path.join(raw, f['file'])); x = x - x.mean(); top = np.abs(x).max()
    if top < 1e-4: print('silent', f['file']); continue
    k = 200; e = np.sqrt(np.convolve(x * x, np.ones(k) / k, 'same')); start = int(np.argmax(e > e.max() * (.02 if held else .05))); start = max(0, start - int(.004 * R)); x = x[start:]
    m = pitch(x, f['note']) if f['note'] is not None else (pitch(x, 48) if f['name'] == 'timpani' else None)
    # The tone of a kettledrum is not its strongest one, so those are measured by hand: see `exact` in the plan.
    if 'exact' in f: m = f['exact']
    clips.append(dict(name=f['name'], m=m, given=None if 'exact' in f else f['note'], x=x, file=f['file']))
# How far the names are from what sounds, for each instrument: an octave or two at most, and the same for all its notes.
for n in {c['name'] for c in clips}:
    d = [c['m'] - c['given'] for c in clips if c['name'] == n and c['m'] is not None and c['given'] is not None]
    if not d: continue
    off = 12 * round(float(np.median(d)) / 12) if n != 'piano' else round(float(np.median(d))); print(n, 'sounds', off, 'from its name;', ' '.join('%.1f' % v for v in d))
    for c in clips:
        if c['name'] == n and c['given'] is not None:
            want = c['given'] + off
            # Near the named note the measured one is right; else the measurement slipped to another partial.
            c['m'] = c['m'] if abs(c['m'] - want) < .38 else want
# What has a tune must know its notes: a clip without one would sound the same whatever is asked of it.
lost = [c['file'] for c in clips if c['m'] is None and c['name'] not in ('cymbal', 'triangle', 'shaker', 'snare', 'snareroll', 'drum', 'crash', 'swell')]
if lost: sys.exit('no pitch: ' + ' '.join(lost))
packed, table, at = [np.zeros(int(.25 * R))], {}, int(.25 * R)
packed[0][int(.05 * R)] = .9; packed[0][int(.05 * R) + 1] = -.9
last = {}
for c in sorted(clips, key=lambda c: (c['name'], c['m'] or 0)):
    secs, held, loud, gap = KIND[c['name']]
    if c['m'] is not None and gap and c['m'] - last.get(c['name'], -99) < gap - .6: continue
    if c['m'] is not None: last[c['name']] = c['m']
    x = c['x']; n = min(len(x), int(secs * R)); loop = None
    if held:
        # The held part: from after the attack to before the player lets go, joined to itself where both ends fade into each other.
        e = np.sqrt(np.convolve(x * x, np.ones(1600) / 1600, 'same')); body = np.median(e[int(.3 * R):max(int(.5 * R), min(len(x), int(3.5 * R)))]); good = np.nonzero(e > body * .5)[0]; end = min(n, int(good[-1]) - int(.12 * R)); a, f = int(.55 * R), int(.34 * R)
        if end - a < int(.9 * R): a, f = int(.35 * R), int(.22 * R)
        if end - a < int(.5 * R): print('short', c['file'], end / R)
        y = x[:end].copy(); w = np.linspace(0, 1, f); y[end - f:end] = y[end - f:end] * np.cos(w * np.pi / 2) + x[a - f:a] * np.sin(w * np.pi / 2); loop = (a, end); y = np.concatenate([y, y[a:a + int(.03 * R)]]); level = np.sqrt((y[a:end] ** 2).mean())
    else:
        y = x[:n].copy(); f = min(len(y) // 3, int(.35 * R)); y[-f:] *= np.linspace(1, 0, f) ** 1.5; level = np.sqrt((y[:int(.25 * R)] ** 2).mean())
    y *= loud / max(level, 1e-6); p = np.abs(y).max()
    if p > .97: y *= .97 / p
    table.setdefault(c['name'], []).append([round(float(c['m']), 2) if c['m'] is not None else None, round(at / R, 4), round(len(y) / R, 4)] + ([round((at + loop[0]) / R, 5), round((at + loop[1]) / R, 5)] if loop else []))
    packed += [y, np.zeros(int(.05 * R))]; at += len(y) + int(.05 * R)
z = np.concatenate(packed); print('seconds', round(len(z) / R, 1), 'clips', sum(len(v) for v in table.values()), {k: len(v) for k, v in table.items()})
os.makedirs(out, exist_ok=True); (z * 32767).clip(-32767, 32767).astype('<i2').tofile(os.path.join(out, 'all.s16'))
subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 's16le', '-ar', str(R), '-ac', '1', '-i', os.path.join(out, 'all.s16'), '-c:a', 'libmp3lame', '-b:a', '112k', os.path.join(out, 'band.mp3')], check=True)
json.dump(dict(rate=R, notes=table), open(os.path.join(out, 'band.json'), 'w'), separators=(',', ':')); print('band.mp3', os.path.getsize(os.path.join(out, 'band.mp3')) // 1024, 'KB')
