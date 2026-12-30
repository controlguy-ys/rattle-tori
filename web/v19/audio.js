// Music and sounds. The music is played on recordings of real instruments, the sounds are synthesized. Most themes hide the lullaby's five notes: sol mi re mi do.
// Those of the second part answer with the same notes backwards, which are Ttori's: do mi re mi sol.
// The third part finds out that both are pieces of one song for eight robots, a step of the scale each.
const SEMI = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };
const midi = n => 12 * (+n.at(-1) + 1) + SEMI[n[0]] + (n[1] === '#' ? 1 : n[1] === 'b' ? -1 : 0);
const hz = m => 440 * 2 ** ((m - 69) / 12);
const tune = s => s.trim().split(/\s+/).map(q => { const [n, d] = q.split(':'); return [n === '-' ? null : midi(n), +(d ?? 1)]; });
const CH = { C: [48, 55, 60, 64], G: [43, 55, 59, 62], Am: [45, 57, 60, 64], F: [41, 57, 60, 65], Em: [40, 55, 59, 64], Dm: [38, 57, 62, 65], E: [40, 56, 59, 64], Bb: [46, 58, 62, 65], Fm: [41, 56, 60, 65], Ab: [44, 56, 60, 63], Eb: [39, 55, 58, 63], Cm: [36, 55, 60, 63], Gm: [43, 55, 58, 62], D: [38, 57, 62, 66], A: [45, 57, 61, 64], Bm: [47, 59, 62, 66], Cs: [48, 55, 62, 65], Gs: [43, 55, 60, 62] };

// The whole lullaby as [robot, beats], four phrases of eight. T-07 holds the leading note, and T-08, who was never planned, brings it home.
export const LULLABY = { bpm: 80, phrases: [
  [[5, 1], [3, 1], [2, 1], [3, 1], [1, 2], [2, 1], [4, 1], [3, 4]],
  [[5, 1], [3, 1], [2, 1], [3, 1], [6, 2], [5, 1], [3, 1], [2, 4]],
  [[6, 1], [4, 1], [3, 1], [4, 1], [2, 2], [5, 1], [6, 1], [7, 4]],
  [[1, 1], [3, 1], [2, 1], [3, 1], [5, 2], [6, 2], [7, 4], [8, 8]],
] };
// The sound that lets a robot sing its note: SINGS[robot - 1].
export const SINGS = [20, 21, 22, 60, 23, 24, 61, 62];
const STEPS = 'CDEFGABC', sung = (k, o) => LULLABY.phrases[k].map(([r, d]) => STEPS[r - 1] + (r === 8 ? o + 1 : o) + ':' + d).join(' ');

