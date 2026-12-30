// The running levels as a game: entity pools, scripts, movement helpers, Hercules, pickups, HUD. Rules from ENG3.DLL, addresses in comments.
// Behaviour of the things in each level is registered in LEVELS by run2.js, run8.js and run10.js.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', H = node ? require('./herc.js') : root.Herc, G = node ? require('./engine.js') : root.HercGame, R = node ? require('./run.js') : root.HercRun;
const { F, rnd, wave, RUNS } = R, LEVELS = { 2: { A: {}, O: {}, E: {}, call: {} }, 8: { A: {}, O: {}, E: {}, call: {} }, 10: { A: {}, O: {}, E: {}, call: {} } }, nop = () => {}, u8 = v => v & 255, s8 = v => (v << 24) >> 24, s16 = v => (v << 16) >> 16;
const S = { run: 0x10037c38, slow: 0x10037ca0, fast: 0x10037cd8, jump: 0x10037e08, fall: 0x10037e48, die: 0x10037e58, dieBig: 0x10037e98, win: 0x10037ea0, hurt: 0x10037f50, hurtAir: 0x10037f88, hurtLoop: 0x10037fb8, power: 0x10037fe8 };

class Entity { // field order follows the original record; vx, mx, ax, bx = speed, limit, gain, loss along the path, same for y and z
  constructor(g, type) {
    this.g = g; this.type = type; this.x = this.y = this.z = this.px = this.py = this.pz = 0; this.sx = this.sy = this.otz = 0; this.ox = this.oy = this.oz = 0; this.bank = 1; this.lim = 0; this.gy = 0; this.st = 0; this.t = 0; this.i = -1; this.frame = this.frame2 = 0; this.path = 0;
    this.sc = this.ys = this.zs = 256; this.br = 0x80; this.lerp = 0; this.fl = 2; this.df = -2147483648; this.src = null; this.link = null; this.kid = null; this.a = 0; this.rx = this.ry = this.rz = 0; this.hb = null; this.dx = this.dy = this.dz = 0; this.cb = 0; this.s98 = 0; this.hitGround = 0; this.low = 0;
    this.vx = this.mx = this.ax = this.bx = this.vy = this.my = this.ay = this.by = this.vz = this.mz = this.az = this.bz = 0; this.u0 = this.u1 = this.u2 = 0; this.prev = this.next = null; this.inv = this.ed = 0; this.hp = 1; this.f0 = this.f4 = this.f8 = 0; this.list = 0; this.an = -1; this.hit = 0; this.parts = 0; this.c11e = 0; this.kids = null; this.call = 0; this.s126 = 0; this.up = this.down = null; this.yaw = 0; this.mode = 0;
  }
}

