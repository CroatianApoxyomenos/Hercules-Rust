// Engine of the three into-the-screen running levels (ENG3.DLL): map, camera, renderer, entities, Hercules, HUD.
// Written from the behaviour read in ENG3.DLL; addresses name the function or table. Units: 1 = one map unit, positions of entities are 16.16.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', H = node ? require('./herc.js') : root.Herc, G = node ? require('./engine.js') : root.HercGame;
const F = 65536, W = 320, HH = 240, RUNS = { 2: 'GAUNTLET', 8: 'CYCLOPS', 10: 'TORMENT' }, CHECK = [0x1003b900 + 0x90, 10];
const cos = a => Math.cos(a * Math.PI / 2048), sin = a => Math.sin(a * Math.PI / 2048), sx12 = a => (a << 20) >> 20, rnd = n => n > 0 ? Math.floor(Math.random() * n) : 0;
const SIN = Int16Array.from({ length: 4096 }, (_, i) => Math.round(Math.sin(i * Math.PI / 2048) * 4096)), si = a => SIN[a & 4095], co = a => SIN[a + 1024 & 4095]; // table 0x100407b4: the way and the camera are reckoned in whole numbers, places as 20.12
const wave = i => Math.round(32767 * Math.sin((i & 1023) * Math.PI / 512)); // table 0x10038688
const isRun = l => RUNS[l] !== undefined;
const proj = (X, Y, d, cy, near = 1) => { let z = Math.floor(d * 2); if (z < 1 && (near || !z)) z = 1; const q = (0x1400000 / z) | 0; return [160 + (Math.imul(q, Math.floor(X * 2)) >> 16), cy + (Math.imul(q, Math.floor(Y * 2)) >> 16), z / 2]; }; // gte_rtps 0040b920 (near) and gte_rtpt 0040b320: twice the size, 32-bit products that wrap close to the camera

