// Runs the Rattle kernels on the graphics card. This file only wires them up: which buffers they read and
// write, in what order they run, and what the drawing passes put into the textures. What they compute is in
// kernels.json, which the build translates from src/rt.rs and src/stage.rs.
const MESH = 0, GROUND = 1, GRASS = 2, LEAF = 3, FLOWER = 4, SHEET = 5;

export async function makeCard({ call, memory, base, canvas, kernels, pocket = false, progress = () => {} }) {
  const adapter = await navigator.gpu?.requestAdapter({ powerPreference: 'high-performance' }); if (!adapter) throw new Error('no adapter');
  const L = adapter.limits, size = call('span', 3), end = Math.ceil(call('span', 2) / 16) * 16;
  if (Math.min(L.maxStorageBufferBindingSize, L.maxBufferSize) < Math.max(size, end)) throw new Error('buffers too small');
  const timing = adapter.features.has('timestamp-query');
  const dev = await adapter.requestDevice({ requiredFeatures: timing ? ['timestamp-query'] : [], requiredLimits: { maxStorageBufferBindingSize: L.maxStorageBufferBindingSize, maxBufferSize: L.maxBufferSize } });
  const card = { dev, name: [adapter.info?.vendor, adapter.info?.architecture].filter(Boolean).join(' '), lost: false, errors: [], ms: {}, total: 0, busy: 0, thrift: false, aired: true, vendor: adapter.info?.vendor ?? '', reach: 70, took: {} };
  dev.lost.then(e => { card.lost = true; card.onlost?.(e); }); dev.onuncapturederror = e => { if (card.errors.length < 20) { card.errors.push(e.error.message); console.error(e.error.message); } };
  const U = GPUBufferUsage, T = GPUTextureUsage, C = GPUShaderStage;
  const world = dev.createBuffer({ size: end, usage: U.STORAGE | U.INDEX | U.COPY_DST }), pix = dev.createBuffer({ size, usage: U.STORAGE | U.COPY_SRC | U.COPY_DST });
  const ctx = canvas.getContext('webgpu'), format = navigator.gpu.getPreferredCanvasFormat(); ctx.configure({ device: dev, format, alphaMode: 'opaque' });

  // ---------------------------------------------------------------- programs
  // Numbers go in and out of kernels as floats or as plain bits, whichever the translator found better.
  const use = (k, ...a) => { const e = `${k.entry}(${a.map(([t, x], i) => k.params[i] === 'p' ? `vec2u(${t === 'f' ? `bitcast<u32>(${x})` : x}, 0u)` : t === 'f' && k.params[i] === 'u' ? `bitcast<u32>(${x})` : x).join(', ')})`; return e; };
  const asFloat = (k, e) => k.rets[0] === 'f' ? e : `bitcast<f32>(${e})`;
  const ro = { buffer: { type: 'read-only-storage' } }, tex = (sampleType, visibility) => ({ visibility, texture: { sampleType } });
  const layoutDraw = dev.createBindGroupLayout({ entries: [{ binding: 0, visibility: C.VERTEX | C.FRAGMENT, ...ro }] });
  const layoutZ = dev.createBindGroupLayout({ entries: [{ binding: 1, ...tex('depth', C.FRAGMENT) }] });
  const layoutWork = dev.createBindGroupLayout({ entries: [{ binding: 0, visibility: C.COMPUTE, ...ro }, { binding: 1, visibility: C.COMPUTE, buffer: { type: 'storage' } }] });
  const layoutTex = dev.createBindGroupLayout({ entries: [{ binding: 0, ...tex('uint', C.COMPUTE) }, { binding: 1, ...tex('depth', C.COMPUTE) }, { binding: 2, ...tex('unfilterable-float', C.COMPUTE) }] });
  const layoutShow = dev.createBindGroupLayout({ entries: [{ binding: 0, visibility: C.FRAGMENT, ...ro }, { binding: 1, visibility: C.FRAGMENT, ...ro }] });
  const pl = (...g) => dev.createPipelineLayout({ bindGroupLayouts: g });
  const M = '@group(0) @binding(0) var<storage, read> M: array<vec4u>;\n';
  const module = (label, code) => dev.createShaderModule({ label, code });
  let done = 0; const jobs = [], job = (p, later) => { if (later) return p; const t0 = performance.now(); jobs.push(p.then(q => { card.took[q.label] = Math.round(performance.now() - t0); progress(++done, jobs.length); return q; })); return jobs[jobs.length - 1]; };

  // Compute: one point at a time, in squares of eight.
  const work = {}, workLayout = pl(layoutWork, layoutTex);
  for (const [name, turns, div] of [['skin'], ['light'], ['shine'], ['plainly'], ['few', 0, 1], ['half', 0, 1], ['blend'], ['calm', 4], ['air', 0, 4], ['mist', 0, 4], ['compose'], ['steady'], ['shrink', 6], ['spread', 5], ['develop'], ['carve']]) {
    // What a phone leaves out does not have to be made ready there, nor the other way round.
    if ((pocket ? ['light', 'shine', 'air', 'mist'] : ['plainly', 'few', 'half']).includes(name)) continue;
    const k = kernels['k_' + name], code = `${M}@group(0) @binding(1) var<storage, read_write> P: array<u32>;
@group(1) @binding(0) var gbuf: texture_2d<u32>; @group(1) @binding(1) var zbuf: texture_depth_2d; @group(1) @binding(2) var gtex: texture_2d<f32>;
fn mark(n: u32, x: u32, y: u32) -> u32 { return textureLoad(gbuf, vec2u(x, y), 0)[n]; }
fn glow(n: u32, x: u32, y: u32) -> f32 { return textureLoad(gtex, vec2u(x, y), 0)[n]; }
override N: u32 = 0u;
${k.code}
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) { let s = textureDimensions(${['steady', 'shrink', 'spread', 'develop'].includes(name) ? 'gtex' : 'gbuf'}); ${name === 'carve' ? 'if (false)' : div === 1 ? 'if (id.x >= s.x || id.y >= s.y)' : div ? 'if (id.x * 4u >= s.x || id.y * 4u >= s.y)' : 'if (id.x >= s.x || id.y >= s.y)'} { return; } ${use(k, ['u', '0u'], ['u', '0u'], ['u', 'id.x'], ['u', 'id.y'], ...(turns ? [['u', 'N']] : []))}; }`;
    const m = module(name, code); work[name] = [];
    for (let n = 0; n < (turns || 1); n++) job(dev.createComputePipelineAsync({ label: name + n, layout: workLayout, compute: { module: m, entryPoint: 'main', constants: turns ? { N: n } : {} } }), name === 'carve').then(p => { work[name][n] = p; });
  }

  // Drawing: which surface each point shows. Light comes later.
  const VARY = `struct V { @builtin(position) pos: vec4f, @location(0) n: vec3f, @location(1) uv: vec2f, @location(2) c: vec3f, @location(3) @interpolate(flat, either) id: vec2u }
fn send() -> V { return V(vec4f(O[0], O[1], O[2], O[3]), vec3f(O[4], O[5], O[6]), vec2f(O[7], O[8]), vec3f(O[9], O[10], O[11]), vec2u(u32(O[12]), u32(O[13]))); }\n`;
  const FOLD = `fn fold(v: vec3f) -> u32 { let n = v / (abs(v.x) + abs(v.y) + abs(v.z) + 1e-9); var p = n.xz; if (n.y < 0.0) { p = (1.0 - abs(n.zx)) * select(vec2f(1.0), vec2f(-1.0), n.xz < vec2f(0.0)); } let q = vec2u((p * 0.5 + 0.5) * 65535.0 + 0.5); return q.x | (q.y << 16u); }\n`;
  const draw = {};
  const corner = (name, frag, more, targets, extra, label = name) => {
    const k = kernels['v_' + name], m = module(name, `${M}${VARY}${FOLD}${k.code}\n@vertex fn vs(@builtin(vertex_index) at: u32, @builtin(instance_index) nth: u32) -> V { ${k.entry}(0u, at, nth); return send(); }\n${more}\n${frag}`);
    job(dev.createRenderPipelineAsync({ label, vertex: { module: m, entryPoint: 'vs' }, fragment: { module: m, entryPoint: 'fs', targets }, primitive: { topology: 'triangle-list' }, ...extra })).then(p => { draw[label] = p; });
  };
  const mark = cut => `@fragment fn fs(v: V) -> @location(0) vec4u { ${cut} let c = vec3u(clamp(v.c, vec3f(0.0), vec3f(1.0)) * 255.0 + 0.5); let k = v.id.x; return vec4u(c.x | (c.y << 8u) | (c.z << 16u) | ((k & 15u) << 24u) | (((k >> 4u) & 15u) << 28u), fold(normalize(v.n)), v.id.y | (((k >> 8u) & 1u) << 20u), pack2x16float(v.uv)); }`;
  const solid = [[{ format: 'rgba32uint' }], { layout: pl(layoutDraw), depthStencil: { format: 'depth32float', depthWriteEnabled: true, depthCompare: 'greater' } }];
  // Closed shapes hide their insides, so that a camera within one looks out.
  const closed = [solid[0], { ...solid[1], primitive: { topology: 'triangle-list', cullMode: 'back', frontFace: 'cw' } }];
  for (const n of ['mesh', 'ground']) corner(n, mark(''), '', ...closed); corner('mesh', mark(''), '', ...solid, 'sheet');
  for (const n of ['grass', 'flower']) corner(n, mark(''), '', ...solid);
  corner('leaf', mark(`if (${use(kernels.f_leaf, ['u', '0u'], ['f', 'v.uv.x'], ['f', 'v.uv.y'], ['u', '(v.id.x >> 9u) & 15u'])} == 0u) { discard; }`), kernels.f_leaf.code.replaceAll('fn ftou', 'fn ftou_leaf').replaceAll('ftou(', 'ftou_leaf('), ...solid);
  // Lights and dust. Lights add; dust covers.
  const own = (k, tag) => k.code.replace(/\bftou\b/g, 'ftou_' + tag).replace(/\bT\b(?=\[|: array)/g, 'T_' + tag).replace(/\bS\b(?=\[|: array)/g, 'S_' + tag).replace(/\bC\b(?=\[|: array)/g, 'C_' + tag);
  corner('sprite', `@fragment fn fs(v: V) -> @location(0) vec4f { let kind = v.id.x; let k = ${asFloat(kernels.f_shape, use(kernels.f_shape, ['u', '0u'], ['u', 'kind'], ['f', 'v.uv.x'], ['f', 'v.uv.y'], ['f', 'v.n.x']))} * ${asFloat(kernels.f_front, use(kernels.f_front, ['u', '0u'], ['u', 'u32(v.pos.x)'], ['u', 'u32(v.pos.y)'], ['u', 'kind'], ['f', 'v.n.y'], ['f', 'v.n.z']))} * f32(v.id.y) / 255.0 * clamp(v.n.z * 0.8, 0.0, 1.0);
    let c = v.c * v.c * k; let adds = ((0x3ddd3u >> kind) & 1u) == 1u; /* Signs of light cover a little, so that they show by day. */ let veil = f32((0x39000u >> kind) & 1u) * 0.55; return select(vec4f(c, k), vec4f(c * 1.35, k * veil), adds); }`,
  `@group(1) @binding(1) var zbuf: texture_depth_2d;\n${own(kernels.f_shape, 'a')}\n${own(kernels.f_front, 'b')}`,
  [{ format: 'rgba16float', blend: { color: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha' }, alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha' } } }], { layout: pl(layoutDraw, layoutZ) });
  const k = kernels.s_show, sm = module('show', `${M}@group(0) @binding(1) var<storage, read> P: array<u32>;\n${k.code}\n@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0.0, 1.0); }
@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f { return unpack4x8unorm(${use(k, ['u', '0u'], ['u', '0u'], ['f', 'p.x * SCALE.x'], ['f', 'p.y * SCALE.y'])} | 0xff000000u); }\n@group(0) @binding(2) var<uniform> SCALE: vec4f;`);
  const scale = dev.createBuffer({ size: 16, usage: U.UNIFORM | U.COPY_DST }), layoutLast = dev.createBindGroupLayout({ entries: [{ binding: 0, visibility: C.FRAGMENT, ...ro }, { binding: 1, visibility: C.FRAGMENT, ...ro }, { binding: 2, visibility: C.FRAGMENT, buffer: { type: 'uniform' } }] });
  job(dev.createRenderPipelineAsync({ label: 'show', layout: pl(layoutLast), vertex: { module: sm, entryPoint: 'vs' }, fragment: { module: sm, entryPoint: 'fs', targets: [{ format }] }, primitive: { topology: 'triangle-list' } })).then(p => { draw.show = p; });
  await Promise.all(jobs); void layoutShow;

  const groupDraw = dev.createBindGroup({ layout: layoutDraw, entries: [{ binding: 0, resource: { buffer: world } }] });
  const groupWork = dev.createBindGroup({ layout: layoutWork, entries: [{ binding: 0, resource: { buffer: world } }, { binding: 1, resource: { buffer: pix } }] });
  const groupLast = dev.createBindGroup({ layout: layoutLast, entries: [{ binding: 0, resource: { buffer: world } }, { binding: 1, resource: { buffer: pix } }, { binding: 2, resource: { buffer: scale } }] });
  let W = 0, H = 0, OW = 0, OH = 0, tw = 0, th = 0, gbuf, zbuf, gtex, groupTex, groupZ;
  function resize(w, h, ow, oh) {
    if (w === W && h === H && ow === OW && oh === OH) return; [W, H, OW, OH] = [w, h, ow, oh]; for (const t of [gbuf, zbuf, gtex]) t?.destroy(); const usage = T.RENDER_ATTACHMENT | T.TEXTURE_BINDING, make = (f, a = w, b = h) => dev.createTexture({ size: [a, b], format: f, usage });
    gbuf = make('rgba32uint'); zbuf = make('depth32float'); gtex = make('rgba16float', ow, oh);
    groupTex = dev.createBindGroup({ layout: layoutTex, entries: [{ binding: 0, resource: gbuf.createView() }, { binding: 1, resource: zbuf.createView() }, { binding: 2, resource: gtex.createView() }] });
    groupZ = dev.createBindGroup({ layout: layoutZ, entries: [{ binding: 1, resource: zbuf.createView() }] });
  }

  // ---------------------------------------------------------------- one picture
  const from = call('span', 0), still = call('span', 1), meshIndex = call('span', 4) / 4, landIndex = call('span', 5) / 4, drawsAt = call('span', 6), MOST = call('span', 13);
  const NAMES = ['draw', 'glow', 'skin', 'light', 'shine', 'blend', 'calm', 'air', 'compose', 'steady', 'halo', 'develop', 'show'], qs = timing ? dev.createQuerySet({ type: 'timestamp', count: NAMES.length * 2 }) : null;
  const qb = timing ? dev.createBuffer({ size: NAMES.length * 16, usage: U.QUERY_RESOLVE | U.COPY_SRC }) : null, qr = []; const stamp = n => timing ? { querySet: qs, beginningOfPassWriteIndex: NAMES.indexOf(n) * 2, endOfPassWriteIndex: NAMES.indexOf(n) * 2 + 1 } : undefined;
  // The world that stands still, after it was built.
  // Clouds are carved tile by tile into the card's own copy, some at a time so that nothing stalls.
  const dream = call('span', 15), tileAt = call('span', 16), showAt = call('span', 17); let tile = 32;
  card.settle = realm => { dev.queue.writeBuffer(world, still, memory.buffer, base + still, dream - still); call('carving', 0, 0); tile = [0, 6, 7, 9, 10].includes(realm) ? 0 : 32; };
  function carve() {
    dev.queue.writeBuffer(world, tileAt, new Uint32Array([tile])); const e = dev.createCommandEncoder(), p = e.beginComputePass(); p.setPipeline(work.carve[0]); p.setBindGroup(0, groupWork); p.setBindGroup(1, groupTex); p.dispatchWorkgroups(256, 8); p.end();
    e.copyBufferToBuffer(pix, showAt, world, dream + ((tile >> 4) * 2048 * 1024 + (tile & 15) * 64 * 2048) * 4, 2048 * 64 * 4); dev.queue.submit([e.finish()]); if (++tile === 32) call('carving', 0, 1);
  }
  card.most = MOST;
  // The middle of the last times, which one slow picture does not move.
  let last = []; card.note = t => { last.push(t); if (last.length > 11) last.shift(); card.seen = last.length; card.total = [...last].sort((p, q) => p - q)[last.length >> 1]; }; card.forget = () => { last = []; card.seen = 0; };
  // Looks at w by h points, and finishes a picture of ow by oh.
  card.draw = (w, h, ow = w, oh = h) => {
    if (card.lost) return; resize(w, h, ow, oh); if (canvas.width !== tw || canvas.height !== th) { tw = canvas.width; th = canvas.height; }
    dev.queue.writeBuffer(scale, 0, new Float32Array([ow / tw, oh / th, 0, 0]));
    const t0 = performance.now(); call('thrift', +card.thrift); call('stage', w, h, ow, oh, card.thrift > 1 ? 34 : card.reach); dev.queue.writeBuffer(world, from, memory.buffer, base + from, still - from); card.cpu = (card.cpu ?? 1) * .9 + (performance.now() - t0) * .1;
    for (let i = card.total && card.total < 16 ? 4 : 1; i > 0 && tile < 32 && work.carve[0]; i--) carve();
    const n = call('span', 7), D = new Uint32Array(memory.buffer, base + drawsAt, n * 5), sprites = call('span', 8), e = dev.createCommandEncoder();
    {
      const p = e.beginRenderPass({ colorAttachments: [{ view: gbuf.createView(), loadOp: 'clear', storeOp: 'store', clearValue: [0, 0, 0, 0] }], depthStencilAttachment: { view: zbuf.createView(), depthLoadOp: 'clear', depthStoreOp: 'store', depthClearValue: 0 }, timestampWrites: stamp('draw') });
      p.setBindGroup(0, groupDraw); p.setIndexBuffer(world, 'uint32'); const by = [[], [], [], [], [], []]; for (let i = 0; i < n; i++) by[D[i * 5]].push(i * 5);
      p.setPipeline(draw.mesh); for (const i of by[MESH]) p.drawIndexed(D[i + 2], D[i + 4], meshIndex + D[i + 1], 0, D[i + 3]);
      p.setPipeline(draw.sheet); for (const i of by[SHEET]) p.drawIndexed(D[i + 2], D[i + 4], meshIndex + D[i + 1], 0, D[i + 3]);
      p.setPipeline(draw.leaf); for (const i of by[LEAF]) p.draw(D[i + 2] * 6, D[i + 4], D[i + 1] * 6, D[i + 3]);
      p.setPipeline(draw.ground); for (const i of by[GROUND]) p.drawIndexed(D[i + 2], 1, landIndex + D[i + 1], 0, D[i + 3]);
      p.setPipeline(draw.grass); for (const i of by[GRASS]) p.draw(D[i + 1] * 9, D[i + 2], 0, D[i + 3]);
      p.setPipeline(draw.flower); for (const i of by[FLOWER]) p.draw(51, D[i + 2], 0, D[i + 1]);
      p.end();
    }
    { const p = e.beginRenderPass({ colorAttachments: [{ view: gtex.createView(), loadOp: 'clear', storeOp: 'store', clearValue: [0, 0, 0, 0] }], timestampWrites: stamp('glow') }); if (sprites) { p.setPipeline(draw.sprite); p.setBindGroup(0, groupDraw); p.setBindGroup(1, groupZ); p.draw(6, sprites); } p.end(); }
    const run = (name, steps, w = W, h = H) => { const p = e.beginComputePass({ timestampWrites: stamp(name) }); p.setBindGroup(0, groupWork); p.setBindGroup(1, groupTex); for (const [q, d] of steps) { p.setPipeline(q); const [dx, dy] = d.length ? d : [d, d]; p.dispatchWorkgroups(Math.ceil(w / dx / 8), Math.ceil(h / dy / 8)); } p.end(); };
    run('skin', [[work.skin[0], 1]]); if (card.thrift > 1) { run('light', [[work.plainly[0], 1], [work.few[0], [4, 2]]]); run('shine', [[work.half[0], [2, 1]]]); } else { run('light', [[work.light[0], 1]]); run('shine', [[work.shine[0], 1]]); } run('blend', [[work.blend[0], 1]]); run('calm', (card.thrift > 1 ? work.calm.slice(0, 2) : work.calm).map(q => [q, 1])); if (!card.thrift) run('air', [[work.air[0], 4], [work.mist[0], 4]]); else if (card.aired) e.clearBuffer(pix, airAt, airSize); card.aired = !card.thrift; run('compose', [[work.compose[0], 1]]); run('steady', [[work.steady[0], 1]], ow, oh);
    run('halo', [...work.shrink.map((q, i) => [q, 2 << i]), ...work.spread.map((q, i) => [q, 2 << i]).reverse()], ow, oh); run('develop', [[work.develop[0], 1]], ow, oh);
    { const p = e.beginRenderPass({ colorAttachments: [{ view: ctx.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store' }], timestampWrites: stamp('show') }); p.setPipeline(draw.show); p.setBindGroup(0, groupLast); p.draw(3); p.end(); }
    let r = null; if (timing) { r = qr.pop() ?? (made < 4 ? (made++, dev.createBuffer({ size: NAMES.length * 16, usage: U.MAP_READ | U.COPY_DST })) : null); if (r) { e.resolveQuerySet(qs, 0, NAMES.length * 2, qb, 0); e.copyBufferToBuffer(qb, 0, r, 0, NAMES.length * 16); } }
    dev.queue.submit([e.finish()]); card.busy++; const sent = performance.now();
    // Without a clock on the card, the time until it is done has to serve.
    dev.queue.onSubmittedWorkDone().then(() => { card.busy--; if (!timing && !card.busy) { card.note(performance.now() - sent); } }, () => {});
    if (r) {
      const ran = NAMES.filter(n => n !== 'air' || !card.thrift);
      r.mapAsync(GPUMapMode.READ).then(() => { const t = new BigUint64Array(r.getMappedRange()), at = n => NAMES.indexOf(n) * 2; card.ms = {}; for (const n of ran) card.ms[n] = Number(t[at(n) + 1] - t[at(n)]) / 1e6; const all = Number(t[at('show') + 1] - t[at('draw')]) / 1e6; r.unmap(); qr.push(r); if (all > 0 && all < 2000) card.note(all); }, () => {});
    }
  };
  const airAt = call('span', 21), airSize = call('span', 22); let made = 0; card.idle = () => dev.queue.onSubmittedWorkDone();
  return card;
}
