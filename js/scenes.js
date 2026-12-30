// Forest and Thebes: birds, fish, the rock thrower, rock walls, scenery with a life of its own, people and traffic of the street. Added to Play.
// Handlers and tables are those of ENG1.DLL; the address of each handler stands at its method.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Play, overlap } = node ? require('./play.js') : root.HercPlay, F = 65536;
const rand = n => Math.floor(Math.random() * n), laneOf = z => (z + 64) >> 7, sin = a => Math.sin(a * Math.PI / 512), some = (base, span) => (base + rand(span)) / 256;
const START = { 3: { 0x28: 'thrower', 0x4d: 'salmon', 0x51: 'voice', 0x52: 'voice', 0x55: 'mist', 0x31: 'falls', 0x4b: 'stream' }, 5: { 0x28: 'vendor', 0x2a: 'stormy', 0x2b: 'shaker', 0x2c: 'gloomy', 0x2d: 'sign', 0x33: 'walker', 0x44: 'walker', 0x34: 'charger', 0x3f: 'runner', 0x40: 'runner' } };
// Thebans that walk: pace row, how far ahead they look, which surface flags stop them, script to play then, turn round at once
const WALK = { 0x33: [0, 16, 6, 0, true], 0x44: [2, 24, 6, 8, false] };

const more = {
  // ---- helpers ----
  make(type, x, y, z, o) { // 100300c0: a new actor, object or effect of the level's tables
    const k = type & 0x7000; if (k === 0x2000) { this.effect(x, y, z, type & 0xfff); return this.fx[this.fx.length - 1]; } if (k === 0x4000) return this.object(type, x, y, z, o);
    const r = this.d(0x18) + type * 16, a = this.t.u32(r), list = this.t.u32(r + 4), e = { x, y, z, hx: x, hy: y, hz: z, type, a, list, bank: this.t.byte(r + 12), pairs: !!list, i: list ? -1 : 0, left: 0, frame: 0, flip: false, temp: true, st: 0, vx: 0, vy: 0, vz: 0, ...o }; if (list) this.setAnim(e, 0); this.fx.push(e); return e;
  },
  shed(e, v) { // script command -31; the types used are effects, or objects without a handler of their own
    if (v === 0x403f && this.level === 1) return this.scraps(e.x, e.y, e.z); if (v & 0x7000) this.make(v, e.x, e.y, e.z, {}); if (v === 0x2003) Object.assign(this.fx[this.fx.length - 1], { mix: 1, glow: 0xa0, ang: (this.tick & 7) << 7, deep: -16, flat: [0, 0] }); // 1001a1d0
  },
  rows(e) { return this.t.u32(this.d(0x18) + (e.type & 0xfff) * 16 + 8); },
  stride(e) { if (!e.on) return; const a = this.rows(e) + (e.pace - 1) * 4, dx = this.t.s16(a); e.x += e.dir ? -dx : dx; e.y += this.t.s16(a + 2); }, // 10029160
  stride3(e) { if (!e.on) return; const a = this.rows(e) + (e.pace - 1) * 6, dx = this.t.s16(a), dz = this.t.s16(a + 4); e.x += e.dir ? -dx : dx; e.y += this.t.s16(a + 2); e.z += e.near ? dz : -dz; }, // 100291d0
  shove(e, v) { const x = e.x; e.x += e.dir ? -v : v; const b = this.box(e); if (b && this.flagsAt(e.dir ? b[0] : b[3], e.y, e.z) & 2) e.x = x; }, // the step that many Forest handlers share: undone in front of a wall
  sceneStart(e, id) {
    const T = (START[this.level] || {})[id]; if (!T) return false; e.ai = T; e.st = 0; e.on = true; e.pace = 1; e.dir = false; e.vx = e.vy = e.vz = 0; const set = n => this.setAnim(e, n);
    if (T === 'thrower') { this.settle(e); e.size = 2; e.dir = e.flip = true; e.st = 10; e.run = 2; e.hp = 100; /* only for the fireball, which steers at him: flag 0x200 */ set(2); this.pairStep(e); }
    else if (T === 'salmon') { e.dir = !(this.flagsAt(e.x - 32, e.y - 128, e.z) & 2); e.wait = rand(60); e.st = 1; set(0); }
    else if (T === 'voice') { e.wait = 1; e.hide = true; } else if (T === 'mist') { e.z += 24; e.flip = true; set(0); }
    else if (T === 'falls') { for (let n = 0; n < 11; n++) { const a = 0x100511b0 + n * 24, s = k => this.t.u32(a + k) | 0; if (s(0) / F !== e.x) continue; const w = this.t.s16(a + 16); e.x += s(4) / F; e.y += s(8) / F; e.z += s(12) / F; e.flat = [0, w]; e.size = this.t.s16(a + 20) / 256; break; } e.mix = 1; this.sfx(0x8ca, e); }
    else if (T === 'runner') { e.y = 1248; e.near = id === 0x3f; e.st = e.near ? 2 : 1; set(e.near ? 1 : 0); e.pace = rand(14) + 2; e.dust = true; }
    else { this.settle(e); if (T === 'vendor') { e.st = 1; e.told = 0; set(0); } else if (T === 'stormy') { e.dir = true; e.pace = 11; e.on = false; e.hp = rand(50) + 30; e.tag = 0; e.t = 0; e.cloud = 0x45; set(0); } else if (T === 'shaker') set(0); else if (T === 'gloomy') { e.pace = 5; e.cloud = 0x42; set(0); }
      else if (T === 'sign') { e.st = this.halt | 0; set(e.st ? 0 : 2); } else if (T === 'charger') { e.pace = 1; e.near = e.always = true; set(0); } else if (WALK[id]) { e.pace = WALK[id][0] + 1; if (id === 0x33) { set(rand(23)); e.dir = !!rand(2); e.pace = (rand(3) & 1) + 1; } else { e.dir = !!rand(2); set(rand(6)); } } }
    e.flip = T === 'thrower' || T === 'mist' || T === 'salmon' ? e.flip : e.dir; return true;
  },
  gap(a, b) { // 1002ac10: distances in x, y, z, on the plane and in space, without a square root
    const [x, y, z] = ['x', 'y', 'z'].map(k => Math.abs(Math.floor(a[k] - b[k]))), m = Math.min(x, y), n = Math.max(x, y); return [x, y, z, (m >> 2) + n + (m >> 3), (Math.min(n, z) >> 2) + Math.max(n, z) + (m >> 5) * 11];
  },
  easeView() { // Camera_EaseView, the camera lists of 10011810 and 10036b90, Training_LevelUpdate 1003ca50
    const p = this.p, c = this.cam, me = { x: p.x >> 16, y: p.y >> 16, z: p.z };
    let push = this.push5 || 0, n = 1; for (const v of this.jolts || []) { push += v; n++; } this.jolts = [];
    const s = this.swayed = this.sway || 0, d = s - push / n; this.sway = Math.abs(d) <= 0.25 ? s : d <= 8 && d > -86 ? s - d / 2 - Math.sign(d) * ((d * F & 0x8000) / F) : s - d / 8;
    if (this.level === 1) { const z = this.zone(me.x), to = z === 12 || z > 14 && z < 18 ? 0 : 62, l = this.lift || 0; this.lift = l <= to ? to : l - (l - to < 9 ? 1 : 4); }
    if (this.r.ring || this.level > 5) return; let far = 0;
    if (this.level === 5) { for (const e of this.ents) if (e.type === 0x202d) { const [, y, z, r] = this.gap(e, me); if (z < 65 && y < 129 && Math.abs(e.x - c.x) < 500) this.lift = r < 200 ? r < 160 ? 32 : 32 - Math.trunc((r - 160) * 32 / 40) : 0; } const r = this.gap({ x: 9888, y: 1120, z: 0 }, me)[4]; far = r < 800 ? -300 : r < 1024 ? (Math.trunc(600 * r / 1024) - 600) / 2 | 0 : 0; } // the arena of the harpies is seen from further away. 10011810 asks for a turn of 256 too, but 10026730 leaves out the first of that list (100268d7) and nobody else asks
    const q = this.zoomNow = this.zoomNow || 0, w = q - far; this.zoomNow = q - (Math.abs(w) > 16 ? w >> 3 : w < 0 ? (w >> 1) - (w & 1) : (w >> 1) + (w & 1)); // 10026730
  },
  // ---- Forest: the giant at the back who throws rocks, actors 0x28 (100086f0) and 0x4a (10009a20) ----
  thrower(e) {
    const p = this.p, px = p.x / F, py = p.y >> 16, w = this.water, go = (st, n) => { e.st = st; this.setAnim(e, n); this.pairStep(e); }, walk = () => { e.run = 2; go(10, 2); };
    if (e.st === 9 || e.st === 10) this.shove(e, e.run); if ((e.st === 9 || e.st === 10) && e.i === 3 && e.left === 0 && e.y < w) this.sfx(e.st === 9 ? 0xe0de : 0xe0dd, e); if (e.st < 0x25) this.settle(e);
    if (e.st === 0x25) { if (e.y > w) { if (this.tick & 16) e.sy = Math.max(0x42 / 256, e.sy - 4 / 256); if (this.pairStep(e)) e.gone = true; } else this.pairStep(e); return; }
    if (!this.pairStep(e)) return;
    if (e.st === 10) go(9, 1); else if (e.st === 9) { this.shove(e, -50); this.settle(e); e.flip = e.dir; go(11, 3); }
    else if (e.st === 11) { const n = laneOf(e.z) - laneOf(p.z); if (n > 3 || n < 1 || e.y > w && py < w || Math.abs(e.x - px) > 240) walk(); else go(13, 4); }
    else if (e.st === 13) { if (this.off(e, 32)) go(0x19, 5); else go(15, 7); }
    else if (e.st === 15) { const x = e.x + (e.dir ? -20 : 20); const v = (px - x) / 30; this.make(0x4a, x, e.y - 130, e.z, { ai: 'rock', size: 2, dir: e.dir, flip: e.dir, vx: e.dir ? -v : v, vy: -12, vz: 8, cast: 0x24, hp: 1 }); go(0x19, 5); }
    else if (e.st === 0x19) walk(); else if (e.st === 0x23) { go(0x25, 20); e.size = e.sy = 2; }
  },
  rock(e) { // strike it to send it back at him
    const p = this.p; e.z -= e.vz; const far = Math.floor(p.z - e.z); if (far > 256 || far < -512) { e.gone = true; return; } e.y += e.vy; this.shove(e, e.vx); e.vy++; if (Math.floor(e.y) > this.water) { this.make(0x49, e.x, this.water, e.z, { ai: 'splash', size: 1.5, mix: 1 }); this.sfx(0xcb); e.gone = true; return; }
    if (this.tryLand(e)) { e.vy = -e.vy / 2; this.sfx(0xd0d0, e); } const n = (p.atk | p.spent) & 0x1b; /* a blow that has already hit something counts too */ if (n && overlap(this.body(1), this.box(e))) { this.blowSound(n, 0x27a); if (!(n & 0x13)) { this.sfx(0x8cf, e); this.shards(e, 0x100510e0, 12, true); e.gone = true; return; } this.sfx(0xce); e.vz = -5.5; e.vx = -e.vx; e.vy = -e.vy; p.atk = p.spent = 0; }
    else if (this.touch(e, 0)) { this.sfx(0xcf); this.hurt(3, e, 0x66); this.shake = 8; this.shards(e, 0x100510e0, 12, true); e.gone = true; return; }
    const g = e.vy > 0 && this.ents.find(q => q.ai === 'thrower' && !q.gone && Math.abs(q.z - e.z) <= 32 && Math.abs(q.x - e.x) <= 80); if (g) { this.sfx(0xd0cd, e); this.sfx(0xe0e0, e); this.shards(e, 0x100510e0, 12, true); g.st = 0x23; this.setAnim(g, 12); this.pairStep(g); e.gone = true; return; } this.step(e);
  },
  splash(e) { const i = e.i, l = e.left; this.step(e); if (e.i < i || e.i === i && e.left >= l) e.gone = true; }, // 1000d440: once through; the small one has a single picture
  // ---- Forest: pieces that fly off and bounce, objects 0x28 to 0x46 (1000c940) and those of Training's birds (10043ea0) ----
  shards(e, table, n, wet) { this.sfx(0xcc); for (let i = 0; i < n; i++) this.shard(this.t.u16(table + 6 + i * 8), e.x + this.t.s16(table + i * 8), e.y + this.t.s16(table + 2 + i * 8), e.z + this.t.s16(table + 4 + i * 8), wet); },
  shard(type, x, y, z, wet, o) { return this.object(type, x, y, z, { ai: 'bit', dir: false, vx: some(-0x500, 0xa00), vy: -some(0x200, 0x600), wet, cast: wet ? 0x24 : 0, ...o }); },
  bit(e) {
    const p = this.p, w = this.water; e.vy += 0.5; e.y += e.vy; if (e.vx) if (this.level !== 1) this.shove(e, e.vx); else if (!(this.flagsAt(e.x + e.vx + 16, e.y, e.z) & 7)) e.x += e.vx; /* 10043ea0 */ if (!e.still) this.step(e); const sunk = this.level === 3 && e.y > w; if (this.off(e, 100, 200)) { e.gone = true; return; } if (!this.tryLand(e) && !sunk) return;
    if (p.y / F - e.y > 64) { e.gone = true; return; } if (sunk) { if (e.wet) this.make(this.tick & 1 ? 0x48 : 0x49, e.x, w, e.z, { ai: 'splash', size: 0.5, mix: 1 }); e.gone = e.wet || e.gone; if (e.gone) return; }
    e.vy = -e.vy / 3; if (Math.abs(e.vy) < 0x2800 / F) { e.vx = 0; e.still = true; if (!e.melts) e.gone = true; else if (rand(0x800) < 0x100) { e.size = (e.size === undefined ? 1 : e.size) / 2; if (e.size < 1 / 8) e.gone = true; } }
  },
  feathers(e) { for (let i = 0, a = 0x10051140; i < 10; i++, a += 8) this.object(0x4038, e.x + this.t.s16(a), e.y + this.t.s16(a + 2), e.z + this.t.s16(a + 4), { ai: 'feather', i: rand(15), dir: false, flip: !rand(2), vx: some(-0x100, 0x200), vy: some(0, 0x200), size: some(0x80, 0x80) }); }, // 1000d0c0
  feather(e) { // 1000cc30
    if (e.lies === 2) e.left = 999; this.step(e); if (this.off(e, 100, 200)) e.gone = true; if (e.lies) { if (e.lies === 1 && (e.i === 3 || e.i === 12)) { if (!(rand(0x8000) & 6)) e.gone = true; else { e.lies = 2; e.left = 999; } } return; }
    e.vy += 0x600 / F; e.y += e.vy; this.shove(e, e.vx); if (this.tryLand(e)) { if (this.p.y / F - e.y > 64) e.gone = true; e.lies = 1; }
  },
  // ---- Forest: rock walls 0x4c and 0x4e (1000a010, 1000a490). Fifty blows, or one full power punch ----
  rockHit(e) {
    const p = this.p, deep = e.type === 0x4e; if (deep && laneOf(e.z) !== laneOf(p.z)) return; if (e.rec) e.y += (this.t.u32(0x1004fc18 + --e.rec * 4 + 4) | 0) / F; if (deep) { if (Math.floor(Math.abs(e.x - p.x / F)) > 159) e.rock = 50; } else if (this.off(e, 512, 512)) { e.rock = 50; return; } // taken away there and made anew whole
    const b = this.box(e), n = p.atk & 0x5f, hit = n && overlap(this.body(1), b), full = hit && n & 2 && this.stat.charge > 200, shot = !hit && this.powerHit(b); if (!hit && !shot) return; if (hit) { p.atk &= ~n; p.spent |= n; this.blowSound(n, 0x27a); } else if (e.y !== e.was[1]) return; // a power is used up all the same
    if (!full && --e.rock > 0) { p.atk = 0; this.sfx(0xce); e.rec = 5; const mid = { x: (e.x + (p.x >> 16)) / 2, y: e.y, z: e.z }; this.sfx(deep ? 0xcd : 0xcc); for (let i = deep ? 2 : 4; i--;) { const a = 0x1004fbb8 + rand(12) * 8, v = deep ? { vx: some(-0x280, 0x500), vy: -some(0x180, 0x480), melts: false, cast: 0x23 } : { vx: some(-0x300, 0x600), vy: -some(0x200, 0x600) }; this.shard(this.t.u16(a + 6), mid.x + this.t.s16(a), mid.y + this.t.s16(a + 2), mid.z + this.t.s16(a + 4), !deep, v); } this.effect(mid.x, e.y, e.z - 48, 0x27); return; }
    e.gone = true; this.shake = 8; this.sfx(0xcf); this.sfx(deep ? 0xcd : 0xcc); for (let i = 0, a = 0x1004fb50; i < 13; i++, a += 8) this.shard(this.t.u16(a + 6), e.x + this.t.s16(a), e.y + this.t.s16(a + 2), e.z + this.t.s16(a + 4), !deep, deep ? { vx: some(-0x300, 0x600), vy: -some(0x200, 0xa00) } : { vx: some(-0x300, 0x600), vy: -some(0x200, 0x600) });
    for (const [x, y, z] of [[0, -48, -16], [40, -32, deep ? -48 : -16], [-40, -16, deep ? -48 : -16]]) this.effect(e.x + x, e.y + y, e.z + z, 0x27);
  },
  // ---- Forest: water life and scenery ----
  fish(e) { // actor 0x2b (10008e10) and the ring it leaves, 0x56 (10009100)
    if (!e.out) { if (e.wait-- >= 0) return; e.out = true; e.x = e.hx; e.y = e.hy; e.z = e.hz; e.vx = e.vz = 0; const r = rand(0x8000), h = r >> 8, n = r % 3 + 1, low = (r & 255) / 256;
      if (n === 1) { e.x += (h & 127) - 64; e.z += (h & 15) - 8; e.dir = rand(128) < 65; } else if (n === 2) { e.x += (h & 63) - 32; e.z += h & 63; e.vz = -0.5 - low; e.dir = !!(h & 16); } else { e.dir = !(h & 16); e.vx = -1 - low; e.x += e.dir ? -(h & 63) : h & 63; } e.flip = e.dir; this.setAnim(e, n);
      const q = this.make(0x56, e.x - e.vx, e.y, e.z - e.vz - 4, { ai: 'ring', dir: e.dir, flip: e.dir, vx: e.vx, vz: e.vz, mix: 1 }); this.setAnim(q, n); this.pairStep(e); return; }
    e.x += e.dir ? -e.vx : e.vx; e.z += e.vz; if (this.pairStep(e)) { e.out = false; e.wait = rand(120); this.setAnim(e, 0); this.pairStep(e); }
  },
  ring(e) { const vx = e.vx; e.x += e.dir ? -vx : vx; e.z += e.vz; if (!e.vz) { if (vx && e.i > 16) e.vx /= 2; } else if (e.i > 8) { e.vx /= 2; e.vz /= 2; } if (this.pairStep(e)) e.gone = true; },
  salmon(e) { // 1000e200
    if (e.st === 1) { if (e.wait-- < 0) { e.wait = rand(60); e.x = e.hx; e.y = e.hy; e.z = e.hz; e.st = 0x21; this.setAnim(e, 1); } this.pairStep(e); return; }
    if (e.st === 2) { e.y -= 4; if (this.flagsAt(e.x + (e.dir ? -32 : 32), e.y, e.z) & 2 && rand(0x8000) > 0x5ff) { this.pairStep(e); return; } e.st = 0x1d; this.setAnim(e, 3); this.pairStep(e); return; }
    if (this.pairStep(e)) { const up = e.st === 0x21; e.st = up ? 2 : 1; this.setAnim(e, up ? 2 : 0); if (!up) this.pairStep(e); }
  },
  voice(e) { if (e.wait-- >= 0) return; e.wait = ((rand(48) >> 4) + 3) * 30; const near = e.type === 0x51 ? 0 : 1; this.sfx(0x5800 | (rand(0x8000) < 0x2700 ? 0xc5 + near : rand(0x8000) < 0x4000 ? 0xc7 + near : 0xc9), e); }, // unseen animals, 1000e470 and 1000e560
  mist(e) { this.pairStep(e); }, // 1000c910
  falls(e) { this.step(e); }, // 1000d350
  stream() { if (this.streamAt !== this.tick) { this.streamAt = this.tick; this.map.slide(0, 0, -16); } }, // 1000d460: the water picture runs, once a tick
  // ---- birds: Forest 0x2e (1000ae00, 1000b3f0, choices 1000af20), Training 0x38 (100433d0, 10043440, choices 10043b50) ----
  birdStart(e) {
    e.vx = e.vy = 0; e.dir = false; e.turned = 0; const f = this.floor(e.x, e.y, e.z); if (this.level === 1) { e.st = 0x21; this.setAnim(e, 2); } /* 100433d0 sets 1 and goes on to the next */
    else if (f.down !== null && f.down > 128) { e.dir = !(this.flagsAt(e.x - 32, e.y + 128, e.z) & 2); e.st = 0x1b; this.setAnim(e, 0); } else { this.settle(e); e.y -= 8; e.st = 0x26; this.setAnim(e, 4); }
    if (this.level === 1) e.dir = e.flip; else e.flip = e.dir; e.wild = true; e.awake = false;
  },
  birdMove(e) { // 1000b250, 10043d80
    e.y += e.vy; const x = e.x + (e.dir ? -e.vx : e.vx); if (this.level !== 1) { const old = e.x; e.x = x; const b = this.box(e); if (b && this.flagsAt(e.dir ? b[0] : b[3], e.y, e.z) & 2) e.x = old; return; }
    if (!(this.flagsAt(x + (e.dir ? -16 : 16), e.y, e.z) & 7)) e.x = x; else if (e.st !== 9 && e.st !== 0x23) { e.st = 9; this.setAnim(e, 3); }
  },
  bird(e) {
    const p = this.p, px = p.x / F, T = this.level === 1; if (!e.awake) { if (Math.abs(e.x - this.cam.x) > 416) return; e.awake = true; } // made 256 px beyond the edge of the picture
    const lift = () => { const f = this.floor(e.x | 0, e.y | 0, e.z | 0), n = T ? 38 : 40; if (f.down !== null && f.down < n) e.y += f.down - n; }, slow = () => { e.vx = Math.max(0, e.vx - 0.5); }, fast = () => { e.vx = Math.min(8, e.vx + 0.5); }; if (T || ![0x26, 0x1b, 0x21].includes(e.st)) lift();
    const dx = e.x - px, a = Math.abs(dx), high = this.attr(e.x | 0, e.y | 0, e.z | 0) === 26 && T ? 255 : e.y - p.y / F, same = laneOf(e.z) === laneOf(p.z), i = e.i, steer = () => { if (!T) return; if (high > -64) e.y -= 6; if (high < -128) e.y += 6; };
    switch (e.st) {
      case 2: case 0x27: if (this.pairStep(e)) this.birdNext(e, dx, same); else { steer(); this.birdMove(e); } break;
      case 9: if (i < 14) slow(); else fast(); this.birdMove(e); if (this.pairStep(e)) this.birdNext(e, dx, same); else steer(); break;
      case 0x1b: if (same && a < 240 + rand(96)) { this.feathers(e); e.st = 0x22; this.setAnim(e, 5); e.i = 10; } this.pairStep(e); break;
      case 0x26: e.st = 0x21; this.setAnim(e, 1); this.pairStep(e); break;
      case 0x21: if (i > 5) { if (i < 10) { if (i === 6) { e.vy = -1.5; e.vx = 2; } else if (i === 7) { e.vy = -3; e.vx = 2.667; } else { e.vy = -6; e.vx = 4; } } else e.vx = 8; if (!T) { this.birdMove(e); if (this.pairStep(e)) { e.vy = 0; e.st = 2; e.vx = 8; this.setAnim(e, 2); e.i = 2; } break; } e.y += e.vy; const x = e.x + (e.dir ? -e.vx : e.vx); if (!(this.flagsAt(x + (e.dir ? -16 : 16), e.y, e.z) & 7)) e.x = x; } if (this.pairStep(e)) { e.vy = 0; e.st = 2; e.vx = 8; this.setAnim(e, 2); e.i = 2; } break;
      case 0x22: if (i < 10) e.vx = Math.max(4, e.vx - 0.25); else if (i < 16) { e.vx = Math.min(16, e.vx + 1); e.vy = e.vy + 1 > 12 ? 6 : e.vy + 1; } else if (i < 21) { e.vx = Math.max(4, e.vx - 0.5); e.vy = Math.max(-6, e.vy - 1); } else fast(); if (e.anim !== 5) { e.st = 2; e.vx = 8; e.vy = 0; this.setAnim(e, 2); } this.birdMove(e); this.pairStep(e); break;
      case 0x23: this.birdMove(e); lift(); if (this.pairStep(e)) e.gone = true; return;
      case 0x2b: case 0x2c: if (i < 8) slow(); else if (i > 15) fast(); else { e.z += e.st === 0x2b ? -8 : 8; if (i === 8) e.vx = 0; } this.birdMove(e); lift(); if (this.pairStep(e)) { e.z = e.z + 64 & ~127; this.birdNext(e, dx, same); } break; // into the next lane
      case 0x2d: e.vy -= 0.5; this.birdMove(e); this.pairStep(e); if (this.off(e, 100, 60)) this.rest(e); break;
      default: e.st = 2; this.setAnim(e, 2);
    }
    e.flip = e.dir; if (e.st === 0x23 || e.asleep) return; const n = T && this.touch(e, 0) ? 0 : this.struck(e, 0x27a); if (T && !n && this.p.spent && !this.touch(e, 0) && this.grazed(e)) this.blowSound(this.p.spent, 0x27a); if (!n && this.touch(e, 0)) { this.hurt(T ? 0x11 : 0x12, e); if (this.coach) this.coach.hurts += 2; } if (n || T && this.tryLand(e)) this.kill(e); else if (this.off(e, 500, 320)) this.rest(e);
  },
  unborn(e) { if (e.awake) return false; if (Math.abs(e.hx - this.cam.x) < 417) e.awake = true; else this.rest(e); return !e.awake; }, // at the start of a level: things that walk on far beside the picture are only made when their place comes near
  rest(e) { Object.assign(e, { x: e.hx, y: e.hy, z: e.hz, asleep: true, hide: true }); }, // taken away; made again when its place comes near once more
  birdNext(e, dx, same) {
    const T = this.level === 1, r = rand(0x8000), home = e.x - e.hx, go = (st, n) => { e.st = st; this.setAnim(e, n); this.pairStep(e); }, p = this.p, above = e.y - p.y / F, ahead = e.dir ? -dx : dx, wall = (x, z) => this.flagsAt(x, T ? 0 : e.y, z) & 2;
    if (T ? Math.abs(home) > 640 : home > 640 && dx < 0 || home < -640 && dx > 0) { e.vy = 0; return go(0x2d, 2); }
    if (!T) { const n = rand(1024) / 256; e.vy = (above >= -16 ? -2 : 2) - n + (above <= -128 ? 4 : 0); if (e.turned) { const n = e.turned; e.turned = 0; if (n === 2) return go(2, 2); } if (wall(e.x + (e.dir ? -64 : 64), e.z)) { e.turned = 2; return go(9, 3); } }
    if (!same && r > 0x4000) { const s = laneOf(e.z) <= laneOf(p.z) ? 1 : -1, w = T || s > 0 ? 1 : 64; if (!wall(e.x, e.z + s) && !wall(e.x + (e.dir ? -w : w), e.z + s)) return go(s > 0 ? 0x2c : 0x2b, s > 0 ? 10 : 9); }
    if (ahead > 58.66) return go(9, 3); if (!(r & 6)) return go(0x27, 7); if (ahead < -58.66 && ahead > -176 && same) return T && this.dying ? go(0x27, 7) : go(0x22, 5); return r & 8 ? go(2, 2) : go(0x27, 7);
  },
  kill(e) { // 1000b340 and 10043e20; 24 pieces, 1000cdd0 and 10043ff0
    if (!e.foe.bird) { this.effect(e.x, e.y, e.z - 8, 0x27); e.gone = true; return; } const T = this.level === 1; this.effect(e.x, e.y, e.z - (T ? 0 : 8), 0x27); if (!T) this.sfx(-0x800, e); e.hp = 0; e.st = 0x23; this.setAnim(e, 6); this.pairStep(e); e.vx = Math.max(-3, Math.min(3, e.vx)); if (this.coach) { this.coach.score++; this.coach.bored = 0; }
    for (let i = 0, a = T ? 0x10068970 : 0x10050f60; i < 24; i++, a += 8) this.shard(this.t.u16(a + 6), e.x + this.t.s16(a), e.y + this.t.s16(a + 2), e.z + this.t.s16(a + 4), false, { melts: true }); if (!T && rand(0x8000) > 0x4000) this.item(e.x, e.y, e.z, 1);
  },
  // ---- Thebes: the crossing. A clock (10033720) lets the runners stop and shows it on the signs ----
  street() { if (this.level !== 5) return; if (this.haltFor === undefined) { this.haltFor = 0; this.halt = 0; } if (--this.haltFor < 0) { this.halt ^= 1; this.haltFor = this.halt ? rand(30) + 90 : rand(30) + 180; } },
  gravel(e) { // effect 0x2c of Thebes (100253d0): stones trickle down where a new block comes to lie
    if (!e.wait--) { e.gone = true; return; } if (!rand(6)) this.splinter(e.x + rand(160) - 80, e.y - 256, e.z, 9 + rand(2), (rand(160) + 64) / 256);
  },
  sign(e) { if (this.halt !== e.st) { e.st = this.halt; this.setAnim(e, e.st ? 0 : 2); this.sfx(0x5148, e); } this.pairStep(e); }, // 10033f30
  runner(e) { // actors 0x3f and 0x40 (10035d70); pace rows count from 1 here
    if (!e.noise && this.inPicture(e)) { e.noise = 1; this.sfx(e.pace < 8 ? 0x594a : 0x5949, e); } this.pairStep(e); if (e.st) this.stride3(e); const z = e.z | 0; if (z < -48) { const g = Math.max(0, z * 2 + 224); e.mix = 1; e.glow = 128 - ((128 - g) ** 2 >> 7); e.dark = g * g >> 7; } else e.mix = e.glow = e.dark = undefined; /* 100310e0 draws it twice */
    if (!this.halt && !e.st) { e.st = 1; if (e.anim > 1) this.setAnim(e, e.anim - 2); } const again = to => { e.z = to; e.x = e.hx; e.pace = rand(14) + 2; e.noise = 0; this.sfx(-0x800, e); };
    if (e.near) { if (z > 384) e.x = e.hx + 384 - z; if (z > 576) { again(-128); if (e.pace > 5) e.st = e.pace > 9 ? 2 : 3; } } else { if (z > 384) e.x = e.hx + z - 384; if (z < -108) { again(576); e.st = e.pace > 9 ? 3 : e.pace > 5 ? 2 : 1; } }
    if (this.halt && e.pace > 11 && (e.near ? z >= -63 && z <= -33 : z >= 81 && z <= 127)) e.st = 0; if (!e.st && e.anim < 2) this.setAnim(e, e.anim + 2); if (this.touch(e, 0)) this.hurt(2, e);
  },
  // ---- Thebes: people ----
  held(e, ox, oy, d, mask, z = e.z + 64 & ~127) { if (this.follow1(e, ox) && !(this.flagsAt(e.x + (e.dir ? -d : d), e.y, z) & mask)) return false; e.x = ox; e.y = oy; return true; }, // no ground, or something in the way
  walker(e) { const ox = e.x, oy = e.y, [, d, mask, n, turn] = WALK[e.type]; this.stride(e); this.pairStep(e); if (this.held(e, ox, oy, d, mask)) { if (turn) e.dir = !e.dir; this.setAnim(e, n); } e.flip = e.dir; }, // 10034d00, 10034210
  vendor(e) { // 10034000: he throws his goods about when Hercules comes close
    const p = this.p, dx = Math.abs((p.x >> 16) - e.x), dz = Math.abs(p.z - e.z);
    if (e.st === 2) { if (dx > 128 || dz < 90 && dz > 16) { this.setAnim(e, 9); e.st = 4; } } else if (dz < 16) { if (dx < 48) { this.setAnim(e, 4); e.st = 2; if (!e.told) { e.told = 1; const n = this.sold = (this.sold | 0) + 1; for (let i = 0; i < 8; i++) this.item(e.x, e.y - 32, e.z, this.t.u32(0x1005e9c0 + (i + (n - 1 & 7) * 8) * 4)); } } } else if (dz > 90 && dx < 96) { this.setAnim(e, 4); e.st = 2; }
    if (this.pairStep(e) && e.st === 1 && !rand(5)) { this.setAnim(e, 1); e.st = 4; } e.flip = e.dir; // now and then he moves while he waits
  },
  shaker(e) { // 100343e0: his stamping shakes the picture and brings stones down
    const ox = e.x, oy = e.y; this.pairStep(e); if (this.held(e, ox, oy, 24, 7)) this.setAnim(e, 3); const n = e.frame - 34;
    if (e.st === 4 && n > 0 && n < 40) { const p = this.p, k = this.t.u16(0x1005ef88 + n * 2) * Math.max(0, 512 - this.gap({ x: p.x >> 16, y: p.y >> 16, z: p.z }, e)[4]); if (k) (this.jolts = this.jolts || []).push((rand(k * 2) - k) / 1024); if (!rand(10)) this.stone(e.x, e.y, e.z); } e.flip = e.dir;
  },
  shakerThink(e) { // 10034570
    if (e.st === 4) { e.st = 1; this.setAnim(e, 0); return; } const r = rand(40), dz = this.p.z - e.z, on = this.seen(e) && Math.abs(e.x - this.cam.x) * 320 / (e.z - this.view().z) < 140, act = n => { this.setAnim(e, n); e.st = 4; }; if (r < (on ? 10 : 25)) return; if (r < (on ? 15 : 38)) return this.setAnim(e, 16); if (dz > 32) return; act(r < (on ? 28 : 39) ? 6 : 11);
  },
  stone(x, y, z) { const s = rand(38), v = some(0xc00, 512); this.object(0x402a, x + rand(200) - 100, y - 300, z + rand(200) - 100, { mean: true, ai: 'stoneFall', a: 0, bank: 0, frame: this.t.byte(0x1005ef60 + s), kind: s, size: s > 15 ? (rand(512) + 128) / 256 : 1, dir: false, up: true, near: true, my: [0, v, 0, (0x8000 + rand(0x2000)) / F], mz: [0, 15, 0, 0] }); }, // 10034650
  stoneFall(e) { // 10034750
    e.ax = 1024 - (e.z * 8 & 1023); e.ay = 1024 - (e.x * 8 & 1023); const n = this.bounce(e, true); if (n & 1) { if (e.size > 1.5 || e.kind < 11) { this.sfx(0xd150, e); this.burstStone(e); e.gone = true; return; } if (!e.mz[2] && rand(2)) this.sfx(e.kind < 24 ? 0xd151 : 0xd152, e); e.mz[0] = 4; e.mz[1] = 15; e.mz[2] += 0.5; }
    if (this.touch(e, 0)) this.hurt(1, e); if (e.z < -64 || e.z > 496 || e.y > 1408 || this.off(e, 128)) e.gone = true;
  },
  edge(x, y, z) { const f = this.mapFloor(x | 0, y | 0, z | 0); return this.flagsAt(x, y, z) & 0x100 && (f.down === null || f.down > 256) && f.up !== null && f.up < 256; }, // 10030050
  burstStone(e) { // 10024980: dust and 8 to 18 splinters, object 0x4028 (10024b60)
    this.effect(e.x, e.y - 32, e.z, 0x27); this.sfx(0xc150, e); const n = rand(11) + 8; for (let i = n; i--;) this.splinter(e.x + rand(64) - 32, e.y - rand(48), e.z, 9 + rand(2), (rand(160 - n * 3) - n * 3 + 72) / 256, { near: !!rand(2), mx: (v => [v, v, (0x1000 + rand(0x1000)) / F, 0])(some(0x100, 512)), my: (v => [v, v, 0, (0x4000 + rand(0x2000)) / F])(some(0x800, 512)), mz: (v => [v, v, (0x2000 + rand(0x1000)) / F, 0])(some(0x200, 256)) });
  },
  splinter(x, y, z, frame, size, o) { const v = some(0, 512), w = some(0, 512); this.object(0x4028, x, y, z, { still: true, bank: 0, a: 0, ai: 'splinterFall', frame, size, dir: !!rand(2), up: true, near: true, knocks: 0, mx: [v, v, rand(0x1000) / F, 0], my: [0, some(0xa00, 512), 0, (0x4000 + rand(0x2000)) / F], mz: [w, w, rand(0x1000) / F, 0], ...o }); },
  splinterFall(e) { // 10024b60
    e.ax = 1024 - (e.z * 8 & 1023); e.ay = 1024 - (e.x * 8 & 1023); const n = this.bounce(e, true); if (n & 2) { e.gone = true; return; } if (n & 1 && e.knocks < rand(2) + 1) { this.sfx(0xc153 + rand(2), e); e.knocks++; } const d = (e.size * 256 >> 5) + 5; if (this.edge(e.x + (e.dir ? -d : d), e.y, e.z)) e.dir = !e.dir; if (e.z < -64 || e.y > 1408 || this.off(e, 128, 400)) e.gone = true;
  },
  gloomy(e) { // 10034910, with his own rain cloud 0x42 (10034a30)
    const ox = e.x, oy = e.y; this.stride(e); this.pairStep(e); if (this.held(e, ox, oy, 24, 7, e.z)) this.setAnim(e, 12); e.flip = e.dir;
    if (this.p.z - e.z > 128) { if (e.noise) { e.noise = 0; this.sfx(-0x800, e); } } else if (!this.off(e, 80)) { if (!e.noise) { e.noise = 1; this.sfx(0x594f, e); } if (e.drip) e.drip--; else if (this.seen(e, 32)) { this.sfx(0x514e, e); e.drip = 90 + rand(120); } }
  },
  shower(r) { // the rain under his cloud: actor 0x35 of Thebes (10034c00, 10034b40, 10034bb0, header 1005ebf0), 96 thin triangles from his feet up to the cloud
    const e = this.level === 5 && this.ents.find(q => q.ai === 'gloomy' && Math.abs(q.x - this.cam.x) < 700); if (!e) return; const D = this.drops = this.drops || [], S = this.streak = this.streak || { w: 1, px: new Uint8Array(256) };
    for (let i = D.length ? 4 : 96; i--;) { const a = rand(1024), q = rand(12) + 8; D[(i + this.tick * 8) % 96] = [sin(a) * q, 0, sin(a - 256) * q]; }
    for (let y = 0; y < 256; y++) { const k = (y - this.tick * 8 & 255) >> 1, n = Math.min(2, k / 42 | 0), q = k - n * 42; S.px[y] = q < 4 && this.t.u32(0x1005ebbc + (n * 4 + q) * 4) ? 255 : 0; }
    const P = r.points({ V: [...D, [0, -130 / 2.25, 0]] }, { x: e.x, y: e.y, z: e.z, size: 2.25 }), top = P.pop(); if (top) P.forEach((q, i) => { if (!q) return; const x = Math.round(q[0]), c = i * 68 % 128, x1 = x - Math.trunc(q[2] / 1024) + 2; r.list.push({ key: q[2] / 2, draw: () => r.tri([x, q[1]], [x1, q[1]], [x + 9, Math.max(0, top[1])], [0, c + 128], [0, c + 128], [0, c], S, 65536, 0, 0, 32) }); });
  },
  stormy(e) { // 10033990: lightning strikes him when Hercules is near, then he runs burning
    const p = this.p, ox = e.x, oy = e.y; this.pairStep(e); this.stride(e); const dx = e.x - (p.x >> 16), dz = e.z - p.z, ahead = e.dir ? -1 : 1; if (e.t) e.t--;
    if (e.st < 2) { if (!e.t) { if (Math.abs(dz) < 32) this.sfx(0x5140, e); e.t = rand(60) + 90; } if (!e.tag) { if (Math.abs(dx) < 128 && Math.abs(dz) < 8) { this.make(0x4a, e.x, e.y - 16, e.z, { ai: 'strike', bank: 2, wait: 6, bolt: { a: 0x100554f0, i: 0, left: 0 } }); this.sfx(0x4012, e); this.setAnim(e, 7); this.pairStep(e); e.hp = 160; e.lit = 1; } } else if (!this.inPicture(e)) e.tag--;
      if (e.anim === 0 && (e.dir ? dx < 0 : dx > 0)) { this.setAnim(e, 1); e.hp += 100; } if (e.hp-- < 0) { this.setAnim(e, 4); e.hp = rand(80) + 50; } }
    else if (e.st === 3) { if (!this.follow1(e, ox) && e.anim < 11 || this.flagsAt(e.x + 16 * ahead, e.y, e.z) & 7) { e.x = ox; e.y = oy; e.dir = !e.dir; } else if (e.hp-- < 0) { this.setAnim(e, 4); e.tag = 20; } }
    else if (e.st === 5) { if (e.dir ? dx < 0 : dx > 0) e.dir = !e.dir; if (dz > -32) { this.sfx(0x5941, e); this.sfx(0x5942, e); } e.st = 3; e.lit = 0; } e.flip = e.dir;
    if (e.st === 3) { const f = e.fire = e.fire || this.manFire(); f.x = e.x; f.y = e.y; f.z = e.z; this.step(f); }
  },
  manFire() { const r = this.d(0x18) + 0x450, f = { type: 0x45, a: this.t.u32(r), bank: this.t.byte(r + 12), i: 0, left: 0, frame: 1, mix: 1, glow: 160, cell: true }; this.step(f); return f; }, // 10033cc0; it sheds cinders, script command -31
  strike(e) { // 10033e80: 16 bolts one above the other, list 1005e688; each is one picture behind the one below it
    if (!e.wait--) { e.gone = true; return; } if (e.wait === 5) this.step(e.bolt); this.step(e.bolt); },
  // ---- Thebes: charging men 0x34 (10034e20, choices 100350a0); a lane mark on the ground sends them into the next lane ----
  charger(e) {
    if (this.unborn(e)) return; const ox = e.x, oy = e.y; this.pairStep(e); this.stride3(e); const f = () => this.flagsAt(e.x, e.y, e.z), lane = s => { this.follow1(e, ox); if (s > 0 ? e.z <= e.goal : e.z >= e.goal) return; if (f() & (s > 0 ? 0x10 : 0x20)) { e.goal += 128 * s; return; } e.z = e.goal; e.dir = !e.dir; this.setAnim(e, 4); e.st = 0; };
    if (e.st === 1 || e.st === 11) lane(-1); else if (e.st === 2 || e.st === 12) lane(1); else if (e.st === 3) this.follow1(e, ox);
    else if (!this.follow1(e, ox)) { e.x = ox; e.y = oy - 8; this.settle(e); this.setAnim(e, 7); } else if (this.touch(e, 0)) { e.st = 3; this.hurt(1, e); this.setAnim(e, 22); } else { const n = this.ahead(e, 16); if (n & 2) { e.st = 3; this.setAnim(e, 22); } else if (n & 4) { e.x = ox; e.y = oy; this.setAnim(e, 7); } }
    e.flip = e.dir; if (Math.abs(Math.floor(e.x - this.p.x / F)) > 4096) this.rest(e);
  },
  chargerThink(e) {
    const f = this.flagsAt(e.x, e.y, e.z), mark = f & (e.dir ? 0x20 : 0x10); if (e.st === 1 || e.st === 2) { if (mark) { e.st = e.dir ? 11 : 12; return; } this.setAnim(e, 0); e.st = 0; return; }
    e.st = 0; if (Math.abs(e.x - e.hx) > 2048) return this.setAnim(e, 7); if (mark) { const z = Math.floor(e.z) & 0x7f80; e.goal = z + (e.dir ? -128 : 128); this.setAnim(e, e.dir ? 16 : 10); e.st = e.dir ? 1 : 2; }
  },
  bonesFly(e) { // body parts of a beaten skeleton, object 0x402b (10035a30, 10035b20)
    for (let i = 0; i < 15; i++) { const a = 0x1005ff60 + i * 12, type = this.t.u16(a + 6); if (type !== 0x402b) break; this.object(type, e.x + this.t.s16(a), e.y + this.t.s16(a + 2), e.z + this.t.s16(a + 4), { ai: 'bone', still: true, a: 0, frame: this.t.s16(a + 8), dir: (n => n === 105 ? e.dir : n === 153 ? !e.dir : !!n)(this.t.s16(a + 10)), near: !!rand(2), up: true, knocks: 0, my: this.axis([0x800, 0x200, 0x8000, 0x2000]), mz: this.axis([0x80, 0x80, 0x1000, 0x1000], 2), mx: this.axis([0x300, 0x400, 0x1000, 0x4000], 2) }); }
  },
  bone(e) { // 10035b20
    e.ang = 1024 - (e.x * 8 & 1023) - (e.dir && e.my[0] >= 1 ? 8 : 0); const n = this.bounce(e, true); if (n & 1 && e.knocks < rand(3) + 1) { this.sfx(this.t.u16(0x1005febc + e.frame * 2), e); e.knocks++; } if (this.edge(e.x + (e.dir ? -8 : 8), e.y, e.z) || this.flagsAt(e.x + (e.dir ? -8 : 8), e.y, e.z) & 1) e.dir = !e.dir;
    if (e.my[0] < 1) { if (rand(0x800) < 0x100) e.size = (e.size || 1) - 1 / 16; if (e.size < 1 / 8) e.gone = true; } if (this.off(e, 64, 64) || e.z < -128) e.gone = true;
  },
  // pictures that go with a thing: dust of the runners (effect 0x2e, 10035fe0), the fire on a struck man (0x45, 10033cf0), the rain cloud (0x42)
  trappings(e, out) {
    const with_ = (type, o) => { const k = type & 0x2000, r = k ? this.d(0x28) + (type & 0x1ff) * 8 : this.d(0x18) + type * 16, q = e.extra = e.extra || { a: this.t.u32(r), bank: k ? this.t.u16(r + 6) & 255 : this.t.byte(r + 12), i: 0, left: 0, frame: 0 }; if (q.a && e.extraAt !== this.tick) { e.extraAt = this.tick; this.step(q); } out.push({ x: e.x, y: e.y, z: e.z, type, bank: q.bank, frame: q.frame || 1, flip: e.flip, mix: 1, ...o }); };
    if (e.dark !== undefined) out.push({ ...e, mix: 2, glow: e.dark }); if (e.dust && e.st && e.ai === 'runner') with_(0x202e, { glow: 32 }); if (e.cloud === 0x45 && e.st === 3) if (e.fire) out.push({ ...e.fire, x: e.x, y: e.y, z: e.z, flip: e.flip }); if (e.lit) out.push({ x: e.x, y: e.y, z: e.z - 1, type: 0x2001, bank: 20, frame: 37, flip: e.flip, mix: 1, cell: true }); if (e.type === 0x202b && this.level === 5) out.push({ x: e.x, y: e.y, z: e.z + 64, type: 0x2028, bank: 39, frame: 0x18, mix: 0, glow: 16, cell: true, flip: false }); // 100360a0, 10036120
    if (e.pick >= 0x15 && e.pick <= 0x17 && e.frame) { e.mix = 1; e.glow = 160; e.cell = true; out.push({ x: e.x, y: e.y, z: e.z, type: 0x2007, bank: 2, frame: this.t.s16(0x100534d0 + (e.disc === undefined ? e.i : e.disc) * 2), flip: false }); } // power items glow in front of a disc, 10012c00, 100131c0
    if (e.cloud === 0x42) with_(0x42, { glow: 96, cell: true, mix: 0, frame: 1, flip: false });
    if (this.level === 1) { // effects 0x2a, 0x28, 0x2c, 0x2f and 0x32 of Training
      if (e.ai === 'fish1' || e.ai === 'fish2') { const w = this.water, up = Math.min(0x140, Math.max(0, 0x400 - e.y)) / 512, s = (e.size || 1) - up, sine = n => this.t.s16(0x1005a848 + (n & 1023) * 2); e.cut = (e.y | 0) - w; e.above = true; if (s > 0) out.push({ x: e.hx, /* 10041320 leaves x alone */ y: e.y - 1, z: e.z - 4, type: 0x202a, bank: e.bank, frame: e.frame, flip: e.flip, mix: 1, size: s, sy: s + ((sine((this.tick + 16) * 16) * 80 >> 16) + 32) / 256, flat: [(e.ax || 0) + 255, sine(this.tick * 8) * 64 >> 16], dip: (e.y | 0) - w - 1 }); }
      else if (e.rope) out.push({ x: e.x, y: e.y, z: e.z + 4, type: 0x34, bank: 31, frame: 0x7f, sy: 2, cut: e.cut, flip: false }); // 1003e9b0, 1003e9d0: he hangs on it
      else if (e.ai === 'idler') out.push({ x: e.x, y: e.y, z: e.z, type: 0x2028, bank: 34, frame: e.frame - 19, flip: false });
      else if (e.ai === 'windmill') { with_(0x202c, { z: e.z - 16, flip: true, mix: undefined, ang: e.wind && e.wind.at, glow: e.shine }); }
      else if (e.ai === 'liftGate' && (e.st === 1 || e.st === 2)) { const f = this.mapFloor(e.x - 32, (e.y | 0) - 2, e.z + 48).down; if (f !== null && f <= 256) out.push({ x: e.x - 32, y: e.y - 2 + f, z: e.z + 48, type: 0x202f, bank: 0, frame: 0x40, size: (0x240 - f) / 256, ay: 0x80, glow: 16 }); }
      else if (e.ai === 'barrel' && e.dust && (e.st === 4 || e.st === 5)) with_(0x2032, { mix: 0 });
    }
    if (e.bolt && e.bolt.frame) for (let i = 0; i < 32; i++) out.push({ x: e.x, y: e.y - (i >> 1) * 16, z: e.z, type: 0x4001, bank: 2, frame: 5 + (e.bolt.frame + 11 - (i >> 1)) % 16, mix: 1, glow: 224 }); // every piece twice, 100304f0
  },
};
Object.assign(Play.prototype, more);
if (node) module.exports = { Play };
})(this);
