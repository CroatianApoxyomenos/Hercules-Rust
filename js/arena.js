// The two round arenas: Hydra (level 6) and Medusa (level 7), added to Play. Numbers and state logic are those of ENG1.DLL.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Play, overlap } = node ? require('./foes.js') : root.HercPlay, F = 65536;
const rand = n => Math.floor(Math.random() * n), pick = (...a) => a[rand(a.length)], gap = (a, b) => ((a - b + 512) & 1023) - 512, clamp = (v, n) => Math.max(-n, Math.min(n, v)), pace2 = (v, w) => v + 2 * Math.sign(Math.floor(w) - Math.floor(v)); // 10022b60: always two whole dots, so an odd distance ends in a tremble
const { view } = Play.prototype;
const NECKS = 0x100574d8;
const DROPS = { 6: [0x10056048, 0x100560e0, 0x10056168], 7: [0x10058b08, 0x10058ba0, 0x10058c40] }; // drop lists: easy, medium, hard
const NEXT = { 4: 2, 5: 4, 6: 0, 7: 6 }; // which extra neck joins, by the number grown so far (1001c3f0)
const SKEL = { rise: 0x10058d98, walk: 0x10058f18, step: 0x10058ef8, stop: 0x10058f80, turn: 0x10058e68, back: 0x10059140, wait: 0x10058eb8, hurt: 0x100590d0, stand: 0x10058d88 }, BLOWS = [0x10058f98, 0x10059008, 0x10059078];