class RunMap { // MAP_PSX.BIN "i1.a" (Map_Load 1001a930, 1001aa30)
  constructor(u8) {
    const v = this.v = new DataView(u8.buffer, u8.byteOffset, u8.byteLength); this.u8 = u8; if (v.getUint32(0, true) !== 0x612e3169) throw new Error('Unsupported map version');
    const rel = this.rel = o => o + (v.getUint32(o, true) & ~3), u16 = o => v.getUint16(o, true), s16 = o => v.getInt16(o, true), nArea = u16(10), nPath = u16(12); this.nBlocks = u16(8); this.nModels = u16(14);
    this.vram = new Uint8Array(0x110000); this.upload(0, 0, 1536, 512, rel(0x18)); this.upload(1536, 256, 512, 256, rel(0x1c)); this.faces = rel(0x28); this.uv = rel(0x2c); this.areas = [];
    let p = 0x38; for (let i = 0; i < nArea; i++, p += 4) { const o = p + (v.getUint32(p, true) & ~1); this.areas.push({ cols: u16(o), rows: u16(o + 2), cells: o + 4 }); }
    this.mats = rel(p + 4); this.lights = rel(p + 8); this.blocks = p + 16; p = this.blocks + (this.nBlocks + this.nModels) * 4; this.anims = []; this.scrolls = [];
    for (let i = 0; i < u16(16); i++, p += 4) this.anims.push(p + v.getUint32(p, true)); for (let i = 0; i < u16(18); i++, p += 4) this.scrolls.push({ o: p + v.getUint32(p, true), x: 0, y: 0 });
    this.tracks = []; for (let i = 0; i < u16(20); i++, p += 4) this.tracks.push(this.track(p)); this.surf = p - 4; this.paths = [];
    for (let i = 0, o = rel(0x30); i < nPath; i++, o += 16) {
      const at = k => o + k + s16(o + k), l = at(6), layers = [], kids = [], place = []; for (let k = 0; k < u8[l]; k++) layers.push({ area: this.areas[u8[l + 1 + k * 2]], y: ((u8[l + 2 + k * 2] << 24) >> 24) * 32 });
      for (let k = at(8); u8[k] !== 255; k++) kids.push(u8[k]); for (let k = 0, q = at(14); k < u16(o + 12); k++, q += 8) place.push({ x: u16(q), y: u16(q + 2), z: u16(q + 4), kind: u16(q + 6) });
      this.paths.push({ parent: u8[o], row: u8[o + 1], back: u8[o + 2], ahead: u8[o + 3], turn: u16(o + 4), layers, kids, place, codes: at(10), rows: layers[0].area.rows });
    }
    for (const q of this.paths) this.lay(q);
  }
  upload(x, y, w, h, src) { H.GameMap.prototype.upload.call(this, x, y, w, h, src); }
  track(p) { // 1001b650: points of a camera track
    const v = this.v, o = p + (v.getUint32(p, true) & ~3), n = v.getUint16(o, true), P = []; for (let i = 0, q = o + 4; i < Math.max(1, n); i++, q += 16) P.push({ x: v.getUint16(q, true), z: v.getUint16(q + 2, true), y: v.getUint16(q + 4, true), hw: v.getUint16(q + 6, true), h2: v.getUint16(q + 8, true), low: v.getInt8(q + 10), far: v.getInt8(q + 12) }); return P;
  }
  along(t, x) { // limits and settings of track t at x: z0, z1, low (raises the picture), far (more rows)
    const P = this.tracks[t]; if (!P) return null; let i = 1; x = Math.max(0, x); while (i < P.length && x >= P[i].x) i++; const a = P[i - 1], b = P[i] || a, k = b.x === a.x ? 0 : Math.trunc((x - a.x) * F / (b.x - a.x)), m = (p, q) => p + ((q - p) * k >> 16);
    return { z0: m(a.z - a.hw, b.z - b.hw) - 0x300, z1: m(a.z + a.hw, b.z + b.hw) - 0x300, low: m(a.low, b.low), far: m(a.far, b.far) };
  }
  lay(p) { // 10022790: where every row of the path lies in the world, on whole units; code 1 and -1 are bends of 128 units on a radius of 1304
    const N = p.nodes = [], put = (x, z, a, base, type, a0) => N.push({ x: x & -4096, z: z & -4096, a, base, type, a0 }); let x = 0, z = 0, a = 0;
    if (p.parent !== 0x7f) { const q = this.paths[p.parent].nodes[p.row], d = q.type ? 0 : (p.row - q.base) * 128; x = q.x + si(q.a) * d; z = q.z + co(q.a) * d; a = q.a + p.turn; }
    put(x, z, a, 0, 0, a); let base = 0, d = 0, n = 0, step = 0x20, from = 1; const code = i => this.v.getInt8(p.codes + i);
    for (let i = 1; i < p.rows; i++) {
      const c = code(i); if (!c) { put(x, z, a, base, 0, a); x &= -4096; z &= -4096; from = i + 1; step = 0x20; if (n++ > 0x20) { x += si(a) * (d + 0x7e); z += co(a) * (d + 0x7e); d = 0; n = 0; base = i; } else d += 0x80; }
      else if (c === code(i + 1)) { const b = a + step * c; step = 0x40; x += si(a) * (d + 0x7c); z += co(a) * (d + 0x7c); a = b; put(x, z, a, from, c, N[from - 1].a); d = 4; }
      else { const b = a + c * 0x18; step = 0x18; x += si(a) * (d + 0x70); z += co(a) * (d + 0x70); a = b; put(x, z, a, i, 0, N[i - 1].a); d = 0; base = i; }
    }
  }
  cell(area, row, col) { return row < 0 || col < 0 || row >= area.rows || col >= area.cols ? 1 : this.v.getUint32(area.cells + (row * area.cols + col) * 4, true); }
  ground(x, y, z, p) { // 1001b2e0: distance up and down to the ground, 0x7fff = none
    if (x < 0) x = 0x80; const zz = (z + 0x300) & 0xffff, col = zz >> 7, sub = (zz >> 1) & 63; let down = 0x7fff, up = 0x7fff;
    for (const l of this.paths[p].layers) {
      const w = this.cell(l.area, x >> 7, col); if (w & 1) continue; const e = this.blocks - 2 + ((w >>> 1) & 0x3ff) * 4, o = this.v.getInt16(e, true); if (!o) continue;
      const h = this.height(e + o, w & 0x1000000 ? 63 - sub : sub, (x >> 1) & 63); if (h < 0) continue; const d = l.y - 2 * h + ((w >> 24) & ~1) * -2 - y + 0x40; if (d < 0) up = -d; else down = Math.min(down, d);
    }
    return { up, down };
  }
  height(o, a, b) { // 1001b100
    const u = this.u8, c = u[o], q = o + 1, mul = [4, 8, 16, 32, 64], mask = [63, 31, 15, 7, 3], cnt = [1, 2, 4, 8, 16], val = k => (u[k] & 0x3f) * 2, n = c & 15, s = c >> 4, f = (a & mask[n]) * mul[n];
    let k = q + ((mul[n] * a) >> 8); if (s) k += ((mul[s - 1] * b) >> 8) * (cnt[n] + 1); if (u[k] & 0x80) return -1; if (u[k] & 0x40) return val(k); const h = val(k) + (((val(k + 1) - val(k)) * f) >> 8); if (!s) return h;
    const r = k + cnt[n] + 1; if (u[r] & 0x80) return -1; const g0 = u[r] * 2, g = g0 + (((val(r + 1) - g0) * f) >> 8); return h + (((g - h) * (b & mask[s - 1]) * mul[s - 1]) >> 8);
  }
  surface(x, y, z, p) { // 1001b4a0: number of the surface at a point
    const X = (x - 64) & 0xffff, Z = (z + 0x300) & 0xffff, mul = [4, 8, 16, 32, 64], cnt = [1, 2, 4, 8, 16], v = this.v;
    for (const l of this.paths[p].layers) {
      if (Z >> 7 >= l.area.cols || X >> 7 >= l.area.rows) continue; const w = this.cell(l.area, X >> 7, Z >> 7), k = v.getUint16(this.mats + ((w >>> 11) & 0x1fff) * 4, true); if (!k) continue;
      const o = this.surf + k * 4 + v.getInt32(this.surf + k * 4, true), h = v.getUint16(o, true), a = (h >> 4) & 15, b = h >> 8, c = h & 15; let q = 0;
      if (a) q += (((0x7f - (X & 0x7f)) >> 1) * mul[a]) >> 8; if (b) q += ((mul[b] * ((l.y + ((w >> 24) & ~1) * -2 - y + 0x40) >> 1)) >> 8) * cnt[a]; if (c) q += ((mul[c] * ((Z >> 1) & 63)) >> 8) * cnt[b] * cnt[a]; return v.getInt8(o + 2 + q) & 0xffff;
    }
    return 0;
  }
  model(n) { // free-standing model: { off, boxes, parts: [{ V, F, ex }] }
    if (n < 1 || n > this.nModels) return null; this.mods = this.mods || new Map(); if (this.mods.has(n)) return this.mods.get(n); const M = H.GameMap.prototype.model.call(Object.assign(Object.create(this), { mods: new Map() }), n), e = this.blocks + (this.nBlocks + n - 1) * 4, o = e + this.v.getInt32(e, true), s8 = k => this.v.getInt8(o + k);
    M.off = [s8(4), this.v.getInt16(o + 5, true), s8(7)]; M.size = this.u8[o + 3]; for (const p of M.parts) for (const q of p.V) for (let i = 0; i < 3; i++) q[i] -= M.off[i]; // the shift is applied after turning (100246e0)
    this.mods.set(n, M); return M;
  }
  animate(tick) { // Bg_AnimateTextures 10008050: pictures of water and fire
    const v = this.v; for (const o of this.anims) { const n = v.getUint16(o, true), t = v.getUint16(o + 2, true), x = v.getUint16(o + 4, true), y = v.getUint16(o + 6, true), w = v.getUint16(o + 8, true), h = v.getUint16(o + 10, true); if (t && tick % t === 0) this.patch(x, y, w, h, o + 12 + (((tick / t) | 0) % n) * w * h * 2); }
  }
  scroll(i, dx, dy) { // 10008120: copies a picture to its place, shifted a little further each time
    const s = this.scrolls[i]; if (!s) return; const g = k => this.v.getUint16(s.o + k, true), X = g(6), Y = g(8), w = g(10), h = g(12), sx = g(14), sy = g(16), D = this.vram, at = (x, y) => ((x >> 7) + (y >> 8) * 8) * 65536 + (y & 255) * 256 + (x & 127) * 2; s.x = (s.x + dx + w) % w; s.y = (s.y + dy + h) % h;
    for (let j = 0; j < h; j++) for (let k = 0; k < w; k++) { const a = at(X + k, Y + j), b = at(sx + (k + s.x) % w, sy + (j + s.y) % h); D[a] = D[b]; D[a + 1] = D[b + 1]; }
  }
  patch(x, y, w, h, src) { const X = x * 2, D = this.vram; for (let j = 0; j < h; j++) for (let i = 0; i < w * 2; i++) { const a = X + i, b = y + j, page = (a >> 8) + (b >= 256 ? 8 : 0); D[page * 65536 + (b & 255) * 256 + (a & 255)] = this.u8[src + j * w * 2 + i]; } }
}
RunMap.prototype.block = H.GameMap.prototype.block;

