// Training: Phil, target groups with their gates, traps, bridges, target ranges; statues of Training and Thebes; dropped items. Added to Play.
// Handlers and tables are those of ENG1.DLL; speeds are px per tick (30 ticks a second).
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Play, overlap } = node ? require('./play.js') : root.HercPlay, F = 65536;
const rand = n => Math.floor(Math.random() * n), some = (base, span) => (base + rand(span)) / 256, sin = a => Math.sin(a * Math.PI / 512); // full circle = 1024
const ZONES = 0x10065678, SCRIPT = 0x10065750; // Training's sections (x limits, 12 bytes each) and Phil's script (3 numbers a line)
// target groups: child that must be beaten, how far the reward sinks with the score and when all are beaten, own height shift, x shift
const GROUPS = { 0x32: [0x30, 0x40, 0x80, 128, 0], 0x33: [0x30, 0x40, 0xa0, 0, -2], 0x35: [0x2a, 0x40, 0x60, 0, 0], 0x39: [0x3a, 0x50, 0x80, 0, 0], 0x3e: [0x4d, 0x40, 0x60, 0, 0] };
const PARENTS = [0x32, 0x33, 0x35, 0x39, 0x3e, 0x3f, 0x41, 0x44, 0x45, 0x46, 0x47, 0x49, 0x4e], LANES = [1, 2, 4, 3]; // depth texture row of the four rolling targets (100686c0)
const PIECE = { x: [0x300, 0x200, 0x6000, 0x1000], y: [0x800, 0x200, 0x8000, 0x2000], z: [0x300, 0x200, 0x6000, 0x1000] }; // max speed (1/256), its spread, pull (1/65536), its spread

