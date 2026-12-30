# 토리와 꺼진 등대 (Tori and the Dark Lighthouse)

**[바로 하기](https://claude.ai/artifact/3gP1DP4kgooMhAPmu2ZLvN)** · [English](README.md)

![첫 화면](docs/img/title.jpg)

Rattle로 만든 레이트레이싱 3D 스토리 게임. 게임, 광선 추적, 노이즈 제거, 구름까지 전부 Rattle이고, 직접 만든 번역기 둘이 브라우저에서 돌게 한다.

```
src/*.rs ─ Rattle 컴파일러 ─ 중간 표현(IR) ─┬─ backend/ir2wasm.mjs ─ WebAssembly (게임, 세계 짓기, 기존 렌더러)
                                          └─ backend/ir2wgsl.mjs ─ WGSL (그래픽카드의 광선 커널, WebGPU)
```

| 파일 | 내용 |
|---|---|
| `src/rt.rs` | 광선 커널: 그림자, 등불, 간접광, 거울·물·유리, 공기, 노이즈 제거, 합성, 마무리 |
| `src/bvh.rs` | 광선이 물체를 찾는 상자 나무. 서 있는 것은 한 번, 움직이는 것은 매 장면마다 만든다 |
| `src/stage.rs` | 그릴 목록, 풀·꽃·잎사귀, 꼭짓점 |
| `src/cloud.rs` | 뭉게구름을 깎는 커널과 구름바다 |
| `src/shade.rs`, `src/raster.rs` | 그래픽카드 없이 CPU로 그리는 기존 렌더러. 재질 함수 일부는 광선 커널도 함께 쓴다 |
| `src/story*.rs`, `text/en.json` | 한국어 대본과 영어 번역(페이지가 한국어 문장으로 찾아 바꾼다). 새 문장은 옆에 `/*= English */`로 적고 `node tools/words.mjs --write` |
| `src/play3.rs`, `src/draw3.rs`, `src/realm3.rs` | 3부의 놀이, 그림, 네 세계. 동물, 쉬기, 별꽃밭도 여기 있다 |
| `src/play4.rs`, `src/draw4.rs`, `src/story4.rs` | 4부의 새 규칙 일곱, 그림(일식 포함), 대본 |
| `src/play5.rs`, `src/play6.rs` | 1부와 2부의 새 놀이: 까미 추격, 숨바꼭질, 뗏목, 석상의 속삭임, 눈사태, 발자국, 책벌레, 우편 열차, 우산 비행. 뒤따르는 펭귄과 해파리(`crew`)도 여기 있다 |
| `src/play7.rs`, `src/draw5.rs`, `src/props7.rs` | 3부와 4부의 새 놀이와 그 물건: 별쇠 뽑기(찬물 웅덩이로도), 광장 색칠하기, 편지 방울, 팬케이크 탑, 빵 굽기, 어두운 길 바래다주기. 달 침대와 누리 타기는 `play6.rs`의 우산 비행을 같이 쓴다 |
| `src/vfx.rs` | 모든 장이 함께 쓰는 효과와 연출: 소리와 켜진 등불을 보고 충격파, 별 문양, 불똥, 빛줄기, 번개, 별똥별, 불꽃놀이를 낸다. 카메라의 흔들림, 기울기, 확대도 여기서 정한다. 대본에서는 `Fx`, `Lens`, `Slow`로 부른다 |
| `src/heroes.rs`, `src/actors.rs` | 등장인물의 모양과 몸짓, 표정 |
| `src/folk3.rs`, `src/things3.rs` | 3부의 인물·동물 28종과 물건 57종 |
| `web/v19/card.js` | 커널을 WebGPU에 연결하는 코드. 계산은 없다 |

**한 장면의 순서**: 보이는 표면 그리기 → `skin` 재질 → `light` 해·등불·간접광 광선 → `shine` 거울·굴절 광선 → `blend` 지난 장면과 합치기 → `calm` 이웃끼리 나누기 → `air` 빛줄기 → `compose` → `steady` 가장자리 다듬기 → `shrink`·`spread` 빛 번짐 → `develop`.

**번역기의 규칙**: `api_k_이름`은 커널, `api_v_`는 꼭짓점, `api_f_`는 조각, `api_s_`는 화면. 첫 인자는 읽기만 하는 세계, 둘째는 그림 버퍼다. `gpu_`로 시작하는 함수는 카드의 명령으로 바뀐다.

휴대폰과 버퍼 한도가 작은 그래픽 카드는 `pocket.wasm`과 `pocket.json`을 쓴다. 같은 소스를 표만 작게 하여 `tools/pocket.sh`가 빌드한다. 멈춘 것의 그림자는 미리 구운 지도에서 읽고, 광선은 간접광 1/8, 반사 1/2 점에서만 쏜다(`plainly`, `few`, `half`). `?pocket`으로 컴퓨터에서도 볼 수 있다. 설정의 초당 화면 수 표시에 방식과 해상도가 함께 나온다.

빌드: `bash build.sh web` (Rattle 컴파일러 준비는 [README.md](README.md#build)). 로컬 실행: `node tools/serve.mjs`, http://localhost:8791 (`?classic`은 기존 렌더러). 올린 뒤 내용을 바꿀 때는 폴더 번호(`v19/`)를 올려 이전 파일과 섞이지 않게 한다.

| 시험 | 하는 일 |
|---|---|
| `node tools/kern.mjs '{"chapter":4}'` | 광선 커널을 그래픽카드와 CPU로 돌려 점마다 비교(먼저 `ir2wgsl.mjs out/isekai.ir out/exact.json --exact`) |
| `node tools/carve.mjs out/c.jpg exact` | 구름 커널 비교 |
| `bash tools/all.sh 0 1 2 ..` | 장마다 자동 플레이 |
| `bash check.sh` | 원본 컴파일러의 x86-64 결과와 비교 |
| `node tools/bot.mjs 4 --fast --snaps=20`, `node tools/gallery.mjs out/g 04_` | 장면을 저장하고 광선으로 다시 그리기 |
| `bash tools/moment.sh 이름 장 소리,장수,간격` | 어떤 순간(소리 번호, `s`놀이, `p`대본 자리, `t`초)부터 연속 사진을 찍어 한 장에 모은다 |
| `node tools/page.mjs PORT W H 단계..` | 실제 크롬에서 페이지 조작 |
| `node tools/extra.mjs` | 쓰다듬기, 쉬기, 씨앗 심기, 일지, 저장 값 |
| `node tools/view.mjs out/v.jpg 장 X,Y,Z,yaw,pitch,분위기 ..` | 세계의 아무 곳이나 광선 추적으로 보기 |
| `node tools/model.mjs out/m.jpg OTTER LOOM ..` | 모델 하나씩 보기 |
| `node tools/record.mjs 폴더 번호..` | 곡을 mp3로 뽑아 들어 본다 |
| `node tools/intune.mjs 곡.mp3 번호` 뒤 `python tools/intune.py 곡.mp3` | 녹음된 곡에서 악보에 없는 음이 나는지 잰다 |
| `python tools/tuned.py 폴더` | 악기 녹음 하나하나의 음높이를 다시 잰다 |
| `node tools/cast.mjs 그림.jpg 누구[:표정[:방향]]..` | 등장인물을 한 명씩 세워 본다 |
| `node tools/listen.mjs` | 음악과 소리의 크기, 깨짐, 화음 검사 |
| `bash tools/length.sh [--en]` | 모든 장을 읽는 속도로 끝까지 플레이해 분량을 잰다 |
| `bash tools/clumsy.sh 6` | 몇 초마다 실수하는 플레이어 여섯이 전 장을 끝까지 가는지, 실수가 어디서 가장 비싼지 잰다 |
| `bash tools/leap.sh` | 새 목표가 뜰 때마다 네 방향으로 뛰어내린 뒤에도 장을 끝낼 수 있는지 본다 |
| `bash tools/sight.sh` | 놀이 중에 토리가 가려지는 시간, 카메라가 너무 붙거나 머리를 뚫는 장면을 센다 |
| `bash tools/soak.sh 5` | 실제 페이지에서 휴대폰 크기, 터치만으로 전체를 플레이하며 소리까지 검사 |
| `node tools/crowd.mjs`, `node tools/frame.mjs FILE` | 대본의 인물·물건·카메라가 다른 것 속에 있거나 가려지는지 검사하고, 카메라를 옮긴다 |
| `node tools/map.mjs 장 X0 X1 Z0 Z1 [1]` | 땅 높이(또는 빈 자리) 지도 |

1부는 하늘섬, 2부(내부 장 번호 8~19)는 다섯 세계, 3부(22~32)는 거울호수·코 고는 산·반딧불 골짜기·밤의 꿈, 4부(33~44)는 여덟 세계를 다시 돈다. 이야기는 0~19, 22~36, 43, 37~39, 44, 40~42, 자유 산책 20 순서다. 21은 빛의 정원이다. 설계는 `docs/story.md`와 `docs/part3.md`, `docs/part4.md`.

**거울에만 있는 것**: 물건의 열쇠(`key`)에 `MIRRORED`가 있으면 눈에는 안 보이고 광선에만 보인다. `UNMIRRORED`는 반대다. 3부의 다리, 실, 악몽, 가짜 베개가 이것으로 움직인다.

게임은 증명 없이(`--unproved`) 빌드한다. Rattle의 안전성 증명은 이 결과물에 적용되지 않는다.

## 악기 소리

음악은 실제 악기 녹음으로 연주한다. Versilian Studios의 VSCO 2 Community Edition과 VCSL에서 골랐고, 둘 다 CC0이다. `tools/fetch-samples.mjs`가 받고 `tools/samples.py`가 자르고 음높이를 재어 `band.mp3`와 `band.json`으로 묶는다. 없으면 합성음으로 연주한다.

## 라이선스

[MIT](LICENSE). 악기 녹음은 CC0이다. `backend/patch.py`에는 Apache License 2.0인 Rattle 컴파일러의 코드 몇 줄이 인용되어 있다.