const more = {
  sin(a) { return this.t.s16(0x1005a848 + (a & 1023) * 2) / 32768; },
  s32(a) { return this.t.u32(a) | 0; },
  arenaStart() { // also after every lost life: the original starts the whole fight again
    const p = this.p; this.fx = []; this.ents = this.ents.filter(e => !e.temp); this.reached = false; this.shake = 0; this.clock = 0; this.saved = false; this.bump = this.bumped = this.quake = 0; this.once = new Set(); // boss bar of both arenas: fades in 4 of 128 per tick, then fills, each blow takes 32 of 255, fades out 8 per tick (states 5 to 8 of 10012040)
    this.boss = { foe: null, health: 255, fade: true };
    this.drops = { at: 0, list: DROPS[this.level][this.difficulty | 0], num: 1, den: 1 };
    if (this.level === 6) this.hydraStart(); else { this.cam.z = p.z - 320; p.x = 952 * F; p.z = 76; this.medusaStart(); } [this.cam.x, this.cam.y] = this.camAt; this.cam.x = this.near(this.cam.x); this.follow(); // Level_Reset 1001f320: from the place in the level record one step towards him
  },
  arenaTick() {
    const p = this.p, x = p.x >> 16, d = Math.floor((x - 64) / 4096) * 4096; if (d) { p.x -= d * F; this.lastX -= d * F; this.cam.x -= d; } this.clock++; this.once.clear(); this.bumped = this.bump; this.bump = 0; this.r.aim(this.view()); if (this.saved && this.stat.health < 11) this.stat.health = 10; // 10072014: once the boss is as good as beaten Hercules cannot die (10015780)
    for (const e of this.ents) { e.x = this.near(e.x); }
    if (this.level === 6) this.hydraTick(); else this.medusaTick();
  },
  near(x) { const px = this.p.x >> 16; return x + Math.round((px - x) / 4096) * 4096; }, // the copy of a place that is closest to Hercules
  one(id, e, group = id) { if (this.once.has(group)) return; this.once.add(group); this.sfx(id, e); }, // the original's once-a-tick flags
  jolt(n) { n *= this.clock & 1 ? 1 : -1; this.bump = n > 8 ? n - n / 8 : n / 2; }, // height of the camera (10070cbc) after the first step of 10026730; World_SelectVisible has run by then, so the next tick shows it
  view() { const v = view.call(this); if (this.r.ring && this.bumped) v.y += Math.floor(this.bumped); return v; },
  running() { return this.p.vx >= F; },
  arenaScene(r) { if (this.level === 6) this.hydraDraw(r); else this.medusaDraw(r); },
  nextDrop() { // 1001b760: positive = item number, 0 = the next two numbers are the chance from here on, -1 = start again
    const d = this.drops; let v, n = 0; while ((v = this.s32(d.list + d.at * 4)) < 1 && n++ < 20) { d.at++; if (v < 0) d.at = 0; else { d.num = this.s32(d.list + d.at * 4); d.den = this.s32(d.list + d.at * 4 + 4); d.at += 2; } }
    if (rand(d.den) + 1 > d.num || d.num === d.den) { d.at++; return v; } return 0;
  },
  drop1(x, y, z, n, dir) { if (n) this.item(x, y, z, n | 0x200 | (dir === undefined ? 0x80 : dir ? 0x40 : 0x20)); }, // 100131c0; dir 1 = to the left
  speck(x, y, z, o) { this.fx.push({ x, y, z, a: 0, ai: 'mote', temp: true, vx: 0, vy: 0, vz: 0, g: 0, every: 1, ...o }); }, // small sprite: frame..last, one step per `every` ticks, then gone
  mote(e) { if (e.life === undefined) e.life = 0; e.life++; e.x += e.vx; e.y += e.vy; e.z += e.vz; e.vy += e.g; if (e.shrink) { e.size -= e.shrink; if (e.size < 0.03) e.gone = true; } if (e.spin) e.az = (e.az || 0) + e.spin; if (e.loud && !e.gone && !(this.md.sparks++ & 15)) this.sfx(0xd1e7 + rand(3), e); const low = this.ground; if (e.y >= low && e.g && !e.last) { if (e.hops) { const half = v => e.spin ? Math.trunc(v / 2) : v >> 1; e.hops--; e.vy = -Math.trunc(e.vy / 2); e.y = low + e.vy; e.vx = half(e.vx); e.vz = half(e.vz); if (e.spin) { e.spin >>= 1; const n = rand(10); if (n < 5) this.sfx(0xd9e0 + n, e); if (e.vy > -3) e.gone = true; } } else e.gone = true; } if (e.last && (e.every ? e.life % e.every === 0 : this.clock & 1) && ++e.frame > e.last) e.gone = true; },
  dust(x, y, z, power = 1, hops = 0) { this.speck(x, y, z, { bank: this.level === 6 ? 79 : 77, frame: 1 + rand(8), size: 1, shrink: 1 / 64, vx: (rand(12) - 6) * power, vy: -(4 + rand(8)) * power, g: 1, hops, flip: !!rand(2) }); },
  boulder(x, y, z, aimed = true) { // HYDRA_actor51 / MEDUSA_actor52 aimed at Hercules, with their shadows; aimed = false: HYDRA_actor47, which only falls
    const hydra = this.level === 6, k = rand(4), f = (hydra ? [0x42, 0x44, 0x40, 0x45] : [2, 3, 1, 12])[k], w = (hydra ? [0x14, 0x20, 0xf, 0x18] : [0x1c, 0x1c, 0x1c, 0xc])[k], turn = () => rand(64) - 32;
    this.fx.push({ x, y, z, bank: 0, a: 0, frame: f, ai: 'rockfall', temp: true, aimed, vx: hydra ? 0 : rand(10) - 5, vy: 0, vz: hydra ? 0 : rand(10) - 5, size: 1, ax: rand(1024), ay: rand(1024), az: rand(1024), spin: [turn(), turn(), turn()], shade: aimed && w });
  },
  rockfall(e) { // 1001e600, 10021d10, and 1001e3f0 for the ones that are not aimed
    const hydra = this.level === 6, low = this.ground; e.x += e.vx; e.y += e.vy; e.z += e.vz; e.vy += e.aimed ? 1 : 2; e.ax += e.spin[0]; e.ay += e.spin[1]; e.az += e.spin[2];
    if (!e.aimed) { if (e.y < low) return; e.gone = true; this.quake = 1; if (rand(2)) this.sfx(0x188 + rand(3)); return; }
    const hit = overlap(this.body(), this.box(e)); if (e.y < low && !hit) return; if (hit) this.hurt(0, e); else if (hydra) e.y = low;
    e.gone = true; this.quake = hydra ? 1 : 3; let i = 0; do this.dust(e.x, e.y, e.z); while (++i <= rand(4));
    if (hydra) { this.speck(e.x, e.y + 16, e.z, { bank: 79, frame: 0x3e, life: -1, last: 0x4c, every: 2, mix: 1 }); this.sfx(0x188 + rand(3)); const n = !hit && this.nextDrop(), at = this.lap(this.p.x >> 16); if (n) this.drop1(e.x, e.y, this.p.z, n, at <= 0x4e0 ? 0 : at >= 0xca0 ? 1 : undefined); }
    else { this.smoke(e.x, e.y + 16, e.z); if (rand(2)) this.sfx([0xd1cf, 0xd1d0, 0xd1d2, 0xd1d1][rand(10) / 3 | 0], e); }
  },
  shades(r) { for (const e of this.ents) if (e.shade && !e.gone) { const y = this.level === 6 ? 992 : 736; r.sprite(this.bank(this.level === 6 ? 79 : 77).frame(this.level === 6 ? 0x3e : 0x19), e.x, y, e.z, false, Math.min(1023, (e.shade * 256 / 20 | 0) + (y - e.y >> 3)) / 256, 0, 0, 1); } }, // 1001e810, 10021f00: only the width grows

  // ---- Hydra: setup 1001ac10, tick 1001ae00 ----
  hydraStart() {
    const at = [0x394, 0xdea], old = this.hy || { rock: 0, storm: 0 }, M = this.hy = { heads: 8, grown: 0, necks: [], got: 0, split: 0, rock: old.rock, storm: old.storm /* 1006f4a4 and 1006f180 run on through a new life */, end: 0, wait: 0, stones: [], buds: null, out: 0, tail: { at: 0xb40, t: 0, amp: 0, lash: false }, rain: { level: -1, wait: 0, seen: -1, mix: 0, speed: 0, wind: 100, roll: 0, drops: [] }, flash: null, light: 128, goal: 128, tint: 128, pool: null, body: { x: 2176, y: 845, z: 768, size: 2, ax: 0x3f0 }, floor: { x: 1024, y: 992, z: 656, size: 1023 / 128, ay: 512 } }; this.ground = 984;
    this.ents.filter(e => (e.type & 0xfff) === 0x31).forEach((e, i) => { e.x = at[i]; e.z = 128; e.frame = 9 + i; });
    M.shape = { lists: 0x10056680 }; this.morphSet(M.shape, 0); this.morph(M.shape); this.regrow(null); for (let i = 0; i < 88; i++) this.raindrop(i); this.sfx(0x180); this.sfx(0x193);
    for (const [x, frame, last] of [[0x860, 0x50, 0x5d], [0x8e0, 0x60, 0x67]]) this.fx.push({ x, y: 0x3ee, z: 0x280, bank: 79, a: 0, frame, first: frame, last, ai: 'child', temp: true }); // 1001dac0, 1001db40: the two children who called for help run out of the cave
  },
  child(e) { if (++e.frame > e.last) e.frame = e.first; e.z -= 7; if (e.z < 64) e.gone = true; }, // 1001daf0, 1001db70
  // ---- rain and thunder: 1001ed30, 1001ebf0, drops 10002500, 10002920 ----
  raindrop(i) { const a = rand(1024), q = 0xc0 + rand(0x60); this.hy.rain.drops[i] = [this.sin(a) * q, 0, this.sin(a - 256) * q]; },
  weather() {
    const h = this.hy, w = h.rain, B = 0x100588e0, row = n => w.level * n; if (w.wait > 0 && !--w.wait && w.level < 5) w.level++; w.roll = w.roll + w.speed & 255; for (let i = 0; i < 4; i++) this.raindrop((i + this.clock * 8) % 88);
    if (w.seen !== w.level) { // the original blends one step only, so its wind and lightning hardly change after the first cut
      w.seen = w.level; const light = this.t.byte(0x100589fb + row(6)); w.speed = Math.min(8, this.t.byte(B + 4 + row(36))); if (!w.level) { h.goal = light; this.sfx(0x192); } else { if (!w.mix) h.goal = light; w.mix += 2; w.wind = 100 + ((this.s32(0x100589bc + row(8)) - 100) * w.mix >> 8); }
    }
    const odds = this.s32(0x100589b8), d = h.goal - h.light, clap = () => this.sfx(rand(2) ? 0x190 : 0x18b); if (w.level < 0) { if (rand(odds) === 10) this.sfx(0x19c); } else if (h.flash === null) { h.flash = 9; clap(); } else { if (!rand(odds)) { h.flash = 4; clap(); } if (rand(odds * 2) === 10) this.sfx(0x19c); }
    if (h.flash !== null && h.flash >= 0) { h.tint = this.t.byte(0x10058a23 + h.flash * 6); if (this.clock & 1) h.flash--; /* game + 0x38 goes on from the menus, so either half is right */ } else if (d) h.tint = h.light += Math.sign(d) * (Math.abs(d) + 1 >> 1); this.r.tint = h.tint; // on the PC the light changes blended things only
  },
  stormDraw(r) { // 20 thin triangles from the floor to the top edge, filled with a column of 256 rows with a few lit ones that rolls down
    const w = this.hy.rain; if (w.level < 0) return; const place = { x: 2176, y: 992, z: 640, size: 2.25, ay: this.clock / 8 }, skew = Math.floor(this.sin(256 + (2176 - this.cam.x >> 2)) * w.wind), S = { w: 1, px: this.column = this.column || new Uint8Array(256) };
    for (let y = 0; y < 256; y++) { const k = (y - w.roll & 255) >> 1, n = Math.min(2, k / 42 | 0), q = k - n * 42; S.px[y] = q < 4 && this.t.u32(0x100588ac + (n * 4 + q) * 4) ? 255 : 0; }
    r.points({ V: w.drops.slice(0, 20) }, place).forEach((q, i) => { if (!q) return; const x = Math.round(q[0]), c = i * 68 % 128, x1 = x - Math.trunc(q[2] / 1024) + 2; if (q[1] > 0) r.list.push({ key: q[2] / 2, draw: () => r.tri([x, q[1]], [x1, q[1]], [x + skew, 0], [0, c + 128], [0, c + 128], [0, c], S, 65536, 0, 0, 32 * r.dusk >> 7) }); });
  },
  // scripts of (from, percent, ticks) triples: -24 names the shape to go to, -42 ends and names the next script (1001dd50, 10028aa0)
  morphSet(o, n) { o.anim = n; o.list = this.t.u32(o.lists + n * 4); o.i = -1; o.left = 0; },
  morph(o, fast) {
    if (--o.left >= 0) { o.k = o.left ? o.k + o.rate : o.to; return false; } let end = false;
    for (let n = 0; n < 40; n++) {
      const a = o.list + ++o.i * 6, c = this.t.s16(a), v = this.t.s16(a + 2), w = this.t.s16(a + 4);
      if (c === -42) { this.morphSet(o, v); end = true; } else if (c === -24) { o.b = w; o.to = v / 256; } else if (c === -1) { o.i = -1; end = true; }
      else if (c >= 0) { let d = w & 0x4000 ? (w & 0x3fff) + rand(6) : w; if (fast) d = Math.max(1, d / 3 | 0); o.a = c; o.k = v / 256; o.left = d; const u = o.tab === undefined ? 256 : F; o.rate = Math.trunc((o.to - o.k) * u / Math.max(1, d)) / u; return end; /* 10028aa0 counts body and heads in whole 256ths, 1001dd50 the necks 256 times finer */ }
    }
    return end;
  },
  regrow(n) { // 1001c3f0: the first cut brings three necks, each later one the same neck and another
    const h = this.hy; if (n) h.necks[n.id] = null; if (!h.grown) { this.neck(7); h.grown = 1; } else if (h.grown === 1) { [3, 1, 5].forEach(i => this.neck(i)); h.grown = 4; } else { this.neck(n.id); if (NEXT[h.grown] !== undefined) this.neck(NEXT[h.grown++]); }
  },
  neck(id) { // 1001c4d0 with HYDRA_actor41_init and HYDRA_actor45_init
    const g = i => this.s32(NECKS + id * 84 + i * 4), first = !this.hy.grown, size = [], len = [0], full = 0xd4 / 256;
    for (let i = 0; i < 10; i++) { size.push(this.t.s16(0x10057778 + (id * 10 + i) * 4) / 256); len.push(this.s32(0x100578b8 + (id * 16 + i + 1) * 4)); }
    const n = this.hy.necks[id] = { id, x: g(0) / F, y: g(1) / F, z: g(2) / F, turn: g(3) + 512, off: [g(6), g(7), g(8)], reach: g(9), tilt: g(13), x0: g(16), x1: g(17), size, len, lists: 0x10057450, tab: id, sway: rand(1024), st: first ? 3 : 0, t: first ? 60 : 0, grow: 0, dx: 0, flag: 0, roar: 30 + rand(30), wait: 0, pts: [], linked: id & 1 };
    n.head = { lists: 0x100565f8, size: first ? full : 0x90 / 256, ax: 768, ay: 0, az: 512, vx: (5 + rand(5)) * (rand(2) * 2 - 1), vy: -4, vz: -5, hops: 0 };
    this.morphSet(n, id); this.morph(n); this.morphSet(n.head, 0); this.morph(n.head); this.neckShape(n); if (!first) this.one(0x183, null, 'call');
  },
  inReach(n) { const x = this.p.x >> 16; return x >= n.x0 && x <= n.x1; },
  neckShape(n) { // 1001c720: ten rings, each turned against the one before by a blend of two rows of the angle table
    const row = (r, i) => this.t.s16(this.t.u32(0x10057498 + n.tab * 4) + (r * 11 + i) * 2), h = this.hy; let y = n.y, z = n.z, th = n.turn, A = -512, B = -512, br = h.breath || [0, 0, 0]; n.pts = [{ x: n.x, y, z, ax: n.turn, ay: 0, az: 0, size: n.size[0], off: n.off.map((v, i) => v + br[i]) }]; n.facing = false;
    for (let i = 1; i < 11; i++) {
      let x = n.x, len = n.len[i]; const wave = this.sin(n.sway + i * 0x66) * i, lo = this.s32(0x10057ab8 + i * 4), hi = this.s32(0x10057ae8 + i * 4); br = br.map(v => v >> 1);
      if (n.st < 2) { len = n.t < lo ? 0 : n.t > hi ? len : Math.trunc(len * (n.t - lo) / (hi - lo)); if (!n.st && i === 1 && n.t < 24) len += Math.trunc((24 - n.t) * ({ 1: 110, 3: 40, 5: 114 }[n.id] || 0) / 24); }
      if (n.st === 2) len = 0; else if (n.st === 1) x += wave * 32; else if (n.st === 4) { len += n.grow; x += n.dx * i / 10 + wave * 3 * (n.t < 17 ? (16 - n.t) / 16 : n.t >= 56 ? (n.t - 56) / 8 : 0); } else x += wave * 3;
      y += this.sin(th) * len; z -= this.sin(th + 256) * len; A += row(n.a, i); B += row(n.b, i); th = n.turn - Math.floor((B - A) * n.k) - A; n.pts.push({ x, y, z, ax: th + 512, ay: 0, az: 0, size: n.size[i - 1], off: n.off.map((v, j) => v + br[j]) });
    }
    const t = n.pts[10], e = n.head; if (!e || n.st === 1 || n.st === 2 || e.cut) return; e.x = t.x; e.y = t.y; e.z = t.z; e.off = t.off;
    if (h.heads < 1) { e.ax -= clamp(gap(e.ax, 0x180), 8); if (!e.limp) { e.limp = true; this.morphSet(e, 3); this.one(0x19e, null, 'call'); } if (!rand(0x78)) this.sfx(0x184); } else e.ax = n.tilt + t.ax;
    if (this.inReach(n)) { n.facing = true; const p = this.p, a = this.towards(p.z - e.z, p.x / F - this.near(e.x)) + 512; e.ay -= clamp(gap(e.ay, a), n.st === 4 && n.t > 37 ? 0 : 12); } else { e.ay -= clamp(gap(e.ay, Math.floor(this.sin(n.sway * 2 + 256) * 64)), 4); }
    t.ax = e.ax - 96; t.ay = e.ay; t.az = e.az + 512;
  },
  towards(dz, dx) { dz = Math.floor(dz); dx = Math.floor(dx); const a = Math.abs(dz), b = Math.abs(dx), at = (v, w) => this.t.s16(0x10055c28 + Math.floor(v * 512 / w) * 2); let v = a === b ? a && 128 : b < a ? at(b, a) : 256 - at(a, b); if (dz < 0) v = 512 - v; return dx < 0 ? 1024 - v : v; }, // 1001ce80: whole angles from a table
  hydraTick() {
    const h = this.hy, p = this.p, px = p.x >> 16; h.bare = h.out > 1; /* 1001bab0: she is gone the tick after the second stone */ const live = h.necks.filter(Boolean).sort((a, b) => Math.abs(a.x - px) - Math.abs(b.x - px));
    if (h.heads > 0) this.morph(h.shape); h.breath = this.shapeShift(0x10056398); const torn = h.split;
    for (const n of live) { if (this.morph(n, n.facing && n.anim < 8)) n.end = true; else n.end = false; if (n.end) n.tab = n.anim; if (n.st < 5) this.neckShape(n); this.neckState(n); if (h.out) { if (n.head) { this.behead(n); n.st = 5; } else h.necks[n.id] = null; } }
    this.tailTick(); if (torn && h.split < 1) h.split += 1 / 16;
    if (h.heads > 0 && --h.rock < 1) { h.rock = 30 + rand(75); const d = this.running() ? (234 + rand(64)) * (p.left ? -1 : 1) : rand(96) - 48; this.boulder(Math.max(1056, Math.min(3424, px + d)), 192, p.z); } let jolt = 0;
    if (h.storm > 0) { h.storm--; jolt = h.storm ? 3 : 0; if (!(this.clock & 3)) { this.boulder(this.near(rand(4096)), 192, 256 - rand(128), false); this.dust(this.near(rand(4096)), 192, 256 - rand(128)); } } if (this.quake > 0) { this.quake--; jolt = 9; } if (jolt) this.jolt(jolt); if (h.heads < 1) this.hydraEnd();
    for (const n of h.necks) if (n && n.head) this.headTick(n); this.stood = this.r.project(null, p.x >> 16, p.y >> 16, p.z); this.weather(); // from here on the handlers, 10025d00
    this.boss.health = Math.max(0, 255 - 32 * (8 - h.heads)); if (h.pool && h.pool.frame < 0x2d && ++h.pool.t % 3 === 0) h.pool.frame++;
    for (const s of h.stones) if (!s.down) { s.y += s.vy; s.vy += 2; if (s.y >= s.stop) { s.y = s.stop; s.down = true; this.quake = 1; this.sfx(0x188); if (++h.out === 1) { this.sfx(0x19f); this.sfx(0x193); this.sounds.push(-0x180); h.pool = { x: 0xf00, y: 984, z: 0x26f, ax: 768, size: 1023 / 256, frame: 0x1d, t: 0 }; } } } // 1001ea90
  },
  shapeShift(a) { const s = this.hy.shape; return [0, 1, 2].map(j => { const v = f => this.s32(a + (f - 34) * 12 + j * 4); return v(s.a) + Math.trunc((v(s.b) - v(s.a)) * Math.round(s.k * 256) / 255); }); }, // shift of a part for the body's present shape
  tailTick() { const q = this.hy.tail; q.at = (q.at + 0x2d00 - 0x51) % 0x2d00; q.pose = q.lash; if (q.lash) { q.wave = q.t -= 0x96; if (q.t < -0x1680) { q.t = rand(100); q.lash = false; } } else if (--q.t < 0) { q.t = 0; q.lash = true; q.amp = 8 + rand(16); } }, // 1001bce0, 1001bf40
  neckState(n) {
    const h = this.hy, e = n.head;
    if (n.st === 0) { n.t++; n.sway += 20; if (e) e.size = Math.trunc(0x90 + (0xd4 - 0x90) * n.t / 64) / 256; if (n.t > 63) { if (e) e.size = 0xd4 / 256; n.st = 3; } else this.budsGrow(); }
    else if (n.st === 1) { // the stump thrashes and draws back, then the next necks grow
      const q = n.pts[10]; this.speck(q.x, q.y, q.z, { bank: 79, frame: 15, last: 20, every: 3, size: 2, vx: rand(30) - 15, vy: -4 - rand(8), g: 2 }); // 1001c720: in every tick, some ring is always drawing back
      if (n.t < 1) { this.budsGrow(); if (h.quiet > 0) h.quiet--; else n.st = 2; return; } n.sway += 80;
      if (--n.t === 1) { if (e) n.t = 2; else if (!h.split) { h.split = 1 / 16; h.quiet = 5; if (h.grown === 1) h.buds = [0, 1, 2].map(i => { const g = j => this.s32(0x10057b18 + i * 40 + j * 4); return { x: g(1) / F, y: g(2) / F, z: g(3) / F, ax: g(4), ay: g(5), az: g(6), id: g(7), size: 0.25, born: this.clock }; }); } }
    } else if (n.st === 2) { this.budsGrow(); if (h.heads > 0) this.regrow(n); // 1001da00: after the last blow the stump stays
    } else if (n.st === 3) { // 1001d170
      n.sway += 6; if (n.end && n.wait-- < 1 && this.stat.health > 0 && this.inReach(n) && !n.flag && h.heads > 0) {
        const aim = Math.max(1152, Math.min(3312, this.p.x / F + rand(32) - 16 + n.off[0] / 512)); if (!h.necks.some(o => o && o.st === 4 && Math.abs(o.aim - aim) <= 124)) { n.aim = aim; n.st = 4; n.t = 0; this.morphSet(n, 8 + n.id); n.left = 0; n.tab = 8 + n.id; n.flag = 1; }
      } if (n.roar-- < 1 && n.wait >= 0 && this.inReach(n) && !n.flag && h.heads > 0) n.flag = 2;
    } else if (n.st === 4) { // 1001d360
      const t = n.t++; n.sway += 6; if (t === 0x1c) { this.morphSet(e, 2); e.left = 0; n.flag = 0; this.sfx(0x598c + rand(4), e); } if (t === 0x28) this.sfx(0x5196 + rand(4), e); if (t === 0x2d && !rand(2)) this.sfx(0x51a0 + rand(2), e);
      const f = t > 27 && t < 39 ? (t - 28) / 10 : t > 52 && t < 64 ? (63 - t) / 10 : null; if (f !== null) { n.dx = (n.aim - n.x) * Math.min(1, f); n.grow = Math.trunc(n.reach * f); } if (n.end) { n.st = 3; this.morphSet(n, n.id); n.left = 0; n.grow = 0; n.wait = 0; }
    }
  },
  budsGrow() { // 1001d910: the three blood fountains of the first cut; every cut or growing neck moves them on, so three necks do it three times a tick
    const h = this.hy; for (const b of h.buds || []) { b.off = [6, 7, 8].map((k, i) => this.s32(NECKS + b.id * 84 + k * 4) + h.breath[i]); if (b.hold === undefined) { b.size += 90 / 256; if (b.size >= 2.25) b.hold = 15; } else if (--b.hold < 0) { b.size -= 1 / 32; if (b.size < 1) h.buds = h.buds.filter(q => q !== b); } }
  },
  headTick(n) { // HYDRA_actor45_draw, cut test 1001b370
    const e = n.head, p = this.p, h = this.hy; if (e.cut) {
      this.morph(e); e.x += e.vx; e.y += e.vy; e.z += e.vz; if (e.vy < 32) e.vy++; e.ax += 16; e.ay -= e.vy >> 1; e.az += e.vy >> 1;
      if (e.y >= 984) { h.storm = h.storm || (8 - h.heads) * 30; this.one(0x188); e.vx = Math.trunc(e.vx / 2); e.vy = Math.trunc(-e.vy * 2 / 3); e.y = 984 + e.vy; const q = this.r.project(null, e.x, e.y, e.z), sx = q && q[0], sy = q && q[1]; if (e.hops++ > 1 || !q || sx < -32 || sx > 352 || sy < -32 || sy > 272) n.head = null; } // or as soon as it lands off the screen (1002ae50)
      if (e.z < 8) n.head = null; return;
    }
    const roar = n.flag === 2; if (this.morph(e)) { if (n.flag === 1) { e.k = 0; e.left = 10; } else if (roar) { n.flag = 3; this.morphSet(e, 1); e.left = 0; this.sfx(0x5984, e); } else if (n.flag === 3) { n.flag = 0; n.roar = 30 + rand(30); } }
    const q = n.seen, at = this.stood; n.seen = n.st === 4 && n.t > 0x24 && n.t < 0x39 ? this.jaws(n) : null; if (n.st !== 4 || n.t < 0x26 || n.t > 0x38 || !q || !at) return; const me = this.onScreen(this.body(), at), blow = p.atk & 0x18 && this.onScreen(this.body(1), at); /* the points and the place of the last picture */ if (q.length < 3 || q.some(v => !v)) return;
    const xs = q.map(v => v[0]), ys = q.map(v => v[1]), among = (v, a, b) => v >= a && v <= b;
    const meet = (a, x0, y0, x1, y1) => a && ((among(a[0], x0, x1) || among(a[2], x0, x1)) && (among(a[1], y0, y1) || among(a[3], y0, y1)) || (among(x0, a[0], a[2]) || among(x1, a[0], a[2])) && (among(y0, a[1], a[3]) || among(y1, a[1], a[3]))); // two boxes that cross without a corner in each other do not count
    if (meet(me, Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys))) this.hurt(0x22, e); // the original tests this first
    if (blow && meet(blow, xs[0] - 12, ys[0] - 12, xs[0] + 12, ys[0] + 12)) { const b = p.atk & 8 || 16; p.atk &= ~b; p.spent |= b; this.cut(n); } // 10019b40: one swing cuts one head
  },
  jaws(n) { const m = i => this.map.model(i), A = m(n.head.a), B = m(n.head.b), out = []; A.parts.forEach((q, i) => { if (q.ex.length) { const P = this.r.points(q, n.head, B.parts[i], n.head.k); for (const j of q.ex) out.push(P[j]); } }); return out; },
  onScreen(b, q) { if (!b) return null; const p = this.p, x = q[0] - (p.x >> 16), y = q[1] - (p.y >> 16); return [b[0] + x, b[1] + y, b[3] + x, b[4] + y]; }, // Hercules' lane is drawn at full size
  cut(n) { // 1001d6c0
    const h = this.hy, e = n.head; if (![3, 4].includes(n.st)) return; const v = { 0: 1, 2: 2, 4: 4, 6: 8 }[n.id]; let item = 0; if (v && !(h.got & v)) { h.got |= v; item = 9; } else item = this.nextDrop(); this.drop1(this.near(e.x), e.y, this.p.z, item, n.id < 2 ? 0 : n.id > 4 ? 1 : undefined);
    this.sfx(0x5985 + rand(3), e); if (this.stat.health <= 0) return; this.behead(n); n.st = 1; n.t = 63; n.born = this.clock; h.heads--; h.rain.wait = 60; if (!h.heads) this.saved = true;
  },
  behead(n) { const e = n.head; if (!e || e.cut) return; e.cut = true; this.morphSet(e, 4); e.left = 0; if (this.once.has('cut')) return; this.once.add('cut'); this.sfx(0x5994 + rand(2), e); this.sfx(0x5993, e); this.sfx(0x1a2); },
  hydraEnd() { // case list of 1001ae00: five rocks close the cave
    const h = this.hy, R = [[0xf00, 0x26f, 1023, 0x4b, 0x3ae], [0x8a, 0x134, 0x27b, 0x4b, 0x3ae], [0x8a0, 0xda, 0x180, 0x48, 0x3bb], [0xc18, 0xda, 0x1dd, 0x4c, 0x3c1], [0x4ca, 0xda, 0x1dd, 0x4d, 0x3bf]];
    if (!h.end) { h.end = 1; h.wait = 60; h.storm = 900; return; }
    if (--h.wait > 0) return; if (h.end < 6) { const [x, z, size, frame, stop] = R[h.end - 1]; h.stones.push({ x, y: 80, z, size: size / 128, ay: 0x3c0, frame, stop, vy: 0 }); h.wait = h.end === 5 ? 60 : 30; if (h.end === 1) this.speech = 1042; } else if (h.end === 6) { this.reached = true; this.boss.over = 60; } h.end++;
  },
  hydraDraw(r) {
    r.torn = !!this.hy.split; // 1001d780: the faces inside the wound show once the body tears
    const c = this.cam, back = this.nearest([0x3f, 0x53, 0x6f]), m = i => this.map.model(i), h = this.hy; r.px.fill(back);
    for (const at of [0xb80, 0x580]) { const q = r.project(null, at, 768, 0), d = this.lap(c.x) - at; if (q) this.sky(100 - Math.trunc(d / 8) - (Math.round(q[0]) - 56), 0, Math.round(q[0]) - 56, Math.round(q[0]) + 24, 204); } // 1001efe0: the sky behind the two openings
    const b79 = this.bank(79); r.solid(m(3), h.floor, null, 0, null, null, 768); this.shades(r); this.stormDraw(r); if (h.pool) r.card(b79.frame(h.pool.frame), h.pool); // 1001e090: her blood spreads on the floor
    for (const s of h.stones) r.solid(m(s.frame), s);
    if (!h.bare) {
      const out = [], s = h.shape, b = h.body; r.solid(m(s.a), b, m(s.b), s.k, null, out); const body = out.slice(); r.solid(m(47), { x: b.x, y: b.y - 70, z: b.z - 60, size: 2, ax: 0x3f1, off: this.shapeShift(0x10056338).map((v, i) => v + [-31, 8, -5][i]) }, m(46), h.split, this.pairsAt(0x10056220), out);
      this.tube(r, m(5), this.tailRings(), this.pairsAt(0x100561f0), body, this.pairsAt(0x10056208)); for (const n of h.necks) if (n) this.neckDraw(r, n, m, out);
      if (h.buds) for (const q of h.buds) r.card(b79.frame(21 + ((this.clock - q.born + 1) / 3 | 0) % 8), q);
    }
  },
  tailRings() { // 1001bce0 sways, 1001bf40 lashes: a wave runs down the tail and lifts it
    const q = this.hy.tail, b = this.hy.body, wave = v => this.sin(Math.trunc(Math.trunc(v / 16) * F / 45) + 256 >> 9); /* 1002bec0: whole degrees to the nearest step */ let off = this.shapeShift(0x100562d8); const L = [{ x: b.x, y: b.y + 107, z: b.z + 191, ax: 456, off }];
    for (let i = 1; i < 11; i++) { off = [i > 1 ? off[0] >> 1 : off[2], 0, 0]; const at = (i - 1) * 0x140, up = q.pose ? Math.min(0, wave(at + q.wave) * q.amp) * this.t.u16(0x100562b8 + i * 2) / 4 : 0; L.push({ x: b.x + wave(q.at + at) * 16 * i, y: Math.min(992, L[0].y + 4 + i * 4 + up), z: L[0].z + 16 + 16 * i, ax: q.pose ? 512 : 482, off, size: [272, 240, 208, 176, 144, 112, 80, 48, 16, 2][i - 1] / 256 }); } return L;
  },
  pairsAt(a) { const l = []; for (let i = 0, k = this.t.byte(a); i < k; i++) l.push([this.t.byte(a + 1 + i * 2), this.t.byte(a + 2 + i * 2)]); return l; },
  // rings of one tube model from the body outwards. edge = [own vertex, the one that takes the place of the ring before] pairs (10031990); links = first ring taken from the body's exported points
  tube(r, M, rings, edge, out, links) {
    const part = M.parts[0]; let P; if (links) { P = []; for (const [i, j] of links) P[i] = out[j]; } else { P = r.points(part, rings[0]); r.faces(part, P); }
    for (const g of rings.slice(1)) { const Q = r.points(part, g); for (const [a, b] of edge) Q[b] = P[a]; r.faces(part, Q); P = Q; }
  },
  neckDraw(r, n, m, out) {
    const e = n.head; if (e) r.solid(m(e.a), e, m(e.b), e.k); if (n.st === 5) return;
    if (n.st === 1) { const q = n.born === this.clock ? { ...n, z: n.z + 32 } : n.pts[10]; r.card(this.bank(79).frame(21 + ((this.clock - n.born + 1) / 3 | 0) % 8), { x: q.x, y: q.y, z: q.z - 32, size: 1 }); } // 1001df50: faces the camera; made at the root of the neck, its first of three ticks is the one of the cut
    this.tube(r, m(n.id === 1 || n.id === 5 ? 0x4e : 4), n.pts, this.pairsAt(0x10056240), out, n.linked ? this.pairsAt({ 1: 0x100562a0, 3: 0x10056270, 5: 0x10056288, 7: 0x10056258 }[n.id]) : null);
  },

  // ---- Medusa: setup 10021050, tick 10021210 and MEDUSA_actor46_draw ----
  medusaStart() {
    this.ground = 728; this.r.tint = 77; // header byte 0x2c of the map: the light on blended things
    const old = this.md || { said: 0, snake: 0 }, M = this.md = { hits: 8, idle: 3, timer: 30, asked: 0, hit: false, skel: 0, next: 500, order: 0, told: false, sparks: 0, said: old.said, snake: old.snake /* 1006fe58 and 1006fe54 start at 0 and outlast a life */, beams: null, floor: { x: 1024, y: 736, z: 656, size: 1023 / 128, ay: 512 }, posts: [] };
    for (let i = 0; i < 8; i++) M.posts.push({ x: 160 + 512 * i, st: 0, parts: [{ frame: 16, x: 160 + 512 * i, y: 704, z: 178, size: 2 }], glass: { x: 160 + 512 * i, y: 544, z: 226, ay: 512, vy: 0 } });
    M.her = { x: 952, y: 752, z: 640, size: 2, list: 0x10059398, bank: 77, st: 0, frame: 61, on: false }; this.setAnim(M.her, 0); this.sfx(0x1c6);
    for (let i = 0; i < 16; i++) this.fx.push({ x: 32 + 256 * i, y: 672, z: 8, bank: 77, frame: 93 + i % 8, a: 0, ai: 'torch', temp: true, mix: 1, lit: 93, odd: rand(2) });
  },
  torch(e) { if ((this.clock & 1) === e.odd && ++e.lit > 100) e.lit = 93; e.frame = Math.abs(e.x - (this.p.x >> 16)) < 1024 ? 0 : e.lit; }, // 10021780: only those across the arena are seen, the near ones hang behind the camera
  cue(e, v) { // callbacks 1 to 6 of her scripts (table at 10058b00 onwards)
    const M = this.md, idle = () => this.medusaRest(); if (!M || e !== M.her) return;
    if (v === 1) { if (M.idle) M.idle--; else if (!M.asked && this.stat.health > 0 && rand(4) < 3) { M.asked = 1; this.setAnim(e, 3); if (!rand(4)) this.sfx(0x1c2); } }
    else if (v === 2) { const L = [0x10058ce0, 0x10058d10, 0x10058d38][this.difficulty | 0]; let k = this.s32(L + M.order++ * 4); if (k < 0) { M.order = 1; k = this.s32(L); } this.setAnim(e, k === 0 ? 2 : k === 1 ? 6 : 5); }
    else if (v === 3) { e.st = 2; M.timer = 180; M.ring = { x: 1024, y: 736, z: 656, ax: 128, size: 3, i: 0, left: 0 }; this.sfx(0x1d3); this.sfx(0x1cd); }
    else if (v === 4) { e.st = 1; this.sfx(0x1c7); this.sfx(0x1c8); M.beams = [-16, 16].map(d => ({ x: this.p.x / F + d, y: e.y - 8, z: 640, st: 0, eye: d < 0 ? 33 : 140 })); if (M.hits === 1 && M.beams.some(b => M.posts.some(q => q.st === 6 && Math.abs(q.glass.x - b.x) <= 32))) this.saved = true; this.beamTick(); }
    else if (v === 5) this.medusaNext(); else if (v === 6) { for (const d of [-1, 1]) this.fx.push({ x: e.x + d * 1023, y: e.y - 96, z: e.z - 100, y0: e.y - 96, bank: 77, frame: 0x82, a: 0, ai: 'snakes', temp: true, mix: 1, st: 0, way: -d, v: 0, life: 2048, flip: d > 0 }); this.sfx(0x1e6); for (const q of this.fx.slice(-2)) this.sounds.push([0x59e5, q, e]); /* 100075e3: heard at her place first */ idle(); }
  },
  medusaRest() { const M = this.md; M.asked = 0; M.her.st = 0; M.timer = 30; }, // 100218f0
  medusaNext() { const M = this.md, e = M.her; this.medusaRest(); if (M.hits < 1) { if (!M.dying) { M.dying = 1; this.setAnim(e, 7); this.sfx(0x1c1); } return; } if (!M.hit) { this.setAnim(e, 0); return; } M.hits--; M.hit = false; },
  medusaTick() {
    const M = this.md, e = M.her, p = this.p, px = p.x >> 16; M.timer--; for (const q of M.posts) { const d = this.near(q.glass ? q.glass.x : q.x) - (q.glass ? q.glass.x : q.x); if (q.glass) q.glass.x += d; for (const a of q.parts) a.x = this.near(a.x); q.x = this.near(q.x); }
    if (!M.gone) { this.pairStep(e); e.x = px; } if (e.st === 1) this.beamTick(); else if (e.st === 2) {
      if (!(this.clock & 3)) { if (!rand(8)) this.boulder(this.near(rand(4096)), 392, 424 - rand(348)); else this.boulder(px + (this.running() ? (120 + rand(32)) * (p.left ? -1 : 1) : rand(64) - 32), (p.y >> 16) - 280, p.z); } this.dust(this.near(rand(4096)), 392, 424 - rand(348)); this.jolt(4); if (M.timer < 0) { this.bump = 0; this.medusaRest(); } }
    if (this.quake > 0) { this.quake--; this.jolt(10); } const w = M.ring; if (w && --w.left < 1) { w.left = this.t.s16(0x10058d50 + w.i * 4); w.frame = 0x76 + this.t.s16(0x10058d54 + w.i * 4); w.i += 2; if (w.left < 0) M.ring = null; } // 100219e0
    M.posts.forEach((q, i) => this.postTick(q, i)); this.boss.health = Math.max(0, 255 - 32 * (8 - M.hits));
    if (M.hits > 0 && --M.next < 1) { M.next = 60 + rand(120); if (M.skel < 3) { const d = this.running() ? (496 + rand(64)) * (p.left ? -1 : 1) : (pick(0, 1) ? 48 + rand(96) : rand(96) - 144); this.skeletonNew(px + d); } }
    if (M.dying === 2 && !(this.clock & 3) || M.dying === 3 && !(this.clock & 1)) this.crumble(e, 1); if (M.dying && M.timer < 1) { M.timer = 20; M.dying++; if (M.dying === 3) this.speech = -1039; if (M.dying === 4) { M.timer = 90; M.gone = true; M.ring = null; for (const [x, y, wait] of [[0, -72, 0], [-2048, -128, 5], [2048, -56, 8], [-1024, -64, 10]]) this.fx.push({ x: this.near(e.x + x), y: e.y + y, z: e.z - 8, bank: 77, frame: 0, a: 0, size: 3, mix: 1, left: wait, ai: 'blast', temp: true }); for (let i = 0; i < 100; i++) this.crumble(e, 2); this.sounds.push(-0x1c6); this.sfx(0x1ea); } if (M.dying === 5) { this.reached = true; this.boss.over = 60; } }
  },
  blast(e) { if (--e.left > 0) return; e.left = 2; e.frame = e.frame ? e.frame + 1 : 0x86; if (e.frame > 0x93) e.gone = true; }, // 10021940
  crumble(e, n) { this.speck(e.x + rand(1600) - 800, e.y - 128, e.z - 24, { bank: 77, frame: 1 + rand(8), size: 1, shrink: 1 / 64, vx: (rand(10) - 5) * n, vy: -(rand(8) + 3) * n, vz: -(rand(8) + 1) * n, g: 1, hops: n > 1 ? 3 : 0, loud: n > 1, flip: !!rand(2) }); },
  smoke(x, y, z) { this.speck(x, y, z, { bank: 77, frame: 9, last: 24, every: 0, size: 2, mix: 3, vy: -(1 + rand(5)) / 2 }); },
  beamTick() { // 10022280, 10022440
    const M = this.md, e = M.her, p = this.p, px = p.x >> 16, B = M.beams, end = b => { b.st = -1; }, hush = () => this.sounds.push(-0x1c7);
    B.forEach((b, i) => {
      if (b.st < 0) return; // each of the two ends by itself: both groan when both come back
      if (b.st === 0) {
        b.z -= 32; for (const q of M.posts) { if (q.st === 6 && b.z < p.z + 164 && Math.abs(q.glass.x - b.x) <= 32) { b.st = 2; b.post = q; M.timer = 30; this.sfx(0x51ce, q.glass); if (!M.told) { M.told = true; this.speech = 1038; } break; } if (!q.st && b.z < p.z + 132 && Math.abs(q.x - b.x) <= 44) { b.st = 1; b.post = q; this.sfx(0x51c9, q.parts[0]); break; } }
        if (!b.st) { for (const s of this.ents) if (s.ai === 'bones' && !s.gone && b.z < p.z + 8 && Math.abs(s.x - b.x) <= 15) s.hp = 0; if (p.y >> 16 >= 720 && b.z < p.z + 8 && Math.abs(px - b.x) <= 16) { hush(); this.hurt(3, b); if (!rand(4)) this.sfx(0x1c5); end(b); } else if (b.z < p.z - 32) { hush(); end(b); } }
      } else if (b.st === 1) { b.y -= 4; if (!(this.clock & 1)) this.dust(b.x + rand(32) - 16, b.y + rand(32) - 16, b.z); if (b.y < 576) { end(b); hush(); this.sounds.push(-0x1c9); const q = b.post; if (q.parts.length === 1) { q.parts = [[11, 704], [2, 640], [3, 576], [4, 512]].map(([frame, y]) => ({ frame, x: q.x, y, z: 178, size: 1 })); if (!(M.posts.indexOf(q) & 1)) this.drop1(q.x, 512, p.z, 9); this.sfx(0xd1c0, q.parts[3]); } } }
      else { const g = b.post.glass, go = pace2; b.x = go(b.x, g.x + (i ? 8 : -8)); b.y = go(b.y, g.y); b.z = go(b.z, p.z + 164); b.back = [px + (i ? 204 : -31), 671, 544]; if (!(this.clock & 1)) this.smoke(...b.back); if (M.timer < 1) { end(b); hush(); this.setAnim(e, 1); this.sfx(0x1c3 + rand(2)); M.hit = true; } }
      if (!(this.clock & 1)) this.smoke(b.x, b.y, b.z + 6);
      if (b.st < 0 && b.post && !(i && B[0].post)) b.post.st++; // 10022280
    });
    if (B[0].st !== B[1].st) { if (B[0].st > 0) end(B[1]); else if (B[1].st > 0) end(B[0]); } if (B.every(b => b.st < 0)) { M.beams = null; this.medusaNext(); }
  },
  postTick(q, i) { // MEDUSA_actor48_draw (pieces) and MEDUSA_actor45_draw (mirror)
    const g = q.glass, px = this.p.x >> 16, st = q.st, fly = st > 4; /* the mirror sees the state of the tick before */ if (q.st > 0 && q.st < 5) for (const a of q.parts) if (!a.vz && q.st < 5) { a.vx = (7 + rand(5)) * (a.x < px ? -1 : 1); a.vy = -5 - rand(5); a.vz = -8 - rand(8); a.hops = 0; a.ax = 0; q.st++; }
    if (fly) for (const a of q.parts) if (a.vz !== undefined) { if (!(this.clock & 7)) this.smoke(a.x, a.y, a.z); a.x += a.vx; a.y += a.vy; a.z += a.vz; if (a.vy < 32) a.vy++; a.ax += a.vy + 4; if (a.y >= 720) { for (let n = a.hops; n < 4; n++) this.dust(a.x, a.y, a.z); if (!a.hops++) this.quake = 3; a.vx = Math.trunc(a.vx / 2); a.vz = Math.trunc(a.vz / 2); a.vy = -Math.trunc(a.vy / 2); a.y = 720 + a.vy; if (a.vy > -3) a.gone = true; } } q.parts = q.parts.filter(a => !a.gone);
    if (!g) return; if (st === 5) { g.y += g.vy; if (g.vy < 32) g.vy++; if (g.y >= 720) { if (!g.rang) { g.rang = true; this.sfx(0x59cb, g); } g.vy = -Math.trunc(g.vy / 4); g.y = 720 + g.vy; if (g.vy > -3) q.st = 6; } }
    else if (st === 7) { g.vx = rand(4) - 2; g.vy = -8 - rand(8); g.vz = -10 - rand(8); q.st = 8; this.sfx(0x59ca, g); } else if (st === 8) { g.x += g.vx; g.y += g.vy; g.z += g.vz; g.ay += 48; if (g.vy < 32) g.vy++; if (g.y >= 720) { g.vx = Math.trunc(g.vx / 2); g.vz = Math.trunc(g.vz / 2); g.vy = -Math.trunc(g.vy / 2); g.y = 720 + g.vy; if (g.vy > -3) q.glass = null; } }
  },
  snakes(e) { // MEDUSA_actor51_draw
    if (!(this.clock & 3) && ++e.frame > 0x85) e.frame = 0x82; if (overlap(this.body(), this.box(e))) { this.hurt(2, e); e.gone = true; return; } this.speck(e.x, e.y, e.z, { bank: 77, frame: 0x7a, last: 0x81, mix: 1 });
    if (!e.st) { const a = Math.trunc((540 - e.z) * 2048 / 464); e.y = e.y0 - (Math.round(4096 * Math.cos((a - 1024) * Math.PI / 2048)) * 0x780 >> 16); e.z -= 16; if (e.z <= this.p.z) { e.z = this.p.z; e.st = 1; e.flip = !e.flip; let n = rand(3); if (n === this.md.snake) n = (n + 2) % 3; this.md.snake = n; e.y0 = [680, 712, 728][n]; } }
    else { e.y = pace2(e.y, e.y0); e.x += e.v / 4; e.life -= Math.abs(e.v >> 2); e.v += e.way * 2; if (e.life < 1) e.gone = true; }
  },
  skeletonNew(x) { this.md.skel++; this.ents.push({ x, y: 736, z: this.p.z, bank: 78, a: 0, frame: 62, ai: 'bones', temp: true, hp: 4, st: 1, left: 0, then: 0, dir: x < this.p.x >> 16, near: 90 + (this.running() ? 10 : 0), safe: 50, q: SKEL.rise, script: SKEL.rise }); },
  bones(e) { // MEDUSA_actor50_draw 10023b30: scripts of (frame, ticks) numbers, 32 bits each
    const px = this.p.x >> 16, d = px - e.x, play = (a, then = 0) => { e.q = e.script = a; e.left = 0; e.then = then; e.st = 1; }, walks = () => e.script === SKEL.walk || e.script === SKEL.step, near = e.near; let hop = 0, lit = 0; e.flip = e.dir !== Math.abs(d) > 1024;
    for (let n = 0; n < 30; n++) {
      if (e.st === 0) { if (e.dir !== d >= 0) { if (e.script === SKEL.walk) play(SKEL.stop); else { play(SKEL.turn, 2); this.sfx(0x51d5, e); } } else if (Math.abs(d) > near) play(walks() ? SKEL.walk : SKEL.step); else { const k = this.stat.health > 0 ? rand(11) : 10; if (k < 3) this.sfx(0x51d9, e); if (k < 9) play(BLOWS[k / 3 | 0]); else if (k === 9) play(SKEL.back, 3); else play(SKEL.wait); } }
      if (e.st === 1) {
        let stay = true; if (--e.left < 1) { const c = this.s32(e.q), v = this.s32(e.q + 4); e.q += 8; stay = c > 0; if (!c) e.st = e.then; else if (c === -1) this.sfx(v, e); else if (c === -2) lit = v; else { e.frame = c; e.left = v; e.shown = lit; } }
        if (walks() && Math.abs(d) <= near && rand(4)) { e.st = 0; stay = false; } if (stay) break;
      }
      else if (e.st === 2) { e.dir = !e.dir; e.flip = !e.flip; play(SKEL.stand); e.near = this.running() ? 100 : 90; } else if (e.st === 3) { hop = -36; play(SKEL.stand); }
    }
    if (e.script === SKEL.walk) hop = 4; e.x += e.dir ? hop : -hop; const b = this.box(e, 1); if (b && overlap(this.body(), b)) { if (this.hurt(1, e)) this.sfx(0xd1dd, e); } else if (b && e.near > 70) e.near--;
    if (!e.safe) { const q = this.box(e, 0), p = this.p, shot = this.powerHit(q), hit = !shot && overlap(this.body(1), q), n = shot ? 128 : hit ? this.blow(q, 0x27a) : 0; if (hit && !n) { this.blowSound(p.spent, 0x27a); e.safe = 5; } if (n) { e.hp -= n; e.safe = 5; if (hit) play(SKEL.hurt); this.sfx(0xd1de, e); if (e.hp <= 0 && !rand(8)) { let v = rand(3); if (v === this.md.said) v = (v + 2) % 3; this.md.said = v; this.speech = 1039 + v; } } }
    if (e.hp > 0 && this.md.hits > 0) return; e.gone = true; this.md.skel--; this.sfx(0xd1df, e); if (!this.saved) this.drop1(e.x, e.y, this.p.z, this.nextDrop());
    for (const [x, y, f] of [[-15, -15, 12], [15, -15, 12], [-15, -15, 9], [15, -15, 9], [0, -35, 3], [0, -45, 5], [-20, -50, 10], [20, -50, 10], [-30, -50, 7], [30, -50, 7], [e.dir ? -50 : 50, -60, 4], [0, -65, 2]]) this.speck(e.x - x, e.y + y, e.z, { bank: 78, frame: 0x56 + f, vx: rand(20) - 10, vy: -5 - rand(8), g: 1, hops: 9, spin: 5 + rand(50), flip: x < 0 });
  },
  medusaDraw(r) {
    r.px.fill(this.nearest([0, 0, 0])); const M = this.md, m = i => this.map.model(i), e = M.her, b77 = this.bank(77); r.solid(m(14), M.floor, null, 0, null, null, 768);
    for (const q of M.posts) { for (const a of q.parts) r.solid(m(a.frame), a); if (q.glass) r.solid(m(15), q.glass); } if (!M.gone) { r.sprite(b77.frame(M.dying ? 60 : e.frame), e.x, e.y, e.z, false, 2); if (M.dying) r.sprite(b77.frame(e.frame), e.x, e.y, e.z - 8, false, 2); } // 100220c0: another actor dies in front of her, she keeps her last picture
    this.shades(r); if (M.ring) r.card(b77.frame(M.ring.frame), M.ring, 1);
    for (const b of M.beams || []) if (b.st >= 0) { // 10022190: eye, beam and eye again (or the way back from the mirror) joined into one bright strip; brightness 0xff on light 77
      const eye = { x: e.x + b.eye, y: 623, z: 544 }, back = b.back ? { x: b.back[0], y: b.back[1], z: b.back[2] } : eye; let P = null; for (const [n, q] of [[6, eye], [5, { x: b.x, y: b.y, z: b.z, size: 2 }], [6, back]]) { const part = m(n).parts[0], Q = r.points(part, q); if (P) for (const [i, j] of this.pairsAt(0x10058d78)) Q[j] = P[i]; r.faces(part, Q, false, 0, true, 153); P = Q; }
    } for (const s of this.ents) if (s.shown && !s.gone) r.sprite(this.bank(78).frame(s.shown), s.x, s.y, s.z - 1, s.flip, 1, 1, { cell: true });
  },
};
Object.assign(Play.prototype, more);
if (node) module.exports = { Play };
})(this);