const more = {
  // ---- movement with a speed, a limit and two pulls per axis (1002b4c0, 1002bc50) ----
  glide(e) { for (const [k, s] of [['x', 'dir'], ['y', 'up'], ['z', 'near']]) { const a = e['m' + k]; if (!a) continue; a[0] = Math.min(a[1], Math.max(0, a[0] + a[2] - a[3])); e[k] += e[s] ? -a[0] : a[0]; } },
  bounce(e, keep) { // 1 = touched the ground, 3 = and lies still. 1002bc50; with keep 1002bd20, where the way sideways is not halved
    this.glide(e); const { mx, my, mz } = e; if (my[0] === 0) { my[2] = my[3]; my[3] = 0; e.up = false; if (mx) { mx[3] = mx[2]; mx[2] = 0; } } if (e.up) return 0; e.vy = my[0]; if (!this.tryLand(e, keep)) return 0;
    my[3] = my[2]; my[2] = 0; my[0] = Math.floor(my[0] * F / 2) / F; e.up = true; if (mx) { if (!keep) mx[1] /= 2; mx[2] = mx[3]; mx[3] = 0; } if (mz && !keep) mz[1] /= 2; return my[0] ? 1 : 3;
  },
  off(e, dx, dy) { // 1002a9e0 and 1002aa30: it was not to be seen in the last picture, and its place there lies so far outside; never in the first four ticks of a life (10071376). What has no picture asks for its place now (1002ae50)
    const a = e.frame && !e.hide ? e.unseen && e.drawnAt : this.spotNow(e); return !this.lifeStart && !!a && (a[0] + dx < 0 || a[0] - dx > 319 || dy !== undefined && (a[1] + dy < 0 || a[1] - dy > 239));
  },
  aimNow() { const v = this.view(); v.y += Math.floor(this.sway || 0); this.r.aim(v); }, // World_SelectVisible comes before the things move, 10020300
  spotNow(e) { return Math.floor(e.z) - this.r.far < 32 ? null : this.r.see(...this.r.spot(e.x, e.y, e.z)); }, // 10032300: nothing is worked out for what is behind the camera
  mark() { // Sprites_Build 10003a50, 100313e0: where everything is drawn (+0xc, +0xe) and whether something of it shows (bit 2 of +0x1f, unseen = false). Its handler asks in the next tick
    for (const e of this.ents) {
      if (e.gone || e.asleep || e.awake === false) continue; e.unseen = true; if (e.hide || !e.frame) continue; const q = this.spotNow(e); if (!q) continue; // shortcut: a sprite behind the camera takes the place of the one drawn before it in the original; here its own last one stays
      e.drawnAt = q; const z = q[2] >> 1, k = Math.floor((e.size === undefined ? 1 : e.size) * 256 * 160 / z), [x, y] = q, inside = x >= 0 && x <= 320 && y >= 0 && y <= 240; if (z < 1 || z > (e.bank ? 0x480 : 0x440)) continue;
      if (!e.bank) { const M = this.map.model(e.frame), r = M ? k * M.reach >> 8 : 0; e.unseen = !M || !inside && !(x >= -r && x <= 320 + r && y >= -r && y <= 240 + r); continue; } // 10032050: a model shows while a ball around it touches the picture
      const f = this.bank(e.bank).frame(e.frame); if (!f) continue; const [x0, x1, y0, y1] = f.edge, X = x + (e.flip ? -f.ox : f.ox), Y = y + f.oy, part = n => X + ((e.flip ? -x0 : x1) * k * n >> 7) >= 0 && X + ((e.flip ? -x1 : x0) * k * n >> 7) <= 320 && Y + (y1 * k >> 7) >= 0 && Y + (y0 * k >> 7) <= 240; e.unseen = !inside && !part(1) && !((e.cast === 8 || e.cast === 9) && part(2)); // 10030d00; a picture with a slanted shadow is taken twice as wide
    }
  },
  inPicture(e) { return e.unseen === false; }, // did it show in the last picture
  seen(e, d) { if (!d) return this.inPicture(e); if (this.lifeStart) return true; const q = this.spotNow(e); return !!q && q[0] >= -d && q[0] <= 320 + d && q[1] >= -d && q[1] <= 240 + d; }, // without d: did it show in the last picture; 32 for all that ask through 1002ae50
  object(type, x, y, z, o) { const r = this.d(type & 0x4000 ? 0x20 : 0x28) + (type & 0x1ff) * 8, a = this.t.u32(r), e = { x, y, z, type, a, bank: this.t.u16(r + 6) & 255, i: 0, left: 0, frame: 0, temp: true, flip: false, ...o }; this.fx.push(e); return e; }, // its first picture comes with its first step, in arrive()
  pieces(n, x, y, z, type, make, q = PIECE) { for (let i = 0; i < n; i++) this.object(type, x, y, z, { still: true, ai: 'piece', dir: !rand(2), near: !rand(2), up: true, mx: this.axis(q.x, q.part || 2), my: this.axis(q.y), mz: this.axis(q.z, q.part || 2), ...make(i) }); },
  axis([max, span, pull, more], part) { const m = some(max, span), g = (pull + rand(more)) / F; return part ? [m / part, m, g, 0] : [m, m, 0, g]; }, // sideways it starts with a part of the limit
  piece(e) { // flying debris: 10041f00, 10040de0, 100408b0, 1003fe00, 10043330, 10043ea0
    if (e.a) this.step(e); if (e.tumble) { e.ax = 1024 - (Math.floor(e.z * 8) & 1023); e.ay = 1024 - (Math.floor(e.x * 8) & 1023); } const n = this.bounce(e, e.type === 0x4041); if (e.spin) e.az = (e.az || 0) + e.spin;
    if (e.shrinks) { if (this.flagsAt(e.x + (e.dir ? -8 : 8), e.y, e.z) & 1) e.dir = !e.dir; if (e.my[0] >= 1) e.az = (e.az || 0) - (e.dir ? 8 : 0); else { if (rand(0x800) < 0x100) e.size -= 1 / 16; if (e.size < 1 / 8) e.gone = true; } return; } // 100408b0
    const chip = e.type === 0x4041; if (n === 3 || this.off(e, 128, chip ? 400 : 128) || chip && (e.z < -64 || e.y > 832)) e.gone = true;
  },
  rubble(x, y, z) { this.pieces(8 + rand(8), x, y, z, 0x4037, () => ({ y: y - rand(32), frame: 1 + rand(11), spin: 4 })); }, // 10041da0
  // ---- things that fall out of enemies, pots and vendors: Item_Drop 100131c0, 10013570 ----
  item(x, y, z, bits) {
    const s = this.stat, hard = this.difficulty | 0; let k = bits & 15; if (k === 4 && s.lives >= 9) k = 3; if (k === 4) { if (hard ? this.livesDropped : this.livesDropped > 1) k = 3; this.livesDropped = Math.min(6, (this.livesDropped || 0) + 1); }
    if (k === 10 && s.max === 255) k = 3; if (k === 9) { const n = this.vaseNext = (this.vaseNext || 0) + 1; k = n < 5 ? 4 + n : 2; } if (k > 4 && k < 9 && s.vases >> k - 5 & 1) k = 2;
    if (!this.r.ring) z = (z + 64) & ~127; const e = { x, y, z, type: 0x4012, pick: this.t.u32(0x10052b90 + k * 8) & 0xfff, a: this.t.u32(0x10052b94 + k * 8), bank: 2, i: 0, left: 0, frame: 0, temp: true, ai: 'dropped', cast: 0x23, up: true, near: false, need: 3, life: (bits >> 16 & 255) || 250, wait: bits & 0x2000 ? rand(20) : bits >>> 24 & 31, glow: k >= 11 && k <= 13 };
    if (k === 1 || k === 2) { s.total++; } if (bits & 0x1000) { bits = bits & ~0x460 | 0x880; e.near = true; e.mz = [8, 8, 0, 0.25]; }
    const v = bits & 0x800 ? 6 : bits & 0x400 ? 4 : some(0x500, 256); e.my = [v, v, 0, bits & 0x800 ? 0x5000 / F : bits & 0x400 ? 0x3000 / F : (0x4000 + rand(0x1000)) / F];
    if (bits & 0xe0) { const d = (bits & 0xe0) >> 6; e.dir = d > 1 ? !rand(2) : !!d; const w = bits & 0x200 ? 3 : bits & 0x100 ? 1 : some(0x80, 512); e.mx = [w, w, 0, 1 / 16]; } this.fx.push(e); return e;
  },
  dropped(e) {
    if (e.wait) { e.wait--; e.frame = 0; return; } this.step(e); const n = this.bounce(e);
    if (!n) { if (e.up && (e.my[0] > 2 || !(this.tick & 3))) { this.twinkle(e.x + rand(12) - 6, e.y + 2, e.z, 0, 0x100535b0); if (!e.fell) this.twinkle(e.x + rand(12) - 6, e.y + 2, e.z, 1, 0x100535b0); } if (!e.up) e.fell = true; } else { if (e.a === 0x10053548) e.a += 8; if (e.need) e.need--; if (n === 1) this.sfx(e.need === 1 ? 0x335 : e.need === 2 ? 0x334 : 0x336, e); }
    const l = this.flagsAt(e.x - 32, e.y - 1, e.z) & 1, r = this.flagsAt(e.x + 32, e.y - 1, e.z) & 1; if (l && r) return; if (l) e.x += 2; if (r) e.x -= 2;
    if (overlap(this.body(), this.box(e))) { if (e.need < 3 && !this.dying) this.take(e); return; } if (--e.life <= 0) { e.gone = true; this.effect(e.x, e.y - 16, e.z, 0x11); } else if (this.off(e, 256)) e.gone = true;
  },

  // ---- Training ----
  zone(x) { let n = 0; for (; n < 18; n++) if (x < this.t.u16(ZONES + n * 12)) return n; return 255; },
  kids(e) { // Actor_SpawnParts for Training: actors, objects and effects of one group
    const out = [], id = e.type & 0xfff, [sx, sy] = this.level !== 1 ? [0, 0] : id === 0x49 ? [-2, 0] : GROUPS[id] ? [GROUPS[id][4], GROUPS[id][3]] : [0, 0] /* the parent moves first: 1003ca80, 1003ce10, 1003f620 */, part = this.t.u32(this.d(0x18) + id * 16 + 8); e.kids = []; e.zone = this.zone(e.x + (GROUPS[id] ? GROUPS[id][4] : 0));
    for (let n = 0; n < 24; n++) {
      const o = part + n * 12, type = this.t.u16(o + 6), k = type & 0x7000; if (!type) break; const r = this.d(k === 0x4000 ? 0x20 : k ? 0x28 : 0x18) + (type & 0x1ff) * (k ? 8 : 16), dx = this.t.s16(o), dy = this.t.s16(o + 2), dz = this.t.s16(o + 4);
      const q = { x: e.x + dx + sx, y: e.y + dy + sy, z: e.z + dz, dx, dy, dz, type, a: k ? this.t.u32(r) : 0, bank: k ? this.t.u16(r + 6) & 255 : this.t.byte(r + 12), i: 0, left: 0, frame: this.t.s16(o + 8), word: this.t.u16(o + 10), flip: false, of: e, own: true, zone: e.zone };
      if (type === 0x4031) q.ai = 'gear'; if (type === 0x2029 || type === 0x202b) { q.y = 800; q.z = 256; q.frame = type === 0x202b ? 0x83 : 0x66; } /* 1002d9b0, 1002da10 */ if (!k) { q.list = this.t.u32(r + 4); q.pairs = !!q.bank; if (q.pairs) q.i = -1; q.st = 0; } e.kids.push(q); out.push(q);
    }
    return out;
  },
  trainStart(e, id) {
    const T = { 0x31: 'phil', 0x36: 'dropper', 0x37: 'head', 0x3c: 'fish1', 0x3d: 'fish2', 0x2b: 'barrel', 0x2c: 'barrel', 0x2d: 'barrel', 0x3f: 'stoneGate', 0x44: 'liftGate', 0x45: 'liftGate', 0x41: 'bridge', 0x47: 'bridge', 0x46: 'windmill', 0x49: this.level === 5 ? 'statue' : 'range', 0x4e: 'statue', 0x30: 'target', 0x4d: 'target', 0x2a: 'roller', 0x3a: 'target', 0x43: 'hub', 0x2f: 'pot', 0x4a: 'popup', 0x4b: 'prize', 0x42: 'idler' }[id] || GROUPS[id] && 'group'; if (!T) return false;
    this.gateSt = this.gateSt || {}; this.paid = this.paid || {}; e.ai = T; e.st = 0; e.mean = T === 'hub'; e.zone = e.zone === undefined ? this.zone(e.x) : e.zone; e.run = e.vy = e.g = 0; const set = n => this.setAnim(e, n);
    if (T === 'phil') { this.settle(e); e.always = true; e.dir = e.flip = false; e.pace = 2; e.line = 0; e.on = false; this.philTalk = 0; set(0); this.phil0 = e; this.coach = { zone: 255, score: 0, hurts: 0, knocks: 0, bored: 0, quiet: 0, t1: 0, t2: 0, t3: 0, b1: 0, b2: 0, s1: 10, s2: 10, s3: 10, lever: 0x66, lever2: 0x83 }; }
    else if (T === 'group') { const G = GROUPS[id]; e.frame = id === 0x32 || id === 0x3e ? 1 : 0; e.y0 = e.y - (id === 0x32 ? 40 : id === 0x3e ? 0 : 128); e.y += G[3]; e.x += G[4]; e.top = e.y; e.x0 = e.x; e.deck = !!e.frame; e.phase = 0x2ff; e.lean = 0; e.anew = true; for (const q of e.kids) if (q.type === 0x4032 || q.type === 0x4033) { q.frame = 0x7f; if (q.type === 0x4033) q.sy = 2; } }
    else if (T === 'target') { e.hp = id === 0x3a ? 5 : 3; e.cast = 0x22; e.noise = id === 0x3a ? 20 : 0; set(13); } else if (T === 'roller') { e.hp = 4; e.cast = 0x22; e.on = e.near = true; e.dir = e.flip = false; e.lane = LANES[e.of.kids.filter(q => q.type === 0x2a).indexOf(e)]; set(0); }
    else if (T === 'pot') { e.st = 1; e.y1 = e.y; if (e.of.type === 0x39) e.z = 128; set(0); } else if (T === 'hub') { e.frame = 5; e.ay = (this.tick >> 3) & 1023; }
    else if (T === 'dropper') { e.up = true; const m = some(0xe00, 512); e.my = [m / 16, m, 0, (0x8000 + rand(0x2000)) / F]; e.cast = 0x22; e.rope = true; set(13); }
    else if (T === 'head') { this.settle(e); e.frame = 0x41; e.ay = rand(256) - 128; e.ax = -256; e.load = 3; e.speed = 4 + 4 * rand(4); e.solid = 2; }
    else if (T === 'fish1' || T === 'fish2') { e.hp = 5; e.wait = T === 'fish1' ? 30 : 5; set(0); }
    else if (T === 'barrel') { const q = e.tub = { x: e.x, y: e.y, z: e.z + 16, type: 0x3b, bank: 0, a: 0, frame: 6, ai: 'tub', list: 0x100668a0, of: e }; this.settle(q); this.setAnim(q, 0); this.fx.push(q); e.y = 904; e.my = [0, 8, 0, 0]; e.dir = e.near = true; e.mx = [0, 8, (0x6000 + rand(0x4000)) / F, (0x4000 + rand(0x4000)) / F]; e.mz = [0, 8, 0.5, 0]; e.hp = 1; set(0); }
    else if (T === 'stoneGate') { this.settle(e); e.frame = 0x35; e.solid = 1; e.z1 = e.z + 224; e.st = this.gateSt[e.zone] | 0; if (e.st > 2) e.z = e.z1; /* an open gate stays open, 10065682 */ for (const q of e.kids) if (q.type === 0x4039) { q.frame = this.t.u16(0x10066040 + e.zone * 2); q.solid = 1; q.size = 3; } else if (q.type === 0x202b) q.frame = e.st ? 0xa3 : 0x83; }
    else if (T === 'liftGate') { this.settle(e); e.frame = this.t.u16(0x10066040 + e.zone * 2); e.size = 3; e.solid = 1; e.st = this.gateSt[e.zone] | 0; e.y1 = e.y; e.up = true; e.my = [0, 19, 0, 0x1f000 / F]; for (const q of e.kids) { q.frame = 0x7f; q.sy = 2; if (q.type === 0x403a) { q.y = 756; q.z = 256; } } }
    else if (T === 'bridge') { this.settle(e); e.wait = 30; if (e.kids.every(q => q.gone)) e.gone = true; else for (const q of e.kids) { q.y = e.y; q.st = 0; q.gone = false; q.deck = true; q.word &= 15; } } /* one that fell only in part is whole again in the next life, one that is down stays down */
    else if (T === 'windmill') { e.frame = 0x37; e.wheel = true; e.size = 1.25; e.ax = 0x300; e.v = 0; e.ay = 0; }
    else if (T === 'range') { for (const q of e.kids) if (q.type === 0x4a && q.st !== 9) { q.st = 0; q.ax = -256; } }
    else if (T === 'statue') { this.settle(e); const T = this.level === 5; e.hp = T ? 50 : 35; for (const q of e.kids) { q.y = e.y + q.dy; q.solid = T ? 26 : 27; } }
    else if (T === 'popup') { this.settle(e); e.frame = e.of && e.of.kids.indexOf(e) % 2 ? 4 : 2; /* 1003f620: two figures in turn */ e.ax = -256; e.wait = 0; e.solid = 2; } else if (T === 'prize') { this.settle(e); e.frame = 6; e.list = 0x100668c8; this.setAnim(e, 0); }
    return true;
  },
  // which targets are beaten; the reward sinks while Phil turns the winch (1003eb30 and the draw handlers of 0x32, 0x33, 0x35, 0x39, 0x3e)
  group(e) {
    const id = e.type, G = GROUPS[id], K = e.kids.filter(q => q.type === G[0]), n = K.filter(q => q.st === 9).length, c = this.coach || {}, here = c.zone === e.zone; e.done = n === K.length; e.score = n; if (here) c.group = e;
    if (this.off(e, 512)) { e.anew = true; for (const q of [e, ...e.kids]) this.sfx(-0x800, q); return; } const part = Math.trunc(G[1] * n / K.length), goal = e.top - part;
    if (e.remade) { e.remade = false; e.phase = 0x2ff; e.sound = 0; if (id === 0x32) e.y = goal; for (const q of e.kids) if (q.type === 0x43) q.noise = 0; else if (q.type === 0x2f) q.y = q.y1 + (e.done ? G[2] : part); else if (q.type === G[0]) { if (q.type === 0x2a) { q.z = q.st === 9 ? 128 : q.hz; q.near = true; } if (q.st !== 9) this.trainStart(q, q.type); } } // taken away and made anew: what is beaten stays so, the others are whole again, platform and pot hang where they belong (table 10065678)
    if (id === 0x32) { if (e.y > goal) { c.need = 1; if (c.turning) e.y--; } this.map.slide(5, 0, -(c.gear >> 4)); } // platform carried up; the ropes run with it (10002d80)
    const ox = e.x; let swing = 0; if (id === 0x3e) { // swinging platform
      if (!e.sound) { e.sound = 1; this.sfx(0x64, e); } /* from its first tick on, seen or not: 1003dcd0 */ else e.phase = e.phase + 8 & 1023; const was = e.lean; e.lean = Math.floor(sin(e.phase) * 127.99); e.x = e.x0 + sin(e.lean) * 160; e.y = e.y0 + Math.cos(e.lean * Math.PI / 512) * 160; this.map.slide(1, 0, e.lean - was); swing = was - e.lean;
      if (e.lean === 127 && e.sound === 1) { e.sound = 2; this.sfx(0x63, e); } if (e.lean === -128 && e.sound === 2) { e.sound = 1; this.sfx(0x64, e); }
    }
    if (e.deck && this.p.on === e) { this.p.x += (e.x - ox) * F; if (this.pounded) for (let k = 2 + rand(3); k > 0; k--) { const q = K.find(q => q.st !== 9 && q.hp > 0); if (q) { q.hp = -1; c.knocks++; } } }
    const hubs = e.kids.filter(q => q.type === 0x43); let ring = -1, turn = 0;
    for (const q of e.kids) {
      if (q.type === 0x43) { ring++; turn = q.ay; } else if (q.type === 0x3a) { if (!q.noise) turn &= 1023; const h = hubs[ring], a = turn & 1023; q.x = h.x + sin(a) * 120; q.z = h.z + sin(turn + 256) * 120; q.ang = Math.floor(sin(turn - 512) * 127.99); if (!q.noise && h.z < 128 && a > 504 && a < 520) { this.sfx(0x67, q); q.noise = 20; } turn += 256; }
      else if (q.type === 0x2f) { const goal = q.y1 + (e.done ? G[2] : part); if (q.y < goal) { c.need = e.done ? 2 : 1; if (c.turning) { const twice = e.done && c.turning === 1; q.y += twice ? 4 : 2; if (id === 0x32) this.map.slide(5, 0, twice ? 4 : 2); else this.map.slide(id === 0x3e ? 5 : 0, 0, e.done ? twice ? 3 : 2 : 1); } } if (e.done && q.st < 8) q.st |= 4; q.rope = true; q.cut = q.y - e.y0; }
      else if (q.type === 0x30 && id === 0x32) q.y = e.y; else if (q.type === 0x4d) { q.x = q.hx + e.x - e.x0; q.y = e.y; }
      else if (q.type === 0x4032) { q.y = e.y - (id === 0x32 ? 10 : 8); if (id === 0x32) q.cut = q.y - e.y0; else { q.x = q.hx + e.x - e.x0; q.ang = -e.lean; } } else if (q.type === 0x4033) { q.x = e.x - 180; q.y = e.y; const dx = q.x - (e.x0 - 348), dy = q.y - (e.y0 + 84), o = this.slope(Math.abs(dx), Math.abs(dy)); q.ang = dx > 0 ? dy > 0 ? o + 0x300 : 0x2ff - o : dy > 0 ? 0xff - o : o + 0x100; /* 1002c090 */ q.cut = q.y - e.y0 - 84; }
      else if (q.type === 0x4031) { if (id === 0x3e && q.z > 288) q.pull = swing; else if (here) q.pull = c.gear; } // the wheels at the back go with the swing
    }
  },
  gear(q) { const w = q.word, n = w & 31, v = q.pull | 0, k = w & 0x800 ? 0x300 : 0x100; if (!q.set) { q.set = q.wheel = true; if (q.frame === 0x36) q.size = 0x50 / 256; if (w & 0x100) q.az = k; if (w & 0x400) q.ax = k; } if (w & 0x100) q.ax = (q.ax || 0) + (n * v >> 2); if (w & 0x200 || w & 0x400) q.ay = (q.ay || 0) + (n * v >> 2); }, // 10040a50, 10040ab0
  beaten(e) { e.st = 9; this.setAnim(e, 11); e.st = 9; if (this.coach) this.coach.score++; },
  target(e) { // 1003e160, 1003e280, 1003e5d0
    this.pairStep(e); if (e.st === 9) return; if (e.noise) e.noise--; const moving = e.type !== 0x30; if (!e.safe) { const d = this.struck(e); if (d) { e.hp -= d; this.setAnim(e, 20); } if (d || this.grazed(e)) e.safe = 10; } if (e.hp < 1) return this.beaten(e); if (moving && (!e.safe || e.type === 0x4d) && this.touch(e, 0)) { this.hurt(1, e); this.coach.hurts++; }
  },
  roller(e) { // 1003e3d0: runs to and fro in depth on a lane, 8 a tick (first line of 10066230, 100291d0)
    if (e.of.anew) return; this.pairStep(e); if (e.on) { e.z += e.near ? -8 : 8; this.map.slide(e.lane, 0, e.near ? 8 : -8); } if (e.z < -24) { e.z = -24; this.setAnim(e, 1); e.near = false; } if (e.z > 304) { e.z = 304; this.setAnim(e, 2); e.near = true; } if (e.st === 9) return; if (!e.safe) { const d = this.struck(e); if (d) { e.hp -= d; this.setAnim(e, e.st === 1 ? 5 : 8); this.sfx(-0x800, e); e.safe = 20; if (e.hp < 1) this.beaten(e); } else if (this.grazed(e)) e.safe = 20; else if (this.touch(e, 0)) { this.hurt(1, e); this.coach.hurts += 3; } }
  },
  hub(e) { if (e.of.anew) return; e.ay = (e.ay || 0) + (e.z & 128 ? 8 : -8) & 1023; if (!e.noise && this.seen(e)) { e.noise = 1; this.sfx(e.word, e); } },
  pot(e) { // 10040e50: blows only dent it; once the group is beaten a touch opens it
    if (e.st < 8) { if (e.st & 4 && this.touch(e, 0)) { this.setAnim(e, 13); this.sfx(0x6f, e); this.item(e.x, e.y, e.z, this.t.byte(0x10066e88 + e.zone)); this.effect(e.x, e.y + 32, e.z, 0x27); this.coach.opened = true; } if (this.struck(e)) { const n = e.anim; e.st &= ~3; if (n === 0) { this.setAnim(e, 4); e.st |= 2; } else { if (n < 3) this.setAnim(e, 7); e.st |= 3; } } } this.pairStep(e);
  },
  dropper(e) { // 1003e770
    this.pairStep(e); if (e.st < 9 && (this.struck(e) || this.grazed(e))) { this.item(e.x, e.y + 64, e.z, 2); this.setAnim(e, 11); e.st = 9; e.safe = 30; }
    if (e.st === 0) { if (Math.abs((this.p.x >> 16) - e.x) < 32 && Math.abs(this.p.z - e.z) < 32) this.setAnim(e, 23); } else if (e.st === 1) { const b = this.box(e), d = b ? b[4] - e.y : 0; e.y += d; e.was[1] += d; if (this.bounce(e) & 1) { this.sfx(0x40, e); this.setAnim(e, 11); e.st = 9; e.safe = 30; } e.y -= d; if (overlap(this.body(), b)) { this.hurt(1, e); this.coach.hurts++; } }
    else { if (e.st === 9 && !e.safe) { e.st = 19; this.sfx(0x44, e); } e.y -= 2; /* state 9 falls through into 0x13: it goes up at once */ if (this.off(e, 128, 64)) e.gone = true; }
  },
  head(e) { // 1003f1c0: rises, turns and spits along its line of sight
    if (e.load) e.load--; if (!e.st) { if (!this.seen(e)) return; e.st = 1; this.sfx(0x56, e); } else if (e.st === 1) { e.ax += 4; if (e.ax > 0) { e.ax = 0; e.st = 2; } }
    else { e.ay = e.ay + e.speed & 1023; const a = this.bearing(Math.floor(this.p.x / F - e.x), Math.floor(this.p.z - e.z)); if (Math.abs(e.ay - a) < 12 && !e.load && !this.dying) { this.object(0x4028, e.x, e.y - 32, e.z, { ai: 'spit', vx: -this.sine(a) * 32 / F, vz: -this.sine(a + 256) * 32 / F, free: 4, size: 0.5, mix: 1 }); e.load = 20; } } // the front of the model is angle 0, towards the viewer
    const d = this.struck(e); if (d) { e.load -= d; e.shy = true; } /* the time to the next shot is also its life; no fireball aims at it any more */ if (e.load < 0 || this.thrownAt(e)) { e.gone = true; this.sfx(0x5a, e); this.rubble(e.x, e.y, e.z); }
  },
  bearing(dx, dz) { // 1003f1c0 with 1002acf0 and 1002bfb0: 1024 = full circle, as rough as its distance without a square root
    const x = Math.abs(dx), z = Math.abs(dz), m = Math.min(x, z), d = (m >> 3) + (m >> 2) + Math.max(x, z), q = d && Math.trunc(x * 32768 / d); let lo = 0, hi = 511, n = 255; if (!d) lo = 0; else if (!x) lo = 255; else for (;;) { const v = this.sine(256 + n) - q; if (!v) { lo = n; break; } if (v < 0) hi = n; else lo = n; if (hi - 1 <= lo) break; n = (hi - lo >> 1) + lo; }
    return (dx < 0 ? dz < 0 ? 0x100 - lo : lo + 0x100 : dz < 0 ? lo + 0x300 : 0x300 - lo) & 1023;
  },
  slope(dx, dy) { // 1002bf30, 1002bef0: the angle of a way in quarters of a degree, 0 = level, as an angle of the circle of 1024
    if (!dx) return 256; const t = Math.trunc(dy * F / dx); let lo = 0, hi = 0x167; for (let n = 0xb3; ; n = (hi - lo >> 1) + lo) { const v = this.t.u32(0x1005b048 + n * 4) | 0; if (v === t) { lo = n; break; } if (v < t) lo = n; else hi = n; if (hi - 1 <= lo) break; } return Math.trunc((lo << 14) / 45) >> 9;
  },
  spit(e) { // 1003fb00
    const on = this.inPicture(e); this.step(e); if (!e.noise && on) { e.noise = 1; this.sfx(0x5857 + rand(3), e); } e.x += e.vx; e.z += e.vz; const b = this.body(), burst = () => this.flare(e, 0x4025); /* 10030380 */ if (overlap(b, this.dot(e))) { this.hurt(1, e); return burst(); }
    if (e.free) { e.free--; return; } const row = e.z + 64 & 0xf80, s = this.attr(e.x - 16 | 0, e.y | 0, row); if (s === 0x18 && !(e.z & 128) || s === 0x19 && e.z & 128 || this.flagsAt(e.x - 16, e.y, row) & 7) return burst(); /* always 16 to the left */ if (e.z < -96 || e.z > 512 || !on) e.gone = true;
  },
  // ---- thugs hidden in barrels: 1003ff30, decisions 100405e0 ----
  barrel(e) {
    const p = this.p; this.pairStep(e); e.dust = e.st === 4 || e.st === 5; /* its trail comes the tick after it lands */ if (e.st >= 9) { if (e.mad) e.mad--; return; } /* a beaten top lies there for good and still pushes the others back */ const t = e.tub, my = e.my;
    if (e.st === 1 || e.st === 2) {
      my[0] = Math.min(my[1], Math.max(0, my[0] + my[2] - my[3])); e.y += e.up ? -my[0] : my[0]; if (e.st === 2) { e.mz[0] = Math.min(8, Math.max(0, e.mz[0] + e.mz[2] - e.mz[3])); e.z -= e.mz[0]; } if (!my[0]) { my[2] = my[3]; my[3] = 0; e.up = false; if (e.st === 2) { e.mz[3] = e.mz[2]; e.mz[2] = 0; } }
      if (e.st === 1) { if (!e.up && e.y > 848 && t.anim < 3) this.setAnim(t, 3); if (e.y > 904) { e.y = 904; e.st = 0; } } else if (!e.up) { if (t.anim < 3) this.setAnim(t, 6); e.vy = my[0]; if (this.tryLand(e)) { e.y = Math.floor(e.y); e.cast = 8; /* its shadow keeps the distance it had last: 1000ef10 */ my[0] = 0; e.mz = [e.mz[0], 6, (0x7000 + rand(0x4000)) / F, (0x4000 + rand(0x4000)) / F]; e.near = true; e.st = 4; this.sfx(0x54, e); } }
      return;
    }
    if (e.st !== 4 && e.st !== 5) return; let axes = 5; const turn = o => { o.dir = !o.dir; o.near = !o.near; }; if (e.mad) e.mad--; if (e.mad) { e.mad--; axes = 0x28; } /* counted twice a tick: 100256ed for every actor and here */
    for (const o of this.ents) if (o !== e && o.ai === 'barrel' && !o.mad && !o.gone && overlap(this.box(e), this.box(o))) { turn(e); turn(o); e.mad = 10 + rand(10); o.mad = 10 + rand(10); axes = 0; }
    const d = this.struck(e, 0x27a) || this.grazed(e); if (d) { /* it has no hit points: a spent blow ends it too */ e.mad = 10 + rand(10); this.sfx(-0x800, e); this.sfx(0x55, e); this.burst(e); for (let i = 0; i < 4; i++) this.item(e.x, e.y - 32, e.z, this.t.u32(0x10066738 + (i + rand(4) * 4) * 4)); this.setAnim(e, 4); e.dust = false; }
    if (!e.mad) { if (this.touch(e, 0)) { this.hurt(3, e); turn(e); e.mad = 10; axes = 0; this.coach.hurts++; } if (this.flagsAt(e.x - 24, e.y - 32, e.z + 16) & 7 || this.flagsAt(e.x + 24, e.y - 32, e.z + 16) & 7) { turn(e); e.mad = 10; axes = 0; } }
    const b = !this.dying && Math.abs((p.x >> 16) - e.hx) < 320 && this.body(); /* measured from his barrel, 1002ad70 */ this.seek(e, b ? { x: b[0] + b[3] >> 1, z: b[2] + b[5] >> 1 } : { x: e.hx, z: e.hz }, axes);
  },
  seek(e, to, axes) { // 1002b5e0: 1 and 4 steer x and z towards the goal, 0x20 and 8 let them run on
    for (const [k, s, a, b] of [['x', 'dir', 1, 8], ['z', 'near', 4, 0x20]]) { const m = e['m' + k]; if (axes & a) { m[0] += (e[s] ? to[k] <= e[k] : e[k] <= to[k]) ? m[2] : -m[3]; if (m[0] < 0) { m[0] = 0; e[s] = !e[s]; } if (m[0] > e.mx[1]) m[0] = m[1]; /* against the limit for x, 1002b5e0 */ } else if (axes & b) m[0] += m[2] - m[3]; m[0] = Math.max(0, Math.min(axes & b ? m[1] : 1e9, m[0])); e[k] += e[s] ? -m[0] : m[0]; }
  },
  barrelThink(e) {
    const p = this.p, dx = Math.floor(Math.abs(e.x - p.x / F)), t = e.tub; if (e.st === 4 || e.st === 5) { if (this.gap({ x: p.x >> 16, y: p.y >> 16, z: p.z }, e)[4] < 128) { const to = e.st === 4 ? [1, 5] : [0, 4]; this.setAnim(e, to[0]); e.st = to[1]; } return; } if (e.st) return;
    const busy = this.ents.filter(o => o.ai === 'barrel' && o.st > 1 && o.st < 9 && !o.gone).length, go = dx < 256 && (!busy || busy === 1 && !rand(2)); e.up = true; this.setAnim(t, 1); e.my = go ? [14, 14, 0, (0x8000 + rand(0x2000)) / F] : [10, 10, 0, (0x6000 + rand(0x2000)) / F]; e.st = go ? 2 : 1; if (go) e.cast = 9; this.sfx(go ? 0x53 : 0x52, e);
  },
  burst(e) { // 100407b0: body parts listed with the actor
    const o0 = this.t.u32(this.d(0x18) + e.type * 16 + 8); for (let n = 0; n < 24; n++) { const o = o0 + n * 12, type = this.t.u16(o + 6); if (!type) break; const x = e.x + this.t.s16(o), y = e.y + this.t.s16(o + 2), z = e.z + this.t.s16(o + 4); if (type === 0x403c) this.pieces(1, x, y, z, type, () => ({ frame: this.t.s16(o + 8), bank: 32, a: 0, size: 1, dir: !!this.t.s16(o + 10), shrinks: true }), { x: [0x300, 0x400, 0x1000, 0x4000], y: [0x800, 0x200, 0x8000, 0x2000], z: [0x80, 0x80, 0x1000, 0x1000] }); else if (type === 0x403f) this.scraps(x, y, z); else if (type & 0x2000) this.effect(x, y, z, type & 0xfff); }
  },
  scraps(x, y, z) { // 10042390: twelve scraps that shoot up out of the barrel and sink slowly
    for (let o = 0x10065b98; this.t.u16(o + 6); o += 12) { const s = k => this.t.s16(o + k), u = some(0x600, 1024), v = some(0x400, 2048), w = some(0x600, 1024), slow = () => (0xf000 + rand(0x6000)) / F; this.object(0x403f, x + s(0), y + s(2) + 64, z + s(4), { still: true, ai: 'leaf', a: this.t.u32(0x10067070 + s(8) * 4), i: rand(4) + 1, dir: !!rand(2), near: true, up: true, st: 0, wait: 30 + rand(30), mx: [u, u, 0, slow()], my: [v, v, 0x2000 / F, (0xa000 + rand(0x2000)) / F], mz: [w / 2, w, 0, slow()] }); }
  },
  leaf(e) { // 10042540
    const { mx, my, mz } = e; if (e.st) { if (!e.wait-- || this.off(e, 128, 128)) e.gone = true; return; } this.step(e); my[0] = e.up ? Math.max(0, my[0] - my[3]) : Math.min(my[1], my[0] + my[2]); mx[0] = Math.max(0, mx[0] - mx[3]); mz[0] = Math.max(0, mz[0] - mz[3]);
    e.x += e.dir ? -mx[0] : mx[0]; e.y += e.up ? -my[0] : my[0]; e.z += e.near ? -mz[0] : mz[0]; if (!my[0]) { e.up = false; my[1] /= 2; } if (!e.up && e.y > 768 && this.tryLand(e)) e.st = 1; if (this.off(e, 128, 128)) e.gone = true;
  },
  tub(e) { this.shapeStep(e); if (e.of.gone) e.gone = true; }, // 10040a00
  shapeStep(e) { // 10028aa0: models that change shape (frame -> frame `shape`, amount `mixTo` of 256) and turn
    if (--e.left < 0) for (let n = 0; n < 64; n++) {
      const o = e.a + ++e.i * 6, c = this.t.s16(o), s = this.t.s16(o + 2), v = this.t.s16(o + 4); if (c >= 0) { e.frame = c; e.left = Math.max(1, v); e.from = s; e.amount = s; e.grow = Math.trunc((e.goal - s) / e.left); break; }
      if (c === -24) { e.shape = v; e.goal = s; } else if (c === -40) this.sfx(v, e); else if (c === -33) { e.axTo = s & 1023; e.axBy = Math.trunc((((s - (e.ax || 0)) << 22) >> 22) / v); } else if (c === -4) this.setAnim(e, e.anim + 1); else if (c === -1) e.i = -1;
    } else e.amount = e.left ? e.amount + e.grow : e.goal;
    if (e.axBy) { if (Math.abs(((e.axTo - e.ax || 0) << 22) >> 22) <= Math.abs(e.axBy)) { e.ax = e.axTo; e.axBy = 0; } else e.ax = (e.ax || 0) + e.axBy; }
  },
  // ---- jumping fish: 100410e0 and 10041490 ----
  leapFish(e) {
    const m = e.my; this.glide(e); if (!m[0]) { m[2] = m[3]; m[3] = 0; e.up = false; const a = e.mz || e.mx; a[3] = a[2]; a[2] = 0; } if (e.st === 1 && e.y < this.water) { this.effect(e.x, e.y, e.z, 0x2e); this.sfx(0x5b, e); e.st = 2; } if (e.st < 9 && !e.up && e.y > 864) { this.effect(e.x, e.y, e.z, 0x2d); this.sfx(0x5c, e); e.st = 9; e.wait = 60; }
  },
  fish1(e) { const hold = e.frame === 27 && e.my && e.my[0] < 0.25 && e.left > 0; if (hold) e.left = 0; this.pairStep(e); if (e.wait-- === 0) { Object.assign(e, { x: e.hx, y: e.hy, z: e.hz, up: true, near: true, my: [15, 15, 0, 0x9000 / F], mz: [0, 3, 1 / 16, 0] }); this.settle(e); this.setAnim(e, 3); e.dir = e.flip = (this.p.x >> 16) < e.x; } if (e.st) this.leapFish(e); if (this.touch(e, 0)) { this.hurt(0x13, e); this.coach.hurts++; } },
  fish2(e) {
    if (e.i === 4 && e.mx && e.mx[0] > 9 && e.left > 0) e.left = 0; this.pairStep(e); if (e.st === 0 && e.wait-- < 0) { const l = this.p.left; Object.assign(e, { x: e.hx + (l ? -188 : 188), y: e.hy, z: e.hz, dir: !l, up: true, mx: [0, 12, 0.40625, 0], my: [12, 12, 0, 0.40625], hp: 5 }); this.settle(e); this.setAnim(e, 6); } if (!e.st) return; this.leapFish(e); if (e.y > 976) { if (e.hp < 1) this.rest(e); else { e.wait = e.st === 20 ? e.hp : 60; e.st = 0; this.setAnim(e, 0); } }
    if (e.st < 20 && !e.safe) { const d = this.struck(e); if (d) { e.hp = (e.st === 9 ? 60 : 0) - d; if (e.up) { e.my[2] = e.my[3]; e.my[3] = 0; e.up = false; e.mx[3] = e.mx[2]; e.mx[2] = 0; e.dir = !e.dir; } this.setAnim(e, 9); e.st = 20; e.safe = 30; } else if (this.grazed(e)) { e.safe = 30; if (e.st !== 9) { e.st = 21; e.hp = -1; } } else if (this.touch(e, 0)) { this.hurt(0x13, e); this.coach.hurts += 3; } } e.flip = e.dir;
  },
  // ---- gates: 1003ecb0 boulder rolled aside, 1003eec0 gate that is lifted and falls shut behind Hercules ----
  stoneGate(e) { const c = this.coach; if (c.zone === e.zone) c.gate = e; this.gateSt[e.zone] = e.st; let v = 0; if (e.st === 3) { if (e.z < e.z1) { e.z += 4; v = -32; } else { e.st = 9; this.sfx(-0x800, e); } } for (const q of e.kids) if (q.type !== 0x202b) { q.x = e.x + q.dx; q.y = e.y + q.dy; q.z = e.z + q.dz; if (q.type === 0x4031) q.pull = v; } },
  liftGate(e) {
    const c = this.coach; if (c.zone === e.zone) c.gate = e; this.gateSt[e.zone] = e.st; if (this.again(e, 512)) { e.y = e.y1; this.trainStart(e, e.type); if (e.anew) return; } /* left behind it is made again on the ground, and rises again */ if (e.st === 1) { if (e.y > e.y1 - 128) e.y -= 2; if (this.p.x / F > e.x + 192) { e.st = 2; e.up = true; e.my = [0, 19, 0, 0x1f000 / F]; this.sfx(0x4b, e); } } else if (e.st === 2 || e.st === 4) { const n = this.bounce(e); if (e.st === 2 && n & 1) { e.st = 4; this.sfx(0x4c, e); } else if (n & 2) { e.st = 0; e.y = e.y1; } }
    for (const q of e.kids) if (q.type === 0x403b) { q.x = e.x + q.dx; q.y = e.y + q.dy; q.z = e.z + q.dz; } else q.y = (e.y1 - e.y) / 4 + 756;
  },
  bridge(e) { // 100418a0, planks 10041ad0 and 10041b70: each waits for the one before it to fall; those that make no sound carry him down
    if (this.dying) return;
    const on = this.p.on; if (!e.st) { if (on && on.of === e) { if (--e.wait < 0) e.st = 1; } else e.wait = 30; } let go = e.st ? 2 : 0;
    for (const q of e.kids) { if (q.gone) continue; if (!q.st && go === 2) { q.st = 1; q.wait = 6; } go = q.st || 0; if (q.st === 1 && --q.wait < 0) { q.st = 2; if (q.word) { if (q.type === 0x4035) q.deck = false; this.sfx(0xc069 + q.word, q); } q.up = true; const m = some(0xe00, 1024); q.my = [0, m, 0, (0x8000 + rand(0x6000)) / F]; } if (q.st === 2) { const over = q.type === 0x403e && q.y > this.water; if (over) this.effect(q.x, q.y, q.z, 0x2e); const hit = this.fallOn(q) & 1; if (hit) this.rubble(q.x, q.y, q.z); if (hit || over || q.y > 2000) q.gone = true; } }
  },
  windmill(e) { if (this.again(e, 512)) { e.v = e.ay = e.shine = 0; e.wind = null; } const v = e.v | 0; e.v = Math.min(8, e.v + 1 / 16); e.ay += e.v | 0; const w = e.wind = e.wind || { s: 0, goal: 0, at: 0 }; if (w.s === 0) { if (e.v === 8 && rand(20) === 1) { e.v = rand(1024) / 256; w.s = 2; w.goal = (8 - e.v | 0) << 5; } } else if (w.s === 1) { if (w.goal < w.at) w.at -= 8; else w.s = 3; } else if (w.s === 2) { if (w.at < w.goal) w.at += 6; else { w.goal = -w.goal; w.s = 1; } } else if (w.at < 0) w.at += 6; else w.at = w.s = 0; for (const q of e.kids) q.pull = v; if (!e.shine) { e.shine = 96 + rand(128); e.gust = 20 + rand(40); } if (e.gust-- < 0) { this.sfx(0x40c3 + rand(2), e); e.gust = 20 + rand(40); } }, // the last two: his wings, effect 0x2c, 10042220 and 10042280
  idler(e) { this.pairStep(e); }, // 10041f80
  range(e) { // 1003f720: all five targets of a stand hit = the pot opens
    if (this.off(e, 512)) for (const q of e.kids) if (q.type === 0x4a && q.st !== 9) q.ax = -256; /* taken away: they rise again */ if (this.paid[e.hx] || e.kids.some(q => q.type === 0x4a && q.st !== 9)) return; this.paid[e.hx] = true; /* 10070008: kept over a life */ this.rangesDone = (this.rangesDone || 0) + 1; const q = e.kids.find(q => q.type === 0x4b); this.setAnim(q, 1); for (let i = 0; i < 4; i++) this.item(q.x, q.y, q.z, this.t.u32(0x10066e90 + (this.rangesDone) * 16 + i * 4));
  },
  popup(e) { // 1003f8d0: raised while on the screen, hit by a thrown boulder or a blow
    if (e.st === 9) { if (!e.wait--) { e.wait = 0; e.frame = 0; e.solid = 0; } return; } const on = this.seen(e); if (!e.st) { if (on) { e.st = 1; this.sfx(0x56, e); } } else if (e.st === 1) { e.ax += 4; if (e.ax > 0) { e.ax = 0; e.st = 2; } } if (!on) e.st = 0; if (e.ax < -192) return; const power = this.powerHit(this.box(e, 0)), ball = !power && this.thrownAt(e); if (power || ball || this.struck(e)) { this.sfx(0x5a, e); this.rubble(e.x, e.y, e.z); e.st = 9; e.wait = ball ? 3 : 0; if (ball) this.coach.score += 2; else { e.frame = 0; e.solid = 0; } }
  },
  prize(e) { this.shapeStep(e); },
  // ---- statues: Training 0x4e (10042770, pieces 10042bd0), Thebes 0x49 (100361a0, pieces 100365f0) ----
  statue(e) {
    const T = this.level === 5, all = e.kids.filter(q => !q.gone); if (!all.length) { e.gone = true; return; } if (!e.broken && this.off(e, 256)) { e.hp = T ? 50 : 35; e.anew = true; return; } /* taken away, and made anew when he comes back */ if (e.dip) { for (const q of all) q.y -= 2; e.dip = 0; } else if (!e.broken) for (const q of all) { if (q.y0 === undefined) q.y0 = q.y; if (q.y < q.y0) q.y++; }
    const broke = e.due; e.due = false; if (!e.broken && !broke) for (const q of all) { let d = 0; /* every piece asks for itself, 100365f0 */ const p = this.p, b = this.box(q), n = p.atk & 0x5f; if (this.powerHit(b)) d = q.y !== q.y0 ? 0 : T ? 1 : 2; else if (n && overlap(this.body(1), b)) { p.atk &= ~n; p.spent |= n; d = n & 2 && this.stat.charge >= 200 ? 99 : 1; this.blowSound(n, 0x27a); } if (!d) continue; this.flakes(e, d > 9 ? 12 + rand(12) : 6 + rand(6), d > 9 ? 128 : 96); e.hp -= d; if (d < 9) this.sfx(T ? 0xd151 : 0xd070, e); if (e.hp > 0) { e.dip = 1; this.sfx(T ? 0xd152 : 0xd04c, e); continue; } this.sfx(T ? 0xd150 : 0xd071, e); e.due = true; e.dip = 0; /* it bursts in the next tick, state 2 */ }
    if (broke) { e.broken = true; if (!T) this.checkpoint = 2;
      for (const [x, y, z, wait] of [[16, -112, 0], [-24, -180, -16], [0, -32, -32], [rand(32) - 16, -64 - rand(32), -32, 4 + rand(8)], [rand(32) - 16, -96 - rand(32), -32, 6 + rand(12)]]) if (wait) this.late(e.x + x, e.y + y, e.z + z, wait); else this.effect(e.x + x, e.y + y, e.z + z, 0x27);
      all.forEach(q => { const n = q.word & 3, v = some(0x400, 512), r = [6, 5, 4][n]; Object.assign(q, { solid: T ? 26 : 0, dir: this.p.x / F > q.x, near: true, up: true, my: [v, v, 0, (0x5000 + rand(0x2000)) / F], mz: [r / 4, r, 0x2800 / F, 0], mx: [1.75, 7, 0x3000 / F, 0], sx: [16, 8, 4][n], sy: [0, 12, 16][n], ax: 0, ay: 0 }); }); }
    if (e.broken) for (const q of all) { q.ax += q.sx; q.ay += q.sy; const hit = this.bounce(q, true) & 1; if (hit) { if (T) { this.sfx(0xd150, q); this.burstStone(q); } else { this.sfx(0xd071, q); this.effect(q.x, q.y - 32, q.z, 0x27); this.flakes(q, 8 + rand(11), 48); } } if (hit || q.z < (T ? -180 : -100) || q.y > (T ? 1408 : 832) || this.off(q, 256)) q.gone = true; }
  },
  flakes(e, n, tall) {
    const f = [0x58, 0x59], w = tall === 48 ? 64 : 32; if (this.level === 5) { for (let i = 0; i < n; i++) this.splinter(e.x + rand(32) - 16, e.y - rand(tall) - (tall === 96 ? 48 : 0), e.z + rand(32) - 16, 9 + rand(2), (tall === 96 ? rand(128 - n * 4) + 64 - n * 4 : rand(160 - n * 3) + 64 - n * 2) / 256, { near: !!rand(2), mx: (v => [v, v, (0x1000 + rand(0x1000)) / F, 0])(some(0x100, 512)), my: (v => [v, v, 0, (0x4000 + rand(0x2000)) / F])(some(0x800, 512)), mz: (v => [v, v, (0x2000 + rand(0x1000)) / F, 0])(some(0x200, 256)) }); return; }
    this.pieces(n, e.x, e.y, e.z, 0x4041, () => ({ x: e.x + rand(w) - w / 2, y: e.y - rand(tall) - (tall === 96 ? 48 : 0), z: tall === 48 ? e.z : e.z + rand(32) - 16, bank: 0, a: 0, frame: f[rand(2)], size: (tall === 96 ? rand(128 - n * 4) + 64 - n * 4 : tall === 48 ? rand(160 - n * 3) + 72 - n * 3 : rand(160 - n * 3) + 64 - n * 2) / 256, tumble: true }), { x: [0x100, 0x200, 0x1000, 0x1000], y: [0x800, 0x200, 0x4000, 0x2000], z: [0x200, 0x100, 0x2000, 0x1000], part: 1 });
  }, // 10042db0, 100367b0 a blow; 10042f90, 10036990 a charged sword (128); 10043160 a piece that lands (48)
  // ---- Phil: 1002cd30, script 1002d440 ----
  philThink(e) { // table 10068138: 2 = 1002d1f0 beside a winch, which he turns while something waits to be moved, 4 = 1002d320, 0 = he only stands
    const need = this.coach.need; if (this.philTalk === 4) { if (!e.st) this.philIdle(e, 4); return; } if (this.philTalk !== 2) return;
    if (e.st === 7) { if (need !== 1) this.setAnim(e, 19); } else if (need === 1) { e.dir = false; this.setAnim(e, 17); } else if (!need && !e.st) this.philIdle(e, 6);
  },
  philIdle(e, n) { // idle gestures, turning towards Hercules
    const px = this.p.x / F; if (e.dir ? e.x < px : px < e.x) return this.setAnim(e, 3); this.setAnim(e, [22, 25, 28, 37, 40, 43][rand(n)]);
  },
  phil(e) {
    const c = this.coach, px = this.p.x >> 16, T = 0x1005c3b8, say = n => { this.speech = 1000 + n; };
    for (const [k, s, n] of [['score', 's1', 50], ['knocks', 's2', 50], ['hurts', 's3', 12]]) if (c[k] && !--c[s]) { c[k]--; c[s] = n; } // each count fades with time
    if (e.st === 11 || e.st === 0) { if (!c.score && !c.hurts && !c.knocks) c.bored++; } else c.bored = 0; for (const k of ['t1', 't2', 't3']) if (c[k]) c[k]--;
    const z = c.mine | 0, hint = tab => { say(this.t.u16(tab + (c.b1 & 3) * 2)); c.b1++; }, bored = () => { if (c.bored < 251 || c.t3) return; say(this.t.u16((z !== 12 && !this.angry ? 0x1005c3f8 : 0x1005c400) + (c.b2 & 3) * 2)); c.b2++; c.t3 = 350; c.quiet = 160; c.bored = 0; };
    if ([12, 43, 44, 45].includes(this.p.n)) this.angry = 50; else if (this.angry) this.angry--; // 1006efa4: he has just used a weapon
    if (c.quiet) c.quiet--; else if (!this.dying) { const cap = (z > 0 && z < 6 ? this.t.u16(T + z * 2) : z === 12 ? 6 : 1e9), hurts = z > 0 && z < 6 ? 20 : z === 8 || z === 12 ? 10 : 1e9;
      if (c.score > cap) { say(this.t.u16(0x1005c3d0 + z * 2)); c.score = 0; c.quiet = 250; } else if (z > 0 && z < 6 && c.knocks > 1) { if (!c.t1) { say(26); c.t1 = 800; c.quiet = 100; c.knocks = 0; } } else if (c.hurts > hurts) { if (!c.t2) { hint(0x1005c3f0); c.t2 = 240; c.quiet = 160; c.hurts = 0; } } else if (z > 0 && z < 6 || z === 8 || z === 12) bored(); } // table 1002d1d4: nothing in the other sections
    c.mine = this.zone(px); c.turning = 0; e.x = Math.max(1272, e.x); const own = this.zone(e.x); if (c.mine !== c.zone && c.mine !== own) this.philGo(e, c.mine); c.own = own; this.philStep(e);
    if (e.st === 10) e.hide = true; else { e.hide = false; this.pairStep(e); if (e.on) e.x += (e.dir ? -1 : 1) * (e.pace - 1); c.gear = e.gear | 0; e.flip = e.dir; if (e.st === 7) { c.turning = 1; c.lever = e.part; } else if (c.need === 2) { c.turning = 2; c.gear = 16; c.lever = 0x66; } c.lever2 = e.st === 2 || e.st === 5 ? e.part : 0; }
    c.need = 0; c.winch = c.handle = undefined; for (const q of this.ents) if (q.of && !this.off(q.of, 512)) { const here = q.of.zone === c.zone; if (q.type === 0x2029) { if (here) c.winch = q.x; q.frame = c.lever; } else if (q.type === 0x202b) { if (here) c.handle = q.x; if (c.lever2) q.frame = c.lever2; } else if (q.type === 0x403a && here) c.handle = q.x - 26; }
    const hum = c.gear && c.group ? c.group.type === 0x32 ? 0x60 : 0x5f : 0; if (hum !== (c.hum | 0)) { if (c.hum) this.sounds.push(-c.hum); if (hum) this.sounds.push(hum); c.hum = hum; } // goes on for as long as the winch turns
  },
  philGo(e, z) { for (let n = 0; ; n++) { const o = this.t.s16(SCRIPT + n * 6); if (o === 20 && this.t.s16(SCRIPT + n * 6 + 4) === z) { this.coach.zone = z; e.line = n; return; } if (!o) return; } },
  philStep(e) {
    const c = this.coach, at = SCRIPT + e.line * 6, op = this.t.s16(at), a = this.t.s16(at + 2), b = this.t.s16(at + 4), px = this.p.x >> 16, set = n => this.setAnim(e, n), rest = e.st === 0 || e.st === 11, pots = z => (this.potOf[z] || { st: 0 }).st, gates = z => (this.gateOf[z] || { st: 0 }).st;
    if (!this.potOf) { this.potOf = {}; this.gateOf = {}; for (const q of this.ents) { if (q.ai === 'pot') this.potOf[q.zone] = q; if (q.ai === 'stoneGate' || q.ai === 'liftGate') this.gateOf[q.zone] = q; } return; }
    const warp = (to, n) => { if (this.seen(e)) return; const x = this.cam.x, d = (this.map.areas[0].rowZ[e.z >> 8] - this.view().z) / 2, c = x - 32 >> 6; let i = 0, j = 1; while ((c + i) * 64 - x <= d) i++; while (x - (c - j) * 64 <= d) j++; const lo = ((x >> 6) - j - 2 - n) * 64, hi = ((x >> 6) + i + 2 + n) * 64; /* the columns of the map in sight, 10070e6c */ if (lo < to && e.x < lo) e.x = lo; if (to < hi && e.x > hi) e.x = hi; }; // out of sight he follows the edge of the picture
    switch (op) {
      case 0: case 14: return; case 1: e.x = a; e.y = b; this.settle(e); e.line++; return;
      case 2: { const to = b === 1 && c.winch || b === 2 && c.handle || a, d = Math.abs(e.x - to); if (e.st === 1) { if (d < 66) return set(8); warp(to, 0); e.dir = e.x >= to; return; } if (e.st === 21) { if (d > 66) set(7); return; } if (e.st === 22) { if (d < 16) { e.x = to; e.line++; } else e.line++; return; } set(6); e.dir = e.x >= to; return; }
      case 3: this.philTalk = a; c.zone = b; c.group = c.gate = c.winch = c.handle = undefined; e.line++; return;
      case 4: if (c.group && c.group.done) e.line++; return;
      case 5: case 6: { const G = c.gate, z = c.own; if (rest) { if (pots(z) > 7) { if (gates(z) === 0) { set(op === 5 ? 34 : 49); e.dir = false; } else { e.st = 4; e.dir = false; } c.opened = false; } else if (c.opened) { set(op === 5 ? 34 : 49); e.dir = false; c.opened = false; } } else if (e.st === 5) { if (G && G.st === 0) { G.st = op === 5 ? 3 : 1; this.sfx(op === 5 ? 0x49 : 0x4a, G); } } else if (e.st === 9 && G && (op === 5 ? G.st === 9 : a < this.p.x / F)) e.line++; return; }
      case 7: set(46); e.line++; return; case 8: e.z = a; e.line++; return; case 9: if (a < this.p.x / F) { e.st = 0; e.line++; } else e.st = 10; return;
      case 11: { e.x = Math.max(a, Math.min(b, e.x)); const d = e.x - px; if (!this.seen(e)) { warp(px, 1); e.dir = e.x >= px; } if (e.st === 1) { if (e.dir ? d < -24 : d > 24) set(8); return; } if (e.st || (e.dir ? d < 1 : d >= 0)) return; if (Math.abs(d) > 96) set(7); return; }
      case 12: e.line += pots(b) > 3 ? a + 1 : 1; return; case 13: set(0); e.line++; return; default: e.line++;
    }
  },
};
Object.assign(Play.prototype, more);
Play.PARENTS = { 1: PARENTS, 5: [0x49] };
if (node) module.exports = { Play, PARENTS };
})(this);