export const THEMES = {
  // The first eight are what one hears first, and carry the tune of the whole story: sol mi re mi do.
  // The letter. A piano by itself, then a harp, then the strings come in under them.
  1: { bpm: 63, form: 'ABC', A: { c: 'Cadd9 G/B Am7 Fmaj7 Cadd9 Em7 Fmaj7 Gsus', v: [.7, .85], arp: ['harp', '..0.1.2.', .42], piano: 'G5:1.5 E5:.5 D5:1 E5:1 C5:3 -:1 A4:1 C5:1 E5:1 G5:1 E5:2 D5:2 G5:1.5 E5:.5 D5:1 E5:1 B4:3 G4:1 A4:1 C5:1 F5:1 E5:1 D5:4' },
    B: { c: 'Fmaj7 Em7 Dm7 G7 Em7 Am7 Dm7:2 G7sus:2 Cadd9', v: [.8, .95], pad: ['ens', .5], bass: ['cb', '1.......', .5], arp: ['harp', '0.1.2.1.', .4], ob: ['C5:1 A5:1 G5:1 E5:1 D5:1.5 E5:.5 G5:2 F5:1 E5:1 D5:1 F5:1 E5:1 D5:1 B4:2 G5:1 E5:1 D5:1 E5:1 C5:1.5 D5:.5 E5:2 F5:1 A5:1 G5:1 D5:1 C5:3 -:1', .9] },
    C: { c: 'Cadd9 G/B Am7 Em/G Fmaj7 C/E Dm7:2 Gsus:2 Cadd9', v: [.95, .7], pad: ['ens', .62], bass: ['cb', '1.......', .55], arp: ['harp', '0.1.2.3.', .42], vn: ['G4:1.5 E5:.5 D5:1 E5:1 G5:3 E5:1 C5:1 E5:1 A5:1 G5:1 E5:3 D5:1 A5:1.5 G5:.5 F5:1 A5:1 G5:2 E5:2 F5:1 E5:1 D5:1 G4:1 C5:4', .9], gl: ['-:4 G6:.5 E6:.5 D6:1 -:2 -:8 -:4 -:4 G6:.5 E6:.5 D6:.5 E6:.5 C6:2', .4] } },
  // The meadow, where the journey begins. The lullaby's five notes stride out: horns first, then everybody.
  2: { bpm: 116, form: 'IABCB2', I: { c: 'D D', v: [.6, .95], bass: ['sp', '1...1.1.', .9], arp: ['sp', '..0.1.2.', .5], hits: '1.4:W:.5', harp: '-:4 D4:.25 F#4:.25 A4:.25 D5:.25 F#5:.25 A5:.25 D6:.25 F#6:.25 -:2' },
    A: { c: 'D Bm7 G A D/F# G Em7 A7sus:2 A7:2', v: [.85, 1], bass: ['pz', '1...5.1.', 1], arp: ['sp', '0.1.2.1.', .42], pad: ['ens', .3], hs: 'A4:1.5 F#4:.5 E4:.5 F#4:.5 D4:1 F#4:1 A4:1 B4:1.5 A4:.5 D5:1.5 B4:.5 A4:1 G4:1 A4:3 -:.5 A4:.5 A4:1.5 F#4:.5 E4:.5 F#4:.5 A4:1 B4:1 D5:1 E5:1.5 D5:.5 B4:1 G4:1 A4:1 B4:1 A4:2 C#5:1 E5:1',
      fl: ['-:4 -:2 F#5:.5 G5:.5 A5:1 -:4 E5:.5 F#5:.5 A5:1 C#6:1 E6:1 -:4 -:2 G5:.5 A5:.5 B5:1 -:4 A5:.5 B5:.5 C#6:.5 D6:.5 E6:2', .55], drums: '........t.......', hits: '26.4:W:.6' },
    B: { c: 'D A/C# Bm7 G D/F# G A7sus A7 D A/C# Bm7 F#m7 G D/F# Em7:2 A7:2 D', v: [1, 1.12], pad: ['ens', .55], pad2: ['tb', .24], bass: ['sp', '1.1.1.11', 1], bass2: ['tu', '1---5---', .5], arp: ['sp', '01201201', .4], drums: 't.....t.t...t...', drums2: 'D...............', hits: '0:C:.9 29.5:R:.6 32:C:.7 58.4:W:.5',
      vn: 'A5:1.5 F#5:.5 E5:.5 F#5:.5 D5:1 E5:1 A5:1 C#6:1.5 B5:.5 D6:1.5 C#6:.5 B5:1 A5:1 B5:3 A5:.5 G5:.5 F#5:1.5 G5:.5 A5:1 D6:1 B5:1.5 A5:.5 G5:1 B5:1 A5:1 D6:1 E6:1.5 D6:.5 C#6:4 D6:1.5 A5:.5 F#5:.5 A5:.5 D6:1 C#6:1.5 B5:.5 A5:2 B5:1 D6:1 F#6:1.5 E6:.5 C#6:2 A5:2 B5:1.5 A5:.5 G5:1 F#5:1 A5:1.5 G5:.5 F#5:1 D5:1 E5:1 G5:1 F#5:1 E5:1 D5:3 -:1',
      hs: ['F#4:2 A4:2 A4:2 E4:2 F#4:2 D4:2 G4:1.5 B4:.5 D5:2 A4:2 F#4:2 D4:2 G4:2 D5:2 A4:2 C#5:1 E5:1 C#5:1 A4:1 F#4:2 A4:2 E4:2 C#5:2 D5:2 B4:2 A4:2 C#5:2 D5:2 B4:2 A4:2 F#4:2 G4:2 C#5:2 A4:3 -:1', .62], tp: ['-:12 -:2 D5:.25 D5:.25 D5:.5 G5:1 -:12 E5:.5 E5:.25 E5:.25 A5:1 C#6:2 -:12 -:1 A5:.5 A5:.5 C#6:2 -:8 -:2 A5:.5 A5:.25 A5:.25 A5:1 F#5:3 -:1', .6] },
    C: { c: 'Bm7 G D A Bm7 G Em7 A7sus:2 A7:2', v: [.72, 1], pad: ['ens', .42], bass: ['cb', '1.......', .5], arp: ['harp', '01234321', .4], fl: 'F#5:1 B5:1 A5:1 F#5:1 G5:1.5 A5:.5 B5:2 A5:1 F#5:1 D5:1 F#5:1 E5:3 -:1 F#5:1 B5:1 C#6:1 D6:1 B5:1.5 A5:.5 G5:2 G5:1 B5:1 E6:1.5 D6:.5 C#6:4', ob: ['-:16 D5:2 F#5:2 D5:1.5 C#5:.5 B4:2 B4:1 E5:1 G5:2 E5:2 E5:2', .55], hits: '26.4:W:.7 29.8:R:.5' } },
  // The Hush behind one's back.
  3: { bpm: 148, hit: .85, form: 'ABC', A: { c: 'Am Am F F Dm Dm E7sus E7', v: [.85, 1], bass: ['sp', '1.11.1.1', 1.1], bass2: ['tb', '1.......', .5], arp: ['sp', '0.0120.1', .62], drums: 'b......t....t...', hits: '0:C:.6 24.8:W:.7',
      hs: 'A4:1.5 B4:.5 C5:1 E5:1 D5:1 C5:1 B4:1 G4:1 A4:1.5 B4:.5 C5:1 F5:1 E5:1 D5:1 C5:1 A4:1 D5:1.5 E5:.5 F5:1 D5:1 C5:1 B4:1 A4:1 G4:1 B4:3 A4:1 G#4:2 B4:2' },
    B: { c: 'F G Em Am F G E7sus E7', v: [1, 1.12], pad: ['ens', .36], pad2: ['tb', .2], bass: ['sp', '1.111.11', .95], bass2: ['tu', '1---1---', .45], arp: ['sp', '01201201', .46], drums: 't...t..t', drums2: 'D..S.SS.', hits: '0:C:.8 16:C:.6 29:R:.6', vn2: ['A4:2 C5:1 A4:1 B4:2 D5:1 B4:1 G4:1.5 A4:.5 B4:1 G4:1 A4:3 E4:1 F4:1 A4:1 C5:1 F5:1 E5:1 D5:1 B4:1 G4:1 A4:2 B4:2 G#4:4', .7], vn: 'A5:2 C6:1 A5:1 B5:2 D6:1 B5:1 G5:1.5 A5:.5 B5:1 G5:1 A5:3 E5:1 F5:1 A5:1 C6:1 F6:1 E6:1 D6:1 B5:1 G5:1 A5:2 B5:2 G#5:4', hs: ['F4:4 G4:4 G4:2 E4:2 C5:4 A4:2 C5:2 B4:2 D5:2 A4:4 G#4:2 B4:2', .7], tp: ['-:14 A4:.25 A4:.25 A4:.5 C5:1 A4:2 C5:2 B4:2 D5:2 E5:1.5 E5:.25 E5:.25 A5:2 G#5:3 -:1', .55] },
    C: { c: 'Am Bb Am Bb F Dm Bm7b5 E7', v: [.9, 1.12], pad: ['ens', .4], bass: ['sp', '1.1.1.11', 1.1], bass2: ['tu', '1.......', .5], arp: ['sp', '0120121.', .6], drums: 'b.......t...t.t.', hits: '24.8:W:.8', tb: 'A3:3 E4:1 D4:2 F4:2 E4:3 C4:1 D4:2 Bb3:2 C4:1 F4:1 A4:2 G4:1 F4:1 D4:2 D4:1 F4:1 B3:2 G#3:4', vc: ['A3:3 E4:1 D4:2 F4:2 E4:3 C4:1 D4:2 Bb3:2 C4:1 F4:1 A4:2 G4:1 F4:1 D4:2 D4:1 F4:1 B4:2 G#4:4', .8], fl: ['-:3 E6:.5 F6:.5 D6:3 -:1 -:3 E6:.5 F6:.5 D6:3 -:9 B5:.5 D6:.5 F6:1 -:2 E6:4', .5] } },
  // The light answers. The whole lullaby, the first time that one hears it.
  4: { bpm: 72, form: 'AB', A: { c: 'C Am7:2 F:2 C C/E F:2 C/E:2 G F Dm7:2 G:2 G/B C C/E:2 F:2 G7sus Cadd9 Cadd9', v: [.75, .98], pad: ['ens', .45], bass: ['cb', '1.......', .5], arp: ['harp', '0.1.2.3.', .5], hits: '52:tr:.45 52.5:W:.7', fl: 'G4:1 E5:1 D5:1 E5:1 C5:2 D5:1 F5:1 E5:4 G4:1 E5:1 D5:1 E5:1 A5:2 G5:1 E5:1 D5:4 A4:1 F5:1 E5:1 F5:1 D5:2 G5:1 A5:1 B5:4 C5:1 E5:1 D5:1 E5:1 G5:2 A5:2 B5:4 C6:6 -:2' },
    B: { c: 'C Am7:2 F:2 C C/E F:2 C/E:2 G F Dm7:2 G:2 G/B C C/E:2 F:2 G7sus Cadd9 Cadd9', v: [1, 1.12], pad: ['ens', .65], pad2: ['tb', .3], bass: ['cb', '1...5...', .6], bass2: ['tu', '1-------', .6], arp: ['harp', '01234321', .4], drums: 'b.......t.......', hits: '0:C:1 32.5:W:.6 36:C:.7 44:tr:.5 44.5:W:.7 48:C:1', vn: 'G4:1 E5:1 D5:1 E5:1 C5:2 D5:1 F5:1 E5:4 G4:1 E5:1 D5:1 E5:1 A5:2 G5:1 E5:1 D5:4 A4:1 F5:1 E5:1 F5:1 D5:2 G5:1 A5:1 B5:4 C5:1 E5:1 D5:1 E5:1 G5:2 A5:2 B5:4 C6:6 -:2', hs: ['E4:4 C4:2 A4:2 G4:4 G4:4 C5:2 C5:2 B4:4 A4:4 F4:2 B4:2 D5:4 E4:4 C5:2 C5:2 D5:4 E5:6 -:2', .75], tp: ['-:28 -:2 G4:.5 G4:.5 G4:1 -:4 C5:1 E5:1 D5:1 E5:1 G5:2 A5:2 B4:2 D5:2 E5:6 -:2', .6], gl: ['-:8 G6:.5 E6:.5 D6:.5 E6:.5 C6:2 -:8 -:4 D6:.5 G6:.5 B6:3 -:16 -:4 -:4 G6:.5 E6:.5 D6:.5 E6:.5 C6:2', .35] } },
  // The village, shy at first. Everybody on tiptoe.
  5: { bpm: 98, form: 'ABAC', A: { c: 'G Em7 C D7 G/B C Am7:2 D7:2 G', v: [.8, .95], bass: ['pz', '1...5...', .95], arp: ['pz', '..0...1.', .55], cl: 'D5:.5 B4:.5 A4:.5 B4:.5 G4:1 -:1 E5:.5 D5:.5 B4:1 G4:1 -:1 E5:1 C5:.5 E5:.5 G5:1 E5:1 D5:1 A4:1 F#4:1 -:1 D5:.5 B4:.5 A4:.5 B4:.5 G4:1 B4:1 C5:.5 D5:.5 E5:1 G5:1 E5:1 D5:1 C5:1 B4:1 A4:1 G4:2 -:2', bn: ['-:3 D4:.5 B3:.5 -:3 E4:.5 D4:.5 C4:1 -:3 F#4:1 A3:1 -:2 -:3 D4:.5 G4:.5 E4:2 C4:2 -:4 -:2 D4:.5 B3:.5 G3:1', .5] },
    B: { c: 'Cmaj7 Bm7 Am7 D7 Gmaj7 E7 Am7 D7sus', v: [.85, 1], pad: ['ens', .4], bass: ['pz', '1...5...', .9], arp: ['harp', '0.1.2.1.', .45], ob: 'E5:1.5 D5:.5 B4:1 G4:1 D5:1.5 B4:.5 F#5:2 E5:1 C5:1 A4:1 C5:1 D5:3 -:1 B4:1 D5:1 G5:1.5 F#5:.5 E5:1 G#4:1 B4:1 D5:1 C5:1 E5:1 A5:1 G5:1 G5:2 D5:2' },
    C: { c: 'Cmaj7 D/C Bm7 Em7 Am7 D7 G E7 Am7 D7 G G', v: [.95, .85], pad: ['ens', .5], bass: ['pz', '1...5...', 1], arp: ['harp', '0.1.2.1.', .45], fl: 'G5:1 E5:1 C5:1 E5:1 F#5:1 A5:1 F#5:2 D5:1.5 F#5:.5 B5:1 A5:1 G5:3 -:1 E5:1 G5:1 C6:1 B5:1 A5:1 F#5:1 D5:2 D5:.5 B4:.5 A4:.5 B4:.5 G4:2 G#4:1 B4:1 E5:2 C5:1 E5:1 G5:1 A5:1 F#5:2 A4:2 G4:4 -:4', cl: ['-:44 D5:.5 B4:.5 A4:.5 B4:.5 G4:2', .6] } },
  // The colors are back, and everybody dances.
  6: { bpm: 176, meter: 3, form: 'ABACA2', A: { c: 'D A/C# Bm7 F#m7 G D/F# Em7 A7 D A/C# Bm7 F#m7 G D/F# A7 D', v: [.95, 1.05], bass: ['pz', '1..5..', 1.1], arp: ['pz', '..1.2.', .7], drums: 'x.xxx.', vn: 'A5:1.5 F#5:.5 E5:.5 F#5:.5 D5:2 E5:1 F#5:1 A5:1 D6:1 C#6:2 A5:1 B5:1.5 A5:.5 G5:1 A5:1 F#5:1 D5:1 E5:1 G5:1 B5:1 A5:3 A5:1.5 F#5:.5 E5:.5 F#5:.5 D5:2 E5:1 F#5:1 A5:1 D6:1 C#6:1.5 D6:.5 E6:1 D6:1 B5:1 G5:1 F#5:1 A5:1 F#5:1 E5:1 F#5:1 C#5:1 D5:3' },
    B: { c: 'G A/G F#m7 Bm7 Em7 A7 D D7 G A/G F#m7 B7 Em7 Em7 A7sus A7', v: [.9, 1], pad: ['ens', .35], bass: ['pz', '1..5..', 1], arp: ['harp', '0.1.2.', .55], drums: 'x...x.', fl: 'B5:1 D6:1 B5:1 C#6:2 A5:1 A5:1.5 B5:.5 C#6:1 D6:3 G5:1 B5:1 D6:1 C#6:1.5 B5:.5 A5:1 F#5:3 -:3 B5:1 D6:1 G6:1 E6:2 C#6:1 A5:1 C#6:1 E6:1 D#6:2 B5:1 G5:1 B5:1 E6:1 D6:1 B5:1 G5:1 A5:3 -:3', ob: ['-:18 D5:1 E5:1 F#5:1 A5:3 -:18 E5:3 C#5:3', .6] },
    C: { c: 'Bm7 F#m7 G D Em7 Bm7 G A Bm7 F#m7 G D/F# Em7 G A7sus A7', v: [.85, 1.05], pad: ['ens', .5], bass: ['pz', '1..5..', 1], arp: ['pz', '0.1.2.', .55], hs: 'F#4:2 B4:1 A4:3 B4:1 D5:1 B4:1 A4:3 G4:1 B4:1 E5:1 D5:2 B4:1 B4:1 A4:1 G4:1 A4:3 F#4:2 B4:1 C#5:3 D5:1 B4:1 G4:1 A4:3 B4:1.5 A4:.5 G4:1 B4:2 D5:1 E5:3 -:3', vn: ['-:24 D5:3 C#5:3 D5:2 G5:1 F#5:3 G5:1 B5:1 G5:1 D6:2 B5:1 A5:3 C#6:3', .6] } },
  // Wind Gorge. High and wide open.
  7: { bpm: 104, form: 'ABCB', A: { c: 'Dadd9 C/D G/B D Dadd9 C/D Gmaj7 A7sus', v: [.85, .95], pad: ['ens', .4], bass: ['cb', '1.......', .45], arp: ['harp', '0123432101234321', .4, .25], oc: 'A4:1 D5:1 E5:1 F#5:1 G5:1.5 F#5:.5 E5:2 D5:1 B4:1 D5:1 G5:1 F#5:3 -:1 A5:1.5 G5:.5 F#5:1 D5:1 E5:1.5 F#5:.5 G5:2 B5:1 A5:1 G5:1 E5:1 A5:4' },
    B: { c: 'Bm7 G D A/C# Bm7 G Em7 A', v: [1, 1.14], pad: ['ens', .6], pad2: ['tb', .26], bass: ['sp', '1...5.1.', 1], bass2: ['tu', '1-------', .5], hits: '0:C:.8 16:C:.6', arp: ['harp', '0123432101234321', .4, .25], drums: 't.......', vn: 'D6:2 C#6:1 B5:1 B5:1.5 A5:.5 G5:2 A5:1 F#5:1 D5:1 F#5:1 E5:3 -:1 D6:2 E6:1 F#6:1 G6:1.5 F#6:.5 D6:2 B5:1 D6:1 E6:1 D6:1 C#6:3 -:1', hs: ['F#4:4 G4:2 D5:2 D5:4 C#5:4 B4:4 D5:2 B4:2 G4:4 E5:3 -:1', .7], tp: ['-:12 -:1 E5:.5 E5:.5 A5:2 -:8 -:4 -:1 A4:.5 A4:.5 C#5:1 E5:1', .55] },
    C: { c: 'Gmaj7 A/G F#m7 Bm7 Gmaj7 A/G D D', v: [.9, .8], pad: ['ens', .5], bass: ['cb', '1.......', .5], arp: ['harp', '0.1.2.3.', .5], fl: 'D5:1 F#5:1 B5:1 A5:1 C#6:1.5 B5:.5 A5:2 A5:1 E5:1 F#5:1 A5:1 F#5:3 -:1 D5:1 F#5:1 B5:1 D6:1 C#6:1 B5:1 A5:1 E5:1 F#5:6 -:2', oc: ['-:12 -:3 B5:.5 A5:.5 -:8 A5:1 F#5:1 E5:1 F#5:1 D5:4', .7], hits: '26.9:W:.7' } },
  // On the back of a whale.
  8: { bpm: 69, form: 'AB', A: { c: 'Fmaj7 C/E Dm7 Am7 Bbmaj7 F/A Gm7 C7sus', v: [.85, 1], pad: ['ens', .6], bass: ['cb', '1.......', .7], arp: ['harp', '0.1.2.3.', .45], hits: '28.6:W:.7 28:tr:.4', hs: 'C4:2 A4:2 G4:3 E4:1 F4:1 A4:1 C5:2 E5:3 -:1 D5:2 C5:1 Bb4:1 C5:2 A4:2 Bb4:1 A4:1 G4:1 D4:1 G4:3 -:1' },
    B: { c: 'Fmaj7 C/E Dm7 Am7 Bbmaj7 C/Bb Am7 Dm7 Gm7 C7sus F F', v: [1.05, 1.12], pad: ['ens', .65], pad2: ['tb', .3], bass: ['cb', '1...5...', .7], bass2: ['tu', '1-------', .6], arp: ['harp', '01234321', .4], drums: 'b.......t.......', hits: '0:C:.9 16:C:.6 28.6:W:.5 32:C:.7', vn: 'C5:2 A5:2 G5:3 E5:1 F5:1 A5:1 C6:2 E6:3 -:1 D6:2 C6:1 Bb5:1 C6:1.5 Bb5:.5 G5:2 A5:1 G5:1 E5:2 F5:3 -:1 Bb5:1.5 A5:.5 G5:1 D5:1 F5:2 G5:2 A5:1 F5:1 E5:1 F5:1 C5:4', hs: ['-:3 C4:1 -:4 A3:2 F4:2 C5:4 Bb4:4 E4:4 C5:4 A4:4 D4:4 F4:2 E4:2 F4:8', .6], tp: ['-:12 -:3 E5:1 F5:4 E5:2 G5:2 -:24', .45] } },
  // The ruins at night. Something old hums under the stones.
  9: { bpm: 72, form: 'ABAC', A: { c: 'Am Em/G Fmaj7 E7 Am F Dm6 E7sus:2 E7:2', v: [.7, .85], pad: ['ens', .5], bass: ['cb', '1.......', .5], arp: ['harp', '0.1.2.1.', .42], cl: 'E5:1.5 B4:.5 C5:1 -:1 B4:1.5 E4:.5 G4:1 -:1 E5:1.5 D5:.5 C5:1 A4:1 B4:1 A4:1 G#4:2 A4:1.5 B4:.5 C5:1 E5:1 A5:2 G5:1 F5:1 F5:1.5 E5:.5 D5:1 B4:1 B4:2 G#4:2', gl: ['-:3 E6:.5 B5:.5 -:4 -:3 C6:.5 A5:.5 -:4 -:3 E6:.5 C6:.5 -:4 -:8', .35] },
    B: { c: 'F G C Am Dm7 G7sus Cmaj7 E7', v: [.85, 1], pad: ['ens', .55], bass: ['cb', '1...5...', .5], arp: ['harp', '01234321', .34], fl: 'A5:2 G5:1 F5:1 D5:1 G5:1 B5:2 G5:1.5 E5:.5 D5:1 E5:1 C5:3 -:1 F5:1.5 A5:.5 C6:1 A5:1 G5:1 C5:1 D5:1 F5:1 E5:3 D5:1 B4:2 G#4:2', hs: ['F4:4 D4:4 E4:4 E4:4 F4:4 C5:2 B4:2 G4:4 G#4:2 E4:2', .42] },
    C: { c: 'Am F Dm Am/C Bbmaj7 F/A E7sus E7', v: [.8, 1.02], pad: ['ens', .5], pad2: ['tb', .2], bass: ['cb', '1.......', .6], arp: ['harp', '0.1.2.1.', .4], hits: '27:W:.5 28:tr:.35', vc: 'A3:1 C4:1 E4:2 F4:1.5 E4:.5 C4:2 D4:1 F4:1 A4:2 G4:1 E4:1 C4:2 D4:1.5 F4:.5 Bb4:2 A4:1 F4:1 C4:2 B3:1 D4:1 E4:1 A4:1 G#4:4', oc: ['-:4 -:2 A5:1 C6:1 -:4 -:2 E5:1 G5:1 -:4 -:8 -:4', .5] } },
  // The night of the siege. Low strings run, the horns stand their ground.
  10: { bpm: 144, hit: .66, gain: 1.05, form: 'IABAC', I: { c: 'Am Am', v: [.75, 1], bass: ['sp', '1.111.11', .86], drums: 'b..b..b.', hits: '1:W:.6' },
    A: { c: 'Am Am F E7 Dm Am F E7', v: [.9, 1.02], pad: ['ens', .32], bass: ['sp', '1.111.11', .8], bass2: ['tb', '1.......', .42], arp: ['sp', '01201201', .32], drums: 'b..t..t.', drums2: 'D...S.S.', vn: 'E5:1 D5:.5 C5:.5 B4:1 E4:1 A4:1 B4:1 C5:1 E5:1 F5:1 E5:.5 D5:.5 C5:1 A4:1 B4:1 C5:1 G#4:2 D5:1 E5:.5 F5:.5 A5:1 F5:1 E5:1.5 D5:.5 C5:1 A4:1 C5:1 F5:1 A5:1 C6:1 B5:2 G#5:2', hs: ['A4:4 E4:2 A4:2 A4:4 G#4:2 B4:2 A4:4 C5:2 A4:2 A4:2 C5:2 B4:2 E4:2', .5] },
    B: { c: 'C G/B Am Em F C/E Dm7 E7', v: [1, 1.1], pad: ['ens', .42], pad2: ['tb', .12], bass: ['sp', '1.1.1.11', .8], bass2: ['tu', '1---5---', .5], arp: ['sp', '01201201', .30], drums: 't...t.t.', drums2: 'D.S.D.SS', hits: '0:C:.8 16:C:.5 29:R:.6', hs: 'G4:1.5 E4:.5 D4:.5 E4:.5 C4:1 D4:1 G4:1 B4:1.5 A4:.5 C5:1.5 B4:.5 A4:1 E4:1 G4:3 -:1 A4:1.5 G4:.5 F4:1 A4:1 G4:1 C5:1 E5:1.5 D5:.5 D5:1 F5:1 E5:1 D5:1 E5:2 G#4:2', tp: ['-:4 -:2 G4:.25 G4:.25 G4:.5 D5:1 -:4 -:2 B4:.25 B4:.25 B4:.5 E5:1 -:4 -:2 G4:.25 G4:.25 G4:.5 C5:1 A4:1 D5:1 C5:1 A4:1 B4:2 E5:2', .55], vn: ['G5:4 G5:4 E5:4 G5:2 B5:2 A5:4 G5:2 C6:2 A5:2 F5:2 G#5:2 B5:2', .55] },
    C: { c: 'F G Am Am/G F G E7sus E7', v: [1, 1.12], pad: ['ens', .42], pad2: ['tb', .14], bass: ['sp', '1.111.11', .8], bass2: ['tu', '1.......', .5], arp: ['sp', '01201201', .30], drums: 'b.t.b.t.', drums2: 'S.S.SSSS', hits: '0:C:.8 16:C:.7 24.6:W:.7', vn: 'A5:1.5 C6:.5 A5:1 F5:1 B5:1.5 D6:.5 B5:1 G5:1 C6:1.5 B5:.5 A5:1 E5:1 A5:3 -:1 C6:1.5 A5:.5 F5:1 A5:1 D6:1.5 B5:.5 G5:1 B5:1 E6:2 D6:1 B5:1 G#5:4', hs: ['F4:2 A4:2 G4:2 B4:2 A4:2 C5:2 E5:4 F4:2 A4:2 G4:2 D5:2 A4:2 B4:2 B4:2 E4:2', .65], tp: ['-:12 -:2 E5:.25 E5:.25 E5:.5 A5:1 -:8 E5:4 E5:4', .55] } },
  // The road to the lighthouse, with a friend asleep on one's back.
  11: { bpm: 68, form: 'ABAC', A: { c: 'Cm Abmaj7 Ebmaj7 Bb/D Fm7 Cm/Eb Gm7 Cm', v: [.7, .82], pad: ['ens', .5], arp: ['harp', '0.1.2.1.', .42], bass: ['cb', '1.......', .5], fl: 'G4:1 Eb5:1 D5:1 Eb5:1 C5:3 -:1 G4:1 Eb5:1 D5:1 Eb5:1 F5:3 -:1 Ab5:1 G5:1 F5:1 Eb5:1 G5:2 Eb5:2 D5:1.5 C5:.5 Bb4:1 D5:1 C5:4' },
    B: { c: 'Abmaj7 Bb Gm7 Cm Fm7 Bb7 Ebmaj7 G7', v: [.85, 1], pad: ['ens', .6], bass: ['cb', '1...5...', .5], arp: ['harp', '01234321', .34], vn: 'C5:1 Eb5:1 Ab5:2 F5:1 D5:1 Bb5:2 G5:1.5 F5:.5 D5:2 Eb5:3 -:1 Ab5:1.5 G5:.5 F5:1 C5:1 D5:1 F5:1 Ab5:2 G5:3 Eb5:1 D5:2 B4:2', ob: ['-:4 -:4 -:2 Bb4:1 D5:1 C5:3 -:1 -:4 -:2 Bb4:1 D5:1 Bb4:4 G4:4', .5] },
    C: { c: 'Cm Fm7 Bb7 Ebmaj7 Abmaj7 Fm7 G7sus:2 G7:2 C', v: [.95, .75], pad: ['ens', .6], pad2: ['tb', .16], bass: ['cb', '1.......', .6], arp: ['harp', '0.1.2.3.', .4], hs: 'G4:1 Eb5:1 D5:1 Eb5:1 C5:2 Ab4:2 D5:1 C5:1 Bb4:1 F4:1 G4:3 -:1 Ab4:1 C5:1 Eb5:1.5 D5:.5 C5:1 Ab4:1 F4:2 D5:2 B4:2 C5:4', gl: ['-:24 -:4 G6:.5 E6:.5 D6:.5 E6:.5 C6:2', .4] } },
  // Up the tower, before the dark is there.
  12: { bpm: 150, hit: .66, gain: 1.05, form: 'ABAC', A: { c: 'Cm Cm Ab Ab Fm Fm G7sus G7', v: [.92, 1.05], pad: ['ens', .34], bass: ['sp', '1.111.11', .86], bass2: ['tb', '1.......', .5], arp: ['sp', '01201201', .34], drums: 'b..b..b.', drums2: 'D..S..S.', hits: '0:C:.7 25:W:.7', vn: 'C5:.5 Eb5:.5 G5:1 F5:.5 Eb5:.5 D5:1 Eb5:.5 D5:.5 C5:1 G4:2 Ab4:.5 C5:.5 Eb5:1 D5:.5 C5:.5 Bb4:1 C5:1 Eb5:1 Ab5:2 F5:.5 Ab5:.5 C6:1 Bb5:.5 Ab5:.5 G5:1 Ab5:.5 G5:.5 F5:1 C5:2 D5:1 F5:1 G5:1 C6:1 B5:4', hs: ['G4:4 C5:2 G4:2 Ab4:4 C5:4 C5:4 Ab4:4 G4:4 G4:2 B4:2', .55] },
    B: { c: 'Eb Bb/D Cm Gm Ab Eb/G Fm7 G7', v: [1, 1.12], pad: ['ens', .45], pad2: ['tb', .14], bass: ['sp', '1.1.1.11', .84], bass2: ['tu', '1---5---', .55], arp: ['sp', '01201201', .30], drums: 't.t.t.tt', drums2: 'D.S.D.SS', hits: '0:C:.9 16:C:.6 29:R:.7', hs: 'Bb4:1.5 G4:.5 F4:.5 G4:.5 Eb4:1 F4:1 Bb4:1 D5:1.5 C5:.5 Eb5:1.5 D5:.5 C5:1 G4:1 Bb4:3 -:1 C5:1.5 Bb4:.5 Ab4:1 C5:1 Bb4:1 Eb5:1 G5:1.5 F5:.5 F5:1 Eb5:1 C5:1 Ab4:1 G4:2 B4:2', tp: ['-:4 -:2 F4:.25 F4:.25 F4:.5 Bb4:1 -:4 -:2 G4:.25 G4:.25 G4:.5 D5:1 Eb5:2 C5:2 Bb4:2 Eb5:2 C5:1 F5:1 Eb5:1 C5:1 D5:2 G5:2', .6], vn: ['Bb5:4 Bb5:2 F5:2 G5:4 G5:2 Bb5:2 C6:4 Bb5:4 Ab5:2 C6:2 B5:2 D6:2', .55] },
    C: { c: 'Ab Bb Cm Cm/Bb Ab Fm G7sus G7', v: [1.02, 1.14], pad: ['ens', .45], pad2: ['tb', .16], bass: ['sp', '1.111.11', .84], bass2: ['tu', '1.......', .55], arp: ['sp', '01201201', .30], drums: 'b.b.b.bb', drums2: 'S.S.SSSS', hits: '0:C:.9 8:C:.6 16:C:.8 24.7:W:.8', vn: 'C6:1.5 Eb6:.5 C6:1 Ab5:1 D6:1.5 F6:.5 D6:1 Bb5:1 Eb6:1.5 D6:.5 C6:1 G5:1 C6:3 -:1 Eb6:1.5 C6:.5 Ab5:1 C6:1 F5:1 Ab5:1 C6:1 F6:1 D6:2 C6:1 G5:1 B5:4', hs: ['Ab4:2 C5:2 Bb4:2 D5:2 C5:2 Eb5:2 G4:4 Ab4:2 C5:2 F4:2 Ab4:2 G4:2 C5:2 D5:2 G4:2', .65], tp: ['-:12 -:2 G4:.25 G4:.25 G4:.5 C5:1 -:8 G4:2 C5:2 D5:4', .6] } },
  // Every light in the land answers, and nobody has to burn alone.
  13: { bpm: 92, form: 'AB', A: { c: 'C F C/E G/B Am7 F C/G G F G/F Em7 Am7 Dm7 G7sus C C', v: [.92, 1.05], pad: ['ens', .6], bass: ['cb', '1...5...', .6], bass2: ['tu', '1-------', .4], arp: ['harp', '01234321', .42], drums: 't.......t...t...', hits: '0:C:.8 28:W:.4 32:C:.6 60.5:W:.7 60:tr:.5', vn: 'G4:1 E5:1 D5:1 E5:1 C5:3 G5:1 A5:1 G5:1 E5:1 D5:1 G5:4 C6:1 B5:1 A5:1 G5:1 A5:2 F5:2 G5:1 E5:1 D5:1 E5:1 D5:4 A5:1 C6:1 B5:1 A5:1 B5:3 G5:1 G5:1 E5:1 D5:1 E5:1 C6:4 A5:1 F5:1 E5:1 F5:1 D5:2 F5:2 E5:1 G5:1 D5:1 E5:1 C5:4', hs: ['E4:4 A4:4 G4:4 D5:4 C5:4 A4:4 E4:4 B4:4 C5:4 D5:4 B4:4 A4:4 F4:4 C5:2 B4:2 G4:4 E4:4', .55] },
    B: { c: 'F G Em7 Am7 F C/E Dm7 G F G E7 Am F G7sus C C', v: [1.05, 1.16], pad: ['ens', .7], pad2: ['tb', .3], bass: ['cb', '1...5...', .7], bass2: ['tu', '1---5---', .5], arp: ['harp', '01234321', .4], drums: 'b...t...b...t.t.', drums2: 'D.......S.......', hits: '0:C:1 16:C:.6 32:C:.9 48:C:.7 29:R:.5 60.5:W:.6', tp: 'G4:1 E5:1 D5:1 E5:1 D5:2 B4:2 G4:1 E5:1 D5:1 E5:1 C5:4 A4:1 F5:1 E5:1 F5:1 G5:2 E5:2 F5:1 E5:1 D5:1 A4:1 B4:4 C5:1 A5:1 G5:1 A5:1 B5:2 G5:2 G#5:1 B5:1 A5:1 G#5:1 A5:4 A5:1 G5:1 F5:1 A5:1 G5:2 D5:2 E5:4 C5:4', vn: ['C6:4 B5:4 B5:2 G5:2 E5:4 A5:4 G5:4 A5:2 F5:2 D6:4 C6:4 D6:4 E6:2 D6:2 C6:4 C6:4 C6:2 B5:2 G5:1 E6:1 D6:1 E6:1 C6:4', .7], hs: ['A4:4 G4:4 E4:4 A4:4 C5:4 C5:4 A4:4 D5:4 A4:4 B4:4 B4:4 C5:4 F4:4 C5:2 B4:2 G4:4 G4:4', .6], gl: ['-:56 G6:.5 E6:.5 D6:.5 E6:.5 C6:2 -:4', .4] } },
  14: { bpm: 96, hit: .45, form: 'AB', A: { c: 'C Am7 Fmaj7 G Em7 F G7sus:2 G7:2 C', v: [.85, .97], pad: ['ens', .34], bass: ['pz', '1...5...', .85], arp: ['harp', '0.1.2.1.', .4], drums2: 's...s.s.', fl: 'G4:1 E5:1 D5:1 E5:1 C5:3 -:1 A4:1 F5:1 E5:1 F5:1 D5:3 -:1 G5:1 E5:1 D5:1 E5:1 A5:2 G5:2 F5:1 E5:1 D5:1 B4:1 C5:4', gl: ['-:4 -:2 G5:1 C6:1 -:4 -:2 B5:1 D6:1 -:8 -:4 -:2 E6:1 G6:1', .4] },
    B: { c: 'F C/E Dm7 G7 Am7 Fmaj7 Dm7:2 G7:2 C', v: [.95, 1.06], pad: ['ens', .48], bass: ['cb', '1...5...', .55], arp: ['harp', '01234321', .34], drums2: 's...s.s.', vn: 'A5:1 C6:1 A5:1 F5:1 G5:2 E5:1 C5:1 D5:1 F5:1 A5:1.5 G5:.5 F5:1 D5:1 B4:2 C5:1 E5:1 A5:1 B5:1 C6:2 A5:1 E5:1 F5:1 D5:1 G5:1 F5:1 E5:4', hs: ['C5:4 G4:4 F4:4 G4:4 E4:4 A4:4 A4:2 B4:2 G4:4', .42] } },
  // Snow at noon. Bells on a sledge.
  15: { bpm: 84, hit: .5, form: 'ABA', A: { c: 'G Em7 Cmaj7 D7 G/B Bm7 Cmaj7:2 D7:2 G', v: [.8, .92], pad: ['ens', .32], bass: ['pz', '1...5...', .8], arp: ['harp', '..0.1.2.', .42], drums2: 's...s...', gl: ['G5:1 B5:.5 D6:.5 C6:1 B5:1 G5:1.5 A5:.5 B5:2 E5:1 G5:.5 B5:.5 A5:1 G5:1 D5:4 G5:1 B5:.5 D6:.5 E6:1 D6:1 B5:1.5 A5:.5 F#5:2 C6:1 B5:1 A5:1 F#5:1 G5:4', .75], harp: ['G4:1 B4:.5 D5:.5 C5:1 B4:1 G4:1.5 A4:.5 B4:2 E4:1 G4:.5 B4:.5 A4:1 G4:1 D4:4 G4:1 B4:.5 D5:.5 E5:1 D5:1 B4:1.5 A4:.5 F#4:2 C5:1 B4:1 A4:1 F#4:1 G4:4', .8], cl: ['D4:4 G4:4 G4:4 F#4:4 D5:4 D5:4 E5:2 C5:2 B4:4', .4] },
    B: { c: 'Cmaj7 Bm7 Am7 D7 Em7 Bm7 Cmaj7 D7sus:2 D7:2', v: [.9, 1], pad: ['ens', .5], bass: ['pz', '1...5...', .85], arp: ['harp', '0.1.2.1.', .4], drums2: 's...s.s.', fl: 'E5:1 G5:1 B5:1.5 G5:.5 D5:1 F#5:1 A5:2 C5:1 E5:1 G5:1.5 E5:.5 F#5:2 D5:2 G5:1 B5:1 D6:1.5 B5:.5 A5:1 F#5:1 D5:2 E5:1 G5:1 B5:1 C6:1 G5:2 F#5:2', hn: ['E4:4 D4:4 C4:4 A4:4 G4:4 F#4:4 G4:4 A4:4', .4] } },
  // The quiet nights, and what is read aloud.
  16: { bpm: 62, form: 'AB', A: { c: 'Cadd9 Em7 Fmaj7 Cadd9/E Am7 Dm7 G7sus:2 G7:2 C', v: [.72, .85], pad: ['ens', .34], bass: ['cb', '1.......', .4], arp: ['harp', '..0.1.2.', .3], piano: 'C5:1 E5:1 D5:1 E5:1 G5:4 A5:1 G5:1 E5:1 C5:1 D5:3 -:1 C5:1 E5:1 D5:1 E5:1 A5:3 G5:1 F5:1 E5:1 D5:1 B4:1 C5:4' },
    B: { c: 'Fmaj7 Em7 Dm7 Cmaj7 Fmaj7 Em7 Am7 Dm7:2 G7:2', v: [.85, .95], pad: ['ens', .48], bass: ['cb', '1.......', .45], arp: ['harp', '0.1.2.1.', .32], ob: 'A5:2 C6:1 A5:1 G5:3 E5:1 F5:1 A5:1 G5:1 F5:1 E5:4 A5:1 B5:1 C6:1 E6:1 D6:1.5 B5:.5 G5:2 C6:1 B5:1 A5:1 E5:1 F5:2 D5:2', vc: ['F3:4 G3:4 F3:4 G3:4 A3:4 B3:4 C4:4 D4:2 B3:2', .5], gl: ['-:12 -:2 E6:1 G6:1 -:12 -:4', .35] } },
  // The star train at full steam. The strings are its wheels.
  17: { bpm: 148, hit: .8, form: 'IABAC', I: { c: 'C C', v: [.6, .95], bass: ['sp', '11111111', .8], drums2: 's.s.s.s.', hits: '1:W:.5' },
    A: { c: 'C G/B Am7 F C/E Dm7 G7 C', v: [.88, 1], pad: ['ens', .32], bass: ['sp', '15851585', .9], arp: ['sp', '.012.012', .42], drums: 't.......', drums2: 's.ssS.ss', fl: 'C5:.5 E5:.5 D5:.5 E5:.5 G5:1 G5:1 B5:.5 A5:.5 G5:.5 B5:.5 D5:2 C5:.5 E5:.5 D5:.5 E5:.5 G5:1 C6:1 A5:1.5 G5:.5 F5:2 G5:.5 A5:.5 G5:.5 E5:.5 C6:1 G5:1 F5:.5 A5:.5 G5:.5 F5:.5 D5:2 D5:.5 E5:.5 F5:.5 G5:.5 A5:1 B5:1 C6:3 -:1', hn: ['E4:4 D4:4 E4:4 C5:4 C5:4 A4:4 B4:4 G4:4', .4] },
    B: { c: 'F G Em7 Am7 Dm7 G7 Cmaj7 C7', v: [1, 1.1], pad: ['ens', .45], pad2: ['tb', .2], bass: ['sp', '1.1.1.11', 1], bass2: ['tu', '1---5---', .45], arp: ['sp', '01201201', .4], drums: 't...t...', drums2: 'D.sSD.sS', hits: '0:C:.8 29:R:.5', hs: 'A4:1.5 C5:.5 F4:1 A4:1 B4:1.5 D5:.5 G4:1 B4:1 G4:1 B4:1 E5:1.5 D5:.5 C5:3 -:1 D5:1.5 C5:.5 A4:1 F4:1 G4:1 B4:1 D5:1 F5:1 E5:3 D5:1 C5:2 Bb4:2', tp: ['-:12 -:2 E5:.25 E5:.25 E5:.5 A4:1 -:8 G4:1 C5:1 E5:2 E5:4', .5], vn: ['F5:4 G5:4 G5:4 E5:4 F5:4 D5:2 F5:2 G5:4 E5:4', .5] },
    C: { c: 'Fmaj7 Em7 Dm7 Cmaj7 Fmaj7 Em7 Dm7 G7sus', v: [.75, 1.02], pad: ['ens', .5], bass: ['pz', '1...5...', 1], arp: ['harp', '01234321', .45], drums2: '..s...s.', hits: '26:W:.7', vn: 'A5:2 C6:1 A5:1 G5:3 E5:1 F5:2 A5:1 F5:1 E5:3 -:1 A5:2 C6:1 E6:1 D6:1.5 B5:.5 G5:2 F5:1 A5:1 D6:1 C6:1 B5:1 C6:1 D6:2', cl: ['-:3 C5:.5 E5:.5 B4:2 D5:2 -:3 A4:.5 C5:.5 G4:2 B4:2 -:3 C5:.5 E5:.5 D5:2 B4:2 A4:4 C5:2 B4:2', .5] } },
  // A blizzard.
  18: { bpm: 108, hit: .7, form: 'AB', A: { c: 'Em Em/D Cmaj7 B7sus:2 B7:2 Em G/D Am7 B7', v: [.88, 1.02], pad: ['ens', .4], bass: ['sp', '1.1.1.1.', .85], arp: ['sp', '01210121', .32], drums: 'b.......t...t...', hits: '27:W:.6', hs: 'E4:2 G4:1 F#4:1 E4:2 B4:2 E5:2 D5:1 B4:1 B4:2 A4:1 F#4:1 E4:2 G4:1 F#4:1 D5:2 B4:2 C5:2 B4:1 A4:1 B4:4', vn: ['B5:4 B5:4 C6:4 B5:2 A5:2 B5:4 D6:4 C6:4 B5:2 D#6:2', .5] },
    B: { c: 'Am7 Em/G F#m7b5 B7 Am7 Em/G Cmaj7 B7', v: [1, 1.1], pad: ['ens', .45], pad2: ['tb', .15], bass: ['sp', '1.1.1.11', .85], bass2: ['tu', '1-------', .45], arp: ['sp', '01210121', .30], drums: 'b...t...b.t.t...', hits: '0:C:.7 26.6:W:.7', vn: 'C6:1.5 B5:.5 A5:1 E5:1 G5:1.5 F#5:.5 E5:1 B4:1 A5:1 C6:1 E6:1 C6:1 B5:2 D#6:2 E6:1.5 D6:.5 C6:1 A5:1 B5:1.5 A5:.5 G5:1 E5:1 G5:1 B5:1 E6:1 D6:1 D#6:4', hs: ['A4:4 B4:4 C5:4 B4:2 D#5:2 A4:4 B4:4 C5:4 B4:4', .55] } },
  // The desert, where the sand runs upwards.
  19: { bpm: 98, hit: .5, form: 'ABA', A: { c: 'E E F E Am Dm/F E7sus E', v: [.85, .98], pad: ['ens', .3], bass: ['pz', '1..1.1..', .95], arp: ['harp', '0.1.2.1.', .36], drums: 't..t.t..', drums2: 's.sss.s.', ob: 'E5:1.5 F5:.25 E5:.25 D5:1 E5:1 G#4:1 A4:.5 B4:.5 E5:2 A5:1.5 G5:.5 F5:1 C5:1 B4:.5 C5:.5 B4:.5 A4:.5 G#4:2 A4:1 C5:1 E5:1.5 D5:.5 F5:1 E5:1 D5:1 A4:1 B4:1 D5:1 E5:1 A5:1 G#5:4', bn: ['E3:4 E3:4 F3:4 E3:4 A3:4 F3:4 E3:4 E3:4', .35] },
    B: { c: 'Am F G E Am F Dm E7', v: [1, 1.08], pad: ['ens', .45], pad2: ['tb', .13], bass: ['pz', '1..1.1..', 1], arp: ['harp', '01234321', .32], drums: 't..t.tt.', drums2: 's.sss.ss', hits: '0:C:.6', vn: 'E5:1 A5:1 C6:1.5 B5:.5 A5:3 F5:1 B5:1.5 A5:.5 G5:1 D5:1 E5:4 E5:1 A5:1 C6:1 E6:1 D6:1 C6:1 A5:2 F5:1 A5:1 D6:1 C6:1 B5:2 G#5:2', hs: ['A4:4 A4:4 B4:4 G#4:4 C5:4 C5:4 A4:4 B4:4', .5] } },
  // The haunted wood. A bassoon on tiptoe.
  20: { bpm: 104, form: 'ABA', A: { c: 'Am Am Dm6 E7 Am F Bm7b5 E7', v: [.85, .95], bass: ['pz', '1...5...', .9], arp: ['pz', '..1...2.', .5], bn: ['A3:.5 -:.5 E4:.5 -:.5 D#4:.5 E4:.5 C4:1 A3:.5 -:.5 C4:.5 -:.5 E4:2 F4:.5 -:.5 D4:.5 -:.5 B3:.5 C4:.5 D4:1 E4:.5 D4:.5 C4:.5 B3:.5 G#3:2 A3:.5 -:.5 E4:.5 -:.5 G4:.5 F#4:.5 E4:1 F4:1.5 E4:.5 C4:2 D4:.5 -:.5 F4:.5 -:.5 A4:.5 G#4:.5 A4:1 G#4:2 E4:2', 1.1], gl: ['-:3 E6:.5 D#6:.5 -:4 -:3 F6:.5 E6:.5 -:4 -:3 C6:.5 B5:.5 -:4 -:3 D6:.5 C6:.5 B5:4', .5] },
    B: { c: 'F C/E Dm Am F C/E E7sus E7', v: [.92, 1.02], pad: ['ens', .36], bass: ['pz', '1...5...', .9], arp: ['pz', '..1.2.1.', .42], cl: 'A4:1 C5:1 F5:1.5 E5:.5 G5:1 E5:1 C5:2 D5:1 F5:1 A5:1.5 F5:.5 E5:3 -:1 A5:1 G5:1 F5:1 C5:1 E5:1.5 D5:.5 C5:1 G4:1 A4:1 B4:1 D5:1 E5:1 G#4:4', vc: ['F3:4 G3:4 F3:4 E3:4 A3:4 G3:4 A3:4 G#3:4', .5] } },
  // The ball of the ghosts.
  21: { bpm: 126, hit: .7, form: 'ABA2', A: { c: 'Am Dm E7 Am F C/E E7 Am', v: [.9, 1], bass: ['pz', '1...5...', 1], arp: ['pz', '..c...c.', .5], drums: 't.......', vn: 'A4:1 C5:.5 E5:.5 A5:1 E5:1 F5:.5 E5:.5 D5:1 D5:2 G#4:1 B4:.5 D5:.5 G#5:1 D5:1 E5:.5 D5:.5 C5:1 A4:2 F5:1 A5:.5 C6:.5 A5:1 F5:1 E5:1 G5:.5 E5:.5 C5:2 D5:.5 C5:.5 B4:.5 A4:.5 G#4:1 B4:1 A4:3 -:1', gl: ['E6:.5 -:1.5 C6:.5 -:1.5 D6:.5 -:1.5 A5:.5 -:1.5 B5:.5 -:1.5 G#5:.5 -:1.5 C6:.5 -:1.5 A5:.5 -:1.5 -:16', .5] },
    B: { c: 'C G/B Am Em F C/E Dm7 E7', v: [.95, 1.05], pad: ['ens', .4], bass: ['pz', '1...5...', 1], arp: ['pz', '..c...c.', .42], drums: 't.......', cl: 'G5:1 E5:.5 G5:.5 C6:1 G5:1 B5:1 G5:.5 B5:.5 D5:2 C5:1 E5:.5 A5:.5 C6:1 A5:1 B5:1.5 A5:.5 G5:2 A5:1 F5:.5 A5:.5 C6:1 A5:1 G5:1 E5:.5 G5:.5 C5:2 F5:.5 E5:.5 D5:.5 F5:.5 A5:1 C6:1 B5:2 G#5:2', hs: ['E4:4 D4:4 E4:4 G4:4 F4:4 G4:4 A4:4 G#4:4', .42] } },
  // Deep water.
  22: { bpm: 58, form: 'AB', A: { c: 'Cmaj7 Am7 Fmaj7 Gsus Cmaj7 Fmaj7 Gsus:2 G:2 Cadd9', v: [.75, .9], pad: ['ens', .5], bass: ['cb', '1.......', .5], arp: ['harp', '0123432101234321', .3, .25], fl: 'G4:3 E5:1 C5:4 A4:2 C5:1 E5:1 D5:4 G4:3 E5:1 F5:3 E5:1 D5:2 B4:2 C5:4', gl: ['-:4 -:2 G6:1 E6:1 -:8 -:4 -:2 C6:1 E6:1 -:8', .3] },
    B: { c: 'Am7 Em7 Fmaj7 Cmaj7 Dm7 Am7 Fmaj7 Gsus', v: [.88, .98], pad: ['ens', .55], bass: ['cb', '1.......', .5], arp: ['harp', '0123432101234321', .28, .25], vc: 'A3:2 C4:1 E4:1 G4:3 E4:1 F4:2 A4:1 C5:1 B4:4 A4:2 F4:1 D4:1 E4:3 C4:1 F4:1 A4:1 C5:1 A4:1 G4:4', oc: ['-:4 -:2 B5:1 G5:1 -:4 -:2 G5:1 E5:1 -:4 -:2 C5:1 E5:1 -:8', .5] } },
  // Something that must not notice.
  23: { bpm: 76, hit: .6, form: 'A', A: { c: 'Cm Cm Fm6 G7 Cm Abmaj7 Fm7 G7sus', v: [.8, .95], pad: ['ens', .34], bass: ['cb', '1.......', .8], bass2: ['pz', '1.....1.', .6], drums: 't.......t.......', vc: 'C4:3 Eb4:1 C4:4 Ab3:3 F3:1 G3:4 C4:3 Eb4:1 Eb4:3 C4:1 Ab3:2 C4:2 D4:4', gl: ['-:6 C6:1 B5:1 -:14 G5:1 Ab5:1 -:8', .4] } },
  // The city in the rain.
  24: { bpm: 74, hit: .35, form: 'AB', A: { c: 'Fmaj7 Em7 Dm7 G7sus:2 G7:2 Fmaj7 Em7 Am7 Dm7:2 G7:2', v: [.8, .9], pad: ['ens', .34], bass: ['pz', '1...5...', .8], arp: ['harp', '..0.1.2.', .34], drums2: 's...s.s.', piano: 'C5:1 E5:.5 D5:.5 E5:1 G5:1 B5:1.5 A5:.5 G5:2 F5:1 E5:.5 D5:.5 C5:1 A4:1 C5:2 B4:2 C5:1 E5:.5 D5:.5 E5:1 A5:1 G5:1.5 D5:.5 B4:2 A4:.5 C5:.5 E5:1 G5:1 E5:1 F5:2 D5:2' },
    B: { c: 'Am7 Em7 Fmaj7 Cmaj7 Dm7 Em7 Fmaj7 G7sus', v: [.88, .98], pad: ['ens', .46], bass: ['cb', '1...5...', .5], arp: ['harp', '0.1.2.1.', .34], drums2: 's...s.s.', cl: 'E5:2 G5:1 E5:1 D5:3 B4:1 A4:1 C5:1 E5:1 F5:1 G5:3 E5:1 F5:1 A5:1 C6:1 A5:1 G5:2 E5:1 D5:1 C5:1 E5:1 A5:1.5 G5:.5 D5:4', hn: ['C4:4 B3:4 A3:4 G3:4 A3:4 B3:4 C4:4 D4:4', .42] } },
  // The rain is over.
  25: { bpm: 84, form: 'AB', A: { c: 'C G/B Am7 F C/E F G7sus:2 G7:2 C', v: [.85, .98], pad: ['ens', .5], bass: ['cb', '1...5...', .55], arp: ['harp', '0.1.2.3.', .4], vn: 'C5:1 E5:1 D5:1 E5:1 G5:4 A5:1 G5:1 E5:1 D5:1 C5:3 -:1 E5:1 G5:1 C6:2 A5:1 C6:1 A5:1 F5:1 D5:2 F5:2 E5:4', gl: ['-:4 G6:.5 E6:.5 D6:.5 E6:.5 -:2 -:8 -:12 G6:.5 E6:.5 C6:3', .35] },
    B: { c: 'F G Em7 Am7 Dm7 G7 C C', v: [1, 1.08], pad: ['ens', .55], pad2: ['tb', .18], bass: ['cb', '1...5...', .6], bass2: ['tu', '1-------', .35], arp: ['harp', '01234321', .36], drums: 't.......', hits: '0:C:.6 26:W:.4', hs: 'A4:1 C5:1 F4:2 B4:1 D5:1 G4:2 G4:1 B4:1 E5:2 C5:3 A4:1 F4:1 A4:1 D5:2 B4:2 D5:2 C5:4 E5:4', vn: ['C6:4 B5:4 B5:4 C6:4 A5:4 B5:2 F5:2 G5:4 C6:4', .55] } },
  // Part three. A theme is a form of sections. In a section, c are chords (a bar each, or :beats), v how loud it is or grows,
  // pad [voice, level], bass and arp [voice, pattern, level, step] with 1 3 5 8 or chord notes 0-7, 'c' a chord and 'r' a rolled one,
  // drums and drums2 one letter per half beat. gain trims the theme, hit its drums. Every other key is a melody: an instrument, with a digit if it appears twice.
  // The long night: the lullaby starts again and again and never gets to its last note, while a clock ticks.
  26: { bpm: 84, gain: 1.15, meter: 3, swing: .07, form: 'ABAC', A: {
      c: 'C Am7 Dm7 G7 C Am7 F G7sus Em7 A7 Dm7 Fm6 C/G G7 Ab G7sus', v: .95, pad: ['pad', .34], bass: ['bass', '1-----', .42], arp: ['pizz', '..c.c.', .34], drums: 'q...p.', drums2: '..q...',
      box: ['G5:1 E5:1 D5:1 E5:2 -:1 -:1 F5:.5 E5:.5 D5:1 B4:2 -:1 G5:1 E5:1 D5:1 E5:1 D5:1 E5:1 A5:2 -:1 D5:1 -:2 G5:1 E5:1 D5:1 C#5:2 -:1 D5:1 F5:1 A5:1 Ab5:2 -:1 G5:1 E5:1 D5:1 E5:1 D5:1 B4:1 Eb5:2 -:1 D5:1 -:2', 1.25] },
    B: { c: 'F Em7 Dm7 G7 Em7 A7 Dm7 G7sus', pad: ['pad', .4], bass: ['bass', '1-----', .42], arp: ['pizz', '..c.c.', .34], drums: 'q...p.', drums2: '..q...',
      reed: ['A4:1 C5:1 F5:1 E5:2 D5:1 F5:1 E5:1 D5:1 B4:3 G4:1 B4:1 E5:1 C#5:2 A4:1 D5:1.5 E5:.5 F5:1 G5:1 -:2', .62], cel: ['-:21 -:1 G5:1 E5:1', .6] },
    C: { c: 'Am7 D7 Fm6 C/E Dm7 G7 Dm7 G7sus', v: [.95, .7], pad: ['pad', .4], bass: ['bass', '1-----', .42], arp: ['pizz', '..c...', .34], drums: 'q...p.',
      reed: ['C5:2 E5:1 F#5:2 -:1 F5:2 D5:1 E5:3 F5:1 E5:1 D5:1 B4:2 -:1 -:6', .6], box: ['-:18 G5:1 E5:1 D5:1 E5:2 -:1', 1] } },
  // The mirror lake under a sunset that does not end.
  27: { bpm: 90, meter: 3, form: 'ABD', A: {
      c: 'Dadd9 Dadd9 Gmaj7 Gmaj7 Bm7 F#m7 Em7 A7sus D Bm7 Gmaj7 Gm6 D/A Bm7 Em7:2 A7:1 Dadd9', v: [.85, 1], pad: ['choir', .5], bass: ['bass', '1-----', .62], arp: ['pluck', '012421', .42],
      flute: 'A4:2 D5:1 F#5:2 E5:1 B4:1 D5:1 F#5:1 E5:2 D5:1 D5:2 F#5:1 A5:2 F#5:1 G5:2 F#5:1 E5:3 D6:2 C#6:1 B5:2 A5:1 F#5:2 D5:1 D5:1 E5:1 G5:1 F#5:2 A5:1 D5:2 F#5:1 E5:1 G5:1 C#5:1 D5:3' },
    B: { c: 'Bbmaj7 C Dadd9 Dadd9 Bbmaj7 C A7sus A7', v: [.9, 1.05], pad: ['choir', .55], bass: ['bass', '1-----', .66], arp: ['pluck', '012421', .42],
      horn: ['D5:2 F5:1 E5:2 G5:1 F#5:3 -:1 A4:1 D5:1 D5:2 A4:1 G4:2 C5:1 D5:1 E5:1 D5:1 C#5:3', .95], glass: ['-:6 A5:1 D6:1 A5:1 F#5:3 -:12', .7] },
    D: { c: 'D F#m7 Gmaj7 Gm6 D/A Bm7 Em7:2 A7:1 Dadd9', v: [1, .8], pad: ['choir', .5], bass: ['bass', '1-----', .62], arp: ['pluck', '012421', .4],
      flute: 'D6:2 A5:1 A5:2 F#5:1 F#5:2 D5:1 D5:1 E5:1 G5:1 F#5:2 A5:1 D5:2 F#5:1 E5:1 G5:1 C#5:1 D5:3', glass: ['-:3 -:1 C#6:2 -:3 -:1 Bb5:2 -:12', .5], horn: ['F#4:3 A4:3 B4:3 Bb4:3 A4:3 F#4:3 G4:2 G4:1 F#4:3', .6] } },
  // Adrift. The second phrase of the lullaby, before anybody knows there is one.
  28: { bpm: 60, gain: 1.12, form: 'ABA2', A: {
      c: 'Fadd9 Bbmaj7 C7sus Fadd9 Dm7 Am7 Bbmaj7 C7sus', v: .9, pad: ['choir', .55], bass: ['bass', '1-------', .38], arp: ['pluck', '0...2.1.', .34],
      kal: ['C5:1 A4:1 G4:1 A4:1 D5:2 C5:1 A4:1 G4:3 -:1 -:4 F5:1.5 E5:.5 D5:2 C5:3 -:1 D5:1 F5:1 A5:2 G5:3 -:1', 1.35], horn: ['-:12 A4:2 C5:2 -:4 -:2 E4:2 F4:4 -:4', .7] },
    B: { c: 'Bbmaj7 Am7 Gm7 Am7 Bbmaj7 Am7:2 Dm7:2 Gm7:2 C7sus:2 F', v: .95, pad: ['choir', .6], bass: ['bass', '1-------', .38], arp: ['pluck', '0.1.2.1.', .34],
      horn: ['F4:4 E4:4 D4:4 E4:4 F4:4 E4:2 F4:2 D4:2 C4:2 C4:4', .62], kal: ['F5:2 D5:2 E5:1.5 D5:.5 C5:2 Bb4:1 D5:1 F5:2 E5:3 -:1 D5:1 F5:1 D5:2 C5:2 A4:2 Bb4:1 D5:1 C5:2 A4:3 -:1', 1.35] },
    A2: { c: 'Fadd9 Bbmaj7 C7sus Fadd9', v: [.85, .7], pad: ['choir', .5], bass: ['bass', '1-------', .42], arp: ['pluck', '0.......', .3],
      cel: ['C6:1 A5:1 G5:1 A5:1 D6:2 C6:1 A5:1 G5:3 -:1 -:4', .8] } },
  // Something in the reflection: the five notes, then the same five upside down.
  29: { bpm: 52, gain: 1.25, form: 'A', A: {
      c: 'Cm9 Abmaj7 Db G7 Cm9 Abmaj7 Fm9 G7sus Cm9 Abmaj7 Fm Gaug', v: .95, pad: ['choir', .5], bass: ['bass', '1-------', .36], arp: ['glass', '......2.', .16],
      glass: ['G5:2 -:2 Eb5:1 D5:1 Eb5:2 Db5:3 -:1 B4:2 -:2 C5:2 -:2 Eb5:1 F5:1 Eb5:2 Ab5:3 -:1 G5:2 -:2 G5:2 -:2 Eb5:1 D5:1 Eb5:2 -:4 D#5:3 -:1', 1.45], horn: ['-:12 -:2 D4:2 -:24 C4:4 -:4', .5], drums: '........t...............' } },
  // Counting sheep: one jump per bar, the fourth one trips, and at the end the shepherd nods off.
  30: { bpm: 116, swing: .1, gain: 1.15, hit: .55, form: 'ABAC', A: {
      c: 'G C D7 G Em7 A7 D7 G', pad: ['pad', .22], bass: ['bass', '1.5.1.5.', .6], arp: ['pizz', '..c...c.', .4], drums: 'k.x.w.x.',
      reed: 'D5:.5 G5:1 D5:.5 B4:1 -:1 E5:.5 G5:1 E5:.5 C5:1 -:1 F#5:.5 A5:1 F#5:.5 D5:1 -:1 G5:.5 F#5:.5 F5:.5 E5:.5 D5:1 -:1 E5:.5 G5:.5 B5:1 A5:.5 G5:.5 E5:1 C#5:.5 E5:.5 A5:1 G5:.5 E5:.5 C#5:1 D5:.5 F#5:.5 A5:.5 C6:.5 B5:.5 A5:.5 F#5:1 G5:1 -:.5 D5:.5 G5:1 -:1' },
    B: { c: 'G Em7 Am7 D7 C G/B Am7 D7', pad: ['pad', .26], bass: ['bass', '1.5.1.5.', .6], arp: ['pizz', '..c...c.', .4], drums: 'k.x.w.x.',
      cel: ['D6:.5 B5:.5 A5:.5 B5:.5 G5:1 -:1 B5:.5 G5:.5 F#5:.5 G5:.5 E5:1 -:1 C6:.5 A5:.5 G5:.5 A5:.5 E5:1 -:1 D5:.5 -:.5 D5:.5 -:.5 F#5:1 A5:1 -:16', .95], reed: ['-:2 D5:.5 -:.5 D5:.5 -:.5 -:2 B4:.5 -:.5 B4:.5 -:.5 -:2 C5:.5 -:.5 C5:.5 -:.5 -:4 E5:1 G5:.5 E5:.5 C5:1 E5:1 D5:1 G5:.5 D5:.5 B4:1 D5:1 C5:.5 E5:.5 D5:.5 E5:.5 A4:1 C5:1 D5:1 -:.5 A4:.5 D5:1 -:1', .95] },
    C: { c: 'G C D7 Em7 Am7 D7 G G', v: [1, .55], pad: ['pad', .3], bass: ['bass', '1...5...', .6], arp: ['pizz', '..c.....', .35], drums: 'k...w...',
      reed: 'D5:.5 G5:1 D5:.5 B4:1 -:1 E5:.5 G5:1 E5:.5 C5:1 -:1 F#5:1 A5:1 D5:1 -:1 E5:2 -:2 C5:1 E5:1 -:2 D5:1 -:1 F#5:1 -:1 G5:3 -:1 -:4', cel: ['-:24 -:2 B5:.5 A5:.5 B5:.5 -:.5 G5:1 -:3', .6] } },
  // Fireflies, and the den of the sleep thieves. The middle turns kind: do mi re mi sol.
  31: { bpm: 108, swing: .08, gain: 1.7, hit: .36, form: 'ABA', A: {
      c: 'Am6 Am6 Dm7 Am F7 E7 Am6 E7', v: .95, bass: ['pizz', '1.......', .9], arp: ['pizz', '....0.1.', .3], arp2: ['cel', '......5.........', .28], drums: 'k...f...', drums2: '..x...x.',
      pizz: ['A4:.5 -:.5 C5:.5 -:.5 E5:.5 D#5:.5 E5:.5 -:.5 F#5:.5 E5:.5 C5:.5 A4:.5 -:2 D5:.5 -:.5 F5:.5 -:.5 A5:.5 G#5:.5 A5:.5 -:.5 G5:.5 E5:.5 C5:.5 A4:.5 -:2 A4:.5 C5:.5 Eb5:1 D5:.5 C5:.5 A4:1 G#4:.5 B4:.5 D5:1 C5:.5 B4:.5 G#4:1 A4:.5 -:.5 E5:.5 -:.5 C5:.5 -:.5 F#5:.5 E5:.5 B4:.5 -:.5 G#4:.5 -:.5 E4:.5 -:1.5', 1.45], pad: ['pad', .2] },
    B: { c: 'C Fmaj7 Dm7 E7 Am Bm7b5 E7 Am', v: [.95, 1.05], pad: ['pad', .36], bass: ['pizz', '1...5...', .9], arp: ['pizz', '..0.1.2.', .32], drums: 'k...f...', drums2: '..x...x.',
      cel: ['C5:.5 E5:.5 D5:.5 E5:.5 G5:2 A5:1 G5:.5 F5:.5 C5:2 D5:.5 F5:.5 E5:.5 F5:.5 A5:2 G#5:1 F5:.5 E5:.5 B4:2 C6:1 B5:.5 A5:.5 E5:2 F5:1 E5:.5 D5:.5 B4:2 B4:.5 C5:.5 D5:.5 E5:.5 G#5:1 B5:1 A5:.5 -:3.5', 1.05], reed: ['-:2 E5:1 C5:1 -:2 A4:1 C5:1 -:2 F5:1 D5:1 -:2 G#4:1 B4:1 -:2 C5:1 A4:1 -:2 D5:1 F5:1 -:2 E5:1 D5:1 C5:.5 -:3.5', .5] } },
  // The town that whispers: a few steps, everybody holds their breath, a few more steps.
  32: { bpm: 92, gain: 1.15, hit: .4, form: 'ABA', A: {
      c: 'Em Em Am6 B7 Em C7 B7 Em', v: .95, bass: ['pizz', '1...5...1.......', 1.15], drums: 'k...f...f.......', drums2: '..x...x.........',
      pizz: ['E4:.5 -:.5 G4:.5 -:.5 B4:.5 -:1.5 A#4:.5 B4:.5 -:3 C5:.5 -:.5 A4:.5 -:.5 F#4:.5 -:1.5 D#4:.5 F#4:.5 -:3 E4:.5 -:.5 G4:.5 -:.5 B4:.5 -:.5 E5:.5 -:.5 E5:.5 C5:.5 -:.5 Bb4:.5 G4:.5 -:1.5 A4:.5 -:.5 F#4:.5 -:.5 D#4:.5 -:1.5 E4:.5 -:3.5', 1.7], cel: ['-:7 B5:.5 -:8 -:.5 -:15 E6:.5 -:.5', .5], reed: ['-:6 E4:.5 -:.5 -:1 -:6 F#4:.5 -:1.5 -:15 G4:.5 -:.5', .5] },
    B: { c: 'Am7 Em Am7 B7 C G/B Am6 B7', v: [.9, 1.05], pad: ['choir', .3], bass: ['pizz', '1...5...', 1.1], arp: ['pizz', '..1...2.', .45], drums: 'k...f...', drums2: '..x...x.',
      reed: ['A4:1.5 C5:.5 E5:2 D5:1 B4:2 -:1 C5:1.5 B4:.5 A4:1 E4:1 F#4:2 D#4:1 -:1 E4:1 G4:.5 C5:.5 E5:2 D5:1.5 B4:.5 G4:2 F#4:1 A4:1 C5:1 E5:1 D#5:2 -:2', 1.05] } },
  // The eruption.
  33: { bpm: 172, gain: .85, hit: .85, form: 'IABC', I: { c: 'Dm Dm', v: [.8, 1], bass: ['bass', '11811181', .9], arp: ['stac', '01201202', .8], drums: 'b..b..b.', drums2: 'x.x.xxss' },
    A: { c: 'Dm Bb F C Dm Gm A A7', pad: ['pad', .3], bass: ['bass', '11811181', .85], arp: ['stac', '01201202', .7], drums: 'b.kkb.k.', drums2: '..s...sx',
      brass: 'A4:1 D5:1.5 E5:.5 F5:1 F5:1 D5:1 Bb4:2 C5:1 F5:1.5 G5:.5 A5:1 G5:3 E5:1 F5:1 A5:1.5 G5:.5 F5:1 G5:1 Bb5:1.5 A5:.5 G5:1 A5:2 E5:1 C#5:1 E5:3 -:1' },
    B: { c: 'Bb C Am Dm Gm Dm/F A7 Dm', v: [1, 1.08], pad: ['pad', .34], bass: ['bass', '11811181', .85], arp: ['stac', '01201202', .7], drums: 'b.kkb.k.', drums2: '..s...ss',
      brass: 'D5:1 F5:1 Bb5:2 E5:1 G5:1 C6:2 A5:3 E5:1 F5:1 E5:.5 F5:.5 D5:2 Bb5:1 A5:1 G5:1 D5:1 A5:1 F5:1 D5:2 G5:1 E5:1 C#5:1 E5:1 D5:3 -:1', horn: ['-:12 A4:1 F4:1 E4:1 F4:1 G4:4 F4:4 E4:4 D4:3 -:1', .8] },
    // The lullaby in minor, shouted over the noise.
    C: { c: 'Dm Bbmaj7 Gm7 A7 Dm Bb Em7b5 A7', v: [.96, 1.06], pad: ['choir', .5], bass: ['bass', '1.1.1.11', .9], arp: ['stac', '0.1.2.1.', .8], drums: 'b...b...', drums2: 'x.s.x.ss',
      horn: ['A4:1 F4:1 E4:1 F4:1 D4:4 Bb4:1 G4:1 F4:1 G4:1 E4:3 -:1 A4:1 F4:1 E4:1 F4:1 D4:2 F4:2 G4:2 Bb4:2 C#5:2 A4:2', 1.15], strings: ['D5:4 D5:4 D5:4 C#5:4 F5:2 D5:2 F5:2 Bb5:2 Bb5:2 G5:2 E5:1 G5:1 E5:1 C#5:1', .8] } },
  // Lights out, house by house.
  34: { bpm: 56, gain: 1.12, form: 'A', A: {
      c: 'Am7 Fmaj7 C/E G Am7 Em7 Dm7:2 G7sus:2 C Fmaj7 C/E Dm7:2 G7:2 C', v: [1, .85], pad: ['pad', .36], bass: ['bass', '1-------', .36], arp: ['pluck', '0...2...', .26],
      box: ['G5:1 E5:1 D5:1 E5:1 C5:3 -:1 -:4 -:4 A5:2 G5:1 E5:1 D5:2 B4:2 D5:1 F5:1 C5:2 C5:2 -:2 -:4 -:4 -:4 E5:1 D5:1 C5:2', .95], horn: ['-:8 G4:2 E4:2 D4:3 -:1 -:16 A4:1 C5:1 E5:2 G4:3 -:1 F4:2 D4:1 B3:1 C4:4', .7] } },
  // In the arms of the Night. Far away a music box plays the end of the lullaby and stops before its last note.
  35: { bpm: 66, gain: 1.1, form: 'A', A: {
      c: 'Fmaj7 G7sus Fmaj7 Em7 Fmaj7 G7sus Am9 Em7 Dm9 Fmaj7 Em7 G7sus', v: .95, pad: ['choir', .68], bass: ['bass', '1-------', .36], arp: ['glass', '0...2...1...3...', .2],
      box: ['-:8 C5:1 E5:1 D5:1 E5:1 G5:3 -:1 -:8 C5:1 E5:1 D5:1 E5:1 G5:2 -:2 -:4 G5:2 A5:2 B5:4 -:4', .85], glass: ['C5:2 E5:2 D5:4 -:8 A5:2 E5:2 F5:2 D5:2 -:4 -:2 B4:2 F5:2 E5:2 -:8 D5:2 C5:2', .8], horn: ['-:4 -:2 G4:2 A4:4 G4:4 -:4 -:2 C5:2 C5:4 B4:4 A4:4 C5:4 B4:4 D4:4', .4] } },
  // Nightmares: theme 12 chased further down the stairs, and then the lullaby crying above it.
  36: { bpm: 160, form: 'ABA', A: {
      c: 'Cm Db Cm G7 Ab Fm Db G7', pad: ['pad', .4], bass: ['bass', '11811181', .85], arp: ['stac', '01201202', .7], drums: 'kkskkkst',
      strings: ['C5:.5 Eb5:.5 G5:1 F#5:.5 G5:.5 Eb5:1 F5:.5 Eb5:.5 Db5:1 Ab4:2 C5:.5 Eb5:.5 G5:1 C6:1 B5:.5 G5:.5 Ab5:.5 G5:.5 F5:1 D5:2 Eb5:.5 Ab5:.5 C6:1 Bb5:.5 Ab5:.5 Eb5:1 Ab5:.5 G5:.5 F5:1 C5:2 F5:1 Ab5:1 F5:.5 Eb5:.5 Db5:1 D5:1 B4:1 G4:2', 1.15], horn: ['C4:4 Db4:4 Eb4:4 D4:4 C4:4 C4:4 Db4:4 B3:4', .5] },
    B: { c: 'Cm Cm/Bb Ab G7 Fm Cm/Eb Dm7b5 G7', v: [.92, 1.06], pad: ['choir', .5], bass: ['bass', '1.111.11', .85], arp: ['stac', '01201202', .7], drums: 'k.s.k.st', drums2: '..x...x.',
      strings: ['G5:1 Eb5:1 D5:1 Eb5:1 C5:2 D5:1 F5:1 Eb5:4 D5:2 B4:2 Ab5:1 F5:1 Eb5:1 F5:1 G5:2 Eb5:2 F5:1 D5:1 C5:1 D5:1 B4:2 D5:1 G5:1', 1.1], glass: ['-:7 G5:1 C6:4 -:3 B5:1 Ab5:4 -:12', .5] } },
  // The lullaby for eight. Bars 1-14 are the song itself, one more voice for every phrase; bars 15-28 sing it again with everybody.
  // While the last note is held, the horn answers below with the five notes that everybody knew.
  37: { bpm: 80, form: 'abcdABCDz',
    a: { c: 'C Am:2 Dm7:2 C/E', v: 1, box: [sung(0, 5), 1.15], box2: ['C4:2 G4:2 A3:2 F4:2 C4:1 G4:1 C5:1 G4:1', .3] },
    b: { c: 'C F:2 C/E:2 Gsus:2 G:2', v: [.8, .9], box: [sung(1, 5), 1.15], kal: ['E4:2 G4:2 F4:2 E4:2 G4:1 A4:1 B4:2', .8], pad: ['choir', .3] },
    c: { c: 'F Dm7:2 Em7:1 F:1 G7', v: [.72, .86], box: [sung(2, 5), .75], flute: [sung(2, 5), .7], pad: ['choir', .4], bass: ['bass', '1-------', .3], arp: ['pluck', '0.1.2.1.', .45] },
    d: { c: 'Am7 Em7:2 F:2 G:2 G7:2 C F:2 C:2', v: [.72, .9], box: [sung(3, 5), .8], horn: [sung(3, 4), .8], strings: ['C5:4 B4:2 C5:2 D5:2 F5:2 E5:4 F5:2 E5:2', .45], pad: ['choir', .45], bass: ['bass', '1---5---', .42], arp: ['pluck', '01210121', .45] },
    A: { c: 'C Am:2 Dm7:2 C/E', v: [.82, .88], strings: [sung(0, 5), .95], box: [sung(0, 5), .6], horn: ['C5:1 B4:1 A4:1 G4:1 A4:2 F4:2 G4:4', .7], pad: ['choir', .5], bass: ['bass', '1---5---', .55], arp: ['pluck', '01210121', .5], drums: 'k...h...' },
    B: { c: 'C F:2 C/E:2 Gsus:2 G:2', v: [.9, .97], strings: [sung(1, 5), .95], flute: [sung(1, 5), .6], horn: ['E4:1 G4:1 C5:2 A4:2 G4:2 C5:2 B4:2', .7], pad: ['choir', .5], bass: ['bass', '1---5---', .58], arp: ['pluck', '01210121', .5], drums: 'k...h...' },
    C: { c: 'Fmaj7 Dm7:2 Em7:1 F:1 G7', v: [1, 1.2], strings: [sung(2, 5), 1], flute: [sung(2, 5), .65], horn: ['C5:2 A4:2 F4:2 B4:1 C5:1 D5:2 F5:2', .75], pad: ['choir', .55], bass: ['bass', '1---1---', .62], arp: ['pluck', '01210121', .5], cel: ['-:8 -:1 B5:1 D6:1 F6:1', .45], drums: 'k.h.k.hh' },
    D: { c: 'Fmaj7 C/G:2 D7/F#:2 G:2 G7:2 C F:2 C:2', v: [1.24, 1.1], strings: [sung(3, 5), 1.05], flute: [sung(3, 5), .7], box: [sung(3, 5), .75], horn: ['A4:2 C5:2 E5:2 D5:2 D5:2 F5:2 G4:1 E4:1 D4:1 E4:1 C4:4', .95], pad: ['choir', .65], bass: ['bass', '1---5---', .62], arp: ['pluck', '01210121', .5], cel: ['-:12 C6:1 E6:1 G6:2 -:4', .5], drums: 'k...h...', drums2: '....x...' },
    z: { c: 'C C', v: [.85, .7], box: ['C5:1 E5:1 D5:1 E5:1 G5:4', 1.1], pad: ['choir', .28] } },
  // Good morning. The second part of B walks up the whole octave, now that everybody knows how it ends.
  38: { bpm: 116, form: 'ABCA', A: {
      c: 'G C D G Em C Am7:2 D7:2 G', pad: ['pad', .3], bass: ['bass', '1..15...', .66], arp: ['pizz', '0.1.2.1.', .4], drums: 'k.x.f.x.',
      flute: 'G4:.5 B4:.5 A4:.5 B4:.5 D5:1 B4:1 E5:.5 D5:.5 E5:.5 G5:.5 C5:2 F#5:.5 E5:.5 D5:.5 E5:.5 A4:1 D5:1 B4:1.5 A4:.5 G4:1 -:1 G4:.5 B4:.5 A4:.5 B4:.5 E5:1 D5:1 G5:1 E5:.5 D5:.5 C5:1 E5:1 E5:.5 D5:.5 C5:.5 E5:.5 D5:1 F#5:1 G5:2 -:2', cel: ['-:14 D6:.5 B5:.5 G5:1 -:14 G5:.5 B5:.5 D6:1', .6] },
    B: { c: 'C G/B Am7 D B7 Em Am7:2 D7:2 G', v: [1, 1.05], pad: ['pad', .38], bass: ['bass', '1..15...', .66], arp: ['pizz', '0.1.2.1.', .4], drums: 'k.x.f.x.',
      flute: 'G5:1.5 F#5:.5 E5:1 G5:1 D5:1.5 E5:.5 D5:1 B4:1 C5:.5 E5:.5 D5:.5 E5:.5 A5:1 G5:1 F#5:2 A5:1 -:1 D#5:1 F#5:1 B5:1 A5:1 G5:1.5 F#5:.5 E5:1 B4:1 C5:.5 E5:.5 A5:1 F#5:.5 E5:.5 D5:1 G5:3 -:1', strings: ['E4:4 D4:4 E4:4 F#4:4 F#4:4 G4:4 E4:2 F#4:2 G4:4', .5] },
    C: { c: 'Em G/D:2 C:2 D D7 G C:2 G:2', v: [1, 1.08], pad: ['choir', .5], bass: ['bass', '1..15...', .66], arp: ['pluck', '01210121', .45], drums: 'k.x.f.x.',
      strings: ['G4:1 B4:1 A4:1 B4:1 D5:2 E5:2 F#5:4 F#5:4 G5:4 G5:4', .85], cel: ['G5:1 B5:1 A5:1 B5:1 D6:2 E6:2 F#6:8 G6:4 G6:4', .55], flute: ['-:8 A5:1 F#5:.5 E5:.5 D5:1 F#5:1 A5:.5 B5:.5 C6:1 A5:1 F#5:1 B5:1 D5:.5 B4:.5 A4:.5 B4:.5 D5:1 E5:1 C5:1 B4:2', .7] } },
  // The hammer song. Every beat is struck; the melody walks on the beats too.
  39: { bpm: 100, gain: 1.05, form: 'AB', A: {
      c: 'Dm C Dm Am Dm C Bb:2 C:2 Dm', pad: ['pad', .3], bass: ['bass', '1.1.5.5.', .78], arp: ['pizz', '.c.c.c.c', .3], drums: 'k.k.k.k.', drums2: 'x.w.x.w.',
      horn: ['D4:1 D4:1 F4:1 G4:1 G4:1.5 E4:.5 C4:2 D4:1 F4:1 A4:1 D5:1 C5:1.5 A4:.5 E4:2 D5:1 D5:1 C5:1 A4:1 G4:1 C5:1 E5:2 D5:1 Bb4:1 C5:1 G4:1 A4:1 F4:.5 E4:.5 D4:2', 1.1] },
    B: { c: 'F C Gm Dm F C A7 Dm', v: [1, 1.05], pad: ['pad', .36], bass: ['bass', '1.1.5.5.', .78], arp: ['pizz', '.c.c.c.c', .3], drums: 'k.k.k.k.', drums2: 'x.s.x.s.',
      horn: ['A4:1 C5:1 F5:2 E5:1 D5:.5 C5:.5 G4:2 Bb4:1 D5:1 G5:2 F5:1 E5:.5 D5:.5 A4:2 A4:1 C5:1 F5:1 A5:1 G5:1.5 F5:.5 E5:1 C5:1 C#5:1 E5:1 G5:1 E5:1 F5:1 E5:1 D5:2', 1], cel: ['-:2 F5:1 A5:1 -:2 E5:1 G5:1 -:2 G5:1 Bb5:1 -:2 F5:1 D5:1 -:2 A5:1 F5:1 -:8 -:2 D6:1 -:1', .6] } },
  // Part four. The lullaby for eight from its last note to its first: that is how one wakes somebody.
  42: { bpm: 112, hit: .5, form: 'ABA', A: { c: 'C C/E G/B Fmaj7 G Am7 Dm7:2 G7sus:2 C', v: [.86, .98], pad: ['ens', .32], bass: ['pz', '1...5...', .85], arp: ['harp', '0.1.2.1.', .4], drums2: 's...s.s.', fl: 'C6:2 B5:1 A5:1 G5:1 E5:.5 D5:.5 E5:1 C5:1 B5:1 A5:1 G5:1 D5:1 F5:.5 E5:.5 F5:1 A5:2 D5:1 E5:1 G5:2 A5:1 E5:.5 D5:.5 E5:1 G5:1 F5:.5 E5:.5 D5:1 C5:1 D5:1 E5:1 G5:1 C6:2', cl: ['E4:4 G4:4 D4:4 C5:4 B4:4 C5:4 A4:2 G4:2 G4:4', .4] },
    B: { c: 'F G Em7 Am7 F G7 C:2 C/E:2 Dm7:2 G7:2', v: [.96, 1.08], pad: ['ens', .46], pad2: ['tb', .13], bass: ['cb', '1...5...', .6], arp: ['harp', '01234321', .34], drums: 't.......', drums2: 's.s.s.ss', hits: '0:C:.4', vn: 'A5:1.5 C6:.5 A5:1 F5:1 B5:1.5 G5:.5 D5:1 G5:1 B5:1 G5:1 E5:1.5 G5:.5 C6:2 A5:1 E5:1 F5:1 A5:1 C6:1 D6:1 B5:1 G5:1 F5:1 D5:1 E5:1 G5:1 C6:1 G5:1 F5:1 A5:1 B5:1 D6:1', hs: ['C5:4 B4:4 G4:4 C5:4 A4:4 B4:4 G4:4 A4:2 B4:2', .48] } },
  // A kitchen before breakfast.
  40: { bpm: 138, hit: .5, form: 'ABA', A: { c: 'C Dm C F F Em Dm7 G7', v: [.88, 1], bass: ['pz', '1...5...', .95], arp: ['pz', '..c...c.', .45], drums2: 's.s.s.ss', fl: 'C5:.5 E5:.5 G5:.5 E5:.5 A5:.5 G5:.5 E5:1 D5:.5 F5:.5 A5:.5 F5:.5 A5:1 D5:1 E5:.5 G5:.5 C6:.5 G5:.5 C6:.5 B5:.5 G5:1 F5:.5 E5:.5 D5:.5 E5:.5 C5:2 A5:.5 A5:.5 C6:1 C6:.5 A5:.5 G5:1 G5:.5 G5:.5 B5:1 B5:.5 G5:.5 E5:1 F5:.5 A5:.5 G5:.5 F5:.5 E5:.5 D5:.5 E5:.5 F5:.5 G5:1 D5:1 B4:1 G4:1', bn: ['C3:1 E3:.5 G3:.5 C4:1 G3:1 D3:1 F3:.5 A3:.5 D4:1 A3:1 C3:1 E3:.5 G3:.5 C4:1 G3:1 F3:1 A3:.5 C4:.5 F4:1 C4:1 F3:1 A3:.5 C4:.5 F4:1 C4:1 E3:1 G3:.5 B3:.5 E4:1 B3:1 D3:1 F3:1 A3:1 C4:1 B3:1 G3:1 D3:1 G3:1', .55] },
    B: { c: 'Am E7 F C/E Dm7 G7 C:2 A7:2 Dm7:2 G7:2', v: [.95, 1.08], pad: ['ens', .34], bass: ['pz', '1...5...', 1], arp: ['pz', '..c...c.', .4], drums2: 's.sss.ss', cl: 'A5:.5 C6:.5 A5:.5 E5:.5 C5:1 E5:1 G#5:.5 B5:.5 G#5:.5 E5:.5 B4:1 E5:1 A5:1 F5:.5 A5:.5 C6:1 A5:1 G5:.5 E5:.5 C5:.5 E5:.5 G5:2 F5:.5 A5:.5 D6:1 C6:.5 A5:.5 F5:1 G5:.5 B5:.5 D6:1 B5:.5 G5:.5 F5:1 E5:1 G5:1 C#5:1 E5:1 D5:.5 F5:.5 A5:.5 F5:.5 G5:.5 F5:.5 D5:.5 B4:.5', gl: ['-:3 E6:1 -:3 B5:1 -:3 F6:1 -:3 C6:1 -:3 D6:1 -:3 G6:1 -:2 A6:2 -:4', .4] } },
  // The Night and the Sun: the lullaby below, and what answers it from above.
  41: { bpm: 63, form: 'AB', A: { c: 'C G/B:2 Am:2 Am7 Dm7 C/G Em7 Fmaj7 C', v: [.72, .88], pad: ['ens', .42], bass: ['cb', '1.......', .45], arp: ['harp', '..0.1.2.', .32], vn: 'G4:2 E4:2 D4:2 E4:2 C4:4 D4:2 F4:2 E4:4 G4:4 A4:4 G4:4', gl: ['-:4 -:4 C6:1 B5:1 A5:1 G5:1 F5:2 D5:2 E5:4 B5:2 G5:2 C6:1 A5:1 E5:2 -:4', .5] },
    B: { c: 'F G Em7 Am7 Dm7 G7sus C C', v: [.92, 1.08], pad: ['ens', .58], pad2: ['tb', .14], bass: ['cb', '1...5...', .55], bass2: ['tu', '1-------', .3], arp: ['harp', '01234321', .34], hits: '0:W:.3 24:C:.45', vn: 'A4:1 C5:1 F5:2 G5:1 D5:1 B4:2 G4:1 B4:1 E5:2 C5:3 -:1 D5:1 F5:1 A5:1.5 G5:.5 F5:1 D5:1 C5:2 E5:1 G5:1 D5:1 E5:1 C5:4', hs: ['C4:4 D4:4 B3:4 C4:2 E4:2 F4:4 G4:4 G4:4 E4:4', .5], gl: ['-:24 G6:.5 E6:.5 D6:.5 E6:.5 C6:2 -:4', .35] } },
};