class RunView { // the frame: an ordering table filled from back to front, later entries of one depth lie underneath
  constructor(map, pal, rows) { this.m = map; this.p = pal; this.px = new Uint8Array(W * HH); this.ot = []; this.blk = new Map(); this.clear = 0; this.rows = rows; this.dusk = 128; }
  get tint() { return this.m.u8[0x34] * this.dusk >> 7; } // 1000aaa0: the common light of the level, 0x59 in Torment; a screen fade (dusk, of 128) lowers it
  begin(c) { // 10022070; c: path, x, y, z, dist, high (screen offset), shake
    this.c = c; const p = this.m.paths[c.path], l = c.x >> 7, u = c.x & 127, n = p.nodes[Math.min(p.rows - 1, Math.max(0, l) + 1)], o = p.nodes[Math.min(p.rows - 1, Math.max(0, l))], a = o.a + ((sx12(n.a - o.a) * u) >> 7); let X = n.x, Z = n.z;
    if (!n.type) { const d = (l - n.base + 1) * 128; X += si(n.a) * d; Z += co(n.a) * d; }
    this.a = a; this.s = si(a); this.k = co(a); this.X = X + this.s * u + this.k * c.z; this.Z = Z + this.k * u - this.s * c.z; this.Y = (c.shake | 0) + c.y - 0x74; this.cy = c.high - 0x8a; this.px.fill(this.clear); this.ot.length = 0;
  }
  put(i, q) { (this.ot[i] = this.ot[i] || []).push(q); }
  at(path, x, y, z, row = x >> 7, thing) { // 10024bb0 for a thing, 10020b60 and 10021200 for a piece of road: the origin of the piece from the camera, cut to whole units, then the turned place in it, all twice the size
    const N = this.m.paths[path].nodes, n = N[Math.max(0, Math.min(N.length - 1, row))], b = N[n.base], w = thing || n.type ? 6 : 12, dx = (n.type ? b : n).x - this.X >> w, dz = (n.type ? b : n).z - this.Z >> w, C = this.k, S = this.s, p = Math.imul(dx, C) - Math.imul(dz, S) | 0, q = Math.imul(dx, S) + Math.imul(dz, C) | 0, s = x - n.base * 128; let X, Z;
    if (!n.type) { const t = n.a - this.a; X = (p >> 23 - w & -2) + ((co(t) * z + si(t) * s) * 2 >> 12); Z = ((q >> 24 - w) + this.c.dist) * 2 + ((co(t) * s - si(t) * z) * 2 >> 12); }
    else { const k = n.type, u = n.a0 - this.a, t = u + k * Math.trunc(s / 2), r = 1304 - k * z; X = ((p >> 6) + k * co(u) * 1304 >> 11 & -2) + (-k * co(t) * r >> 12) * 2; Z = ((q >> 6) - k * si(u) * 1304 >> 11 & -2) + this.c.dist * 2 + (k * si(t) * r >> 12) * 2; }
    return [...proj(X / 2, y - this.Y, Z / 2, this.cy), X / 2, Z / 2];
  }
  map(spans, fog) { for (const s of spans) for (let r = s.from; r < s.to; r++) for (const l of this.m.paths[s.path].layers) if (r >= 0 && r < l.area.rows) this.row(s.path, r, l, fog); }
  row(pi, r, l, fog) { // 100204c0, 100206f0
    const m = this.m, p = m.paths[pi], mid = ((this.c.z + 0x40) >> 7) + 6, bend = p.nodes[r].type;
    for (const left of [0, 1]) for (let i = left, end = 8 + left; i < end; i++) { // from the middle to the right, then to the left, up to the first piece that starts beside the picture
      const col = left ? mid - i : mid + i; if (col < 0 || col >= l.area.cols) break; const w = m.cell(l.area, r, col); if (w & 1) { i += (w >> (left ? 6 : 1)) & 31; continue; } const bi = (w >>> 1) & 0x3ff; if (!bi) continue; let B = this.blk.get(bi); if (!B) this.blk.set(bi, B = m.block(bi)); if (!B.V.length) continue;
      const mir = w & 0x1000000, y0 = l.y + ((w >> 24) & ~1) * -2, z0 = col * 128 - 0x2c0, o = this.at(pi, r * 128, y0, z0, r), mt = m.v.getUint16(m.mats + 2 + ((w >>> 11) & 0x1fff) * 4, true); if (bend) { if (!(mt & 8) && o[2] < 16) continue; /* 10021a10; the kind of one light only (10021390) is always drawn */ } else if (left ? o[0] < 0 || o[0] > 0x160 : o[0] > 0x140 || o[0] < -0x20) end = i + 1;
      const P = B.V.map(v => this.at(pi, r * 128 + v[2] * 2, y0 + v[1] * 2, z0 + (mir ? v[0] : -v[0]) * 2, r)), oz = o[2] / 2 | 0, key = 0x22 + Math.max(0x80, Math.min(0x7fe, 0x7ff - oz)), f = Math.max(1, Math.min(fog[0], (oz - 64) >> fog[1]));
      for (const g of B.F) { const q = g.i.map(k => P[k]); if (q.some(k => !k)) continue; const c = this.nclip(q[0], q[1], q[2]); if (mir ? c > 0 : c < 0) continue; this.put(key - g.bias, { q, g, fog: f, light: g.semi ? this.shade(mt, B.V[g.i[0]], mir) : 0x80 }); }
    }
  }
  nclip(a, b, c) { return (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]); }
  shade(mt, v, mir) { // red part of the vertex colour, the only part the PC rasteriser looks at (0040dd70), table 1000aaa0; corners 10020ed0, 10021a10
    let i = mt >> 6 & 255; if (!(mt & 8)) { const o = this.m.lights + (mt >> 4) * 4, u = this.m.u8, x = v[0] * 2 + 64, z = v[2]; let a = u[o], b = u[o + 1], c = u[o + 2], d = u[o + 3]; if (mir) { [a, b, c, d] = [b, a, d, c]; } const p = a + Math.trunc((b - a) * x / 128), q = c + Math.trunc((d - c) * x / 128); i = p + Math.trunc((q - p) * z / 64) >> 2; } return this.step(i + (mt & 7) * 64);
  }
  step(i) { return i & 64 ? (i & 63) * this.dusk >> 5 : this.tint; } // rows of 64 steps, red in every other one
  tileLight(pi, x, z) { // 10023b00: the light of the ground, half of the way to the common light. The original counts the rows from the end of the path, so it is the light of another place
    const a = this.m.paths[pi].layers[0].area, X = x - 64, Z = z + 0x300, i = (a.rows - (X >> 7) - 1) * a.cols + (Z >> 7), w = i < 0 || i >= a.rows * a.cols ? 0 : this.m.v.getUint32(a.cells + i * 4, true), mt = this.m.v.getUint16(this.m.mats + 2 + ((w >>> 11) & 0x1fff) * 4, true), u = this.m.u8, m = (u[0x34] + u[0x35] + u[0x36]) / 3 * this.dusk >> 7; let v = mt >> 4;
    if (!(mt & 8)) { const o = this.m.lights + v * 4, p = ((u[o] - u[o + 1]) * (Z & 127) >> 7) + u[o + 1], q = ((u[o + 2] - u[o + 3]) * (Z & 127) >> 7) + u[o + 3]; v = ((q - p) * (X & 127) >> 7) + p; } return this.step((mt & 7) * 64 + Math.max(0, Math.min(63, ((v - m) * 128 >> 8) + m >> 2)));
  }
  // e: entity already placed on the screen (sx, sy, otz); f: frame of its bank
  sprite(e, f, light) { // 10009030, 10009740, 100099b0
    if (!f) return; const kx = e.df & 0x40000000 || e.mode === 6 ? e.sc : (160 * e.sc / e.otz) | 0, ky = e.df & 0x80 ? e.mode === 6 ? e.ys : (160 * e.ys / e.otz) | 0 : kx, k = 0x820 - (e.otz & ~3), C = wave(e.rz + 256) * 2, S = wave(e.rz) * 2, m = e.df & 0x10 ? -1 : 1, mix = e.df & 4 ? e.df & 3 : -1, clip = e.df & 0x10000 ? this.cut(e) : null;
    const ox = e.sx + (f.ox * kx >> 8) * m, oy = e.sy + (f.oy * ky >> 8), same = kx === 256 && ky === 256 && !e.rz; // the origin of a turned picture does not turn
    for (const q of f.tiles) { if (!q.tex) continue; const l = (q.x - f.ox) * m, t = q.y - f.oy, x0 = l * kx >> 8, x1 = (l + q.w * m) * kx >> 8, y0 = t * ky >> 8, y1 = (t + q.h) * ky >> 8, P = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]].map(([x, y]) => e.rz ? [ox + (C * x - S * y >> 16), oy + (S * x + C * y >> 16)] : [ox + x, oy + y]); this.put(k, { P, t: q, mix, light, clip, same: same ? m : 0 }); }
  }
  shadow(e, f, light) { // 100231a0: the same picture laid flat on the ground e.gy below
    if (!f) return; const fl = e.df & 0x10, k = 0x820 - (e.otz & ~3), d = e.otz * 2, X = (e.sx - 160) * d / 320, Y = (e.sy - this.cy) * d / 320 + e.gy, pt = (x, y, near = 0) => proj(X + x, Y, d - y, this.cy, near);
    for (const q of f.tiles) if (q.tex) { const x0 = fl ? -q.x : q.x, x1 = fl ? -q.x - q.w : q.x + q.w; this.put(k, { P: [pt(x0, q.y), pt(x1, q.y), pt(x0, q.y + q.h), pt(x1, q.y + q.h, 1)], t: q, mix: 0, light: 0, clip: null }); }
  }
  card(e, f, light) { // 10023440: the picture as a stiff card turned in space (shadows and mirror images of Hercules and others)
    if (!f) return; const A = Math.PI / 512, a = e.rx * A, b = e.ry * A, c = e.rz * A, sx = Math.sin(a), cx = Math.cos(a), sy = Math.sin(b), cy = Math.cos(b), sz = Math.sin(c), cz = Math.cos(c), k = e.sc / 256, ky = e.df & 0x80 ? e.ys / 256 : k, fl = e.df & 0x10, s = e.df & 0x40000 ? e.lim : 0, clip = e.df & 0x10000 ? this.cut(e) : null;
    const pt = (x, y, near = 0) => { x *= k; y = (y + s) * ky; const X = x * cz - y * sz, y1 = x * sz + y * cz, Y = y1 * cx, Z = y1 * sx; return proj(e.vx0 + X * cy + Z * sy, e.vy0 + Y, e.vz0 - X * sy + Z * cy, this.cy, near); };
    for (const q of f.tiles) if (q.tex) { const x0 = fl ? -q.x : q.x, x1 = fl ? -q.x - q.w : q.x + q.w; this.put(0x820 - (e.otz & ~3), { P: [pt(x0, q.y), pt(x1, q.y), pt(x0, q.y + q.h), pt(x1, q.y + q.h, 1)], t: q, mix: e.df & 4 ? e.df & 3 : -1, light, clip }); }
  }
  cut(e) { const y = Math.max(0, Math.min(239, proj(0, (e.y >> 16) - e.lim - this.Y, e.vz0, this.cy)[1])); return e.df & 0x20000 ? [0, y] : [y, HH]; } // 1000a760
  model(e, M, light, M2) { // 10023d90, Model_DrawParts 10023ef0; M2 and e.lerp: blend with another shape
    if (!M) return null; if (e.sx < 0 || e.sx > 0x140 || e.sy < 0 || e.sy > 0xf0) { const f = v => ((v * 160 / e.otz | 0) * M.size) >> 8, x = f(e.sc), y = e.df & 0x80 ? f(e.ys) : x; if (e.sx < -x || e.sx > x + 0x140 || e.sy < -y || e.sy > y + 0xf0) return null; } // 10024a00
    const A = Math.PI / 512, a = e.rx * A, b = e.ry * A + e.yaw * Math.PI / 2048, c = e.rz * A, sx = Math.sin(a), cx = Math.cos(a), sy = Math.sin(b), cy = Math.cos(b), sz = Math.sin(c), cz = Math.cos(c), k = e.sc / 256, ky = e.df & 0x80 ? e.ys / 256 : k, kz = e.df & 0x80 ? e.zs / 256 : k;
    const T = [e.vx0 + M.off[0] * k, e.vy0 + M.off[1] * ky, e.vz0 + M.off[2] * kz], fog = Math.max(1, Math.min(0x1d, e.otz >> 5)), semi = e.df & 4, four = e.df & 0x40, all = []; let P;
    M.parts.forEach((part, at) => {
      const Q = M2 && M2.parts[at]; P = part.V.map((v, i) => { const w = Q && Q.V[i], t = e.lerp / 256, x = (w ? v[0] + (w[0] - v[0]) * t : v[0]) * k, y = (w ? v[1] + (w[1] - v[1]) * t : v[1]) * ky, z = (w ? v[2] + (w[2] - v[2]) * t : v[2]) * kz;
        const X = x * cz - y * sz, y1 = x * sz + y * cz, Y = y1 * cx - z * sx, Z = y1 * sx + z * cx; return proj(T[0] + X * cy + Z * sy, T[1] + Y, T[2] - X * sy + Z * cy, this.cy); });
      for (const g of part.F) { const q = g.i.map(i => P[i]); if (q.some(i => !i)) continue; if (!g.both && this.nclip(q[0], q[1], q[2]) > 0 && !(g.two && this.nclip(q[1], q[3], q[2]) <= 0)) continue; const z = four ? (q[0][2] + q[1][2] + q[2][2] + q[3][2]) / 8 : (q[0][2] + q[3][2]) / 4; this.put(0x820 - Math.min(0x7fe, z | 0), { q, g: semi ? { ...g, semi: 1 } : { ...g, semi: 0 }, fog, light }); }
    });
    return P;
  }
  end() { for (const l of this.ot) if (l) for (let i = l.length - 1; i >= 0; i--) this.draw(l[i]); return this.px; }
  draw(o) { // same: a picture of natural size, copied dot for dot (100090e0)
    if (o.paint) return o.paint(this); if (o.t) { const t = o.t, a = t.u - (o.same < 0 ? 1 : 0), b = t.u + t.w - (o.same > 0 ? 0 : 1), d = t.v + t.h - (o.same ? 0 : 1), [y0, y1] = o.clip || [0, HH]; return this.poly(o.P, [[a, t.v], [b, t.v], [a, d], [b, d]], t.tex, o.mix < 0 ? -1 : o.mix * 65536, 0, 0, o.light & 255, y0, y1); }
    this.quad({ q: o.q, f: o.g, fog: o.g.semi ? 0 : o.fog, light: o.light & 255 });
  }
  box(x, y, w, h, u0, v0, base) { const px = this.px, V = this.m.vram; for (let j = Math.max(0, -y); j < h && y + j < HH; j++) for (let i = Math.max(0, -x); i < w && x + i < W; i++) { const c = V[base + ((v0 + j) & 255) * 256 + ((u0 + i) & 255)]; if (c) px[(y + j) * W + x + i] = c; } }
}
RunView.prototype.poly = H.Renderer.prototype.poly; RunView.prototype.quad = H.Renderer.prototype.quad;
const api = { RunMap, RunView, RUNS, CHECK, isRun, cos, sin, sx12, rnd, wave, F }; if (node) module.exports = api; else root.HercRun = api;
})(this);
