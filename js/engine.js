// Playable prototype of the side-view engine: movement rules follow ENG1.DLL's player states; level tables are read from the player's own ENG1.DLL.
(function (root) {
'use strict';
const H = typeof module !== 'undefined' ? require('./herc.js') : root.Herc;
class Tables { // the few data tables needed from ENG1.DLL
  constructor(u8, [addr, value] = [0x10068af0 + 7 * 0x48, 11]) { // a known value tells whether this is the analysed file
    this.u8 = u8; const v = this.v = new DataView(u8.buffer, u8.byteOffset, u8.byteLength), pe = v.getUint32(60, true);
    if (v.getUint16(0, true) !== 0x5a4d || v.getUint32(pe, true) !== 0x4550) throw new Error('Not a DLL file');
    this.base = v.getUint32(pe + 52, true); this.sec = []; const n = v.getUint16(pe + 6, true), s = pe + 24 + v.getUint16(pe + 20, true);
    for (let i = 0; i < n; i++) { const q = s + i * 40; this.sec.push([v.getUint32(q + 12, true), v.getUint32(q + 16, true), v.getUint32(q + 20, true)]); }
    if (this.u16(addr) !== value) throw new Error('This DLL is a different version from the one analysed');
  }
  off(a) { const r = a - this.base; for (const [va, n, p] of this.sec) if (r >= va && r < va + n) return r - va + p; return -1; }
  u32(a) { const o = this.off(a); return o < 0 ? 0 : this.v.getUint32(o, true); }
  u16(a) { const o = this.off(a); return o < 0 ? 0 : this.v.getUint16(o, true); }
  s16(a) { return (this.u16(a) << 16) >> 16; }
  byte(a) { const o = this.off(a); return o < 0 ? 0 : this.u8[o]; }
  str(a) { let s = '', c; while (s.length < 80 && (c = this.byte(a++))) s += String.fromCharCode(c); return s; }
  bankPath(i) { return this.str(this.u32(0x1005cee0 + i * 20)); }
  start(l) { const a = this.u32(0x1005a690 + l * 0x18 + 12); return { x: this.u16(a), y: this.u16(a + 2), z: this.byte(a + 4) * 128 }; }
  level(l) { for (let a = 0x10068af0; this.u16(a) !== 999; a += 0x48) if (this.u16(a) === l) return k => this.u32(a + k); throw new Error('No tables for level ' + l); }
}

// Player scripts at these ENG1 addresses hold (frame, ticks) pairs; negative frames are commands.
const ANIM = { idle: 0x10053830, run: 0x10053a20, stop: 0x10053b90, turn: 0x10053c00, jump: 0x10053cc0, runJump: 0x10053d10, land: 0x10053da0, fall: 0x10053df8, punch: 0x10054078, grab: 0x10054680, climb: 0x100546b0, laneIn: 0x10053a90, laneOut: 0x10053ac8, laneInEnd: 0x10053bb0, laneOutEnd: 0x10053bc8 };
const F = 65536;
class Game {
  constructor(archive, tables, level, difficulty = 0) { // difficulty: 0 easy, 1 medium, 2 hard
    this.difficulty = difficulty; this.ar = archive; this.t = tables; this.level = level; this.tick = 0; const dir = 'O:\\' + H.LEVELS[level] + '\\';
    this.map = new H.GameMap(archive.get(dir + 'MAP_PSX.BIN')); this.pal = new H.Palette(archive.get(dir + 'MAP_PSX.CIF')); this.r = new H.Renderer(this.map, this.pal, level);
    this.banks = new Map(); this.d = tables.level(level);
    this.skyFn = { 1: c => [c.x >> 2, ((c.y - 592) / 3) | 0], 3: c => [c.x >> 2, (c.y >> 2) - 48], 5: c => [c.x >> 2, ((c.y - 592) / 5) | 0], 6: () => null, 7: () => null, 9: () => null, 11: c => [c.x >> 3, (c.y >> 2) - 64] }[level]; this.lens = LENS[level] || LENS[0];
    if (!this.skyFn) throw new Error('This level is not rebuilt yet');
    const s = tables.start(level); this.p = { x: s.x * F, y: s.y * F, z: s.z, vx: 0, target: 0, acc: 0, dec: 0x8000, vy: 0, left: false, state: 'fall', max: 0x40000 };
    this.cam = { x: this.r.ring ? s.x : Math.max(160, s.x), y: s.y - 84 }; this.play('fall'); this.ents = this.spawn(); this.tick = 0; this.lastX = this.p.x;
  }
  nearest([r, g, b]) { let best = 0, d = 1e9; const c = this.pal.rgb; for (let i = 0; i < 256; i++) { const e = (c[i * 3] - r) ** 2 + (c[i * 3 + 1] - g) ** 2 + (c[i * 3 + 2] - b) ** 2; if (e < d) { d = e; best = i; } } return best; }
  bank(i) { if (!this.banks.has(i)) { const p = this.t.bankPath(i) + '\\ANIMPSX.BIN'; this.banks.set(i, i && this.ar.has(p) && this.ar.get(p).length > 8 ? new H.Bank(this.ar.get(p)) : null); } return this.banks.get(i); }
  // every map placement whose type has an animation; enemies stand and animate, they have no behaviour yet
  spawn() {
    const out = [], pt = this.d(0x40);
    for (const q of this.map.areas[0].place) {
      const e = pt + q.kind * 10, type = this.t.u16(e + 8), kind = type & 0x7000, id = type & 0xfff; let a, bank;
      if (kind === 0) { const r = this.d(0x18) + id * 16; a = this.t.u32(r); bank = this.t.byte(r + 12); }
      else if (kind === 0x4000 || kind === 0x2000) { const r = this.d(kind === 0x4000 ? 0x20 : 0x28) + id * 8; a = this.t.u32(r); bank = this.t.byte(r + 6); }
      else continue;
      if (!a || !bank) continue; out.push({ x: q.x + this.t.s16(e), y: q.y + this.t.s16(e + 2), z: q.z + this.t.s16(e + 4), type, bank, a, i: 0, left: 0, frame: 0, flip: !!(this.t.u16(e + 6) & 0x1000), tag: this.t.u16(e + 6) & 63, mark: this.t.u16(e + 6) });
    }
    return out;
  }
  step(e) { // simplified Anim_Step for entities: frames and the commands that matter for looks
    if (e.left-- > 0) return; const ARG = { [-0x29]: 1, [-0x28]: 1, [-0x27]: 1, [-0x1f]: 1, [-0x12]: 1, [-0x11]: 1, [-0x10]: 1, [-9]: 1 }; let dur = this.t.s16(e.a);
    for (let n = 0; n < 64; n++) { const c = this.t.s16(e.a + ++e.i * 2); if (c >= 0) { e.frame = c; e.left = dur; return; } if (c === -1) e.i = 0; else if (c === -9) dur = this.t.s16(e.a + (e.i + 1) * 2); else if (c === -0x12) e.bank = this.t.byte(e.a + (e.i + 1) * 2); else if (c === -0x1f && this.shed && e.x !== undefined) this.shed(e, this.t.u16(e.a + (e.i + 1) * 2)); else if (c === -3) e.flip = !e.flip; else if (c === -6 || c === -7 || c === -8) { if (e.temp) { e.dead = true; return; } e.i = 0; } if (ARG[c]) e.i++; }
  }
  play(name) { const p = this.p; p.anim = name; p.a = ANIM[name]; p.i = -1; p.left_ = 0; p.loop = 0; p.done = false; this.animate(); }
  animate() {
    const p = this.p; if (--p.left_ >= 0) return;
    for (let n = 0; n < 64; n++) { p.i++; const c = this.t.s16(p.a + p.i * 4), a = this.t.s16(p.a + p.i * 4 + 2); if (c > 0) { p.frame = c; p.left_ = a; return; } if (c === -13) p.bank = a; else if (c === -2) p.loop = p.i; else if (c === -1) p.i = p.loop; else if (c === -3 || c === -4 || c === -8 || c === 0) { p.done = true; p.i--; return; } }
  }
  lap(x) { return this.r.ring ? ((x - 64) & 4095) + 64 : x; } // arenas are 4096 round
  floor(x, y, z) { // Collision_FloorHeight: distance down and up to the ground, or null
    x = this.lap(x);
    const m = this.map, A = m.areas[0], row = Math.min(A.rows - 1, (z + 63 & 0xffff) >> 7), sec = m.sectionAt(0, x >> 6), Y = y - 32, zz = 63 - (((z + 63) >> 1) & 63); let down = null, up = null, end = A.h - 1; if (Y < 0 || Y >> 6 >= A.h) return { down, up }; // z is taken without its sign: in front of the first row counts the last one
    for (let c = Y >> 6; c < A.h; c++) { const h = this.colHeight(m.cell(sec, row, x >> 6, c), x & 63, zz); if (h >= 0 && c * 64 - h - Y >= 0) { down = c * 64 - h - Y; end = c; break; } }
    for (let c = end; c >= 0; c--) { const h = this.colHeight(m.cell(sec, row, x >> 6, c), x & 63, zz); if (h >= 0 && h - c * 64 + Y >= 0) { up = h - c * 64 + Y; break; } }
    return { down, up };
  }
  colHeight(w, x, z) {
    const m = this.map, i = (w >>> 1) & 0x3ff; if (!i) return -1; let B = this.r.blk.get(i); if (!B) this.r.blk.set(i, B = m.block(i)); if (!B.col) return -1;
    if (w & 1) x = 63 - x; const u = m.u8, c = u[B.col], q = B.col + 1, mul = [4, 8, 16, 32, 64], mask = [63, 31, 15, 7, 3], cnt = [1, 2, 4, 8, 16], val = k => (u[k] & 0x3f) * 2;
    const nx = c & 15, sx = c >> 4, fx = (x & mask[nx]) * mul[nx]; let k = q;
    if (sx) k += ((mul[sx - 1] * z) >> 8) * (cnt[nx] + 1); k += (mul[nx] * x) >> 8;
    if (u[k] & 0x80) return -1; if (u[k] & 0x40) return val(k);
    const a = val(k) + (((val(k + 1) - val(k)) * fx) >> 8); if (!sx) return a;
    const r = k + cnt[nx] + 1, b = val(r) + (((val(r + 1) - val(r)) * fx) >> 8), nz = sx - 1; return a + (((b - a) * (z & mask[nz]) * mul[nz]) >> 8);
  }
  land(reach, falling) { const p = this.p, f = this.floor(p.x >> 16, p.y >> 16, p.z); if (f.up !== null && f.up <= reach) { p.y = ((p.y >> 16) - f.up) * F; return true; } if (f.down !== null && f.down <= (falling ? 0 : reach)) { p.y = ((p.y >> 16) + f.down) * F; return true; } return false; }
  update(k) { // k: left, right, up, down, jump, jumpPressed, punchPressed; one call = 1/30 s
    const p = this.p, dir = k.right - k.left, air = p.state === 'jump' || p.state === 'fall', ox = p.x; this.tick++;
    if (p.state === 'grab') { if (p.done) { p.state = 'jump'; p.climb = true; p.vy = 0xc0000; p.vx = 0x40000; p.max = 0x40000; this.play('climb'); } }
    else if (p.state === 'lane') this.lane(k);
    else if (!air && p.state !== 'punch' && this.laneStart(k)) this.lane(k);
    else if (!air && p.state !== 'punch') {
      if (k.punchPressed) { p.state = 'punch'; p.vx = 0; this.play('punch'); }
      else if (k.jumpPressed) { const run = p.state === 'run'; p.max = run ? p.vx : 0x40000; p.state = 'jump'; p.vy = JUMP.v; p.climb = false; this.play(run ? 'runJump' : 'jump'); }
      else if (dir) { if (p.state !== 'run' || p.left !== dir < 0) { p.state = 'run'; p.left = dir < 0; p.vx = 0x40000; this.play('run'); } p.vx = Math.min(0x80000, p.vx + 0x8000); }
      else if (p.state === 'run') { p.state = 'stop'; p.vx = 0; this.play('stop'); }
      else if (p.done) { p.state = 'idle'; this.play('idle'); }
    } else if (p.state === 'punch') { if (p.done) { p.state = 'idle'; this.play('idle'); } }
    if (p.state === 'jump' || p.state === 'fall') {
      if (p.climb && p.state === 'jump') p.vx = 0x40000; else if (dir) { p.left = dir < 0; p.vx = Math.min(p.max || 0x40000, p.vx + 0x8000); } else p.vx = Math.max(0, p.vx - 0x8000);
      if (p.state === 'jump') { if (!k.jump && !p.climb) p.vy = Math.max(0, p.vy - 0xc000); p.vy -= p.climb ? 0x10000 : JUMP.g; if (p.vy <= 0) { p.vy = 0; p.state = 'fall'; p.climb = p.edge = false; } else p.y -= p.vy; if (!p.climb) this.grab(); }
      else { p.vy = Math.min(0xd0000, p.vy + (p.edge ? 0x8000 : 0x6000)); p.y += p.vy; if (this.land(((p.vy >> 16) + (Math.abs(p.x - this.lastX) >> 16)) * 2 + 16, true)) { p.state = 'land'; p.vx = 0; p.vy = 0; this.play('land'); } else this.grab(); }
    }
    if (p.vx) p.x += p.left ? -p.vx : p.vx; const lim = this.map.areas[0].w * 64 - 32; if (!this.r.ring) p.x = Math.max(32 * F, Math.min(lim * F, p.x));
    if (!p.climb && p.state !== 'grab' && this.wall((p.x >> 16) + (p.left ? -28 : 28), p.y >> 16)) p.x = ox;
    if ((p.state === 'run' || p.state === 'idle' || p.state === 'stop') && !this.land((d => d < 4 ? d + 4 : d + 2)(Math.abs(p.x - ox) >> 16))) { p.max = p.state === 'run' ? 0x80000 : 0x40000; p.edge = true; p.state = 'fall'; p.vy = 0x40000; this.play('fall'); }
    this.sunk();
    this.lastX = ox; this.animate(); this.follow();
    if (this.constructor === Game) for (const e of this.ents) if (Math.abs(e.x - this.cam.x) < 420) this.step(e);
  }
  sunk() { // end of Player_ApplyVertical (10019d70) and 100170c0: below the map he is put on its last row and springs up again; it costs nothing
    const p = this.p, h = this.map.areas[0].h * 64; if ((p.y >> 16) <= h) return false; p.y = h * F; Object.assign(p, { state: 'jump', vy: 0x80000, climb: false, max: 0x40000 }); this.play('jump'); return true;
  }
  follow() { // Camera_Follow 1002fb70
    const f = this.focus, p = f ? { ...this.p, y: this.p.y + f.y * F, left: false } : this.p, c = this.cam, ease = (tab, d) => { let n = 0; while (n < 20 && this.t.u16(tab + n * 2) < Math.abs(d)) n++; return d < 1 ? -n : n; };
    const side = [1, 3, 5].includes(this.level) || c.z !== undefined /* Medusa: 1002fb70 brings the camera to his depth */, z = p.z - 320 + (this.zoomNow || 0) + (f ? f.z : 0), out = this.lens[0] + Math.floor(this.sway || 0) + Math.trunc(((this.p.y >> 16) - c.y) * (side && c.z !== undefined ? 320 / (this.p.z - c.z) : 320 / (320 - (this.zoom || 0)))), d = Math.max(0x20 - out, out - 0xd8), k = d > 0 && !this.r.ring ? Math.min(512, (d + 16) * 16) / 256 : 1; // hurry when he leaves the picture
    if (side && c.z === undefined) c.z = z; for (let i = 0; i < 2; i++) { let n = this.deepen ? this.deepen() : 0; c.x += ease(0x1005e058, ((p.x >> 16) - c.x) * 2 + (p.left ? -1 : 1) * this.lens[2]); if (side && this.stiff) c.z = z; else if (side) c.z += n = ease(0x1005e0a8, (z - c.z) * 2); if (i && n & 1) break; c.y += ease(0x1005e080, Math.floor((((p.y >> 16) - c.y) * 2 - 104) * k) - (this.lens[1] - 104) + (this.lift || 0)); }
    if (!this.r.ring) c.x = Math.max(this.camMin || 160, Math.min(this.map.areas[0].w * 64 - 160, c.x)); c.y = Math.max(124, Math.min(this.map.areas[0].h * 64 - 64, c.y));
  }
  flags(x, y) { const f = this.t.u16(this.d(0x44) + this.attr(x, y, this.p.z) * 2); return f & 0x8000 ? 0 : f; }
  grab() { // an edge marked 0x1000 or 0x2000, 36 px ahead and 48 px up, is caught and climbed
    const p = this.p; if (!(this.flags((p.x >> 16) + (p.left ? -36 : 36), (p.y >> 16) - 48) & 0x3000)) return;
    p.x = (((p.x >> 16) & ~63) + (p.left ? 24 : 40)) * F; p.y = ((((p.y >> 16) - 8) & ~63) + 24) * F; p.vx = p.vy = 0; p.state = 'grab'; this.play('grab');
  }
  corridor() { // depth range open at this spot: flag 0x10 = this lane and the one behind, 0x20 = this lane and the one in front
    const p = this.p, f = this.flags(p.x >> 16, p.y >> 16); let lo = p.z, hi = p.z; const add = z => { lo = Math.min(lo, z); hi = Math.max(hi, z + 128); };
    if (f & 0x10) add(p.z & 0x7f80); if (f & 0x20) add((p.z - 64) & 0x7f80); return [lo, hi];
  }
  laneStart(k) { const p = this.p; if (!k.up && !k.down) return false; const [lo, hi] = this.corridor(); if (!(k.up && p.z < hi) && !(k.down && p.z > lo)) return false; p.state = 'lane'; p.deep = !!k.up; p.vx = 0; p.range = [lo, hi]; this.play(k.up ? 'laneIn' : 'laneOut'); return true; }
  lane(k) {
    const p = this.p; if ((p.deep ? k.down : k.up)) { p.deep = !p.deep; this.play(p.deep ? 'laneIn' : 'laneOut'); }
    const now = this.corridor(); p.range = [Math.min(p.range[0], now[0]), Math.max(p.range[1], now[1])];
    const speed = this.t.s16(0x10055240 + this.level * 4 + (p.deep ? 0 : 2)), old = p.z; p.z += p.deep ? speed : -speed; const lim = p.deep ? p.range[1] : p.range[0]; let end = false;
    if (p.deep ? p.z >= lim : p.z <= lim) { p.z = lim; end = true; } else if (!k.up && !k.down && (old >> 7) !== (p.z >> 7)) { p.z = (p.deep ? p.z : p.z + 127) & ~127; end = true; }
    if (!this.land(speed + 8)) { p.z = Math.round(p.z / 128) * 128; p.state = 'fall'; p.edge = true; p.vy = 0x40000; p.max = 0x40000; this.play('fall'); return; }
    if (end) { p.state = 'stop'; this.play(p.deep ? 'laneInEnd' : 'laneOutEnd'); }
  }
  attr(x, y, z) { // surface attribute of a point, looked up in the level's flag table (10020d30, z without its sign as in floor)
    x = this.lap(x);
    const m = this.map, A = m.areas[0], row = Math.min(A.rows - 1, (z & 0xffff) + 64 >> 7), w = m.cell(m.sectionAt(0, x >> 6), row, x >> 6, (y + 32) >> 6), i = (w >>> 24) & 0x7f; if (!i) return 0;
    const v = m.v, o0 = this.attrBase, e = o0 - 4 + i * 4; let q = e + v.getInt32(e, true); if (q < 0 || q + 2 > m.u8.length) return 0; const h = v.getUint16(q, true); q += 2; if (!h) return m.u8[q];
    const mul = [4, 8, 16, 32, 64], cnt = [1, 2, 4, 8, 16], nx = h & 15, ny = (h >> 4) & 15, nz = h >> 8, X = (x & 63), Yy = (y + 32) & 63, Z = ((z + 63) >> 1) & 63;
    const M = n => n ? mul[n] : 0, C = n => cnt[n]; q += (M(nx) * X >> 8) + (M(ny) * Yy >> 8) * C(nx) + (M(nz) * Z >> 8) * C(nx) * C(ny); return m.u8[q];
  }
  get attrBase() { const v = this.map.v, u = i => v.getUint16(i, true); return this.map.blocks + 4 * (u(10) + u(12) + u(14) + u(16) + u(18)); }
  solid(x, y) { return this.flags(x, y) & 1; }
  wall(x, y) { return this.solid(x, y - 32) || this.solid(x, y - 16); }
  view() { const p = this.p, c = this.cam; return { x: c.x, y: c.y, z: c.z === undefined ? p.z - 320 : c.z, h: 320, cx: 160, cy: this.lens[0], py: p.y >> 16, pz: p.z }; }
  draw() {
    const p = this.p, r = this.r, c = this.cam; r.begin(this.view());
    const back = CLEAR[this.level], at = this.skyFn(c); if (at) { r.px.fill(this.nearest(at[1] < back[0] ? back[1] : back[2])); this.sky(...at); } else this.arenaScene(r); r.world();
    const layer = e => (e.type & 0x7000) === 0x2000 ? 0 : (e.type & 0x7000) === 0x4000 ? 1 : 2; // at one depth effects lie under objects and those under actors (10005370); of one kind the older place in the pool lies on top
    const him = () => { const b = this.bank(p.bank), at = [p.x >> 16, p.y >> 16, p.z]; if (b) r.sprite(b.frame(p.frame), ...at, p.left, 1, p.mix, p); if (p.swoosh) r.sprite(this.bank(1).frame(p.swoosh), ...at, p.swooshLeft, 1, p.glint ? undefined : 1); }, all = (r.ring ? [...this.ents] : [...this.ents].reverse()).sort((a, b) => layer(a) - layer(b) || (b.place ?? 1e9) - (a.place ?? 1e9)); // Sprites_Build 10003a50: shapes are entered before all pictures, Hercules among them, so they lie on top at the same depth
    for (const e of [...all.filter(e => e.bank), null, ...all.filter(e => !e.bank)]) if (!e) him(); else if (e.frame && (r.ring || Math.abs(e.x - c.x) < 700)) { if (!e.bank && r.ring) { const M = this.map.model(e.frame); if (M) r.solid(M, e); continue; } if (!e.bank) { if (e.shape) { e.M2 = this.map.model(e.shape); e.k = e.amount / 256; } r.model(this.map.model(e.frame), e.x, e.y, e.z, e.flip, e.turn, e); continue; } const b = this.bank(e.bank); if (b) r.ring && e.az ? r.card(b.frame(e.frame), e, e.mix) : r.sprite(b.frame(e.frame), e.x, e.y, e.z, e.flip, e.size, e.mix, e); }
    if (this.shower) this.shower(r); return r.end();
  }
  sky(sx, sy, x0 = 0, x1 = H.W, y1 = H.H) { // backdrop: grid of 16x16 tiles from the sky page
    const m = this.map, v = m.v, o = m.sky, w = v.getInt16(o, true), h = v.getInt16(o + 2, true), px = this.r.px;
    for (let y = 0; y < y1; y++) { const ty = (y + sy) >> 4; if (ty < 0 || ty >= h) continue; for (let x = Math.max(0, x0); x < Math.min(H.W, x1); x++) { const tx = (((x + sx) >> 4) % w + w) % w, t = v.getUint16(o + 4 + (ty * w + tx) * 2, true); let u = (x + sx) & 15, q = (y + sy) & 15; if (t & 1) u >>= 1; if (t & 2) q >>= 1; const c = m.vram[(((t >> 8) & 1) ? 15 : 14) * 65536 + (((t >> 8) & 0xf8) + q) * 256 + (t & 0xf8) + u]; if (c) px[y * H.W + x] = c; } }
  }
}
// backdrop offset below which the first colour fills the area outside the sky picture, then the two colours
const CLEAR = { 1: [32, [63, 117, 188], [127, 139, 71]], 3: [81, [87, 171, 243], [163, 167, 87]], 5: [80, [161, 188, 187], [17, 30, 57]], 11: [0, [0, 32, 0], [0, 32, 0]] };
const LENS = { 0: [128, 168, 60], 6: [160, 136, 32], 7: [96, 232, 60] }; // screen row of the camera height, twice the height it keeps above the feet, and how far it looks ahead
const JUMP = { v: 0xe0000, g: 0xe000 };
const api = { Tables, Game, JUMP }; if (typeof module !== 'undefined') module.exports = api; else root.HercGame = api;
})(this);