// ---------------------------------------------------------------- from a score to a list of events
const QUAL = { '': [0, 4, 7], m: [0, 3, 7], 7: [0, 4, 7, 10], maj7: [0, 4, 7, 11], m7: [0, 3, 7, 10], sus: [0, 5, 7], '7sus': [0, 5, 7, 10], add9: [0, 2, 4, 7], 6: [0, 4, 7, 9], m6: [0, 3, 7, 9], m9: [2, 3, 7, 10], m7b5: [0, 3, 6, 10], aug: [0, 4, 8] };
// Coming back, a tune has more people in it.
Object.assign(THEMES[2], { B2: { ...THEMES[2].B, v: [1.08, 1.16], drums2: 'D..S..S.D..S.SS.', tp: ['A4:1.5 F#4:.5 E4:.5 F#4:.5 D4:1 -:8 -:2 D5:.25 D5:.25 D5:.5 G5:1 -:12 E5:.5 E5:.25 E5:.25 A5:1 C#6:2 D5:1.5 A4:.5 F#4:.5 A4:.5 D5:1 -:8 -:1 A5:.5 A5:.5 C#6:2 -:8 -:2 A5:.5 A5:.25 A5:.25 A5:1 F#5:3 -:1', .62], hits: '0:C:1 16:C:.6 29.5:R:.7 32:C:.9 48:C:.6 58.4:W:.5' } });
Object.assign(THEMES[6], { A2: { ...THEMES[6].A, v: [1.02, 1.1], pad: ['ens', .4], drums: 't.x.x.', drums2: 'D.....', hs: ['D4:3 E4:3 D4:3 A4:3 B4:3 A4:3 G4:3 E4:3 F#4:3 A4:3 D5:3 A4:3 B4:3 A4:3 E4:3 F#4:3', .6], tp: ['-:21 A4:.5 A4:.5 C#5:1 E5:1 -:18 E5:.5 E5:.5 A4:2 D5:3', .55], hits: '0:C:.8 24:C:.6' } });
Object.assign(THEMES[21], { A2: { ...THEMES[21].A, v: [1.02, 1.1], pad: ['ens', .4], pad2: ['tb', .14], drums: 't...t...', drums2: 'D.......', hs: ['E4:4 F4:4 D4:4 E4:4 A4:4 G4:4 G#4:4 A4:3 -:1', .5], hits: '0:C:.6' } });

