# Tori and the Dark Lighthouse

A ray-traced 3D story game for the browser, written in [Rattle](https://github.com/anthropics/rattle). A small delivery robot in an acorn cap falls into another world and shares its light with the lanterns that went out. About three hours, in English and Korean, on computers and phones.

**[Play it here](https://claude.ai/artifact/3gP1DP4kgooMhAPmu2ZLvN)** · [한국어 설명](README.ko.md)

![Title screen](docs/img/title.jpg)

| | |
|---|---|
| ![Snowy hills](docs/img/snow.jpg) | ![Mushroom village](docs/img/village.jpg) |
| ![Glowing forest](docs/img/forest.jpg) | ![Painting the square](docs/img/paint.jpg) |

## Play on your own computer

Needs Node.js 20.11 or later. The built game is in `web/`, so nothing has to be compiled.

```sh
node tools/serve.mjs
```

Then open http://localhost:8791. With WebGPU the picture is ray traced; without it a slower renderer draws it on the processor (`?classic` forces that one, `?pocket` the phone edition).

| | Keyboard | Touch |
|---|---|---|
| Move | `W` `A` `S` `D` | Left stick |
| Look | Mouse or arrow keys | Swipe |
| Jump, glide | `Space`, hold in the air | Jump, hold in the air |
| Share light | `E` | Share |
| Pulse | `F` | Pulse |
| Dim | `Shift` | Dim |

Gamepads work too.

## How it is made

```
src/*.rs ── Rattle compiler ── its IR ─┬─ backend/ir2wasm.mjs ── WebAssembly (game, worlds, processor renderer)
                                       └─ backend/ir2wgsl.mjs ── WGSL (ray tracing on the graphics card)
```

Rattle itself compiles to x86-64 Linux. `backend/` holds a small patch that makes its optimizer print the intermediate code, and two translators that turn this into WebAssembly and WGSL. The game, the ray tracing, the noise removal and the clouds are all written in Rattle; `web/v18/card.js` only connects the kernels to WebGPU.

One frame: draw visible surfaces → `skin` materials → `light` rays for sun, lamps and bounced light → `shine` rays for mirrors and glass → `blend` with earlier frames → `calm` noise → `air` light shafts → `compose` → `steady` edges → bloom → `develop`.

The game is built with `--unproved`, so Rattle's safety proofs do not cover it.

## Build

On Linux, or on Windows with Git Bash and WSL:

1. Build the Rattle compiler in `~/rattle` by its [own instructions](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) (several hours). The patch was written against commit `3237c1496`.
2. Copy it to `~/rattle-wasm` and run `bash tools/b.sh` in Linux. This patches the copy and builds `rattle-wasm`.
3. `bash build.sh web` compiles the game into `web/v18`.

The folders are set in `tools/env.sh`. The tests are listed in [README.ko.md](README.ko.md), and the story design is in `docs/` (Korean, with spoilers).

## Sounds

The orchestra is made of real recordings from VSCO 2 Community Edition and VCSL by Versilian Studios, both CC0. `tools/fetch-samples.mjs` and `tools/samples.py` turn them into `web/v18/band.mp3`.

## License

[MIT](LICENSE). The instrument recordings are CC0. `backend/patch.py` quotes a few lines of the Rattle compiler, which is under the Apache License 2.0.