class Run {
  constructor(archive, tables, level, difficulty = 0) {
    if (!RUNS[level]) throw new Error('This level is not a running level'); this.ar = archive; this.t = tables; this.level = level; const dir = 'O:\\' + RUNS[level] + '\\';
    this.map = new R.RunMap(archive.get(dir + 'MAP_PSX.BIN')); this.pal = new H.Palette(archive.get(dir + 'MAP_PSX.CIF')); this.view = new R.RunView(this.map, this.pal); this.banks = new Map(); this.desc = null;
    for (let a = R.CHECK[0] - 0x90; tables.u16(a) !== 999; a += 0x48) if (tables.u16(a) === level) this.desc = a; this.rows = 0x10038528 + level * 0x18; this.cfg = 0x10039870 + level * 0x20; const b = k => tables.byte(this.cfg + k);
    this.fog = [b(12), b(13)]; this.view.clear = G.Game.prototype.nearest.call(this, [b(0), b(1), b(2)]); this.L = LEVELS[level]; this.sounds = []; this.speech = 0; this.panel = archive.get('M:\\LANGUAGE\\SRCLANG\\STPANEL2.DAT');
    this.difficulty = difficulty & 3; this.stat = { health: 128, max: 128, shown: 0, shownMax: 0, lives: 3, coins: 0, letters: 0, vases: 0, deaths: 0, total: 0, over: '' }; this.checkpoint = this.reached = 0; this.tick = 0; this.at = [8, 10, 12].map(k => tables.u16(this.desc + k)); this.places(); this.highest = 0; this.stat.total = this.coinsOf(0); this.reset();
  }
  coinsOf(path) { return this.recs[path].filter(r => r.type === 6 && u8(r.f) === 2).length; } // 1001c010
  respawn() { this.reset(); }
  // ---- level data ----
  bank(i) { if (!this.banks.has(i)) { const p = i && this.t.str(this.t.u32(0x10039548 + i * 20)) + '\\ANIMPSX.BIN'; this.banks.set(i, p && this.ar.has(p) && this.ar.get(p).length > 8 ? new H.Bank(this.ar.get(p)) : null); } return this.banks.get(i); }
  d(k) { return this.t.u32(this.desc + k); }
  places() { const t = this.t, k = this.d(0x40); this.recs = this.map.paths.map(p => p.place.map(q => { const e = k + q.kind * 10; return { x: (q.x + t.s16(e)) * F, y: (q.y + t.s16(e + 2)) * F, z: (q.z + t.s16(e + 4)) * F, f: t.u16(e + 6), st: 0, type: t.u16(e + 8) }; })); }
  reset() { // Level_Reset 1001a560, 1001c720, 100178a0; after a death the counters stay
    const t = this.t, s = t.u32(this.rows + 12) + this.checkpoint * 24, L = this.level, keep = t.u32(this.d(0x1c)); this.A = []; this.O = []; this.E = []; this.tick = 0;
    this.recs.forEach((l, p) => l.forEach((r, i) => { r.f &= ~0x8000; if (r.f & 0x200) { const q = this.map.paths[p].place[i], e = this.d(0x40) + q.kind * 10; r.x = (q.x + t.s16(e)) * F; r.y = (q.y + t.s16(e + 2)) * F; r.z = (q.z + t.s16(e + 4)) * F; r.f = t.u16(e + 6); r.st = 0; } })); // 1001c010: taken things stay away unless flag 0x200 brings them back
    const p = this.p = new Entity(this, 1); p.x = t.u16(s) * F; p.y = t.u16(s + 2) * F; p.z = t.byte(s + 4) * 128 * F; p.path = t.byte(s + 5); p.hp = 0; Object.assign(this, { state: 0, air: 0, slowed: 0, walk: 0, power: 0, wallL: 0, wallR: 0, lane: 0, face: 0, gain: 0, shake: 0, thrown: 0, over: 0, fade: 0, blink: 0, track: this.track | 0, step1: 0, step2: 0, landOnce: 0, boss: null, chase: null, quake: [], yawTo: [], yaw: 0, pitch: 0, dead: 0, mirror: null });
    this.faceV = 0xb9; this.faceTo = 0xb9; this.lifeV = 0x7d; this.lifeTo = 0x7d; this.faceUp = 0; this.lifeUp = 0; this.lifeT = 100; this.faceT = 0; this.lifeGot = 0; this.odd = 0; this.meter = 0; this.letterShow = 0; this.letterT = 0; this.letterN = 0; this.spells = this.spells || 0;
    if (L === 2 || L === 8) p.y = 0x1c00000; if (L === 8) p.z = 0x400000; this.deep = L === 2 ? 0x1e1 : 600; this.slack = L === 2 ? 8 : L === 8 ? 0x10 : 2; this.stat.health = 128;
    this.cam = { path: p.path, x: p.x >> 16, y: p.y >> 16, z: p.z >> 16, dist: 0x140, high: L === 2 ? -0x100 : L === 10 ? 0xc4 : 0xe8, shake: 0, far: 0 }; this.want = 0x140; this.ease = 0; this.rowsFar = L === 2 ? 0x18 : L === 8 ? 0x10 : 0xe; this.target = p; this.easy = 0; p.y = Math.min(p.y, 0x2000000);
    this.letters = []; for (let i = 0; i < 8; i++) { const e = new Entity(this, 6); e.df = -0x40000000; e.bank = 8; e.x = t.u32(0x10038100 + i * 4) | 0; e.frame = t.s16(0x10038120 + i * 4); e.shown = 1; e.sx = e.x >> 16; e.otz = 4; this.letters.push(e); } // 10017130
    p.fl |= 0; this.fxOn(p, 0x2018); this.fallStart(); this.intro = null; // 100178a0 starts him in state 0 at 0,0,0, where nothing carries him: every level begins with a fall, straight down until he lands
    if (t.u16(s + 0x16)) { const e = this.make(0, t.u16(s + 0x16), t.u16(s + 16) * F, t.u16(s + 18) * F, t.u16(s + 20) * F, p.path); this.intro = e; }
    if (this.L.start) this.L.start(this); this.follow(); for (const r of this.recs[p.path] || []) { const w = this.win(p.path), x = r.x >> 16; if ((r.f & 0xc800) === 0x800 || !(r.f & 0xc000) && w && x > w[0] - 0x100 && x < w[1] + 0x100) this.fromPlace(r, p.path); } this.easy = 0; this.follow();
  }
  // ---- entities ----
  handlers(kind, id) { return (kind === 0 ? this.L.A : kind === 1 ? this.L.O : this.L.E)[id] || [nop, nop]; }
  make(kind, type, x, y, z, path) { // 1001cb00, 1001d110, 1001d670 with 10022bd0; kind 0 actor, 1 object, 2 effect
    const t = this.t, id = type & 0xfff, pool = kind === 0 ? this.A : kind === 1 ? this.O : this.E, first = t.u16(this.desc + 8 + kind * 2), end = t.u16(this.desc + 2 + kind * 2), used = new Set(pool.map(e => e.gone ? -1 : e.slot)), at = this.at[kind]; // the pools are kept in the order of their slots, in which things act and are drawn; the search for a free one goes on from the last (1001c8a0, 1001cf00, 1001d430)
    let slot = at; while (slot < end && used.has(slot)) slot++; if (slot >= end) { slot = first; while (slot < at && used.has(slot)) slot++; if (slot >= at) return null; } this.at[kind] = slot;
    const e = new Entity(this, id); e.kind = kind; e.x = e.px = x; e.y = e.py = y; e.z = e.pz = z; e.path = path === undefined ? 0 : path; const q = this.d(0x18 + kind * 8) + id * (kind ? 8 : 16); e.a = t.u32(q); e.bank = t.byte(q + (kind ? 6 : 12)); if (!kind) { e.list = t.u32(q + 4); e.parts = t.u32(q + 8); } e.slot = slot; const i = pool.findIndex(o => o.slot > slot); pool.splice(i < 0 ? pool.length : i, 0, e); return e;
  }
  add(type, x, y, z, path, st, set) { const e = this.make(type & 0x4000 ? 1 : type & 0x2000 ? 2 : 0, type, x, y, z, path); if (e) { if (st !== undefined) e.st = st; if (set) set(e); this.handlers(e.kind, e.type)[0](this, e); } return e; }
  child(p, type, x, y, z) { return this.add(type, x, y, z, p.path, undefined, e => { if (e.kind !== 2) { e.dx = p.dx; e.dy = p.dy; e.dz = p.dz; } if (!e.kind && !p.kind) { let q = p; while (q.down) q = q.down; q.down = e; e.up = q; } }); } // 10022cb0
  fromPlace(r, path) { // Actor_SpawnPlaced and the like
    const k = r.type & 0x7000; if (k !== 0 && k !== 0x4000 && k !== 0x2000) return null; const e = this.make(k === 0x4000 ? 1 : k ? 2 : 0, r.type, r.x, r.y, r.z, path); if (!e) return null; r.f |= 0x8000; e.src = r; if (e.kind !== 2) { e.dx = r.f & 0x1000 ? 255 : 0; e.df |= e.dx & 16; } if (!e.kind) e.st = r.st; this.handlers(e.kind, e.type)[0](this, e); return e;
  }
  fxOn(p, type) { if (p.fl & 0x20000) return null; if (p.link) this.unlink(p); return this.add(type, p.x, p.y, p.z, p.path, undefined, e => { p.link = e; e.link = p; e.fl = 0x10000; }); } // 1001d600
  unlink(p) { const e = p.link; if (!e || p.fl & 0x20000) return; if (p.fl & 0x10000) e.link = null; else p.link = null; if (e.fl & 0x10000) { e.link = null; this.free(e); } }
  kidOff(e) { const k = e.kid; if (k && !(e.fl & 0x40000000)) { e.kid = null; e.df &= ~0x800000; this.free(k); } }
  off(e) { if (e.gone) return; e.gone = 1; this.leave(e); if (e.up) e.up.down = e.down; if (e.down) e.down.up = e.up; }
  free(e) { // Actor_Despawn 1001cb90, 1001d190, 1001d6e0
    if (!e || e.gone) return true; if (e.df & 0x800 && !e.kind) { e.df &= 0x7fffffff; if (e.up) e.up.down = e.down; if (e.down) e.down.up = e.up; e.up = e.down = null; return false; }
    if (!(e.fl & 0x10000000)) { if (e.kids) { for (const k of e.kids) this.free(k); e.kids = null; } const r = e.src; if (r) { if (r.f & 0x2000) return false; if (r.f & 0x100 && e.path === this.cam.path) { r.x = e.x; r.y = e.y; r.z = e.z; r.st = e.st; } if (r.f & 0x80 && e.path === this.cam.path) r.st = e.st; r.f &= 0x7fff; } this.kidOff(e); this.unlink(e); }
    this.off(e); return true;
  }
  take(e) { if (e.src) e.src.f = e.src.f & 0xdfff | 0x4000; } // 1001cd80: never comes back
  gone(e) { this.take(e); this.free(e); } // 1001cd40
  kidsNew(e) { e.kids = null; return e.kids = this.A.filter(q => q.kids && !q.gone).length < this.t.u16(this.desc + 0x16) ? [] : null; } // 1001f3c0: 15 lists, 4 in Torment
  kidAdd(e, type, x, y, z, path) { if (!e.kids || e.kids.length >= this.t.u16(this.desc + 0x14)) return null; const k = this.add(type | 0x4000, x, y, z, path === undefined ? e.path : path); if (k) e.kids.push(k); return k; } // 1001f410
  kidDrop(e, k) { const i = e.kids ? e.kids.indexOf(k) : -1; if (i < 0) return; e.kids.rest = [e.kids.at(-1), ...e.kids.rest || []]; const rest = e.kids.rest; e.kids = e.kids.filter(q => q !== k); e.kids.rest = rest; } // 1001f480: the rest moves up, so a loop over the parts misses the next one for a tick
  leave(e) { if (e.prev) e.prev.next = e.next; if (e.next) e.next.prev = e.prev; e.prev = e.next = null; }
  stand(e, q) { q = q || this.top; if (e.fl & 0x80000 || !q) return; if (e.fl & 0x40000) while (q.next && !(q.next.fl & 0x40000)) q = q.next; e.next = q.next; if (e.next) e.next.prev = e; q.next = e; e.prev = q; } // 1001e440
  win(path) { return this.seen && this.seen.get(path) || null; } // rows of a path drawn in this frame, in units
  far(e, m = 0x100) { const w = this.win(e.path), x = e.x >> 16; return !w || x < w[0] - m || x > w[1] + 0x100 + m; } // 1001b920
  // ---- scripts ----
  sfx(v, e) { if (v & 0x7ff) this.sounds.push([v & 0xffff, e || null]); } // Sfx_Play 1000bc47: audio.js does the rest
  hear(e) { return e.shown ? [e.sx, e.otz] : null; } // where it is on the picture; nothing before it was drawn once
  rewind(e) { e.i = 0; e.t = 0; } // 1001e2d0
  anim(e, n) { e.an = n; e.a = this.t.u32(e.list + n * 4); e.i = -1; e.t = 0; } // Actor_SetAnim
  nextAnim(e) { let a = this.t.u32(e.list + ++e.an * 4); if (!a) { e.an = this.t.s16(e.list + ++e.an * 4); a = this.t.u32(e.list + e.an * 4); } e.a = a; }
  pairs(e) { // Actor_Animate 1001dbc0: (frame, ticks) pairs, true when the script ends or starts again
    let end = false; if (--e.t >= 0) return end; const t = this.t;
    for (let n = 0; n < 200 && !e.gone; n++) {
      const q = e.a + ++e.i * 4, c = t.s16(q), v = t.s16(q + 2); if (c >= 0) { e.frame = c; e.t = v; return end; }
      switch (-c) {
        case 0x30: e.df &= ~0x800000; break; case 0x2f: if (e.kid) { e.df |= 0x800000; e.kid.frame = v; e.kid.df = e.kid.df & ~16 | e.dx & 16; } break; case 0x2d: e.vz = v << 8; break; case 0x2c: e.vy = v << 8; break; case 0x2b: e.vx = v << 8; break; case 0x29: e.st = v; break;
        case 0x28: this.sfx(v, e); break; case 0x27: this.sfx(v); break; case 0x20: e.lerp = v; break; case 0x1f: this.add(v & 0xffff, e.x, e.y, e.z, e.path); break; case 0x1e: e.fl &= ~v; break; case 0x1d: e.fl |= v; break; case 0x1c: e.z += v * F; break; case 0x1b: e.y += v * F; break; case 0x1a: e.x += e.dx ? -v * F : v * F; break;
        case 0x19: if (e.src) { e.x = e.src.x; e.y = e.src.y; e.z = e.src.z; } break; case 0x18: e.frame2 = v; break; case 0x17: e.df &= ~(v << 16); break; case 0x16: e.df &= ~v; break; case 0x15: e.df |= v << 16; break; case 0x14: e.df |= v; break; case 0x12: e.bank = v & 255; break; case 0x11: e.s98 = v; break; case 0x10: e.f4 = v; break;
        case 15: e.c11e = -e.c11e; e.f8 = 0; break; case 14: if (e.c11e < 0) e.c11e = -e.c11e; e.f8 = 0; break; case 13: if (e.c11e > 0) e.c11e = -e.c11e; e.f8 = 0; break; case 12: this.anim(e, v); end = true; break;
        case 11: (this.L.call[v] || nop)(this, e); break; case 10: (this.L.call[e.call] || nop)(this, e); break; case 8: this.take(e); break; case 7: this.gone(e); return end; case 6: this.free(e); return end; case 5: this.child(e, v & 0xffff, e.x, e.y, e.z); break;
        case 4: this.nextAnim(e); e.i = -1; end = true; break; case 1: e.i = -1; end = true; break; case 3: e.df ^= 16; break; case 2: e.dx = ~e.dx & 255; break;
      }
    }
    return end;
  }
  single(e) { // Anim_Step 1001e000: first word = ticks per frame
    let end = false; if (--e.t >= 0) return end; const t = this.t;
    for (let n = 0; n < 200 && !e.gone; n++) {
      const c = t.s16(e.a + ++e.i * 2); if (c >= 0) { e.frame = c; if (e.t < 0) e.t = t.s16(e.a); return end; } const v = [0x29, 0x28, 0x27, 0x1f, 0x12, 0x11, 0x10, 9].includes(-c) ? t.s16(e.a + ++e.i * 2) : 0;
      switch (-c) { case 0x29: e.st = v & 255; break; case 0x28: this.sfx(v, e); break; case 0x27: this.sfx(v); break; case 0x1f: this.add(v & 0xffff, e.x, e.y, e.z, e.path); break; case 0x12: e.bank = v & 255; break; case 0x11: e.s98 = v & 255; break; case 0x10: e.f4 = v; break; case 10: (this.L.call[e.call] || nop)(this, e); break; case 9: e.t = v; break; case 8: this.take(e); break; case 7: this.gone(e); return end; case 6: this.free(e); return end; case 3: e.df ^= 16; break; case 2: e.dx = ~e.dx & 255; break; case 1: e.i = 0; end = true; break; }
    }
    return end;
  }
  // ---- movement ----
  moveXY(e) { // 1001f550
    e.vx = Math.min(e.mx, Math.max(0, e.vx + e.ax - e.bx)); e.vy = Math.min(e.my, Math.max(0, e.vy + e.ay - e.by)); e.x += e.dx ? -e.vx : e.vx; e.y += e.dy ? -e.vy : e.vy;
  }
  moveZ(e) { e.vz = Math.min(e.mz, Math.max(0, e.vz + e.az - e.bz)); e.z += e.dz ? -e.vz : e.vz; } // 1001f620
  move(e) { this.moveXY(e); this.moveZ(e); } // 1001f690
  floor(e, dx = 0, dy = 0, dz = 0) { return this.map.ground((e.x >> 16) + dx, (e.y >> 16) + dy, (e.z >> 16) + dz, e.path); }
  snap(e) { const f = this.floor(e); if (f.down > 0x1ff) { if (f.up < 0x100) e.y -= f.up * F; } else e.y += (f.down - (e.df & 0x10000000 ? 0x20 : 0)) * F; } // 1001eeb0
  onTop(e, both) { // 1001e540, 1001e6d0: things that carry others
    let up = 0x7fff, down = 0x7fff, a = null, b = null; this.top = null;
    for (const q of this.carry) { if (q === e || q.gone) continue; let y; if (!(q.fl & 0x200000)) { const h = this.solid(q); if (!h || e.z < h[0] * F + q.z || e.z > h[3] * F + q.z || e.x < h[2] * F + q.x || e.x > h[5] * F + q.x) continue; y = h[1] * F + q.y; } else { if (!(q.fl & 0x40000) && !(q.x <= e.x && e.x < q.px && e.z < q.z && q.pz < e.z)) continue; y = this.slope(q, e.x, e.z); }
      const d = y - e.y; if (d >= 0) { if (both && (d >> 16) < down) { down = d >> 16; b = q; } } else { const n = both || q.fl & 0x200000 ? -d >> 16 : -(d >> 16); if (n < up) { up = n; a = q; } } }
    this.top = up < down ? a : b || a; return { up, down };
  }
  solid(q) { if (q.hb) return q.hb; const h = this.boxOf(q, 1); return h && [h[0], h[1], h[2], h[3], h[4], h[5]]; } // 1001eda0: lateral0, y0, along0, lateral1, y1, along1 (relative)
  slope(q, x, z) { const h = this.solid(q); if (!h || !q.u0) return 0x7fff; const Z = h[0] * F + q.z, X = h[2] * F + q.x; if (z < Z || z > h[3] * F + Z || x < X || x > h[5] * F + X) return 0x7fff; const v = this.t.byte(q.u0 + (((x - X) >> 16) / q.lim | 0)); return v === 0x7f ? 0x7fff : h[1] * F + q.y + v * F; } // 1001ef50
  walkOn(e) { // Entity_FollowGround 1001e8e0
    let d = Math.abs(s16((e.x - e.px) >> 16)); d = d < 4 ? d + 4 : d + 2; d += Math.abs(s16((e.z - e.pz) >> 16)); const f0 = y => e.y & 0xffff | (y << 16);
    if (!(e.fl & 0x80000)) { if (e.prev) { let q = e.prev; while (q.prev && !(q.fl & 0x40000)) q = q.prev; const y = this.under(q, e.x, e.z); if (y !== 0x7fff) { e.y = y; return true; } this.leave(e); } if (this.carry.length) { const p = this.onTop(e, true); if (p.up !== 0x7fff || p.down !== 0x7fff) { if (p.up > d) { if (p.down <= d) { e.y = (e.y & ~0xffff) + p.down * F; this.stand(e); return true; } } else e.y -= p.up * F; } } }
    const f = this.floor(e); if (f.up !== 0x7fff || f.down !== 0x7fff) { if (f.up <= d) { e.y = (e.y & ~0xffff) - f.up * F; return true; } if (f.down <= d) { e.y += f.down * F; return true; } } return false;
  }
  under(q, x, z) { if (!(q.fl & 0x200000)) { const h = this.boxOf(q, 0); return h && x >= h[0] * F + q.x && x <= h[3] * F + q.x ? h[1] * F + q.y : 0x7fff; } return q.fl & 0x40000 || q.x <= x && x < q.px && z <= q.z && q.pz < x ? this.slope(q, x, z) : 0x7fff; } // 1001e830
  land(e) { // 1001eaf0
    const y = Math.abs(s16((e.y - e.py) >> 16)), x = Math.abs(s16((e.x - e.px) >> 16)), z = Math.abs(s16((e.z - e.pz) >> 16)); if (!(e.fl & 0x80000)) { if (e.prev) this.leave(e); if (this.carry.length) { const q = this.onTop(e, false); if (q.up !== 0x7fff && q.up <= y + 2 + x) { e.y -= q.up * F; this.stand(e); return true; } } }
    const f = this.floor(e); if (f.up === 0x7fff && f.down === 0x7fff) return false; if (f.down === 0) return true; if (f.up <= (z + x + this.slack + y) * 2) { e.y -= f.up * F; return true; } return false;
  }
  land2(e) { const y = Math.abs((e.y - e.py) >> 16), x = Math.abs((e.x - e.px) >> 16), z = Math.abs((e.z - e.pz) >> 16), f = this.floor(e); if (f.up === 0x7fff && f.down === 0x7fff) return false; if (f.down === 0) return true; if (f.up <= y + z + this.slack + x) { e.y -= f.up * F; return true; } return false; } // 1001ec20
  lift(e) { const d = Math.max(4, Math.abs((e.x - e.px) >> 16)) + this.slack, f = this.floor(e); if (f.up === 0x7fff && f.down === 0x7fff || d < f.up) return false; e.y = (e.y & ~0xffff) - f.up * F; return true; } // 1001ea60
  halve(e) { e.ax = e.bx; e.by = e.ay; e.ay = 0; e.dy = 255; e.vy >>= 1; e.mx >>= 1; e.bx = 0; e.hitGround = 1; e.mz >>= 1; return e.vy === 0; }
  bounce(e) { // 10001460: falls, jumps back with half the speed; true when it has come to rest
    let y = 0; if (this.level === 8) y = this.p.path === 0 && e.x > 0x37000000 && (e.x & ~0x7fffff) < 0x41000000 && (e.x & ~0x7fffff) > 0x37000000 ? 0x1400000 : 0x1c00000; this.move(e); e.hitGround = 0; if (!e.vy) { e.ay = e.by; e.by = 0; e.dy = 0; e.bx = e.ax; e.ax = 0; }
    return !e.dy && (this.level === 8 ? e.y >= y : this.land(e)) ? this.halve(e) : false;
  }
  bounce2(e) { // 10001600: the same for models, which touch the ground with the lower edge of their box
    const L = this.level, y = L === 2 ? 0x1c00000 : 0; this.move(e); e.hitGround = 0; if (!e.vy) { e.ay = e.by; e.by = 0; e.dy = 0; e.bx = e.ax; e.ax = 0; } if (e.dy) return false; const b = e.df & 0x10000000 && e.frame ? this.boxOf(e, 1) : null, h = b ? (b[3] - b[0]) * 0x8000 : 0; e.y += h; // half its width, not its height
    const v = (L === 2 ? e.y >= y : this.land(e)) && this.halve(e); e.y -= h; return v;
  }
  // ---- boxes ----
  boxOf(e, n) { // 10023860, 10024870: box n (0 = the first of any) relative to the entity: across, down, along
    if (!e.frame) return null; const k = v => e.sc === 256 ? v : (v * e.sc) >> 8, ky = v => e.df & 0x80 && e.ys !== 256 ? (v * (e.bank ? e.sc : e.ys)) >> 8 : e.df & 0x80 ? v : k(v);
    if (!e.bank) { const m = this.map.model(e.frame), b = m && (n ? m.raw || m.boxes : m.boxes)[n ? n - 1 : 0]; if (!b) return null; const kz = v => e.df & 0x80 ? (v * e.zs) >> 8 : k(v), kY = v => e.df & 0x80 ? (v * e.ys) >> 8 : k(v), x = k(b[0]), y = kY(b[1]), z = kz(b[2]); return [x, y, z, x + k(b[3]), y + kY(b[4]), z + kz(b[5])]; }
    const f = this.bank(e.bank), q = f && f.frame(e.frame), b = q && q.boxes[n ? n - 1 : 0]; if (!b || b.every(v => !v)) return null; const x = k(b[0]), y = ky(b[1]), z = k(b[2] >> 1); return [x, y, z, x + k(b[3] - b[0]), y + ky(b[4] - b[1]), z + k((b[5] >> 1) - (b[2] >> 1))];
  }
  box(e, n = 0) { const b = this.boxOf(e, n); if (!b || b[3] === b[0] && b[4] === b[1]) return null; const x = e.x >> 16, y = e.y >> 16, z = e.z >> 16, r = [b[0] + z, 0, 0, b[3] + z, 0, 0]; if (e.df & 16) { r[5] = x - b[2]; r[2] = r[5] - (b[5] - b[2]); } else { r[2] = x + b[2]; r[5] = x + b[5]; } if (e.df & 32) { r[4] = y - b[1]; r[1] = r[4] - (b[4] - b[1]); } else { r[1] = y + b[1]; r[4] = y + b[4]; } return r; } // 1001f1a0
  touch(a, b) { const p = this.box(b), q = p && this.box(a); return !!q && q[0] <= p[3] && p[0] <= q[3] && q[1] <= p[4] && p[1] <= q[4] && q[2] <= p[5] && p[2] <= q[5]; } // 1001eff0
  near(a, b, d) { const x = (b.x - a.x) >> 16, y = (b.y - a.y) >> 16, z = (b.z - a.z) >> 16; return x * x + y * y + z * z < d * d; } // 10001140
  diff(a, b) { return [s16((a.x - b.x) >> 16), s16((a.y - b.y) >> 16), s16((a.z - b.z) >> 16)]; } // 10001420
  angle(x1, z1, x2, z2) { const dz = Math.abs(z2 - z1), dx = Math.abs(x2 - x1), t = dz >> 16 ? Math.min(255, Math.floor(Math.atan2(dx >> 16, dz >> 16) * 512 / Math.PI)) : 256; return x2 >= x1 ? z2 < z1 ? 0x2ff - t : t + 0x100 : z2 < z1 ? t + 0x300 : 0xff - t; } // 10001050
  dist(a, b) { // 1001f280
    let dx = s16((a.x - b.x) >> 16), dy = s16((a.y - b.y) >> 16), dz = s16((a.z - b.z) >> 16), q = 4, p = [Math.abs(dx), Math.abs(dy)].sort((m, n) => n - m); if (dx < 0) q = 6; if (dy < 0) q -= 4; if (dz < 0) q |= 8; if (Math.abs(dx) < Math.abs(dy)) q++; const two = (p[1] >> 2) + p[0] + (p[1] >> 3); return { dx, dy, dz, d2: two, q };
  }
  steer(e, p, w, d, a, m) { const q = this.diff(e, p); if (q[2] > -w && q[2] < w && q[0] > -0x80 && q[0] < d) { e.st = p.z < 1 ? 2 : 4; e.az = a; e.mz = m; if (q[0] > 0) e.dz = p.z < 1 ? 0 : 255; } } // 10001260, 10001300: rolls towards the middle
  collide(e, list) { for (const q of list.slice()) if (!q.gone) q.cb === 1 ? this.steer(e, q, 0x80, 0x352, 0x8000, 0x70000) : q.cb === 2 || q.cb === 3 ? this.steer(e, q, 0x4a, 0x226, 0x7000, 0x60000) : 0; } // 100013a0, 100013e0, table 10033078
  scene(e) { // 10001890: camera flight, rows of 7 words
    const t = this.t; let q; if (--e.f8 < 0) { for (;;) { e.f4++; q = e.f0 + e.f4 * 14; if (t.s16(q) !== 0x7fff) break; const c = t.s16(q + 2); if (c === -0x19) this.target = e.link; else if (c === -6) { this.off(e); if (this.intro === e) this.intro = null; return; } } e.f8 = t.s16(q + 12); } q = e.f0 + e.f4 * 14;
    e.x += t.s16(q) * F; e.y += t.s16(q + 2) * F; e.z += t.s16(q + 4) * F; e.t90 = ((e.t90 | 0) + t.s16(q + 6)) & 0xfff; e.t92 = ((e.t92 | 0) + t.s16(q + 8)) & 0xfff; e.t8e = (e.t8e | 0) + t.s16(q + 10);
  }
  // ---- surfaces ----
  under1(x, y, z, path) { for (const q of this.cover) if (!q.gone) { const b = this.box(q); if (b && b[2] <= x && x <= b[5] && b[1] <= y && y <= b[4] && b[0] <= z && z <= b[3]) return q.u0; } return this.map.surface(x, y, z, path); } // 1001ecf0
  surf(e, dx = 0, dz = 0) { return this.under1((e.x + dx) >> 16, e.y >> 16, (e.z + dz) >> 16, e.path); }
  junction(e, c) { const v = this.t.u16(this.d(0x44) + c * 2); if (v & 0x8000) return; if (v & 0x100 && e.path !== (v & 255) && this.map.paths[v & 255]) this.toPath(e, v & 255); } // 10022b30
  toPath(e, p) { const d = this.map.paths[p].row * 128; e.path = p; e.x -= d * F; e.px -= d * F; if (e === this.target) { this.cam.path = p; this.cam.x -= d; } } // 10022620
  // ---- one tick, 1/30 s ----
  update(k) {
    if (this.stat.over) return; const p = this.p; if (this.L.camera) this.L.camera(this); this.k = { up: k.up, down: k.down, left: k.left, right: k.right, jump: k.jump, jumpNow: k.jumpPressed }; this.quake = []; this.yawTo = [];
    this.wob = (wave((this.tick & 0x7f) * 8) << 6) >> 16; this.wob2 = (wave(this.tick * 16 + 256) * 0x50) >> 16; this.spawnPlaces(); this.carry = []; this.cover = []; this.soft = []; this.haz = []; this.water = []; this.phase(0); this.hero(); if (this.L.tick) this.L.tick(this); this.phase(1); this.settle();
    for (const n of ['A', 'O', 'E']) this[n] = this[n].filter(e => !e.gone); this.tick++; this.counters(); if (this.over) return this.end(); this.follow(); this.map.animate(this.tick);
  }
  phase(n) { // 1001b9f0 (n = 0) and 1001bd40 (n = 1): who has flag 1 acts before Hercules, who has flag 2 after him
    const bit = n + 1, linked = [], each = (pool, act) => { for (let s = -1, e; e = pool.find(o => o.slot > s && !o.gone);) { s = e.slot; act(e); } }; // what is made in a later slot acts in the same tick
    each(this.E, e => { if (e.fl & 0x10000) linked.push(e.slot); if (e.fl & bit) this.handlers(2, e.type)[1](this, e); });
    each(this.O, e => { if (!n) { if (!(e.fl & 0x800)) { e.px = e.x; e.py = e.y; } if (e.fl & 0x40000) this.carry.push(e); if (e.fl & 0x100000) this.cover.push(e); if (e.fl & 0x400000) this.soft.push(e); } if (e.fl & bit) this.handlers(1, e.type)[1](this, e); });
    each(this.A, e => { if (e === this.intro) return; if (!n) { if (!(e.fl & 0x800)) { e.px = e.x; e.py = e.y; e.pz = e.z; } if (e.fl & 0x100000) this.cover.push(e); if (e.fl & 0x80) this.water.push(e); if (e.inv) e.inv--; else e.ed = 0; if (e.fl & 0x240000) this.carry.push(e); if (e.fl & 0x400000) this.haz.push(e); } if (e.fl & bit) this.handlers(0, e.type)[1](this, e); });
    if (n) { for (const s of linked) { const e = this.E.find(o => o.slot === s && !o.gone); if (e) this.handlers(2, e.type)[1](this, e); } /* shadows of things made since then follow a tick later */ if (this.intro && !this.intro.gone) this.handlers(0, this.intro.type)[1](this, this.intro); }
  }
  spawnPlaces() { for (let path = 0, w; path < this.recs.length; path++) if (w = this.win(path)) for (const r of this.recs[path]) { const x = r.x >> 16; if (!(r.f & 0xc000) && x > w[0] && x > w[1] && x < w[1] + 0x100 && !(this.intro && r.f & 0x400)) this.fromPlace(r, path); } } // 1001c430
  settle() { // 1001c5c0: camera roll and turn follow the mean of what the actors asked for
    let v = this.quake.length ? (this.quake.reduce((a, b) => a + b, 0) / this.quake.length) | 0 : 0; v = s16(this.pitch - v); if (v) this.pitch += v < -16 || v > 16 ? -(v >> 3) : v > 0 ? -((v >> 1) + (v & 1)) : (v & 1) - (v >> 1);
    v = this.yawTo.length ? (this.yawTo.reduce((a, b) => a + b, 0) / this.yawTo.length) | 0 : 0; v = s16(this.yaw - v); if (v) { if (v > 0x7ff) v = 0x1000 - v; if (v < -0x7ff) v += 0x1000; this.yaw += v > -17 && v < 17 ? (v < 0 ? (v & 1) - (v >> 1) : -((v >> 1) + (v & 1))) : -(v >> 4); }
  }
  // ---- camera ----
  easeStep(v) { const T = [0, 20, 39, 57, 74, 90, 106, 123, 140, 158, 176, 195, 214, 234, 254, 296], a = Math.abs(v); let i = 0; while (i < 16 && T[i] < a) i++; return v < 1 ? -i : i; } // table 100399f0
  follow() { // 100222c0
    const c = this.cam, q = this.target, L = this.level, tr = this.map.along(this.track, c.x); c.far = tr ? tr.far : 0; const qx = q.x >> 16, qy = q.y >> 16, qz = q.z >> 16;
    for (let n = 0; n < 2; n++) c.x += this.easeStep((qx - c.x) * 2 - (c.dist >> 1)); for (let n = 0; n < (L === 10 ? 1 : 2); n++) { if (!this.easy) c.y = qy - 0x40; else c.y += this.easeStep((qy - c.y + c.high) * 2 - 0x1a8); } this.easy = 1;
    const f = this.map.ground(c.x - (L === 8 ? 0x80 : 0), c.y - 20, c.z, c.path); if (f.up !== 0x7fff) c.y -= f.up; let z = qz; if (tr && z > tr.z0) z = Math.min(z, tr.z1); else if (tr) z = tr.z0; c.z += this.easeStep((z - c.z) * 2); c.shake = this.shake | 0; this.look();
  }
  look() { // 10020190: which rows of which paths are drawn
    const c = this.cam, P = this.map.paths, n = this.rowsFar + c.far, from = (c.x >> 7) - 1, S = this.spans = [], seen = this.seen = new Map(), put = (path, a, k, force) => { if (path !== c.path && !force && a > P[path].ahead) return; S.push({ path, from: a, to: a + k }); if (a + k > 0 && k > 0 && a < P[path].layers[0].area.rows) /* 100204c0: only a way of which a row was drawn */ seen.set(path, [Math.max(0, a) * 128, Math.max(0, a + k) * 128, a]); }, kid = (i, off, any) => { let k = n - P[i].row + from; if ((any || k >= 0) && k < P[i].layers[0].area.rows) { let a = 0; k += off; if (k > n) { a = k - n; k = n; } put(i, a, k); } };
    put(c.path, from, n); for (const i of P[c.path].kids) kid(i, 0); const q = P[c.path]; if (q.parent !== 0x7f) { if (from < q.back) put(q.parent, q.row + from, n, 1); for (const i of P[q.parent].kids) if (i !== c.path) kid(i, q.row, 1); }
  }
  // ---- Hercules ----
  setScript(a, animate) { const p = this.p; p.a = a; p.i = -1; p.t = -1; if (animate) this.heroAnim(); }
  heroAnim() { // 10018370
    const p = this.p, t = this.t; if (--p.t >= 0) return false; for (let n = 0; n < 100; n++) {
      const q = p.a + ++p.i * 4, c = t.s16(q), v = t.s16(q + 2); if (c >= 0) { p.frame = c > 0x143 ? 0x32 : c; p.t = v; return false; }
      switch (-c) { case 0x28: this.sfx(v, p); break; case 11: this.foot(v); break; case 9: case 5: if (c === -9 ? this.k && this.k.up : this.k && this.k.down) p.i = -1; else { p.a = q + 4; p.i = -1; } break; case 2: p.a = q + 4; p.i = -1; break; case 1: p.i = -1; break; case 8: this.over = 0x21; break; case 0x27: this.sfx(t.s16(p.a + 6 + p.i * 8)); break; case 7: this.fade = 1; break; case 6: p.df ^= 16; break; case 4: p.dx = ~p.dx & 255; p.df = p.df & ~16 | p.dx & 16; break; case 3: return true; }
    } return false;
  }
  foot(v) { if (v === 1) this.step(0x6031, 0x6030, 0x603a, 1); else if (v === 2) this.step(0x6031, 0x602f, 0x6039, 0); else if (v === 4) this.say(this.p); else (this.L.call[v] || nop)(this, this.p); }
  step(a, b, c, right) { // 100169c0, 10016af0: dry steps, steps in the water, wet steps after it
    const p = this.p; if (this.level !== 2) return this.sfx(c, p); const n = right ? 'step1' : 'step2'; if (p.y > this.deep * F) { if (right) { if (!p.s98) { this.sfx(0x6035, p); this.step1 = 0; p.s98 = 1; } this.sfx(0x6034, p); } else if (!p.u2) { p.u2 = 1; this.step2 = 0; } return; }
    if (right ? p.s98 === 1 : p.u2 === 1) { if (right) p.s98 = 0; else p.u2 = 0; this[n] = 3; } if (this[n] < 1) return this.sfx(c, p); this.sfx(this[n] === 3 ? a : this[n] === 2 ? b : c, p); this[n]--;
  }
  say(e) { const p = this.p; if (p.inv || e.hit === 0x10 || e.hit === 0x20) this.sfx(0x6037, p); }
  hero() { // 100174e0
    const p = this.p, c = this.cam, L = this.level; if (this.dead && this.state !== 6) return; if (c.dist <= this.want) c.dist += 4; if (this.want <= c.dist) c.dist -= 4; const n = c.path, T = L === 8 ? [[0, 1], [3, 4], [6, 7]][n] || [0, 1] : L === 2 ? [Math.min(n, 7), 999] : [[4, 0, 1, 2, 3][n] || 0, 999]; this.main = T[0]; this.side = T[1];
    if (p.inv) p.inv--; else p.ed = 0; if (p.path > this.highest) { this.highest = p.path; this.stat.total += this.coinsOf(p.path); } // 10019c20 counts the coins of the ways he went, not of all
    this.junction(p, this.surf(p)); this.early(); this.blinking(); [this.idle, this.running, this.jumping, this.falling, nop, this.hurting, this.dying, nop, this.powered, this.winning, this.dragged][this.state].call(this);
    if (L === 8 && this.track === this.side) { const q = this.map.along(this.side, p.x >> 16); this.slowed = p.y > 0x1400000 && p.y <= 0x1c00000 ? 1 : 0; if (q) p.z = Math.min(q.z1 * F, Math.max(q.z0 * F, p.z)); } if (p.y > 0x1bfffff) this.slowed = 0; this.gauges(); this.spell();
  }
  early() { // 100180e0
    const p = this.p, L = this.level; p.px = p.x; p.py = p.y; p.pz = p.z; if (this.state === 6) return; this.special(this.surf(p)); const tr = this.map.along(this.track, p.x >> 16);
    if (L !== 8 && p.x < 0x3000000) { const even = p.path && p.path % 2 === 0 && (L === 10 ? p.path === 2 : p.path < 7), odd = L === 10 ? p.path === 1 : p.path % 2 === 1 && p.path < 7; if (even && p.z <= 0x200000) p.z = 0x200000; if (odd && p.z >= -0x200000) p.z = -0x200000; } if (p.hp > 0) p.hp--; if (tr) this.cam.high = 0xe8 - tr.low;
  }
  special(c) { // 10017ae0: what the ground does to him
    const p = this.p, L = this.level; switch (c) {
      case 0x50: this.track = this.side; break; case 0x51: this.track = this.main; break; case 0x53: case 0x54: case 0x57: case 0x5b: if (this.L.order) this.L.order(this, c); break; case 0x64: this.slowed = 1; break; case 0x65: this.slowed = 0; break;
      case 0x63: case 0x77: if (p.y > 0x7bffff) this.sink(60, 0x500000); break; case 0x75: if (p.y >= 0x1f40000 && !p.u2) { this.add(0x41, p.x, p.y, p.z, p.path); p.u2 = 1; } break; case 0x76: p.mx = p.vx = 0x70000; if (!p.u1) { this.add(7, p.x, p.y, p.z, p.path); p.u1 = 1; } break;
    }
    const side = L === 2 ? 0x40000 : 0x100000, q = this.surf(p, L === 2 ? 0x400000 : 0x800000, p.z < 0 ? -side : side); if (q === 0x52 || q === 0x56) { this.wallR = 1; this.wallL = 0; p.hit = q === 0x52 ? 0x20 : 0x10; if (this.state !== 5) this.strike(); } else if (q === 0x55 || q === 0x5a) { if (p.z > 0) this.wallR = 1; else this.wallL = 1; } else if (q === 0x5d) { this.wallR = 1; this.wallL = 0; } else if (q === 0x5e) { this.wallL = 1; this.wallR = 0; } else if (q === 0x7a || q === 0x7b) this.wallL = this.wallR = 1;
    if (this.surf(p, 0x600000) === 0x73 && p.y > 0x1c00000) { p.hit = 0x80; if (this.state !== 5) this.strike(); }
    if (L === 8 && p.z < 0) { const r = this.surf(p, 0x800000, 0x100000); if (r === 0x56) { this.wallR = 1; this.wallL = 0; if ((p.x & 0x7f0000) > 0x200000) { p.hit = 0x10; if (this.state !== 5) this.strike(); } } else if (r === 0x5d) { this.wallR = 1; this.wallL = 0; } }
  }
  sink(type, dy) { const p = this.p; if (!p.u2) { const e = this.thrown = new Entity(this, type); this.handlers(0, type)[0](this, e); e.x = p.x; e.y = p.y - dy; e.z = p.z; p.u2 = 1; } if (this.thrown) this.handlers(0, type)[1](this, this.thrown); } // a spare actor outside the lists, moved only from here
  blinking() { // 10019130, table 10038148: flicker while he cannot be hurt
    const p = this.p, T = i => this.t.s16(0x10038148 + i * 4); if (!p.inv) { if (this.gain === 4) this.gain = 2; this.blink = 0; p.df &= ~4; p.br = 0xa0; return; } p.df = p.df & ~3 | 4; const v = T(this.blink++); if (!v) this.blink = 0; p.br = T(this.blink++) - 0x40;
  }
  clampY() { const p = this.p; if (this.level === 2 && p.y > 0x2000000) p.y = 0x2000000; }
  advance(p = this.p) { if (p.vx !== p.mx) p.vx = p.mx < p.vx ? Math.max(p.mx, p.vx - p.bx) : Math.min(p.mx, p.vx + p.ax); p.x += p.dx ? p.f0 - p.vx : p.f0 + p.vx; } // 10019f30
  sidle() { this.steerKeys(); this.aside(); }
  steerKeys() { const p = this.p, k = this.k; p.vz = 0; if (k.left) { if (!this.wallL) p.vz = 0x40000; this.wallL = 0; } if (k.right) { p.vz = this.wallR ? 0 : -0x40000; this.wallR = 0; } p.mz = p.vz; } // 10018d00
  aside() { const p = this.p; p.z -= p.dz ? -p.vz : p.vz; } // 1001a070
  climb() { // 1001a180
    const p = this.p; if (!p.dy) { p.vy = Math.min(p.my, p.vy + p.ay); p.y += p.vy; const m = this.map.paths[this.cam.path].layers[0].area.cols * 0x800000; if (p.y > m) { p.y = m; p.vy = 0x80000; if (this.state !== 6) this.die(); /* shortcut: the original falls for ever when he is pushed off the way, remove this to have that back */ return; } if (p.x >> 23 >= this.map.paths[p.path].rows && this.state !== 6) return void this.die(); /* shortcut: past the last row the original reads beyond the map; same upgrade */ } else { p.vy -= p.by; if (p.vy >= 0) p.y -= p.vy; else { p.vy = 0; p.dy = 0; p.my = 0x100000; p.ay = 0x18000; if (this.state !== 6) this.state = 3; return; } } this.clampY();
  }
  runStart() { const p = this.p; this.state = 1; this.setScript(S.run, 1); Object.assign(p, { f0: 0, f4: 0, vx: 0xc0000, mx: 0xa0000, ax: 0x60000, bx: 0x6000, vy: 0, my: 0, vz: 0, mz: 0, az: 0, u1: 0 }); this.air = 0; } // 10018690
  slowStart() { const p = this.p; this.state = 10; this.setScript(S.slow, 1); Object.assign(p, { f0: 0, f4: 0, vx: 0x10000, mx: 0x10000, vy: 0, my: 0, vz: 0, mz: 0, az: 0, u1: 0 }); this.air = 0; } // 10018bc0
  fallStart() { const p = this.p; this.state = 3; this.setScript(S.fall, 1); Object.assign(p, { vy: 0x40000, my: 0x100000, ay: 0x6000, by: 0xa000, dy: 0 }); this.air = 1; } // 10018f70
  jump() { // 10018dc0, 10018de0
    if (!this.k.jumpNow) return false; const p = this.p; this.state = 2; this.setScript(this.power ? S.power : S.jump, 1); Object.assign(p, { dy: 255, vy: 0xba000, ay: 0x6000, by: 0xa000, my: 0x100000 }); this.leave(p); this.air = 1; return true;
  }
  idle() { if (!this.walkOn(this.p)) return this.fallStart(); if (this.walk) return this.slowStart(); if (this.k.up || this.k.down) { this.runStart(); this.p.dx = this.k.up ? 0 : 255; return; } this.heroAnim(); } // 10018600
  running() { // 10018950
    const p = this.p, k = this.k, L = this.level; if (this.walk) return this.slowStart(); this.clampY(); if (this.stat.health < 1) return this.die(); if (p.y > 0x2000000) p.y = 0x2000000;
    const last = L === 2 ? p.x >= 0x39800000 && p.path >= 7 : L === 8 ? p.x >= 0x74800000 && p.path === 2 : p.x >= 0x71000000 && p.path >= 3; if (!last && this.jump()) return; p.a = S.run; /* 10040614, which the original asks first, is always 0 */ p.mx = 0xa0000; if (this.power) { this.state = 8; this.setScript(S.power, 1); Object.assign(p, { f0: 0, f4: 0, mx: 0x280000, ax: 0x6000, bx: 0x6000, vx: 0xc0000, vy: 0, my: 0, vz: 0, mz: 0, az: 0, u0: 8 }); return; }
    this.want = 0x140; if (k.up) { p.mx = 0x100000; p.a = S.fast; this.want = 0x168; } if (k.down) { p.mx = -0x40000; p.a = S.slow; this.want = 0xf0; if (this.cam.dist < 0xf1) p.mx = 0x50000; } if (L === 2 && p.y > 0x1e10000) p.mx >>= 1; if (this.slowed) p.mx = 0x50000;
    this.advance(); this.sidle(); if (!this.walkOn(p)) this.fallStart(); this.heroAnim();
  }
  powered() { // 10018880
    const p = this.p; p.mx = 0x180000; p.ax = 0x60000; this.clampY(); if (p.frame === 0x4a) { if (p.hp < 1) p.i = 0xd; else { p.i = p.u0; p.u0 = 8; } } if (p.frame === 0x4b || p.hp < 1) { this.power = 0; this.face = 2; return this.runStart(); } if (this.jump()) return; this.advance(); this.aside(); if (!this.walkOn(p)) this.fallStart(); this.steerKeys(); this.heroAnim();
  }
  dragged() { const p = this.p; p.mx = this.level === 8 ? 0x50000 : 0x10000; this.advance(); if (!this.walkOn(p)) this.fallStart(); this.heroAnim(); } // 10018c90
  brake() { const p = this.p; if (!this.walk && this.k.down) { p.mx = -0x60000; this.want = 0xf0; if (this.cam.dist < 0xf1) p.mx = 0x50000; } }
  jumping() { const p = this.p; p.mx -= 0x100; this.heroAnim(); this.brake(); this.advance(); this.sidle(); if (!this.k.jump) p.vy = Math.max(0, p.vy - 0x10000); this.climb(); this.lift(p); } // 10018eb0
  falling() { const p = this.p; this.brake(); this.advance(); this.sidle(); this.climb(); if (!this.land(p)) return void this.heroAnim(); if (this.landOnce) this.sfx(0x6037, p); this.landOnce = 1; if (this.level === 2 && p.y > this.deep * F) this.sfx(0x6036, p); this.runStart(); } // 10019030
  strike(from) { // 10019200; p.hit says what hit him, from = who
    const p = this.p, h = p.hit; if (from) p.foe = from; if (this.power && [0x22, 0x26, 0x36, 0x32].includes(h)) return; this.lane = ((p.z >> 16) - (p.z >> 16 & 0x7f) + 0x40) * F; this.power = 0; p.hp = 0; this.meter = 0; if (!p.inv) this.face = 2; this.sounds.push([-0x2c, p]); if (this.state === 6 || (p.x & 0x7f0000) <= 0x3fffff && h === 1) return;
    if (!p.inv) { this.harm(h); if (this.stat.health < 1) return this.die(); p.inv = 0x40; } else if (h === 4 || h === 0x30) return; this.state = 5; this.setScript(h === 0x80 || !this.air ? S.hurt : S.hurtAir, 1);
  }
  harm(h) { // 10019410, damage table 100380a0 (rows: difficulty)
    if (h !== 0x10 && h !== 0x20) this.sfx(this.air ? 0x602d : 0x602e, this.p); const D = i => this.t.s16(0x100380a0 + this.difficulty * 0x20 + i * 4), s = this.stat; let n = 0; if (h === 0x21 || [0x26, 0x29, 0x2b, 0x2c, 0x2d, 0x80].includes(h)) n = D(1); else if (h === 4 || [0x22, 0x23, 0x24, 0x25, 0x27, 0x34, 0x35].includes(h)) n = D(0); else if (h === 0x40) n = D(1) + D(0); else if (h === 0x2a) n = 2 * D(1) + D(0); else if (h > 0x21 && h < 0x37) n = D(2); else if (h === 0x100) n = D(4); else if ([2, 0x200, 0x400, 0x800].includes(h)) n = D(3); s.health -= n;
  }
  hurting() { // 100195d0: pushed aside, away from whoever hit him
    const p = this.p, h = p.hit, q = p.foe && p.foe.z || 0, side = (z, dx, dz) => { p.df = z ? p.df | 16 : p.df & ~16; p.x -= dx; p.z += z ? dz : -dz; }; this.walkOn(p); this.clampY(); if (p.inv && this.gain === 4 || h === 0x10 || h === 0x20) p.a = S.hurtLoop;
    if ([4, 0x23, 0x24, 0x28, 0x2e, 0x2f, 0x30, 0x32, 0x33, 0x34, 0x40].includes(h)) { p.mx = 0x80000; this.advance(); } else if (h === 0x20 || h === 0x80) { if (h === 0x20 || p.z >= this.lane) side(1, F, 2 * F); else side(0, F, 2 * F); } else if (h === 0x10) side(0, F, 2 * F); else if ([2, 0x25, 0x31, 0x36, 0x100, 0x200].includes(h)) side(q < 0, F, 3 * F); else if (h === 8) side(q < 0, 0, 3 * F); else if (h === 0x35) { if (q >= p.z) side(0, F, 3 * F); else side(1, F, 0x38000); } else if (h === 0x2d) side(q < 0, F, 0); else if (h === 0x29 || h === 0x2b) side(q < 0, F, F); else if ([0x21, 0x22, 0x26, 0x27, 0x2a, 0x2c, 0x400, 0x800].includes(h)) p.x -= F;
    if (p.y > 0x2000000) p.y = 0x2000000; if (!this.walkOn(p)) { Object.assign(p, { vy: 0x40000, my: 0x80000, ay: 0x28000, dy: 0 }); this.climb(); } if (this.heroAnim()) this.runStart(); // he stays mirrored until something else turns him
  }
  die() { // 10019a30
    if (this.slowed) return; const p = this.p, s = this.stat; this.landOnce = 0; this.power = 0; this.gain = 2; p.inv = 0; p.hp = 0; this.letterShow = 0; this.speech = -1; p.state = 'dead'; if (s.lives && !s.endless) s.lives--; p.mx = p.my = p.mz = 0; this.leave(p); this.checkpoint = this.reached; this.state = 6; this.setScript(S.die, 1); if (p.s126) { p.sc = 0x200; this.setScript(S.dieBig, 1); }
  }
  dying() { const p = this.p; this.climb(); if (p.i > 10) this.fade = 1; if (!p.u2 && !p.u1) this.snap(p); if (this.heroAnim()) this.over = this.stat.lives ? 0x21 : 0x22; } // 10019b70
  finish() { if (this.state === 9) return; const p = this.p; this.state = 9; this.setScript(S.win, 1); this.checkpoint = this.reached; p.mx = p.my = p.mz = 0; } // 10019c20
  winning() { if (this.p.i > 0x1e) this.fade = 1; if (this.heroAnim()) this.over = 0x31; } // 10019cd0
  end() { const c = this.over, s = this.stat; this.over = 0; if (c === 0x31) { s.over = 'Level complete'; return; } if (!s.endless) s.deaths++; if (c === 0x22) s.over = 'Game over'; else { this.reset(); if (this.born) this.born(); } } // 10019a30: with the cheat neither the life nor the death counts
  // ---- HUD values ----
  counters() { const s = this.stat, to = (v, w, n) => v < w ? Math.min(w, v + n) : Math.max(w, v - n); s.shown = to(s.shown, s.health, 2); s.shownMax = to(s.shownMax, s.max, 3); }
  gauges() { // 10017210: the little faces turn over when something happens
    const s = this.stat, p = this.p; if (this.lifeGot && this.lifeT > 10) this.lifeT = 10; if (--this.lifeT === 0) { if (!this.lifeGot && this.lifeTo !== 0x7d) { this.lifeTo = 0x7d; this.lifeUp = 0; } else { s.lives = Math.min(9, s.lives); this.lifeUp = 1; this.lifeTo = this.t.s16(0x10038068 + s.lives * 2); this.lifeGot = 0; } this.lifeT = 0x7f; }
    if (this.gain === 1) { this.faceTo = 0x95; this.faceUp = 1; this.gain = 4; } if (this.gain === 2) { this.faceTo = 0xb9; this.faceUp = 1; this.gain = 3; } if (this.face === 1) { this.faceTo = 0xa1; this.faceUp = 1; this.face = 0; } if (this.face === 2) { this.faceTo = 0xb9; this.faceUp = 1; this.face = 0; }
    this.odd ^= 1; if (this.odd && this.lifeV !== this.lifeTo) { if (!this.lifeUp) { if (--this.lifeV % 12 === 0) this.lifeV = this.lifeTo + 6; } else if (++this.lifeV % 12 === 0) this.lifeV = this.lifeTo - 5; } if (this.faceV !== this.faceTo && this.faceT-- < 0) { this.faceT = 0; if (++this.faceV % 12 === 0) this.faceV = this.faceTo - 5; }
    if (!this.power) p.hp = 0; this.meter = 0; if (this.gain === 4 || this.state === 6) this.meter = (p.inv * 0x14666) >> 16; if (this.power) this.meter = (p.hp * 0x2f711) >> 16;
  }
  spell() { // 10016f30, 10017090: the letters of HERCULES slide in when one is found
    const L = this.letters; if (!this.letterShow) { for (const e of L) e.y = 0; return; } if (this.letterShow === 1) { this.letterShow = 2; this.letterT = 0x8c; L.forEach((e, i) => { e.y = 0; e.st = i * 4; e.lerp = 0x320000; if (i === this.letterN) e.a = this.t.u32(0x10038080 + i * 4); else e.frame = this.t.s16(0x10038120 + i * 4); }); } else if (this.letterShow === 2) { if (--this.letterT < 1) this.letterShow = 3; } else if (this.letterShow === 3) { this.letterShow = 4; this.letterT = 100; L.forEach((e, i) => { e.st = i * 4; e.lerp = 0; }); } else if (--this.letterT < 1) this.letterShow = 0;
    L.forEach((e, i) => { if (!e.st) { if (e.y < e.lerp) e.y = Math.min(e.lerp, e.y + 0x80000); else if (e.y > e.lerp) e.y = Math.max(e.lerp, e.y - 0x80000); } else if (!--e.st) this.sfx(0x600d, e); if (i === this.letterN && e.a) this.pairs(e); e.df = this.stat.letters & 1 << i ? e.df & ~7 : e.df | 7; });
  }
  // ---- picture ----
  project(e, V, p = e) { // 10024a80, 10024bb0
    const w = this.win(e.path), r = e.x >> 23; if (!w || !p.anyRow && (r < w[2] || r >= w[1] >> 7)) return false; const N = this.map.paths[e.path], q = V.at(e.path, e.x >> 16, e.y >> 16, e.z >> 16, Math.max(0, r), 1); e.sx = q[0]; e.sy = q[1]; e.otz = q[2] / 2 | 0; e.vx0 = q[3]; e.vy0 = (e.y >> 16) - V.Y; e.vz0 = q[4]; e.yaw = N.nodes[Math.max(0, Math.min(N.rows - 1, r))].a - V.a; return e.otz >= 0x20 && e.otz < 0x641;
  }
  lightOf(e) { return ((e.df & 0x600 ? this.view.tileLight(e.path, e.x >> 16, e.z >> 16) : this.view.tint) * e.br >> 7) & 255; } // 10023b00
  draw() { // Sprites_Build 10008b20 after the map
    const V = this.view, c = this.cam; this.mirror = null; V.begin(c); if (this.L.sky) this.L.sky(this, V); V.map(this.spans, this.fog); const all = [this.p, ...this.A.filter(e => e !== this.intro)].concat(this.O, this.E); const flat = [];
    for (const e of all) { if (e.gone || !(e.df & 0x80000000)) continue; if (e.df & 0x20000000 || e.frame) if (e.df & 0x10000800 || e.bank) e.shown = 1; if (e.df & 0x800) continue; if (e.df & 0x10000000) { if (e.df & 0x20000000 || e.frame) this.solidOf(e, V); } else if (e.bank && e.frame || e.df & 0x20000000 || e.show) flat.push(e); }
    for (const e of flat) { const f = this.bank(e.bank), light = this.lightOf(e); if (e.show) { e.show(this, V, e); continue; } if (e.df & 0x800000 && e.kid) { const k = e.kid; e.x += e.ox * F; e.y += e.oy * F; e.z += e.oz * F; k.x = e.x; k.y = e.y; k.z = e.z; if (k.df & 0x4000000) { this.flat(k, V); this.flat(e, V); } else { this.flat(e, V); this.flat(k, V); } continue; } this.flat(e, V, f, light); }
    for (const e of this.letters) { e.sx = e.x >> 16; e.sy = e.y >> 16; e.otz = 4; if (this.letterShow) V.sprite(e, this.bank(8).frame(e.frame), this.lightOf(e)); } const px = V.end(); this.hud(px); return px;
  }
  flat(e, V, f = this.bank(e.bank), light = this.lightOf(e)) { if (!f || !this.project(e, V)) return; if (e.df & 0x2000 || e.mode === 6) e.otz = e.zs; const s = f.frame(e.frame); if (e.df & 8) V.shadow(e, s); if (e.mode === 5) return V.card(e, s, light); if (e.df & 0x8000000 && e.frame2 && !(e.df & 0x4000000)) V.sprite(e, f.frame(e.frame2), light); V.sprite(e, s, light); if (e.df & 0x8000000 && e.frame2 && e.df & 0x4000000) V.sprite(e, f.frame(e.frame2), light); }
  solidOf(e, V) { e.anyRow = 1; const w = this.win(e.path), x = e.x >> 16; if (!w || x >= w[1] || x - ((e.sc * 32) >> 8) - 48 < w[2] * 128) { e.otz = 0; return; } this.project(e, V); if (e.otz < 1 || e.otz >= 0x681) return; const m = i => this.map.model(i), l = this.lightOf(e); V.model(e, m(e.frame), l, e.mode === 3 ? m(e.frame2) : null); }
  hud(px) { // 100250f0 on the picture STPANEL2.DAT; later calls lie underneath
    const s = this.stat, L = [], put = (...a) => L.push(a), t = this.t, icon = (v, x) => put(x, 0xbb, t.byte(0x100396e8 + v * 2) * 24, t.byte(0x100396e9 + v * 2) * 24 + 56, 24, 24), max = Math.max(28, Math.min(255, (s.shownMax * 0x86) >> 8)), now = Math.max(0, Math.min(max - 1, (s.shown * 0x86) >> 8));
    if (this.meter) { const a = -(((this.meter + 8) * 18) >> 8), v = a + 18; put(0x117, a + 0xcb, 200, v, 24, 18 - v); } put(0xec, 0xb8, 0x88, 0, 0x40, 0x1f); put(max + 0x41, 199, 200, 0x50, 0x24, 0x10); put(0x10, 0xb8, 0, 0, 0x50, 0x25); put(0x60, 0xd4, 0xc0, 0x20, 0x10, 5); icon(this.faceV, 0x2b); icon(this.lifeV, 0x103);
    for (let x = 0; x < max - 12; x += 64) put(0x5c + x, 0xca, 0x18, 0x28, Math.min(64, max - 12 - x), 13); for (let x = 0; x < now; x += 24) put(0x52 + x, 0xcd, 0, 0x28, Math.min(24, now - x), 6); for (let x = now; x < max;) { const u = x % 24, w = Math.min(24 - u, max - x); put(0x52 + x, 0xcd, u, 0x30, w, 6); x += w; }
    for (const [x, y, u, v, w, h] of L.reverse()) for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const c = this.panel[(v + j) * 256 + u + i]; if (c && x + i < 320 && y + j < 240) px[(y + j) * 320 + x + i] = c; }
  }
}
const api = { Run, Entity, LEVELS, S, s16, s8 }; if (node) module.exports = api; else root.HercRunner = api;
})(this);