const pc = s => (SEMI[s[0]] + (s[1] === '#' ? 1 : s[1] === 'b' ? 11 : 0)) % 12;
// The upper notes lie around middle C and move as little as possible from the chord before.
function chord(name, last) {
  const [, r, q, , b] = /^([A-G][#b]?)([^/]*)(\/(.*))?$/.exec(name), root = pc(r), set = QUAL[q].map(i => (root + i) % 12), low = b ? pc(b) : root, n = set.length; let best, cost = 1e9;
  for (let i = 0; i < n; i++) for (const from of [48, 60]) {
    const up = [from + set[i]]; for (let j = 1; j < n; j++) up.push(up[j - 1] + 1 + (set[(i + j) % n] - up[j - 1] - 1 + 144) % 12);
    const c = Math.abs(up.reduce((s, v) => s + v, 0) / n - 61) * .7 + (last ? up.reduce((s, v) => s + Math.min(...last.map(l => Math.abs(l - v))), 0) : 0); if (c < cost) { cost = c; best = up; }
  }
  const fifth = 36 + low + (root + (QUAL[q].includes(7) ? 7 : QUAL[q].at(-1)) - low + 24) % 12, drop = n < 4 ? -1 : best.findIndex(v => v % 12 === (set.includes(low) ? low : set[2]));
  return { name, set, up: best, pad: best.filter((_, i) => i !== drop), 1: 36 + low, 3: 36 + low + (set[1] - low + 12) % 12, 5: fifth > 50 ? fifth - 12 : fifth, 8: 48 + low };
}
// A kettledrum is tuned to the root of the chord.
const kettle = root => 41 + (root % 12 + 7) % 12;
const gcd = (a, b) => b ? gcd(b, a % b) : a, made = {};
// Events are [beat, instrument, note, beats, loudness], sorted. Tests read this too: `chords` are [beat, chord], `lines` the melodies.
export function score(id) {
  const T = THEMES[id]; if (!T || made[id]) return made[id];
  const ev = [], chords = [], lines = [], meter = T.meter ?? 4; let len = 0;
  if (T.chords) {
    len = T.chords.length * 4; const parts = ['box', 'flute', 'strings'].filter(k => T[k]).map(k => { let at = 0; const n = tune(T[k]).map(([m, d]) => { const e = [at, m, d]; at += d; return e; }); return { k, n, len: Math.ceil(at / 4) * 4 }; });
    for (const p of parts) { len = len * p.len / gcd(len, p.len); lines.push(p); }
    // Every time around somebody else has the tune, and the middle one is the quietest.
    const once = len, hasty = T.bpm >= 125 && T.drums, turns = hasty ? 2 : 3, pass = o => Math.floor(o / once), loud = o => (hasty ? [1, 1.06] : [.9, .82, 1])[pass(o)]; len *= turns;
    const WHO = { box: [['harp', 'gl'], ['piano'], ['harp', 'fl']], flute: hasty ? [['fl'], ['fl', 'vn']] : [['fl'], ['ob'], ['fl', 'vn']], strings: hasty ? [['vn'], ['vn', 'hn']] : [['vn'], ['cl'], ['vn', 'fl']] };
    for (const p of parts) for (let o = 0; o < len; o += p.len) for (const [at, m, d] of p.n) if (m !== null) WHO[p.k][pass(o)].forEach((k, i) => ev.push([o + at, k, k === 'hn' && m > 74 ? m - 12 : k === 'gl' && m < 79 ? m + 12 : m, d, loud(o) * (i ? k === 'gl' ? .35 : .6 : 1)]));
    for (let bar = 0; bar < len / 4; bar++) {
      const c = CH[T.chords[bar % T.chords.length]], o = bar * 4; chords.push([o, { name: T.chords[bar % T.chords.length], set: c.map(v => v % 12) }]);
      if (T.pad) for (const m of c.slice(1)) ev.push([o, 'ens', m, 4, T.pad * .8 * loud(o)]);
      if (T.bass) for (let b = 0; b < 4 * T.bass; b += T.bass === 1 ? 2 : 1) ev.push([o + b / T.bass, hasty ? 'sp' : T.drums ? 'pz' : 'cb', c[0], (T.bass === 1 ? 1.9 : .8) / T.bass, (T.bass === 1 ? T.drums ? .95 : .55 : .8) * (b ? .85 : 1) * loud(o)]);
      if (T.arp) { const step = .5 / T.arp, up = [1, 2, 3, 2]; for (let b = 0, k = 0; b < 4; b += step, k++) ev.push([o + b, hasty ? 'sp' : pass(o) === 1 && T.drums ? 'pz' : 'harp', c[up[k % 4]] + (k % 8 > 3 ? 12 : 0), step, (T.arp > 1 ? .42 : .55) * [1.1, .78, .9, .74][k % 4] * loud(o)]); }
      // A kettledrum on the first beat is enough, except where one runs.
      if (T.drums) [...T.drums].forEach((d, k) => { if (d !== '-' && (hasty ? 'kt'.includes(d) : k === 0 && bar % 2 === 0 && T.pad > .5)) ev.push([o + k / 2, 't', 41 + (c[0] % 12 + 7) % 12, .5, hasty ? .7 : .4]); });
      // The last time around the brass comes in, and where one runs the big drum.
      if (T.drums && pass(o) === turns - 1) { ev.push([o, 'tu', c[0], 3.6, .5]); for (const m of c.slice(1)) ev.push([o, 'tb', m, 3.8, hasty ? .42 : .3]); if (hasty) ev.push([o, 'D', 60, 2, .7]); if (bar * 4 % once === 0) ev.push([o, 'C', 60, 3, .6]); }
    }
  } else {
    const warp = b => { const i = Math.floor(b), f = b - i, s = .5 + (T.swing ?? 0); return i + (f < .5 ? f * 2 * s : s + (f - .5) * 2 * (1 - s)); }, beat = b => b % meter === 0 ? 1 : b % 1 ? .87 : .94; let last;
    for (const name of T.form.match(/[A-Za-z]\d?/g)) {
      const S = T[name], cs = []; let at = 0; for (const q of S.c.split(/\s+/)) { const [n, d] = q.split(':'), c = chord(n, last); last = c.up; cs.push([at, c, +(d ?? meter)]); at += +(d ?? meter); }
      const total = at, [v0, v1 = v0] = [S.v ?? 1].flat(), loud = b => v0 + (v1 - v0) * b / total, put = (b, k, m, d, v) => ev.push([len + warp(b), k, m, d, v * loud(b) * (T.gain ?? 1)]), under = b => cs.findLast(c => c[0] <= b + 1e-6)[1], fresh = b => cs.some(c => Math.abs(c[0] - b) < 1e-6);
      for (const c of cs) { chords.push([len + c[0], c[1]]); for (const w of ['pad', 'pad2']) if (S[w]) for (const m of c[1].pad) put(c[0], S[w][0], m, c[2], S[w][1]); }
      for (const [key, x] of Object.entries(S)) {
        const k = key.replace(/\d$/, ''); if (k === 'c' || k === 'v' || k === 'pad') continue;
        // Single strokes: beat, which, how hard.
        if (k === 'hits') { for (const h of x.split(' ')) { const [b, d, v] = h.split(':'); put(+b, d, kettle(under(+b)[1]), 2, +(v ?? 1)); } continue; }
        if (k === 'drums') { [...x].forEach((d, i) => { if (d !== '.') for (let b = i / 2; b < total; b += x.length / 2) put(b, d, kettle(under(b)[1]), .5, (i % 2 ? .85 : 1) * (T.hit ?? 1)); }); continue; }
        if (k === 'bass' || k === 'arp') {
          const [voice, pat, v, step = .5] = x; for (let i = 0; i * step < total; i++) { const b = i * step, ch = k === 'bass' && fresh(b) && pat[i % pat.length] !== '.' ? '1' : pat[i % pat.length]; if (ch === '.' || ch === '-') continue;
            let hold = 1; while (pat[(i + hold) % pat.length] === '-' && hold < pat.length && !fresh(b + hold * step)) hold++; const c = under(b), d = hold * step;
            if (k === 'bass') put(b, voice, c[ch], d * .92, v * beat(b)); else if (ch === 'c') for (const m of c.pad) put(b, voice, m, d, v * .72 * beat(b)); else { const n = +ch, l = c.up.length; put(b, voice, c.up[n % l] + 12 * Math.floor(n / l), d, v * beat(b)); } }
          continue;
        }
        const [notes, v] = [x, 1].flat(); let b = 0; const line = { k: key, at: len, n: [], total }; for (const [m, d] of tune(notes)) { if (m !== null) { put(b, k, m, d, v * beat(b)); line.n.push([b, m, d]); } b += d; } line.len = b; lines.push(line);
      }
      len += total;
    }
  }
  return made[id] = { id, bpm: T.bpm, meter, len, ev: ev.sort((a, b) => a[0] - b[0]), chords, lines };
}

// ---------------------------------------------------------------- the recordings
// One file with single notes of an orchestra, from the libraries VSCO 2 Community Edition and VCSL by Versilian Studios, both CC0.
// band.json says where each note begins, how high it sounds, and between which places a held one may go around.
let band = null, bandOnce = null;
export function warm() {
  return bandOnce ??= (async () => {
    const at = f => new URL(f, import.meta.url), [table, bytes] = await Promise.all([fetch(at('band.json')).then(r => r.json()), fetch(at('band.mp3')).then(r => { if (!r.ok) throw new Error('band ' + r.status); return r.arrayBuffer(); })]);
    const O = globalThis.OfflineAudioContext ?? globalThis.webkitOfflineAudioContext, buf = await new Promise((done, fail) => { const p = new O(1, 1, table.rate).decodeAudioData(bytes, done, fail); p?.then?.(done, fail); });
    // Packing may have moved everything by some samples: a click at the start tells how far.
    const d = buf.getChannelData(0), n = Math.floor(.2 * buf.sampleRate); let top = 0, where = 0; for (let i = 0; i < n; i++) if (Math.abs(d[i]) > top) { top = Math.abs(d[i]); where = i; }
    return band = { buf, shift: where / buf.sampleRate - .05, notes: table.notes };
  })().catch(e => { console.warn('band', e?.message ?? e); return null; });
}

// ---------------------------------------------------------------- the orchestra
const WET = .5, MAKEUP = 1, FX = .76;
// Give it a context of your own (an OfflineAudioContext in tests) or let it open the speakers.
export function makeAudio(given) {
  const AC = window.AudioContext ?? window.webkitAudioContext; if (!given && !AC) return null;
  const ac = given ?? new AC(), gain = (v, to) => { const g = ac.createGain(); g.gain.value = v; if (to) g.connect(to); return g; };
  const filter = (type, f, q, to, db = 0) => { const b = ac.createBiquadFilter(); b.type = type; b.frequency.value = f; b.Q.value = q; b.gain.value = db; if (to) b.connect(to); return b; };
  const squeeze = (threshold, knee, ratio, attack, release, to) => { const c = ac.createDynamicsCompressor(); for (const [k, v] of Object.entries({ threshold, knee, ratio, attack, release })) c[k].value = v; c.connect(to); return c; };

  // Master: less mud, a little air, gentle glue, a limiter, and a soft ceiling just below full scale that nothing passes.
  const ceiling = ac.createWaveShaper(), curve = new Float32Array(4097); for (let i = 0; i < 4097; i++) { const x = (i / 2048 - 1) * 2, a = Math.abs(x); curve[i] = Math.sign(x) * (a < .7 ? a : .7 + .25 * Math.tanh((a - .7) / .25)); }
  ceiling.curve = curve; ceiling.connect(ac.destination);
  const limit = squeeze(-5, 3, 20, .002, .09, gain(.5, ceiling)), glue = squeeze(-23, 18, 3, .01, .24, gain(MAKEUP, limit));
  const master = filter('highpass', 32, .6, filter('peaking', 165, .5, filter('highshelf', 5200, .6, glue, .5), -2.5));

  // Music and effects each have a dry way and a way through the room, so that a volume turns down both.
  const wet = ac.createConvolver(), veil = filter('lowpass', 20000, .5), song = { dry: gain(1, master), wet: gain(1, wet) }, fx = { dry: gain(FX, master), wet: gain(FX, wet) }; veil.connect(song.dry);
  const rate = ac.sampleRate, n = Math.floor(rate * 3.4), ir = ac.createBuffer(2, n, rate);
  for (let c = 0; c < 2; c++) { // A wooden room: a few early echoes, then a tail whose treble dies first and which has no bass.
    const d = ir.getChannelData(c), wait = Math.floor(rate * .016); let l = 0, b = 0;
    for (let i = wait; i < n; i++) { const t = (i - wait) / rate, x = (Math.random() * 2 - 1) * Math.exp(-t * 1.9) * Math.min(1, t * 45) * (1 - i / n); l += (x - l) * (.12 + .6 * Math.exp(-t * 2.6)); b += (l - b) * .02; d[i] = l - b; }
    for (const [ms, v] of [[11, .5], [19, -.42], [29, .36], [41, -.28], [58, .22]]) d[Math.floor(rate * (ms + c * 3.1) / 1000)] += v * (c ? -.9 : 1);
  }
  wet.buffer = ir; wet.connect(gain(WET, master));
  const rustle = (secs, keep) => { const b = ac.createBuffer(1, Math.floor(rate * secs), rate), d = b.getChannelData(0); let l = 0; for (let i = 0; i < d.length; i++) { const x = Math.random() * 2 - 1; l += (x - l) * keep; d[i] = keep < 1 ? l * 5 : x; } const e = Math.floor(rate * .05); for (let i = 0; i < e; i++) d[d.length - e + i] = d[d.length - e + i] * (1 - i / e) + d[i] * i / e; return b; };
  const noise = rustle(3, 1), brown = rustle(5, .03);
  const wave = (...a) => ac.createPeriodicWave(new Float32Array(a.length + 1), Float32Array.from([0, ...a])), HORN = wave(1, .62, .42, .22, .12, .06, .03), CHOIR = wave(1, .5, .3, .34, .16, .05, .07, .03), REED = wave(1, .04, .5, .03, .26, .02, .13, .01, .06), HARP = wave(1, .3, .12, .06, .02);

  // ---- voices
  // The gain rests at zero before its time: a source may start a sample early, and that sample would click.
  const env = (to, t, peak, a, hold, r, send = .5) => { const g = ac.createGain(), p = g.gain; p.value = 0; p.setValueAtTime(.0001, t); p.linearRampToValueAtTime(peak, t + a); p.setValueAtTime(peak, t + a + hold); p.exponentialRampToValueAtTime(.0001, t + a + hold + r); g.connect(to.dry); if (send) g.connect(gain(send, to.wet)); return g; };
  let live = [], bend = 0;
  const osc = (type, f, t, len, g, detune = 0) => { const o = ac.createOscillator(); if (typeof type === 'string') o.type = type; else o.setPeriodicWave(type); o.frequency.setValueAtTime(f, t); o.detune.value = detune + bend; o.connect(g); o.start(t); o.stop(t + len); live.push([o, detune, t + len]); return o; };
  const hiss = (to, t, len, type, f, q, peak, send = .3, a = .004) => { const s = ac.createBufferSource(); s.buffer = noise; const b = filter(type, f, q, env(to, t, peak, a, 0, len, send)); s.connect(b); s.start(t, Math.random() * 2); s.stop(t + a + len + .05); return b; };
  const sway = (o, f, t, d, depth = .007, rate = 5.2) => { const l = ac.createOscillator(), a = gain(0); a.gain.setValueAtTime(0, t); a.gain.linearRampToValueAtTime(f * depth, t + .45); l.frequency.value = rate; l.connect(a).connect(o.frequency); l.start(t + .12); l.stop(t + d + .4); };
  const drop = (to, t, f, g, len, peak, send, secs = len * .5, a = .003) => osc('sine', f, t, len + .06, env(to, t, peak, a, 0, len, send)).frequency.exponentialRampToValueAtTime(g, t + secs);
  // play[instrument](to, hertz, when, seconds, loudness)
  const play = {
    box: (to, f, t, d, v) => { osc('sine', f, t, 1.8, env(to, t, .16 * v, .004, 0, 1.7, .8)); osc('sine', f * 3, t, .7, env(to, t, .035 * v, .003, 0, .5, .4)); osc('sine', f * 5.4, t, .3, env(to, t, .014 * v, .002, 0, .2, .2)); },
    flute: (to, f, t, d, v) => { sway(osc('sine', f, t, d + .4, env(to, t, .13 * v, .07, Math.max(0, d - .16), .22, .7)), f, t, d); osc('triangle', f, t, d + .4, env(to, t, .035 * v, .05, Math.max(0, d - .16), .2, .3)); },
    strings: (to, f, t, d, v) => { const q = filter('lowpass', 2300, 1, env(to, t, .065 * v, .09, Math.max(0, d - .12), .3, .8)); for (const c of [-7, 6, 0]) osc('sawtooth', c ? f : f / 2, t, d + .5, q, c); },
    pad: (to, f, t, d, v) => { const q = filter('lowpass', 950, 1, env(to, t, .034 * v, d * .3, d * .4, d * .5, .6)); osc('sawtooth', f, t, d * 1.25, q, -6); osc('sawtooth', f, t, d * 1.25, q, 7); },
    pluck: (to, f, t, d, v) => { osc('triangle', f, t, .7, env(to, t, .075 * v, .004, 0, .55, .5)); osc('sine', f * 2, t, .3, env(to, t, .02 * v, .003, 0, .2, .2)); },
    bass: (to, f, t, d, v) => { osc('triangle', f, t, d + .1, env(to, t, .138 * v, .012, d * .5, d * .4, .05)); osc('sine', f, t, d + .1, env(to, t, .104 * v, .012, d * .5, d * .4, 0)); },
    // Since part three.
    pizz: (to, f, t, d, v) => { const low = f < 160, r = low ? .95 : .6, q = filter('lowpass', 2600, .7, env(to, t, .115 * v, .007, 0, r, .5)); q.frequency.setValueAtTime(Math.min(3000, f * 5), t); q.frequency.exponentialRampToValueAtTime(f * 1.5, t + .2); osc('triangle', f, t, r + .05, q); osc('sawtooth', f, t, .26, gain(.5, q), 4); },
    kal: (to, f, t, d, v) => { osc(HARP, f, t, 1.5, env(to, t, .15 * v, .004, 0, 1.3, .7)); osc('sine', f * 5.8, t, .12, env(to, t, .022 * v, .002, 0, .09, .3)); },
    cel: (to, f, t, d, v) => { osc('sine', f, t, 1.3, env(to, t, .12 * v, .004, 0, 1.15, .8)); osc('sine', f * 4, t, .5, env(to, t, .02 * v, .003, 0, .4, .5)); },
    glass: (to, f, t, d, v) => { const r = Math.max(1.4, d * 1.1); osc('sine', f, t, r + .2, env(to, t, .11 * v, .06, 0, r, 1)); osc('sine', f * 2.76, t, r * .6, env(to, t, .012 * v, .03, 0, r * .5, .8)); },
    horn: (to, f, t, d, v) => { const q = filter('lowpass', 500, .7, env(to, t, .15 * v, .07, Math.max(0, d - .2), .26, .6)); q.frequency.setValueAtTime(f * 1.3, t); q.frequency.linearRampToValueAtTime(Math.min(2400, f * 3.6), t + .13); q.frequency.setTargetAtTime(f * 2.4, t + .16, .3); const o = osc(HORN, f, t, d + .4, q); if (d > .9) sway(o, f, t, d, .004, 4.6); },
    brass: (to, f, t, d, v) => { const q = filter('lowpass', 900, .8, env(to, t, .075 * v, .028, Math.max(0, d - .1), .18, .55)); q.frequency.setValueAtTime(f * 1.5, t); q.frequency.linearRampToValueAtTime(Math.min(5200, f * 7), t + .06); q.frequency.setTargetAtTime(f * 4, t + .08, .2); osc('sawtooth', f, t, d + .3, q, -5); osc('sawtooth', f, t, d + .3, q, 6); osc(HORN, f / 2, t, d + .3, q); },
    choir: (to, f, t, d, v) => { const g = env(to, t, .048 * v, Math.min(1, d * .3), d * .4, d * .55, .8); osc(CHOIR, f, t, d * 1.3, g, -4); osc(CHOIR, f, t, d * 1.3, gain(.5, g), 9); },
    reed: (to, f, t, d, v) => { const o = osc(REED, f, t, d + .3, filter('lowpass', 1900, .6, env(to, t, .14 * v, .03, Math.max(0, d - .1), .12, .45))); if (d > .9) sway(o, f, t, d, .005); },
    stac: (to, f, t, d, v) => osc('sawtooth', f, t, .22, filter('lowpass', 1900, 1, env(to, t, .1 * v, .006, .03, .15, .35))),
    // Drums.
    k: (to, f, t, d, v = 1) => drop(to, t, 130, 42, .24, .3 * v, .05, .13), s: (to, f, t, d, v = 1) => { hiss(to, t, .13, 'bandpass', 1900, .8, .13 * v); osc('triangle', 190, t, .1, env(to, t, .09 * v, .003, 0, .08, .1)); },
    h: (to, f, t, d, v = 1) => hiss(to, t, .04, 'highpass', 7500, .5, .035 * v, .05), t: (to, f, t, d, v = 1) => drop(to, t, 150, 70, .42, .25 * v, .4, .3),
    b: (to, f, t, d, v = 1) => { drop(to, t, 105, 46, .5, .36 * v, .35, .2); hiss(to, t, .09, 'lowpass', 900, .5, .16 * v, .4); }, x: (to, f, t, d, v = 1) => hiss(to, t, .05, 'highpass', 5200, .4, .035 * v, .1, .014),
    f: (to, f, t, d, v = 1) => hiss(to, t, .045, 'bandpass', 2100, 2.2, .1 * v, .5), w: (to, f, t, d, v = 1) => drop(to, t, 980, 760, .06, .09 * v, .3),
    q: (to, f, t, d, v = 1) => drop(to, t, 1900, 1500, .03, .05 * v, .35), p: (to, f, t, d, v = 1) => drop(to, t, 1300, 1050, .035, .055 * v, .35),
  };
  // ---- the same with recordings. A little early or late, a little louder or softer: people play like that.
  const near = (name, m) => band.notes[name].reduce((a, b) => Math.abs((b[0] ?? m) - m) < Math.abs((a[0] ?? m) - m) ? b : a);
  // o: a attack, r release, send room, low the treble it keeps, off cents, late seconds into the held part, ring whether it sounds on after the note
  function say(to, name, f, t, d, v, o = {}) {
    const m = 69 + 12 * Math.log2(f / 440), c = near(name, m), rate = c[0] === null ? 1 : 2 ** ((m - c[0]) / 12), s = ac.createBufferSource(), cents = (o.off ?? 0) + (Math.random() - .5) * 5, at = c[1] + band.shift; s.buffer = band.buf;
    t += (o.tight ? .004 : .014) * Math.random(); v *= .92 + .14 * Math.random(); let end, g;
    if (c.length > 3) {
      // Held notes swell a little and ebb away again.
      const a = Math.min(o.a ?? .05, d * .5), r = o.r ?? .22; g = ac.createGain(); const p = g.gain; p.value = 0; p.setValueAtTime(.0001, t); p.linearRampToValueAtTime(v * .84, t + a); if (d > .8) { p.linearRampToValueAtTime(v, t + a + (d - a) * .45); p.linearRampToValueAtTime(v * .74, t + d); } else p.setValueAtTime(v * .84, t + Math.max(a, d)); p.exponentialRampToValueAtTime(.0001, t + Math.max(a, d) + r); end = t + Math.max(a, d) + r + .03;
      s.loop = true; s.loopStart = c[3] + band.shift; s.loopEnd = c[4] + band.shift; g.connect(to.dry); if (o.send) g.connect(gain(o.send, to.wet));
    } else { const all = c[2] / rate, l = o.ring ? all : Math.min(all, Math.max(d, .12) + (o.r ?? .3)); g = env(to, t, v, .002, Math.max(.01, l * .55), l * .42, o.send ?? .5); end = t + l; }
    s.playbackRate.value = rate; let q = g; if (o.low) q = filter('lowpass', o.low, .5, g); s.connect(q);
    if (s.detune) { s.detune.value = cents + bend; live.push([s, cents, end]); } else s.playbackRate.value = rate * 2 ** (cents / 1200);
    s.start(t, at + (o.late ?? 0)); s.stop(end); return s;
  }
  const real = {
    harp: (to, f, t, d, v) => say(to, 'harp', f, t, d, .52 * v, { ring: 1, send: .7 }), piano: (to, f, t, d, v) => say(to, 'piano', f, t, d * 1.15, .72 * v, { r: .5, send: .55, low: 5200 }), gl: (to, f, t, d, v) => say(to, 'glock', f, t, d, .42 * v, { ring: 1, send: .9 }),
    pz: (to, f, t, d, v) => say(to, f > 185 ? 'pizz' : 'pizzlow', f, t, d, (f > 185 ? .4 : .46) * v, { ring: 1, send: .5 }), sp: (to, f, t, d, v) => say(to, f > 185 ? 'spic' : 'spiclow', f, t, d, (f > 185 ? .34 : .44) * v, { ring: 1, send: .4, tight: 1 }),
    fl: (to, f, t, d, v) => say(to, 'flute', f, t, d, .95 * v, { a: .06, r: .2, send: .75 }), ob: (to, f, t, d, v) => say(to, 'oboe', f, t, d, .78 * v, { a: .05, r: .18, send: .7 }), cl: (to, f, t, d, v) => say(to, 'clarinet', f, t, d, .95 * v, { a: .05, r: .18, send: .65 }), bn: (to, f, t, d, v) => say(to, 'bassoon', f, t, d, .7 * v, { a: .04, r: .16, send: .55 }),
    oc: (to, f, t, d, v) => say(to, 'ocarina', f, t, d, .85 * v, { a: .05, r: .2, send: .9 }), rec: (to, f, t, d, v) => say(to, 'recorder', f, t, d, .7 * v, { a: .05, r: .2, send: .8 }), hn: (to, f, t, d, v) => say(to, 'horn', f, t, d, 1.05 * v, { a: .07, r: .3, send: .8 }),
    // A section is two groups, one to each side, who don't quite agree.
    vn: (to, f, t, d, v) => { const n = f < 190 ? 'violas' : 'violins'; say(to, n, f, t, d, .58 * v, { a: .1, r: .38, send: .7, off: -4 }); say(to, n, f, t + .012, d, .46 * v, { a: .13, r: .42, send: .7, off: 5, late: .16 }); },
    vc: (to, f, t, d, v) => { say(to, 'celli', f, t, d, .62 * v, { a: .09, r: .35, send: .6, off: -3 }); say(to, 'celli', f, t + .01, d, .4 * v, { a: .12, r: .4, send: .6, off: 5, late: .14 }); },
    cb: (to, f, t, d, v) => { say(to, 'bass', f, t, d, .8 * v, { a: .12, r: .4, send: .35 }); if (f > 60) say(to, 'celli', f, t, d, .3 * v, { a: .14, r: .4, send: .4, low: 1400 }); },
    ens: (to, f, t, d, v) => { const n = f < 140 ? 'celli' : f < 260 ? 'violas' : 'violins', o = { a: Math.min(.7, d * .3), r: Math.min(1.1, .3 + d * .2), send: .8, low: 2600 }; say(to, n, f, t, d * .96, .28 * v, { ...o, off: -5 }); say(to, n, f, t + .02, d * .96, .21 * v, { ...o, off: 6, late: .2 }); },
    // Brass: short notes are recordings of short notes. A section of horns stands to both sides.
    tp: (to, f, t, d, v) => d < .3 ? say(to, 'trumpets', f, t, d, .5 * v, { r: .2, send: .6, tight: 1 }) : say(to, 'trumpet', f, t, d, .6 * v, { a: .03, r: .2, send: .7 }),
    tb: (to, f, t, d, v) => d < .3 ? say(to, 'trombones', f, t, d, .5 * v, { r: .2, send: .5, tight: 1 }) : say(to, 'trombone', f, t, d, .62 * v, { a: .05, r: .26, send: .6 }), tu: (to, f, t, d, v) => { say(to, 'tuba', f, t, d, .62 * v, { a: .05, r: .24, send: .4 }); say(to, 'bass', f, t, d, .42 * v, { a: .05, r: .3, send: .3 }); },
    hs: (to, f, t, d, v) => { if (d < .3) say(to, 'horns', f, t, d, .62 * v, { r: .25, send: .8, tight: 1 }); else { say(to, 'horn', f, t, d, .82 * v, { a: .05, r: .3, send: .8, off: -5 }); say(to, 'horn', f, t + .015, d, .6 * v, { a: .07, r: .3, send: .9, off: 6, late: .2 }); } },
    tr: (to, f, t, d, v) => say(to, 'roll', f, t, d, .7 * v, { a: Math.min(1.2, d * .7), r: .5, send: .6 }), D: (to, f, t, d, v = 1) => say(to, 'drum', 1, t, 2, .62 * v, { ring: 1, send: .6, tight: 1 }), S: (to, f, t, d, v = 1) => say(to, 'snare', 1, t, d, .42 * v, { ring: 1, send: .5, tight: 1 }), R: (to, f, t, d, v = 1) => say(to, 'snareroll', 1, t, 2, .4 * v, { ring: 1, send: .5 }), C: (to, f, t, d, v = 1) => say(to, 'crash', 1, t, 3, .5 * v, { ring: 1, send: .7 }), W: (to, f, t, d, v = 1) => say(to, 'swell', 1, t, 3, .55 * v, { ring: 1, send: .7 }),
    tm: (to, f, t, d, v) => say(to, 'timpani', f, t, d, .62 * v, { ring: 1, send: .6 }), tri: (to, f, t, d, v) => say(to, 'triangle', f, t, d, .5 * v, { ring: 1, send: .8 }), cy: (to, f, t, d, v) => say(to, 'cymbal', f, t, d, .6 * v, { ring: 1, send: .7 }), sh: (to, f, t, d, v = 1) => say(to, 'shaker', f, t, d, .7 * v, { ring: 1, send: .3, tight: 1 }),
  };
  // Who plays what was written for the synthesizer. Of its drums only what an orchestra has stays.
  const kettle = (hz, k) => (to, f, t, d, v = 1) => real.tm(to, f > 70 && f < 190 ? f : hz, t, d, k * v);
  Object.assign(real, { box: (to, f, t, d, v) => { real.harp(to, f, t, d, v); if (f > 700) real.gl(to, f, t, d, .3 * v); }, flute: real.fl, strings: real.vn, pad: real.ens, choir: (to, f, t, d, v) => real.ens(to, f, t, d, 1.2 * v), pluck: (to, f, t, d, v) => real.harp(to, f, t, d, .7 * v), bass: (to, f, t, d, v) => d > 1.2 ? real.cb(to, f, t, d, .7 * v) : real.pz(to, f, t, d, v), pizz: real.pz, kal: (to, f, t, d, v) => real.harp(to, f, t, d, .9 * v), cel: (to, f, t, d, v) => { real.gl(to, f, t, d, .8 * v); real.harp(to, f, t, d, .5 * v); }, glass: (to, f, t, d, v) => { real.gl(to, f, t, d, .55 * v); real.fl(to, f, t, d, .3 * v); }, horn: real.hn, brass: (to, f, t, d, v) => { real.hs(to, f, t, d, .9 * v); real.tb(to, f / 2, t, d, .55 * v); }, reed: (to, f, t, d, v) => (f > 560 ? real.ob : real.cl)(to, f, t, d, v), stac: real.sp,
    k: kettle(87, .3), t: kettle(110, .62), b: (to, f, t, d, v = 1) => { real.tm(to, f > 70 && f < 190 ? f : 73, t, d, .7 * v); real.D(to, f, t, d, .8 * v); }, s: (to, f, t, d, v = 1) => real.sh(to, 1, t, d, v), h: (to, f, t, d, v = 1) => real.sh(to, 1, t, d, .55 * v), x: (to, f, t, d, v = 1) => real.sh(to, 1, t, d, .55 * v), f: (to, f, t, d, v = 1) => real.pz(to, 392, t, .1, .4 * v), w: (to, f, t, d, v = 1) => real.pz(to, 784, t, .1, .4 * v), q: (to, f, t, d, v = 1) => real.pz(to, 988, t, .1, .3 * v), p: (to, f, t, d, v = 1) => real.pz(to, 740, t, .1, .3 * v) });
  const STAND = { harp: 'pluck', piano: 'box', gl: 'cel', pz: 'pizz', sp: 'stac', fl: 'flute', ob: 'reed', cl: 'reed', bn: 'reed', oc: 'flute', rec: 'flute', hn: 'horn', hs: 'horn', tp: 'horn', tb: 'horn', tu: 'bass', tr: 't', D: 'k', S: 's', R: 's', C: 'h', W: 'h', vn: 'strings', vc: 'strings', cb: 'bass', ens: 'pad', tm: 't', tri: 'h', cy: 'h', sh: 'h' };
  const plays = k => band ? real[k] : play[k] ?? play[STAND[k]];
  // Until the recordings are there, there is no music rather than another one.
  let waits = true; const ready = warm().then(() => { waits = false; });
  const SIDE = { tp: .2, tb: .3, tu: .16, hs: -.26, S: .1, R: .1, C: .06, harp: .3, piano: -.08, gl: .34, pz: -.2, sp: .16, fl: -.12, ob: .1, cl: -.24, bn: .2, oc: 0, rec: -.1, hn: -.34, vc: .3, cb: .24, tm: -.1, tri: .4, sh: .36, box: .14, flute: -.12, strings: -.18, horn: .22, brass: .14, reed: -.22, cel: .32, kal: -.1, glass: .34, pizz: -.24, pluck: .24, stac: .26, h: .3, x: .34, f: -.34, w: .28, q: -.42, p: .42 }, WIDE = { pad: 1, choir: 1, strings: 1, brass: 1, ens: 1, vn: 1 };

  // ---- music
  let now = null;
  // Every instrument has its place from left to right; the soft ones pass two slowly moving delays, which makes them wide.
  function strip(me, k) {
    if (me.strips[k]) return me.strips[k]; const to = { dry: me.dry, wet: me.wet };
    if (WIDE[k] || SIDE[k]) { const p = ac.createStereoPanner(); p.pan.value = SIDE[k] ?? 0; p.connect(me.dry); to.dry = p; }
    if (WIDE[k]) for (const s of [-1, 1]) { const d = ac.createDelay(.05), p = ac.createStereoPanner(), l = ac.createOscillator(); d.delayTime.value = .013 + .004 * s; l.frequency.value = .31 + .08 * s; l.connect(gain(.0016, d.delayTime)); l.start(); me.stop.push(l); p.pan.value = .85 * s; if (!me.wide[k]) { me.wide[k] = gain(.42); } me.wide[k].connect(d).connect(p).connect(me.dry); }
    if (WIDE[k]) { const both = gain(1, to.dry); both.connect(me.wide[k]); to.dry = both; }
    return me.strips[k] = to;
  }
  function theme(id) {
    if (now ? now.id === id : !THEMES[id]) return; const t = ac.currentTime;
    if (now) { const o = now, tc = id === 3 || id === 0 ? .25 : .7; for (const g of [o.dry, o.wet]) { g.gain.cancelScheduledValues(t); g.gain.setTargetAtTime(0, t, tc); } setTimeout(() => { o.dry.disconnect(); o.wet.disconnect(); o.stop.forEach(l => l.stop()); }, 5000); now = null; }
    const S = score(id); if (!S) return;
    const me = { id, S, dry: gain(0, veil), wet: gain(0, song.wet), beat: 60 / S.bpm, start: t + .15, i: 0, loop: 0, strips: {}, wide: {}, stop: [] };
    // Beat one falls .15 s after the call, already at full strength.
    for (const g of [me.dry, me.wet]) { g.gain.setValueAtTime(.35, t); g.gain.linearRampToValueAtTime(1, t + .8); }
    now = me; tick();
  }
  function tick() {
    const t = ac.currentTime, until = t + .6; if (live.length > 90) live = live.filter(l => l[2] > t);
    if (now && waits) now.start = t + .15;
    else if (now) { const { S, beat, start } = now; for (;;) { const [b, k, m, d, v] = S.ev[now.i], at = start + (now.loop * S.len + b) * beat; if (at > until) break; const late = Math.max(0, t - at), rest = d * beat - late; if (late < .1 || rest > .8) plays(k)(strip(now, k), hz(m), Math.max(at, t), late < .1 ? d * beat : rest, v); if (++now.i === S.ev.length) { now.i = 0; now.loop++; } } }
    if (bed) for (const e of bed.some) while (e.next < until) { if (e.next > t - .1) e.play(bed.to, Math.max(e.next, t)); e.next = Math.max(e.next, t) + e.gap * (.45 + Math.random() * 1.1); }
  }

  // ---- ambience: looping noise, breathing slowly, and now and then something small
  let bed = null; const R = (a, b) => a + Math.random() * (b - a), any = a => a[Math.floor(Math.random() * a.length)];
  // around(to, p): the same place, a little to the left or right.
  const around = (to, p, far = 1) => { const s = ac.createStereoPanner(); s.pan.value = p; s.connect(gain(1 - far * .3, to.dry)); return { dry: s, wet: to.wet }; };
  const chirp = (to, t, f, v, n = Math.ceil(R(1, 4)), up = R(.75, 1.5)) => { const at = around(to, R(-.8, .8)); for (let i = 0; i < n; i++) { const q = t + i * R(.09, .14), len = R(.05, .09); drop(at, q, f * R(.94, 1.06), f * up, len, v * R(.6, 1), .9, len, .012); } };
  const drip = (to, t, v, f = R(700, 1500)) => { const at = around(to, R(-.7, .7)); drop(at, t, f, f * 1.9, .07, v, 1, .05, .002); hiss(at, t, .02, 'highpass', 4000, .5, v * .25, .8); };
  const crick = (to, t, f, v, p) => { const at = around(to, p); for (let i = 0; i < 3; i++) osc('sine', f, t + i * .042, .04, env(at, t + i * .042, v, .008, .008, .02, .35)); };
  // v is the bed's level. steady: [source, filter, hertz, q, level, breath rate, breath depth 0-1]; some: [mean gap in s, what happens].
  const BEDS = {
    1: { v: .8, steady: [[brown, 'bandpass', 420, .5, .1, .11, .6], [noise, 'bandpass', 2600, .5, .006, .17, .7]], some: [[3.4, (o, t) => chirp(o, t, R(2300, 3600), .02)], [11, (o, t) => chirp(o, t, 1700, .016, 2, .8)]] },
    2: { v: 1.15, steady: [[brown, 'lowpass', 300, .5, .045, .07, .5], [noise, 'bandpass', 4600, 9, .007, 8.6, .8]], some: [[.95, (o, t) => crick(o, t, 4150, .011, -.55)], [1.35, (o, t) => crick(o, t, 3780, .009, .6)], [13, (o, t) => { for (const i of [0, .55]) drop(around(o, .5), t + i, 430, 390, .32, .02, 1, .3, .06); }]] },
    3: { v: .62, steady: [[noise, 'highpass', 2400, .4, .017, .09, .3], [brown, 'bandpass', 520, .4, .09, .13, .3], [noise, 'bandpass', 1100, .5, .012, .21, .4]], some: [[.32, (o, t) => drip(o, t, R(.006, .02))], [26, (o, t) => hiss(o, t, 3.2, 'lowpass', 160, .5, .16, .9, .6)]] },
    4: { v: .8, steady: [[brown, 'bandpass', 380, .7, .12, .23, .85], [noise, 'bandpass', 1500, .8, .009, .31, .9]], some: [[2.1, (o, t) => { const b = hiss(around(o, R(-.7, .7)), t, .5, 'bandpass', 500, 1.6, .035, .5, .16); b.frequency.linearRampToValueAtTime(R(900, 1500), t + .3); }], [4.5, (o, t) => drip(o, t, .018, R(420, 800))]] },
    5: { v: .33, steady: [[brown, 'lowpass', 95, .8, .42, .13, .5], [brown, 'bandpass', 240, .5, .08, .29, .6]], some: [[.4, (o, t) => hiss(around(o, R(-.8, .8)), t, R(.012, .04), 'bandpass', R(1400, 4200), 1.5, R(.008, .035), .3, .001)], [7, (o, t) => drop(o, t, 64, 38, 1.6, .16, .4, 1.4, .3)]] },
    6: { v: .7, steady: [[brown, 'bandpass', 170, .6, .13, .06, .5], [noise, 'bandpass', 900, .6, .0035, .1, .6]], some: [[1.6, (o, t) => drip(o, t, R(.012, .04))], [5, (o, t) => { const f = R(800, 1300); drip(o, t, .03, f); drip(o, t + .17, .014, f * 1.12); }]] },
    7: { v: 1, steady: [[brown, 'bandpass', 500, .5, .055, .1, .5], [noise, 'bandpass', 3200, .5, .0045, .13, .6]], some: [[1.2, (o, t) => chirp(o, t, R(2500, 4300), .021)], [2.8, (o, t) => chirp(o, t, R(1900, 2500), .02, 5, 1.2)], [7, (o, t) => { const a = around(o, -.5); [2093, 2637, 2349].forEach((f, i) => drop(a, t + i * .17, f, f * 1.03, .13, .016, 1, .12, .02)); }]] },
    8: { v: .36, steady: [[brown, 'lowpass', 210, 1.4, .24, .12, .5], [brown, 'bandpass', 620, 2, .05, .19, .8]], some: [[2.6, (o, t) => { const a = around(o, R(-.7, .7)), n = Math.ceil(R(2, 6)), f = R(260, 460); for (let i = 0; i < n; i++) drop(a, t + i * R(.06, .1), f * (1 + i * .13), f * (1.9 + i * .2), .08, .03 * (1 - i * .1), .7, .07, .008); }], [12, (o, t) => drop(o, t, 190, 128, 2.2, .035, 1, 2, .5)]] },
    9: { v: .66, steady: [[noise, 'bandpass', 620, 5, .03, .11, .85], [noise, 'bandpass', 980, 7, .016, .17, .95], [brown, 'bandpass', 260, .5, .13, .07, .6]], some: [[6, (o, t) => { const b = hiss(around(o, R(-.6, .6)), t, 1.9, 'bandpass', 700, 6, .05, .7, .9); b.frequency.linearRampToValueAtTime(R(950, 1400), t + 1); b.frequency.linearRampToValueAtTime(600, t + 2.6); }]] },
    10: { v: 1.35, steady: [[noise, 'bandpass', 5200, 3, .004, .13, .9], [brown, 'bandpass', 330, 1.5, .06, .05, .7]], some: [[1.5, (o, t) => play.glass(around(o, R(-.9, .9)), hz(any([81, 83, 84, 86, 88, 91, 95])), t, 2, R(.05, .13))], [9, (o, t) => [88, 91, 95, 98].forEach((m, i) => play.glass(around(o, -.6 + i * .4), hz(m), t + i * .16, 1.6, .07))]] },
  };
  function ambience(id) {
    if ((bed?.id ?? 0) === id) return; const t = ac.currentTime;
    if (bed) { const o = bed; for (const g of [o.to.dry, o.to.wet]) { g.gain.cancelScheduledValues(t); g.gain.setTargetAtTime(0, t, .8); } for (const s of o.run) s.stop(t + 5); setTimeout(() => { o.to.dry.disconnect(); o.to.wet.disconnect(); }, 5200); bed = null; }
    const B = BEDS[id]; if (!B) return;
    const to = { dry: gain(0, fx.dry), wet: gain(0, fx.wet) }, run = []; for (const g of [to.dry, to.wet]) g.gain.setTargetAtTime(B.v, t, .8);
    B.steady.forEach(([source, type, f, q, v, rate, depth], i) => { for (const side of [-1, 1]) { // Two readers of the same noise far apart in time: left and right differ.
      const s = ac.createBufferSource(), p = ac.createStereoPanner(), g = gain(v * (1 - depth / 2), p), l = ac.createOscillator(); s.buffer = source; s.loop = true; s.playbackRate.value = 1 + .03 * side + .013 * i; p.pan.value = .8 * side; p.connect(to.dry);
      l.frequency.value = rate * (1 + .11 * side); l.connect(gain(v * depth / 2, g.gain)); s.connect(filter(type, f, q, g)); s.start(t, side > 0 ? 1.3 : .2); l.start(t); run.push(s, l); } });
    bed = { id, to, run, some: B.some.map(([gap, play]) => ({ gap, play, next: t + .4 + gap * Math.random() })) };
  }

  // ---- sounds
  const blow = (to, t, len, buf = noise) => { const s = ac.createBufferSource(); s.buffer = buf; s.connect(to); s.start(t, Math.random() * 2); s.stop(t + len); };
  const flutter = (to, t, len, f, depth) => { const m = gain(1 - depth / 2, to), l = ac.createOscillator(); l.frequency.value = f; l.connect(gain(depth / 2, m.gain)); l.start(t); l.stop(t + len); return m; };
  const line = (p, t, ...pts) => { for (const [d, v] of pts) p.exponentialRampToValueAtTime(v, t + d); };
  const far = { dry: gain(.3, fx.dry), wet: gain(1.5, fx.wet) };
  // The eight robots' notes, do to high do, in the order of their sounds.
  const SUNG = { 20: 60, 21: 62, 22: 64, 60: 65, 23: 67, 24: 69, 61: 71, 62: 72 };
  function sound(id) {
    const t = ac.currentTime + .005, f = fx, seq = (k, list, gap, v = 1, at = 0) => list.forEach((m, i) => plays(k)(f, hz(m), t + at + i * gap, gap * 1.4, v));
    const slide = (type, a, b, len, v, send = .3) => osc(type, a, t, len + .05, env(f, t, v, .006, 0, len, send)).frequency.exponentialRampToValueAtTime(b, t + len);
    if (SUNG[id]) { play.box(f, hz(SUNG[id] + 12), t, 1, 2); play.box(f, hz(SUNG[id]), t, 1, 1); return; }
    switch (id) {
      case 1: hiss(f, t, .16, 'bandpass', 620, .8, .07, .2, .02); plays('pz')(f, hz(any([67, 69, 72, 74])), t, .1, .55); break;
      case 2: slide('sine', 160, 70, .12, .22, .1); hiss(f, t, .08, 'lowpass', 900, .5, .08); break;
      case 3: hiss(f, t, .045, 'bandpass', 700 + Math.random() * 500, 1.2, .035, .03); break;
      case 4: seq('box', [84 + Math.floor(Math.random() * 3) * 2, 91], .05, .7); break;
      case 5: hiss(f, t, .5, 'bandpass', 900, .7, .1); seq('box', [72, 76, 79, 84], .08, 1); break;
      case 6: seq('harp', [60, 67, 72, 79, 84], .035, .8); drop(f, t, 150, 90, .14, .14, .2); break;
      case 7: seq('sp', [57, 51], .07, 1.3); drop(f, t, 170, 60, .2, .2, .3); hiss(f, t, .2, 'lowpass', 1400, .6, .14); break;
      case 8: plays('harp')(f, hz(any([79, 81, 84])), t, .1, .28); break;
      case 9: seq('box', [72, 76, 79, 84, 88], .1, 1.2); seq('strings', [60, 64, 67], .02, 1); break;
      case 10: { const o = osc('sawtooth', 48, t, 2.4, filter('lowpass', 180, 1, env(f, t, .5, .4, .5, 1.3, .8))); o.frequency.linearRampToValueAtTime(34, t + 2.2); hiss(f, t, 1.8, 'lowpass', 260, .6, .3); break; }
      case 11: seq('strings', [60, 64, 67, 72], .14, 1.5); seq('box', [79, 76, 74, 76, 72, 84], .16, 1.4); plays('t')(f, 0, t); break;
      case 12: seq('box', [84, 88, 91, 96], .09, .9); break;
      case 13: hiss(f, t, .9, 'bandpass', 500, 1.4, .2, .8).frequency.exponentialRampToValueAtTime(3800, t + .8); break;
      case 14: plays('t')(f, 0, t); hiss(f, t, 1.2, 'lowpass', 700, .5, .4, .9); break;
      case 15: hiss(f, t, .55, 'bandpass', 400, .9, .24, .8).frequency.exponentialRampToValueAtTime(2600, t + .4); seq('box', [79, 84], .03, 1); break;
      case 16: hiss(f, t, .35, 'bandpass', 700, .8, .1).frequency.exponentialRampToValueAtTime(1800, t + .3); break;
      case 17: seq('box', [79, 84, 88], .05, 1.2); break;
      case 18: seq('flute', [76, 79, 84], .09, 1.2); break;
      case 19: seq('strings', [63, 60, 56], .16, 1.4); break;
      case 25: plays('pz')(f, hz(84), t, .1, .6); hiss(f, t, .02, 'bandpass', 2600, 1.4, .06, .2); break;
      case 26: hiss(f, t, .5, 'bandpass', 2400, .9, .16, .8).frequency.exponentialRampToValueAtTime(300, t + .45); seq('box', [96, 91], .06, .6); break;
      case 27: seq('box', [79, 83, 86, 91, 95], .08, 1.2); break;
      case 28: slide('sine', 500, 110, .5, .14, .7); break;
      case 29: seq('flute', [84, 86, 84], .07, .7); break;
      // Part three. 30: the Night yawns. 31, 32: the mountain snores in and out.
      case 30: { const mouth = filter('lowpass', 380, 1.4, env(f, t, .17, .85, .45, 1.7, .9)); line(mouth.frequency, t, [.9, 1250], [1.5, 900], [3, 210]); for (const [w, c] of [['sawtooth', -6], [CHOIR, 7]]) line(osc(w, 112, t, 3.1, mouth, c).frequency, t, [.85, 176], [1.35, 164], [3, 56]); line(hiss(f, t, 1.9, 'bandpass', 600, .8, .075, .9, .8).frequency, t, [.9, 1500], [2.7, 320]); break; }
      case 31: { const m = flutter(env(f, t, .6, .82, .06, .56, .5), t, 1.48, 22, .85), b = filter('bandpass', 340, 1.5, m); line(b.frequency, t, [1.1, 720]); blow(b, t, 1.46); line(osc('sawtooth', 58, t, 1.46, filter('lowpass', 420, 1, gain(.4, m))).frequency, t, [1.2, 78]); break; }
      case 32: { const m = flutter(env(f, t, .3, .12, .45, 1, .5), t, 1.6, 13, .75); blow(filter('lowpass', 260, 1, m), t, 1.6, brown); osc('sawtooth', 52, t, 1.6, filter('lowpass', 240, 1, gain(.6, m))).frequency.linearRampToValueAtTime(40, t + 1.5); const w = osc('sine', 1180, t + .1, 1.5, env(f, t + .1, .055, .2, .35, .85, .8)); line(w.frequency, t, [.5, 1480], [1.55, 690]); hiss(f, t, 1.2, 'bandpass', 1500, 2, .05, .5, .2); break; }
      case 33: { const p = R(300, 430), len = R(.42, .7), m = flutter(env(f, t, .34, .05, len * .5, len * .5, .4), t, len + .2, R(8.5, 12), .6); for (const [q, v] of [[R(650, 850), 1], [R(1700, 2100), .7]]) { const o = osc('sawtooth', p * .9, t, len + .1, filter('bandpass', q, 3, gain(v, m))); line(o.frequency, t, [.08, p * 1.06], [len, p * .9]); } break; }
      case 34: for (const [r, v, len] of [[1, .13, 1.5], [1.006, .08, 1.3], [2.76, .09, .9], [5.4, .06, .45], [8.93, .035, .2]]) osc('sine', 932 * r, t, len + .1, env(f, t, v, .002, 0, len, .6)); hiss(f, t, .025, 'highpass', 3000, .5, .22, .4, .001); drop(f, t, 240, 120, .07, .16, .2); break;
      case 35: line(hiss(f, t, .24, 'bandpass', 900, .7, .3, .4, .012).frequency, t, [.12, 2500]); hiss(f, t, .1, 'lowpass', 500, .5, .24); for (const d of [.06, .13, .2]) drop(f, t + d, R(500, 900), R(1100, 1700), .06, .06, .5); break;
      case 36: for (const [r, v] of [[1, .065], [1.5, .018]]) { const o = osc('sine', 2700 * r, t, 1.1, env(f, t, v, .04, .25, .75, .8)); line(o.frequency, t, [1.02, 480 * r]); sway(o, 2700 * r, t, .8, .006, 9); } hiss(f, t, .8, 'highpass', 6000, .5, .018, .8, .05); break;
      case 37: seq('kal', [60, 67, 72, 76], .045, .9); seq('cel', [79, 84, 88], .06, .9, .12); plays('glass')(f, hz(91), t + .28, 1.6, .7); break;
      case 38: { const k = any([0, 2, 3]); [86, 90, 87].forEach((m, i) => { const o = osc(REED, hz(m + k) * .88, t + i * .095, .1, filter('lowpass', 4200, 1, env(f, t + i * .095, .12, .008, .02, .055, .4))); o.frequency.exponentialRampToValueAtTime(hz(m + k) * 1.05, t + i * .095 + .045); }); break; }
      case 39: line(hiss(f, t, .5, 'bandpass', 1500, .8, .16, .7, .05).frequency, t, [.5, 320]); [[79, .55], [76, .4], [72, .28]].forEach(([m, v], i) => plays('box')(f, hz(m), t + .08 + i * .2, 1, v)); break;
      case 40: { const m = flutter(env(f, t, .5, .12, .25, .3, .1), t, .75, 26, .9); blow(filter('bandpass', 190, .9, m), t, .72, brown); plays('kal')(f, hz(76), t + .1, 1, .5); plays('kal')(f, hz(81), t + .26, 1, .6); break; }
      case 41: { const p = R(330, 520); drop(f, t, p, p * 2.5, .1, .17, .6, .085, .008); if (Math.random() < .6) drop(f, t + .1, p * 1.3, p * 3, .07, .08, .6, .06, .006); break; }
      case 42: { const g = env(f, t, .5, .08, .4, .3, .5), a = filter('bandpass', 720, 5, g), b = filter('bandpass', 1500, 7, gain(.6, g)), o = osc('sawtooth', 70, t, .85, a); o.connect(b); let p = R(60, 80); for (let d = .06; d < .8; d += .06) { p = Math.max(48, Math.min(150, p * R(.86, 1.24))); o.frequency.linearRampToValueAtTime(p, t + d); } line(a.frequency, t, [.75, R(500, 1000)]); break; }
      case 43: hiss(f, t, .02, 'bandpass', 3400, .7, .15, .15, .001); hiss(f, t + .075, .03, 'bandpass', 1900, .9, .22, .15, .001); drop(f, t + .075, 300, 180, .04, .1, .1); break;
      case 44: drop(f, t, 66, 46, .17, .42, .1, .1, .012); drop(f, t + .2, 58, 42, .2, .27, .1, .12, .012); break;
      case 45: plays('pizz')(f, hz(79), t, .1, .55); break;
      case 46: plays('pizz')(f, hz(72), t, .1, .7); plays('pizz')(f, hz(79), t + .07, .1, .7); hiss(f, t, .16, 'bandpass', 1600, .8, .035, .4, .04); break;
      case 47: drop(f, t, 420, 110, .09, .3, .3, .06, .001); hiss(f, t, .06, 'bandpass', 1700, .5, .28, .5, .001); for (let i = 0; i < 9; i++) drop(around(f, R(-.8, .8)), t + .1 + i * R(.04, .07), hz(any([84, 86, 88, 91, 93, 96])), hz(84), .05, .035 * (1 - i * .07), .9, .3); break;
      case 48: drop(f, t, 95, 34, .8, .5, .4, .4, .006); line(hiss(f, t, .9, 'lowpass', 1500, .6, .5, .6, .01).frequency, t, [.7, 160]); for (let i = 0; i < 7; i++) hiss(around(f, R(-.8, .8)), t + .1 + i * R(.05, .1), .03, 'bandpass', R(1200, 3500), 1.5, .09, .5, .001); break;
      case 49: { const g = env(f, t, .3, .03, .42, .06, .12); blow(filter('bandpass', 210, .7, g), t, .53, brown); blow(filter('bandpass', 1250, 2.5, gain(.09, g)), t, .53); for (const [d, v] of [[.02, 1], [.13, .7]]) { hiss(f, t + d, .035, 'bandpass', 1500, 1.8, .1 * v, .2, .001); drop(f, t + d, 190, 110, .05, .11 * v, .1); } break; }
      case 50: { const b = hiss(f, t, .2, 'bandpass', 1500, 1.1, .13, .15, .07); line(b.frequency, t, [.14, 4200], [.27, 2300]); hiss(f, t + .2, .035, 'bandpass', 2600, .8, .1, .1, .003); break; }
      // Steps: 51 snow, 52 sand, 53 water, 54 wood or stone.
      case 51: for (const [d, v] of [[0, 1], [.035, .8], [.07, .5]]) hiss(f, t + d + R(0, .008), .035, 'bandpass', R(1500, 2300), 1.4, .034 * v, .03, .006); hiss(f, t, .07, 'lowpass', 420, .6, .035, .02); break;
      case 52: hiss(f, t, .085, 'bandpass', R(2300, 3100), .7, .019, .03, .022); hiss(f, t, .05, 'lowpass', 380, .6, .035, .02, .008); break;
      case 53: line(hiss(f, t, .13, 'bandpass', R(700, 1000), .8, .04, .25, .012).frequency, t, [.09, R(1700, 2300)]); drop(f, t + R(.04, .09), R(480, 800), R(1000, 1500), .05, .016, .4); break;
      case 54: { const p = R(180, 235); drop(f, t, p, p * .6, .05, .055, .12, .035, .002); hiss(f, t, .014, 'bandpass', R(1500, 2100), 1, .03, .15, .001); break; }
      case 55: plays('horn')(far, hz(48), t, .7, 1.5); plays('horn')(far, hz(55), t + .62, 1.9, 1.6); plays('horn')(far, hz(43), t + .62, 1.9, .7); break;
      case 56: [67, 69, 72, 74, 76, 79, 81, 84, 86, 88, 91, 96].forEach((m, i) => plays('pluck')(around(f, i / 7 - .8, .3), hz(m), t + i * .034 + i * i * .001, .2, .75 + i * .04)); plays('glass')(f, hz(96), t + .5, 1.4, .55); break;
      case 57: plays('box')(f, hz(84), t, .5, 1.1); plays('cel')(f, hz(91), t + .045, .5, 1.1); plays('cel')(f, hz(96), t + .09, .5, .7); hiss(f, t, .03, 'highpass', 6000, .5, .06, .3, .001); break;
      case 58: plays('kal')(f, hz(79), t, .4, 1.1); break;
      case 59: drop(f, t, 175, 98, .15, .22, .1, .12); osc(REED, 208, t, .24, filter('lowpass', 700, .8, env(f, t, .12, .01, .04, .16, .15))).frequency.exponentialRampToValueAtTime(165, t + .2); break;
    }
  }

  // ---- what the game turns while playing
  // Wind that rises with speed, and a heart that beats in danger.
  const gust = ac.createBufferSource(), gg = gain(0, fx.dry), gf = filter('bandpass', 480, .6, gg); gust.buffer = noise; gust.loop = true; gust.connect(gf); gust.start();
  let nextBeat = 0, loud = 1, ducked = false, slowed = 0; const level = tc => { for (const g of [song.dry, song.wet]) g.gain.setTargetAtTime(loud * (ducked ? .5 : 1), ac.currentTime, tc); };
  setInterval(tick, 120);
  return {
    ac, theme, sound, ambience,
    air(speed, danger) { gg.gain.setTargetAtTime(.012 + speed * .055, ac.currentTime, .25); gf.frequency.setTargetAtTime(380 + speed * 520, ac.currentTime, .3); if (danger > .35 && ac.currentTime > nextBeat) { nextBeat = ac.currentTime + 1.05 - danger * .5; const t = ac.currentTime; for (const d of [0, .16]) osc('sine', 62, t + d, .2, env(fx, t + d, .3 * danger, .005, 0, .15, 0)); } },
    volume(m, s) { loud = m; level(.1); for (const g of [fx.dry, fx.wet]) g.gain.setTargetAtTime(s * FX, ac.currentTime, .1); },
    // When the recordings are ready to be played.
    ready,
    // Music steps back by 5 dB while somebody talks.
    duck(on) { if (ducked === !!on) return; ducked = !!on; level(.11); },
    // Time slows, k from 0 to 1: the music goes under a blanket and everything sinks by up to a semitone.
    slow(k) { k = Math.round(Math.max(0, Math.min(1, k)) * 20) / 20; if (k === slowed) return; slowed = k; bend = -100 * k; const t = ac.currentTime; veil.frequency.setTargetAtTime(20000 * (650 / 20000) ** k, t, .08); live = live.filter(l => l[2] > t); for (const [o, d] of live) o.detune.setTargetAtTime(d + bend, t, .08); },
    // Where the music is, in beats since the first one, as it is heard: 0 is beat one, negative just before it, null without music.
    beat() { return now ? (ac.currentTime - (ac.outputLatency || ac.baseLatency || 0) - now.start) / now.beat : null; },
  };
}
