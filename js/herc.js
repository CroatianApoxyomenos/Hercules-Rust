// File formats and world renderer for Disney's Hercules (PC), written from the behaviour documented in ../CLONE_GUIDE.md.
(function (root) {
'use strict';
const LEVELS = { 1: 'TRAINING', 3: 'FOREST', 5: 'THEBES', 6: 'HYDRA', 7: 'MEDUSA', 9: 'TITANS', 11: 'VORTEX' };
// per level: fog limit, fog shift (ENG1 table at 0x1005DF10, 0x1C bytes per level)
const FOG = { 1: [30, 5], 3: [30, 3], 5: [30, 5], 6: [0, 0], 7: [0, 0], 9: [30, 5], 11: [30, 5] };

const hash = p => { let h = 0; for (let i = 0; i < p.length; i++) h = (h + (p.charCodeAt(i) << (8 * (i % 4)))) | 0; return (h + p.length) >>> 0; };
const normalize = p => {
  p = p.toUpperCase().replace(/[\\/]+/g, '\\');
  const to = { 'O:': 'M:\\GRAFIX\\MAPS\\', 'P:': 'M:\\GRAFIX\\CHOP\\', 'Q:': 'M:\\LANGUAGE\\SONIX\\', 'R:': 'M:\\LANGUAGE\\SONIX\\' }[p.slice(0, 2)];
  return to ? to + p.slice(3) : p;
};

class Archive { // HERCULES.FS
  constructor(u8) {
    const v = new DataView(u8.buffer, u8.byteOffset, u8.byteLength); this.map = new Map(); this.files = [];
    for (let i = 0; i < 0x3000; i += 12) {
      const h = v.getUint32(i, true), o = v.getUint32(i + 4, true), n = v.getUint32(i + 8, true);
      if (!h && !o) break;
      if (o + n > u8.length) throw new Error('HERCULES.FS is damaged or incomplete');
      this.map.set(h, u8.subarray(o, o + n)); this.files.push(u8.subarray(o, o + n));
    }
    if (!this.map.size) throw new Error('Not a HERCULES.FS file');
  }
  has(p) { return this.map.has(hash(normalize(p))); }
  get(p) { const f = this.map.get(hash(normalize(p))); if (!f) throw new Error('Not in HERCULES.FS: ' + p); return f; }
}
const view = u8 => new DataView(u8.buffer, u8.byteOffset, u8.byteLength);

class Palette { // MAP_PSX.CIF: 256 RGB, 4 blend tables [mode][src][dst], 256 light rows, 31 fog rows
  constructor(u8) {
    this.rgb = u8.subarray(0, 768); this.blend = u8.subarray(768, 768 + 0x40000);
    this.light = u8.subarray(0x40300, 0x50300); this.fog = u8.subarray(0x50300, 0x52200);
  }
}

class GameMap { // MAP_PSX.BIN of the side-view levels ("i2.5")
  constructor(u8) {
    const v = this.v = view(u8); this.u8 = u8;
    if (v.getUint32(0, true) !== 0x352e3269) throw new Error('Unsupported map version');
    const rel = o => o + (v.getUint32(o, true) & ~3);
    const nArea = v.getUint16(8, true);
    this.vram = new Uint8Array(0x110000); // 16 pages of 256x256, then the sprite page
    this.upload(0, 0, 1536, 512, rel(0x14)); this.upload(1536, 256, 512, 256, rel(0x18));
    this.uv = rel(0x28);
    let p = 0x30; this.areas = [];
    for (let i = 0; i < nArea; i++, p += 4) this.areas.push(this.area(rel(p)));
    this.nodes = rel(p); this.cells = rel(p + 4); this.lights = rel(p + 8); this.sky = rel(p + 12); this.blocks = p + 16;
    this.nBlocks = v.getUint16(12, true); this.nModels = v.getUint16(14, true); this.faces = rel(0x24);
    this.sections = new Map();
  }
  upload(x, y, w, h, src) {
    for (let j = 0; j < h; j++) for (let i = 0; i < w; i += 256) {
      const page = ((x + i) >> 8) + (y + j >= 256 ? 8 : 0), s = src + j * w + i;
      this.vram.set(this.u8.subarray(s, s + 256), page * 65536 + ((y + j) & 255) * 256);
    }
  }
  area(o) {
    const v = this.v, rows = v.getInt8(o), nSec = v.getInt8(o + 2); let z = 0; const rowZ = [], sec = [];
    for (let i = 0; i < rows; i++) rowZ.push(z += v.getInt32(o + 12 + 4 * i, true));
    for (let i = 0; i < nSec; i++) { const s = o + 12 + rows * 4 + i * 12, g = k => v.getInt16(s + k, true); sec.push({ sector: g(0), count: g(2), start: g(4), span: g(6), from: g(8), to: g(10) }); }
    const n = v.getUint16(o + 8, true), pl = o + 10 + v.getInt16(o + 10, true), place = [];
    for (let i = 0; i < n; i++) { const q = pl + i * 8; place.push({ x: v.getUint16(q, true), y: v.getUint16(q + 2, true), z: v.getUint16(q + 4, true), kind: v.getUint16(q + 6, true) }); }
    return { rows, rowZ, w: v.getInt16(o + 4, true), h: v.getInt16(o + 6, true), sec, place };
  }
  section(a, i) { // grid of rows -> columns -> cells, streamed by sector
    const key = a * 100 + i; let s = this.sections.get(key); if (s) return s;
    const A = this.areas[a], o = A.sec[i].sector * 2048, v = this.v, start = v.getInt16(o, true); let q = o + 2 * ((A.rows + 2) & ~1); const rows = [];
    for (let r = 0; r < A.rows; r++) { const w = v.getInt16(o + 2 + 2 * r, true); rows.push({ w, o: q }); q += w * A.h * 4; }
    this.sections.set(key, s = { start, rows }); return s;
  }
  sectionAt(a, cx) { const S = this.areas[a].sec; let r = 0; S.forEach((s, i) => { if (s.start + s.from <= cx) r = i; }); return this.section(a, r); }
  cell(sec, row, cx, cy) { const R = sec.rows[row], i = cx - sec.start; return !R || i < 0 || i >= R.w || cy < 0 || cy >= this.areas[0].h ? 0 : this.v.getUint32(R.o + (i * this.areas[0].h + cy) * 4, true); }
  node(i) { const o = this.nodes + i * 16, v = this.v, a = v.getUint32(o + 8, true), t = v.getUint16(o + 14, true); return { x: v.getInt32(o, true) / 4096, z: v.getInt32(o + 4, true) / 4096, a: a & 0xfff, a2: (a >> 12) & 0xfff, prev: (a >>> 24) * 16, link: v.getUint16(o + 12, true), base: t & 0x3fff, type: t >> 14 }; }
  block(i) {
    const v = this.v, e = this.blocks - 4 + i * 4, g = e + v.getInt16(e, true) * 4, col = v.getInt16(e + 2, true), nv = this.u8[g + 2], nf = this.u8[g + 3], V = [], F = [];
    for (let k = 0; k < nv; k++) { const w = v.getInt32(g + 4 + k * 4, true); V.push([(w << 24) >> 24, (w << 8) >> 16, w >> 24]); }
    for (let k = 0; k < nf; k++) {
      const q = g + nv * 4 + 8 + k * 8, w = v.getUint32(q, true), t = v.getUint32(q + 4, true);
      F.push({ i: [w & 63, (w >> 6) & 63, (w >> 12) & 63, (w >> 18) & 63], semi: (w >>> 24) & 0x20, flat: w >>> 31, bias: t >>> 24, uv: this.uv + (t & 0xffff), color: t & 255 });
    }
    return { V, F, col: col ? e + 2 + col : 0, big: v.getInt16(g, true) === 1 };
  }
}

// pictures in the map that change: LIST 0 = animated (10002cb0), LIST 1 = sliding (10002d80). Places and widths are in words of two dots
Object.assign(GameMap.prototype, {
  blit(x, y, w, h, get) { for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const X = x + i, Y = y + j; this.vram[((X >> 8) + (Y > 255 ? 8 : 0)) * 65536 + (Y & 255) * 256 + (X & 255)] = get(i, j); } },
  list(n) { const v = this.v, o = this.blocks + (this.nBlocks + this.nModels + (n ? v.getUint16(16, true) : 0)) * 4; return Array.from({ length: v.getUint16(n ? 18 : 16, true) }, (_, i) => { const p = o + i * 4, q = p + v.getInt32(p, true) + (n ? 6 : 0); return { q: q + 12, w: [0, 2, 4, 6, 8, 10].map(k => v.getUint16(q + k, true)), x: 0, y: 0 }; }); },
  animate(tick) { this.moving = this.moving || this.list(0); for (const { q, w: [n, every, x, y, w, h] } of this.moving) if (every && tick % every === 0) { const s = q + (tick / every % n) * w * h * 2; this.blit(x * 2, y, w * 2, h, (i, j) => this.u8[s + j * w * 2 + i]); } },
  slide(n, dx, dy) {
    this.sliding = this.sliding || this.list(1); const s = this.sliding[n]; if (!s) return; const [x, y, w, h, sx, sy] = s.w, at = (X, Y) => this.vram[((X >> 8) + (Y > 255 ? 8 : 0)) * 65536 + (Y & 255) * 256 + (X & 255)];
    s.x = ((s.x + dx) % w + w) % w; s.y = ((s.y + dy) % h + h) % h; this.blit(x * 2, y, w * 2, h, (i, j) => at(sx * 2 + (i + s.x * 2) % (w * 2), sy + (j + s.y) % h));
  },
});

// free-standing model n (1-based), used by objects without a sprite bank: { boxes, parts: [{ V, F, ex }] }; ex = vertices handed to the next model of a chain
GameMap.prototype.model = function (n) {
  if (n < 1 || n > this.nModels) return null; this.mods = this.mods || new Map(); if (this.mods.has(n)) return this.mods.get(n);
  const v = this.v, u = this.u8, e = this.blocks + (this.nBlocks + n - 1) * 4, o = e + v.getInt32(e, true), s8 = k => (u[k] << 24) >> 24, off = [s8(o + 4), v.getInt16(o + 5, true), s8(o + 7)], boxes = [], parts = [];
  for (let i = 0; i < u[o + 2]; i++) { const q = o + 8 + i * 8; boxes.push([v.getInt16(q + 1, true) + off[0], s8(q + 3) + off[1], s8(q) + off[2], v.getUint16(q + 5, true), u[q + 7], u[q + 4]]); }
  let q = o + 10 + u[o + 2] * 8, f = this.faces + v.getUint16(o, true) * 4;
  for (let more = 1; more && parts.length < 20;) { // 10031540: vertices and faces of all parts follow each other
    const V = [], F = [], nv = v.getUint16(q, true), nf = v.getUint16(f, true); more = u[f + 2]; const nx = u[f + 3]; q += 2; f += 4; if (nv > 64) break;
    for (let i = 0; i < nv; i++, q += 4) V.push([v.getInt16(q + 1, true) + off[0], s8(q + 3) + off[1], s8(q) + off[2]]); // free models store depth, width, height (10031ec0)
    for (let i = 0; i < nf; i++, f += 8) { const w = v.getUint32(f, true), t = v.getUint32(f + 4, true); F.push({ i: [w & 63, (w >> 6) & 63, (w >> 18) & 63, (w >> 12) & 63], semi: (w >>> 24) & 0x20, both: ((w >>> 24) & 9) === 9, inner: ((w >>> 24) & 13) === 12, two: w & 0x40000000, flat: t >>> 24, bias: 64, uv: this.uv + (t & 0xffffff), color: t & 255 }); }
    parts.push({ V, F, off, ex: [...u.subarray(f, f + nx)] }); f = (f + nx + 3) & ~3; q += 2;
  }
  const M = { boxes, parts, reach: u[o + 3] }; this.mods.set(n, M); return M;
};

class Bank { // ANIMPSX.BIN
  constructor(u8) { this.u8 = u8; this.v = view(u8); if (this.v.getUint16(0, true) !== 0x3169) throw new Error('Not an animation bank'); this.count = this.v.getUint16(4, true); this.cache = new Map(); }
  frame(n) {
    if (this.cache.has(n)) return this.cache.get(n);
    let f = null; const e = n >= 1 && n <= this.count ? this.v.getInt32(4 + 4 * n, true) : 0;
    if (e) {
      let o = 4 + (e >> 8); const b = this.u8, s8 = k => (b[k] << 24) >> 24, tiles = b[o], boxes = []; const nb = b[o + 1];
      for (let i = 0; i < nb; i++) { const q = o + 2 + i * 6; boxes.push([0, 1, 2, 3, 4, 5].map(k => s8(q + k))); }
      o += 2 + nb * 6; const ox = s8(o + 4), oy = s8(o + 5), edge = [0, 1, 2, 3].map(k => s8(o + k)); let d = o + 6 + tiles * 4, last = null; const T = [];
      for (let i = 0; i < tiles; i++) {
        const q = o + 6 + i * 4, fl = b[q], w = (b[q + 1] & 15) * 8, h = (b[q + 1] >> 1) & 0x78; let u = 0, t = 0;
        if (fl & 0x80) { u = (fl & 15) * 8; t = (fl >> 1) & 0x38; }
        else { // run-length data: 2 ends the tile; 1 or 3..127 repeats the next byte; anything else is a pixel
          const tw = (fl & 3) * 8 + 8, th = (fl & 12) * 2 + 8, px = new Uint8Array(tw * th); let k = 0;
          for (;;) { const c = b[d++]; if (c === 2 || c === undefined) break; if (c === 0 || c > 127) px[k++] = c; else { px.fill(b[d++], k, k + c); k += c; } }
          last = { w: tw, h: th, px, n: k };
        }
        T.push({ x: s8(q + 2) * 2 + ox, y: s8(q + 3) * 2 + oy, w, h, u, v: t, tex: last });
      }
      f = { tiles: T, boxes, ox, oy, edge };
    }
    this.cache.set(n, f); return f;
  }
}

const IDX = [-1, -1, -1, -1, 2, 4, 6, 8], STEP = [7]; // standard IMA step table
for (const s of '8 9 10 11 12 13 14 16 17 19 21 23 25 28 31 34 37 41 45 50 55 60 66 73 80 88 97 107 118 130 143 157 173 190 209 230 253 279 307 337 371 408 449 494 544 598 658 724 796 876 963 1060 1166 1282 1411 1552 1707 1878 2066 2272 2499 2749 3024 3327 3660 4026 4428 4871 5358 5894 6484 7132 7845 8630 9493 10442 11487 12635 13899 15289 16818 18500 20350 22385 24623 27086 29794 32767'.split(' ')) STEP.push(+s);
function decodeSound(u8) { // ESF: "ESF\3", u32 PCM bytes, u16 rate, u8 loop at 12, u8 play with 8 bits at 13
  const v = view(u8); if (v.getUint32(0, true) !== 0x03465345) throw new Error('Not an ESF sound');
  const pcm = new Int16Array((u8.length - 16) * 2); let p = 0, i = 0, n = 0;
  for (let k = 16; k < u8.length; k++) for (const c of [u8[k] >> 4, u8[k] & 15]) {
    const s = STEP[i]; let d = s >> 3; if (c & 4) d += s; if (c & 2) d += s >> 1; if (c & 1) d += s >> 2;
    p = Math.max(-32768, Math.min(32767, c & 8 ? p - d : p + d)); i = Math.max(0, Math.min(88, i + IDX[c & 7])); pcm[n++] = p;
  }
  if (u8[13]) for (let k = 0; k < n; k++) pcm[k] = ~(pcm[k] >> 8) << 8; // Wave_Load 0040f3d0 cuts all effects, but not speech, to 8 bits and turns them over
  return { rate: v.getUint16(8, true), loop: !!u8[12], pcm };
}

const W = 320, H = 240;
// The fixed point arithmetic of HERCULES.EXE: a place is seen in half units, screen points are whole dots
const COS = new Int16Array(4096), SIN10 = new Int32Array(1024), RECIP = new Float64Array(2048); // tables HERCULES.EXE 0x437480 (its quarters are one step out of line), ENG1 0x1005a848, HERCULES.EXE 0xa8e918
{ const q = i => Math.round(4096 * Math.sin(i * Math.PI / 2048)); for (let k = 0; k < 1024; k++) { COS[k] = q(1023 - k); COS[k + 1024] = -q(k); COS[k + 2048] = -q(1023 - k); COS[k + 3072] = q(k); SIN10[k] = Math.max(-32767, Math.min(32767, Math.trunc(32768 * Math.sin(k * Math.PI / 512)))); } for (let i = 1; i < 2048; i++) RECIP[i] = Math.floor(0x40000000 / i); }
const cos = a => COS[a & 4095], sin = a => COS[(a - 1024) & 4095], mul = Math.imul, clamp = (v, a, b) => v < a ? a : v > b ? b : v;
const turned = (ax, ay, az, sx = 0x2000, sy = sx, sz = sx) => { // RotMatrix_B, ScaleMatrix 0040bc30; 4096 = full circle, 0x2000 = natural size
  const a = sin(ax), A = cos(ax), b = sin(ay), B = cos(ay), c = sin(az), C = cos(az), i = b * a >> 12, j = a * B >> 12;
  return [mul(sx, c * i + C * B >> 12) >> 12, mul(sy, C * i - c * B >> 12) >> 12, mul(sz, b * A >> 12) >> 12, mul(sx, c * A >> 12) >> 12, mul(sy, C * A >> 12) >> 12, mul(sz, -a) >> 12, mul(sx, c * j - b * C >> 12) >> 12, mul(sy, C * j + c * b >> 12) >> 12, mul(sz, B * A >> 12) >> 12];
};
const wheeled = (ax, ay, az, s) => { // RotMatrix_A 0040b9e0: the turn about its own axis comes before the tilt; for things with flag 0x4000
  const a = sin(ax), A = cos(ax), b = sin(ay), B = cos(ay), c = sin(az), C = cos(az), i = b * a >> 12, j = -(b * A) >> 12;
  return [C * B >> 12, -(c * B) >> 12, b, C * i + c * A >> 12, C * A - c * i >> 12, -(a * B) >> 12, C * j + c * a >> 12, a * C - c * j >> 12, B * A >> 12].map(v => mul(s, v) >> 12);
};
const PLAIN = turned(0, 0, 0), EDGE = [new Float64Array(6), new Float64Array(6)], PX = new Int32Array(4), PY = new Int32Array(4), PU = new Int32Array(4), PV = new Int32Array(4);

class Renderer {
  constructor(map, pal, level) {
    this.m = map; this.p = pal; this.fog = FOG[level]; this.px = new Uint8Array(W * H); this.list = []; this.cells = []; this.dusk = 128; this.blk = new Map(); this.bg = 0; this.ring = level === 6 || level === 7; this.hall = level === 7; this.tint = map.u8[0x2c];
    const v = map.v; this.nodes = Array.from({ length: (map.cells - map.nodes) >> 4 }, (_, i) => { const o = map.nodes + i * 16, t = v.getUint16(o + 14, true), w = v.getUint32(o + 8, true); return { id: i, x: v.getInt32(o, true), z: v.getInt32(o + 4, true), w, a: w & 0xfff, link: v.getUint16(o + 12, true), base: t & 0x3fff, type: t >> 14 }; });
  }
  get tint() { return this.even * this.dusk >> 7; } set tint(v) { this.even = v; } // 10005a60: a screen fade (dusk, of 128) also lowers the light of see-through things
  aim(cam) { // World_SelectVisible 1002f840. cam: x, y, z of the camera, cy = screen height of its axis, py, pz = height and depth of Hercules
    const A = this.m.areas[0], cx = cam.x >> 6; this.cam = cam; this.sec = this.ring ? this.m.section(0, 0) : this.m.sectionAt(0, clamp(cx, 0, A.w - 1));
    const n = this.nodeOf(cam.x, cam.py, cam.pz), f = cam.x & 63, prev = (n.w >>> 24) * 16, a = (((n.a - prev) << 20 >> 20) * f >> 6) + (this.ring ? 32 : 0) + prev & 0xfff, C = cos(a), S = sin(a); let X = n.x, Z = n.z;
    if (!n.type) { const s = (clamp(cx, this.sec.start, this.sec.start + this.sec.rows[0].w - 1) - n.base) * 64; X += cos(n.a) * s; Z += sin(n.a) * s; }
    this.X = X + C * f; this.Z = Z + S * f; this.Y = Math.floor(cam.y); this.a = -(a === 1 ? 0 : a); this.C = cos(this.a); this.S = sin(this.a); this.far = Math.floor(cam.z); this.from = new Map();
  }
  begin(cam) { this.list.length = this.cells.length = 0; this.px.fill(this.bg); this.aim(cam); }
  nodeOf(x, y, z) { const m = this.m, A = m.areas[0], r = clamp((z + 64) >> 7, 0, A.rows - 1), R = this.sec.rows[r]; return this.nodes[m.v.getUint16(m.cells + ((m.cell(this.sec, r, this.sec.start + clamp((x >> 6) - this.sec.start, 0, R.w - 1), clamp(y >> 6, 0, A.h - 1)) >>> 11) & 0x1fff) * 4, true)]; }
  // where the points of a piece of the path are counted from, seen from the camera: straight pieces from their first column, bends from the middle of the bend
  origin(L, bend, th) {
    const key = L.id * 8192 + (bend ? (th & 4095) + 1 : 0), old = this.from.get(key); if (old) return old; const x = L.x - this.X >> 6, z = L.z - this.Z >> 6, C = this.C, S = this.S, e = mul(x, C) - mul(z, S) | 0, g = mul(x, S) + mul(z, C) | 0; let o;
    if (bend) o = [((e >> 6) + cos(th + 1024) * 652 >> 11) & ~1, 0, ((g >> 6) + cos(th) * 652 >> 12) * 2 - this.far * 2]; else o = [(e >> 17) & ~1, 0, ((g >> 18) - this.far) * 2]; this.from.set(key, o); return o;
  }
  spot(x, y, z) { // 10032300, 10032130: place -> half units from the eye; yaw is left behind for models
    x = Math.floor(x); if (this.ring) x = ((x - 64) & 4095) + 64; y = Math.floor(y) - this.Y; z = Math.floor(z); const n = this.nodeOf(x, y + this.Y, z), L = this.nodes[n.link], s = x - n.base * 64;
    if (!n.type) { const a = -(L.a + this.a), o = this.origin(L, 0, 0); this.yaw = a; return a & 0xfff ? this.view(turned(0, a, 0), o, s, y, z) : [o[0] + s * 2, y * 2, o[2] + z * 2]; }
    const th = (L.w >>> 24) + this.a, o = this.origin(L, 1, th), r = z - 652; this.yaw = -s - th; return [o[0] + (cos(s + th + 1024) * r >> 12) * 2, y * 2, o[2] + (sin(s + th + 1024) * r >> 12) * 2];
  }
  view(m, o, x, y, z) { return [(m[0] * x + m[1] * y + m[2] * z >> 12) + o[0], (m[3] * x + m[4] * y + m[5] * z >> 12) + o[1], (m[6] * x + m[7] * y + m[8] * z >> 12) + o[2]]; }
  see(X, Y, Z) { if (Z < 1) Z = 1; const q = Math.floor(0x1400000 / Z); return [Math.floor(q * X / 65536) + 160, Math.floor(q * Y / 65536) + this.cam.cy, Z / 2]; } // api_gte_rtps: screen x, y and the depth in whole units
  project(n, s, y, z) { return this.see(...this.spot(n ? s + n.base * 64 : s, y, z)); }
  nodeAt(cx, r, cy) { return this.ring ? null : this.nodeOf(cx << 6, cy << 6, r << 7); }
  world() { // World_Draw 1002da90: rows from far to near, columns from the middle outwards, cells up and then down as far as the map says something can be seen
    const A = this.m.areas[0], ring = this.ring, hall = this.hall, up = ring ? 16 : 10, shift = ring ? hall ? 2 : -2 : 0, ccx = this.cam.x - 32 >> 6, ccy = (this.Y - 32 >> 6) + 2, lim = ring ? [32, 32] : [24, 24];
    let r = ring ? 2 : Math.max(6, Math.trunc((this.far + 0x180) / 128) + 5);
    for (let n = ring ? 2 : 6; n--;) {
      if (--r >= A.rows) continue; if (r < 0) break; const R = this.sec.rows[r];
      for (const left of [0, 1]) {
        let i = left + (ring && !hall ? left ? 17 - 2 * r : 16 - 2 * r : 0); const end = left + lim[left]; this.wide = false; this.side = left;
        for (; i < end; i++) {
          const last = this.wide, col = ring ? ((left ? -i : i) + ccx & 63) + 2 : (left ? -i : i) + ccx; if (!ring && (col < this.sec.start || col >= this.sec.start + R.w)) break;
          this.high = false; for (let k = 0; k < up; k++) { const y = ccy - k; if (y + shift < 0 || y + shift >= A.h) break; const w = this.m.cell(this.sec, r, col, y); if (!(w & 0x7fe)) { if (w & 0x80000000) break; } else { k += this.piece(w, r, col, y); if (this.high && k > 2) break; } }
          this.high = false; for (let k = 1; k < up; k++) { const y = ccy + k; if (y + shift < 0 || y + shift >= A.h) break; const w = this.m.cell(this.sec, r, col, y); if (!(w & 0x7fe)) { if (w & 1) break; } else { k += this.piece(w, r, col, y); if (this.high && k > 1) break; } }
          if (last && !ring) break;
        }
        lim[left] = i + 2;
      }
    }
  }
  piece(w, r, col, cy) { // one cell of the map, 1002df20; returns 1 when it was a piece of double size
    const m = this.m, bi = (w >>> 1) & 0x3ff; let B = this.blk.get(bi); if (!B) this.blk.set(bi, B = m.block(bi)); if (!B.V.length) return 0;
    const at = m.cells + ((w >>> 11) & 0x1fff) * 4, n = this.nodes[m.v.getUint16(at, true)], lamp = m.v.getUint16(at + 2, true), flip = !(w & 1), rz = m.areas[0].rowZ[r], y = cy * 64 - this.Y; let P, z4;
    if (!n.type) { // 1002e3b0
      const a = -(n.a + this.a), o = this.origin(n, 0, 0), x = (col - n.base) * 64;
      if (!a) {
        const X = o[0] + x * 2, Y = y * 2, Z = o[2] + rz * 2, s = this.see(X, Y, Z); if ((s[1] & 0xffff) > 0xf0) this.high = true; if ((s[0] & 0xffff) > 0x140) this.wide = true; if (Z < 0xc0) return 0; z4 = Z >> 2;
        P = B.V.map(v => this.see(X + (flip ? 64 - v[0] : v[0]) * 2, Y + v[1] * 2, Z + v[2] * 2)); // 1002e600
      } else {
        const M = turned(0, a - 1, 0), q = this.view(M, o, x + 32, y, rz), s = this.see(...q); if (this.side ? s[0] < 0 : s[0] > 0x140) this.wide = true; if (q[2] < 0x100) return 0; z4 = q[2] >> 2;
        P = B.V.map(v => this.see(...this.view(M, o, x + (flip ? 64 - v[0] : v[0]), y + v[1], rz + v[2]))); // 1002e6c0
      }
    } else { // 1002e7a0, double size 1002ef60
      const th = ((n.w >>> 12) & 0xfff) + this.a, o = this.origin(this.nodes[n.link], 1, th), s = (col - n.base + 16) * 64 + th, bent = (u, v, d) => { d += rz - 652; return [o[0] + (cos(s + u) * d >> 12) * 2, (y + v) * 2, o[2] + (sin(s + u) * d >> 12) * 2]; };
      const q = bent(64, B.big ? 32 : -y, 0); z4 = q[2] >> 2; if (!B.big) { if ((this.see(q[0], y * 2, q[2])[1] & 0xffff) > 0xf0) this.high = true; if (z4 < 0x40) return 0; }
      P = B.V.map(v => this.see(...(B.big ? bent((64 - v[0]) * 2, v[1] * 2 + 32, v[2]) : bent(flip ? 64 - v[0] : v[0], v[1], v[2])))); // 1002ea50, 1002f340, 1002f120
    }
    const fog = clamp(z4 - 64 >> this.fog[1], 0, this.fog[0]);
    for (const f of B.F) {
      const a = P[f.i[0]], b = P[f.i[1]], c = P[f.i[2]], cr = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]); if (flip ? cr < 0 : cr > 0) continue;
      const v = B.V[f.i[0]]; this.cells.push({ key: z4 + f.bias - 64, q: [a, b, c, P[f.i[3]]], f, fog, light: f.semi ? lamp & 8 || !n.type ? this.light(w, flip, v[0], v[1]) : this.tint : 128 });
    }
    return B.big && n.type ? 1 : 0;
  }
  // light of a map cell. The PC version looks at the red part only, and only for see-through faces and sprites
  shade(i) { return i < 512 && i & 64 ? (i & 63) * 4 * this.dusk >> 7 : this.tint; } // 10005a60: eight rows of 64 steps, red in every other one
  light(cell, flip, x, y) { // 1002ed10; x, y as stored in the block
    const m = this.m, w = m.v.getUint16(m.cells + ((cell >>> 11) & 0x1fff) * 4 + 2, true), k = (w & 7) * 64; if (w & 8) return this.shade(k + ((w & 0x3fc0) >> 6));
    const o = m.lights + (w >> 4) * 4, [b0, b1, b2, b3] = m.u8.subarray(o, o + 4), T = Math.trunc; if (flip) { const t = T(x * (b1 - b0) / 64) + b0; return this.shade(k + (T((T(x * (b3 - b2) / 64) - t + b2) * (32 - y) / 64) + t >> 2)); }
    const t = (x * (b0 - b1) >> 6) + b1; return this.shade(k + ((((x * (b2 - b3) >> 6) - t + b3) * (32 - y) >> 6) + t >> 2));
  }
  // sprite with its feet at path position x, height y, depth z. o: sy = height scale, ang = turn (1024 = full circle), flat = [x turn, y turn], cut/above = hide what is above (below) y - cut, glow = brightness (128 = the level's own)
  sprite(frame, x, y, z, mirror, size = 1, mix, o, sy = size, turn) {
    if (!frame || Math.floor(z) - this.far < 32) return; if (typeof o !== 'object') o = { lit: o, sy, ang: turn }; const at = this.spot(x, y, z); if (o && o.off) this.shift(at, o.off); const z4 = Math.trunc(at[2] / 4); if (z4 < 1 || z4 > 0x480) return;
    const light = mix === undefined ? 128 : o && o.lit !== undefined ? o.lit : (this.tint * (o && o.glow !== undefined ? o.glow : 128)) >> 7 & 255; // & 255: strong light rolls over, 100312f3. Flags 0x600 ask for the light of the place (100311a0), but 10032300 keeps the upper half of a 13 bit number for it, always 0, and so all sprites have the mean light
    this.list.push({ key: z4 + (o && o.deep || 0), sp: frame, p: this.see(...at), at, mirror, size, mix, o, light });
  }
  card(frame, e, mix) { this.sprite(frame, e.x, e.y, e.z, e.flip, e.size, mix, { flat: [e.ax || 0, e.ay || 0], ang: e.az || 0, off: e.off }); } // sprite turned in the frame of the camera (10030a20)
  shift(p, o) { p[0] += o[0] * this.C - o[2] * this.S >> 12; p[1] += Math.floor(o[1]); p[2] += o[0] * this.S + o[2] * this.C >> 12; return p; } // entity flag 0x1000: +0x14..0x18, half units along the axes of the map
  // a free model stands stiff in the frame of its place (10032810). o: turns ax, ay, az, size, M2 and k = shape to blend with, mix = see-through
  model(M, x, y, z, mirror, turn = 0, o = {}) { if (!M || Math.floor(z) - this.far < 32) return; const deep = Math.trunc(this.spot(x, y, z)[2] / 4); if (deep > 0 && deep <= 0x440) /* 100313e0 */ this.solid(M, { x, y, z, ax: o.ax, ay: o.ay, az: turn * 512 / Math.PI + (o.az || 0), size: o.size, mirror, glow: o.glow, wheel: o.wheel, mean: o.mean }, o.k ? o.M2 : null, o.k); }
  faces(part, P, mirror, key, semi, light = this.tint, mean) { // Model_DrawParts 10031540; the first face lies on top. mean: flag 0x40, the depth of all four corners instead of two
    for (let i = part.F.length - 1; i >= 0; i--) {
      const f = part.F[i], q = f.i.map(k => P[k]); if (q.some(k => !k) || f.inner && !this.torn) continue; const away = (a, b, c) => { const cr = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]); return mirror ? cr > 0 : cr < 0; };
      if (!f.both && !semi && away(q[0], q[1], q[2]) && !(f.two && !away(q[1], q[3], q[2]))) continue; /* a bent face also counts when only its second half looks this way */ this.list.push({ key: key || Math.min(0x4bf, mean ? (q[0][2] + q[1][2] + q[2][2] + q[3][2]) / 8 | 0 : (q[0][2] + q[3][2]) / 4 | 0), q, f, fog: 0, semi, light });
    }
  }
  // points of a model. e: x, y, z, size, turns ax, ay, az (1024 = full circle, applied z, x, y), off = shift; part2 and k: shape to blend with (0..1)
  points(part, e, part2, k) {
    const T = this.spot(e.x, e.y, e.z), s = Math.round((e.size === undefined ? 1 : e.size) * 256), M = (e.wheel ? wheeled : turned)(Math.round((e.ax || 0) * 4), this.yaw + Math.round((e.ay || 0) * 4), Math.round((e.az || 0) * 4), s << 5), o = part.off || [0, 0, 0], d = Math.round((k || 0) * 256); if (e.off) this.shift(T, e.off); for (let i = 0; i < 3; i++) T[i] += o[i] * s >> 7; // 10031d30
    return part.V.map((v, i) => { const w = part2 && part2.V[i], [a, b, c] = w ? v.map((n, j) => ((w[j] - n) * d >> 8) + n) : v; return this.see(...this.view(M, T, (e.mirror ? o[0] - a : a - o[0]), b - o[1], c - o[2])); }); // 100318d0, 10031a70
  }
  // draws a whole arena model; links = [vertex, exported point] pairs taken from out, which also collects this model's own exported points. Returns the last part's points
  solid(M, e, M2, k, links, out, key) {
    let P, at = 0; const put = part => { P = this.points(part, e, M2 && M2.parts[at], k); if (links && !at) for (const [i, j] of links) P[i] = out[j]; if (out) for (const i of part.ex) out.push(P[i]); this.faces(part, P, e.mirror, key, undefined, e.glow === undefined ? this.tint : this.tint * e.glow >> 7 & 255, e.mean); at++; }; M.parts.forEach(put); return P;
  }
  end() { // DrawOTag 0x0040ac60: far to near; of equal depth the map lies underneath and what was made first on top
    const all = this.cells.reverse().concat(this.list).sort((a, b) => b.key - a.key); for (const e of all) e.draw ? e.draw() : e.sp ? this.drawSprite(e) : this.quad(e); this.cells.length = 0; return this.px;
  }
  drawSprite({ sp, p, at, mirror, size, mix, o, lit = 128, light = lit, turn }) { // mix: blend table 0..3, undefined = solid
    const z4 = Math.max(1, p[2] >> 1), one = v => Math.floor(Math.round(v * 256) * 160 / z4), k = one(size), kh = o && o.sy !== undefined ? one(o.sy) : k, bl = mix === undefined ? -1 : mix * 65536, s = mirror ? -1 : 1, ang = Math.round(turn || o && o.ang || 0), flat = o && o.flat; let top = 0, end = H; // 10003f60
    if (o && o.cut !== undefined) { const c = clamp(this.see(at[0], at[1] - Math.floor(o.cut) * 2, at[2])[1], 0, 239); if (o.above) end = c; else top = c; } // 100058e0
    const M = flat && turned(Math.round(flat[0] * 4), Math.round(flat[1] * 4), ang * 4, Math.round(size * 256) << 5, Math.round((o.sy === undefined ? size : o.sy) * 256) << 5), C = SIN10[(ang + 256) & 1023] * 2, S = SIN10[ang & 1023] * 2, bx = p[0] + (sp.ox * k >> 8) * s, by = p[1] + (sp.oy * kh >> 8), same = !flat && !ang && k === 256 && kh === 256 ? 0 : 1; // the origin of a turned picture does not turn, 100048b0
    for (let i = sp.tiles.length - 1; i >= 0; i--) {
      const t = sp.tiles[i]; if (!t.tex) continue; const l = (t.x - sp.ox) * s, r = l + t.w * s, u = t.y - sp.oy, d = u + t.h; let P;
      if (flat) { const y = sp.oy + (o.dip || 0); P = [[l, u], [r, u], [l, d], [r, d]].map(([X, Y]) => this.see(...this.view(M, at, sp.ox * s + X, y + Y, 0))); } // 10030a20
      else if (ang) P = [[l, u], [r, u], [l, d], [r, d]].map(([X, Y]) => { X = X * k >> 8; Y = Y * kh >> 8; return [(C * X - S * Y >> 16) + bx, (S * X + C * Y >> 16) + by]; });
      else { const x0 = (l * k >> 8) + bx, x1 = (r * k >> 8) + bx, y0 = (u * kh >> 8) + by, y1 = (d * kh >> 8) + by; P = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]]; } // 10004010, 10004650
      const a = t.u - (mirror && !same ? 1 : 0), b = t.u + t.w - (mirror || same ? 1 : 0), c = t.v, e = t.v + t.h - same; this.poly(P, [[a, c], [b, c], [a, e], [b, e]], t.tex, bl, 0, 0, light, top, end);
    }
  }
  quad({ q, f, fog, semi, light }) {
    let tex = null, mode = 0, U = q;
    if (!f.flat) { const v = this.m.v, u = this.m.u8, o = f.uv, tp = v.getUint16(o + 6, true); if (o + 12 > u.length) return; U = [[u[o], u[o + 1]], [u[o + 4], u[o + 5]], [u[o + 8], u[o + 9]], [u[o + 10], u[o + 11]]]; tex = ((tp & 0x1f) >> 1) * 65536; mode = (tp >> 5) & 3; }
    this.poly(q, U, tex, f.semi || semi ? mode * 65536 : -1, fog, f.color, light);
  }
  tri(a, b, c, A, B, C, ...rest) { this.poly([a, b, c], [A, B, C], ...rest); }
  // 0040d420 (solid), 0040cc50 (fog), 0040e680 and 0040dd70 (see-through, which has light but no fog): follows the left and the right edge from the highest corner down, dot by dot between them. Left and upper dots belong to the shape, right and lower ones do not
  poly(P, U, tex, bl, fog, color, light = 128, top = 0, end = H) { // tex: offset into the texture memory, a picture { w, h, px } or null for one colour
    const n = P.length; let t = 0, y1 = -1e9, x0 = 1e9, x1 = -1e9;
    for (let i = 0; i < n; i++) { const j = n === 4 && i > 1 ? 5 - i : i, x = PX[i] = Math.floor(P[j][0]), y = PY[i] = Math.floor(P[j][1]); PU[i] = U[j][0]; PV[i] = U[j][1]; if (y < PY[t]) t = i; if (y > y1) y1 = y; if (x < x0) x0 = x; if (x > x1) x1 = x; }
    const exact = (bl < 0 || light === 128) && n === 4 && PX[0] === PX[3] && PX[1] === PX[2] && PY[0] === PY[1] && PY[2] === PY[3] && PX[0] <= PX[1] && PU[0] === PU[3] && PU[1] === PU[2] && PV[0] === PV[1] && PV[2] === PV[3] && PU[1] - PU[0] === PX[1] - PX[0] && PV[2] - PV[0] === PY[2] - PY[0]; if (exact) top = 0; // copied dot for dot, 0040cab0 and 0040c8f0, which know no upper limit
    let y = PY[t]; if (y1 - y >= 0x800 || x1 - x0 >= 0x800 || x1 < 0 || x0 >= W || y >= end || y1 < top) return; if (y < top) y = top; if (y1 > end) y1 = end;
    const L = EDGE[0], R = EDGE[1], px = this.px, pic = tex && tex.px, src = pic || this.m.vram, wide = pic ? tex.w : 256, off = pic ? 0 : tex, F = this.p.fog, fo = (fog - 1) * 256, D = this.p.blend, G = this.p.light, dark = light * 256;
    L[4] = R[4] = -1e9; L[5] = R[5] = t;
    for (; y < y1; y++) {
      for (let s = 0; s < 2; s++) { const E = EDGE[s]; while (E[4] <= y) { const a = E[5], b = s ? a + 1 === n ? 0 : a + 1 : a ? a - 1 : n - 1, h = PY[b] - PY[a], d = y - PY[a]; if (h > 0) { const c = RECIP[h] / 16384; E[3] = exact ? 65536 : Math.floor((PV[b] - PV[a]) * c); const sx = Math.floor((PX[b] - PX[a]) * c), su = Math.floor((PU[b] - PU[a]) * c); E[0] = PX[a] * 65536 + d * sx; E[1] = PU[a] * 65536 + d * su; E[2] = PV[a] * 65536 + d * E[3]; if (s) { RX = sx; RU = su; } else { LX = sx; LU = su; } } E[4] = PY[b]; E[5] = b; } }
      const A = R[0] > L[0] ? L : R, B = A === L ? R : L; let a = A[0] >> 16, b = B[0] >> 16; const w = b - a;
      if (w > 0 && b >= 0 && a < W) {
        const c = RECIP[w] / 0x40000000, du = exact ? 65536 : Math.floor((B[1] - A[1]) * c), dv = Math.floor((B[2] - A[2]) * c); let u = A[1], v = A[2]; if (a < 0) { u -= a * du; v -= a * dv; a = 0; } if (b > W) b = W;
        for (let i = y * W + a, z = y * W + b; i < z; i++, u += du, v += dv) {
          let c = tex === null ? color : src[off + ((v >> 16) & 255) * wide + ((u >> 16) & 255)]; if (!c) continue;
          if (bl < 0) px[i] = fog ? F[fo + c] : c; else px[i] = D[bl + (light === 128 ? c : G[dark + c]) * 256 + px[i]];
        }
      }
      L[0] += LX; L[1] += LU; L[2] += L[3]; R[0] += RX; R[1] += RU; R[2] += R[3];
    }
  }
}
let LX = 0, LU = 0, RX = 0, RU = 0; // steps of the two edges of poly
const api = { LEVELS, hash, normalize, Archive, Palette, GameMap, Bank, Renderer, decodeSound, W, H };
if (typeof module !== 'undefined') module.exports = api; else root.Herc = api;
})(this);
