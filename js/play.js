// Rules on top of the movement engine: attacks, damage, enemies, pickups, lives, checkpoints, HUD and sound events.
// Numbers and state logic come from ENG1.DLL; addresses name the function or table they were read from.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Game } = node ? require('./engine.js') : root.HercGame, F = 65536;
const SETTLE = { 1: [0x25, 0x31, 0x42], 3: [0x25, 0x28], 5: [0x25, 0x28, 0x2d, 0x30, 0x31, 0x32, 0x49] }; // actors whose setup puts them on the ground
const GRIPS = [0x2005, 0x202b, 0x2030], BALL = 32; // things to swing from; radius of the boulder
// enemies: damage class given to Player hurt code, hit points, extra kind. From each type's handler.
const FOES = {
  1: { 0x36: { hurt: 1, hp: 1 }, 0x38: { hurt: 0x11, hp: 1, bird: 1 }, 0x3c: { hurt: 0x13 }, 0x3d: { hurt: 0x13, hp: 5 }, 0x2b: { hurt: 3 }, 0x2c: { hurt: 3 }, 0x2d: { hurt: 3 } },
  3: { 0x26: { hurt: 4, hp: 9 }, 0x27: { hurt: 3, hp: 5 }, 0x29: { hurt: 4, hp: 7 }, 0x2b: { fish: 1 }, 0x2e: { hurt: 0x12, hp: 1, bird: 1 }, 0x46: { hurt: 4, hp: 6 }, 0x47: { hurt: 4, hp: 1 } },
  5: { 0x26: { hurt: 4, hp: 9 }, 0x27: { hurt: 3, hp: 5 }, 0x34: { hurt: 1 }, 0x37: { hurt: 3, hp: 6 }, 0x38: { hurt: 3, hp: 3 }, 0x3e: { hurt: 3, hp: 3 }, 0x3f: { hurt: 2 }, 0x40: { hurt: 2 }, 0x47: { hurt: 3 } },
};
const overlap = (a, b) => a && b && a[0] <= b[3] && b[0] <= a[3] && a[1] <= b[4] && b[1] <= a[4] && a[2] <= b[5] && b[2] <= a[5];
// shadow kind of the actors: 8 = drawing flag 8, 9 = the same while the ground of the map is less than 257 below (1000ef10), 0x22 = round blob, 0x23 and 0x24 = their own picture lying on the floor (10027cd0's callers)
const SHADE = { 1: { 0x25: 9, 0x38: 9, 0x31: 8, 0x30: 0x22, 0x2a: 0x22, 0x3a: 0x22, 0x36: 0x22 }, 3: { 0x25: 8, 0x26: 8, 0x27: 8, 0x28: 0x24, 0x2b: 0x24, 0x29: 0x23, 0x2c: 0x24, 0x2d: 0x23, 0x2a: 0x23, 0x2e: 0x23, 0x2f: 0x24, 0x30: 0x23, 0x46: 0x23, 0x47: 0x23, 0x4a: 0x24, 0x4d: 0x24 }, 5: Object.fromEntries([[0x38, 9], [0x47, 9]].concat([0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x30, 0x31, 0x32, 0x33, 0x34, 0x3e, 0x3f, 0x40, 0x44].map(n => [n, 8]))) };
const WATER = { 1: 0x360, 3: 0x2e1 }; // height of the water surface, 100718e0
// actors that are taken away when they are this far beside (and above or below) the picture, and made anew when their place comes near again: 1002a9e0 and 1002aa30 in their handlers
const REACH = { 1: { 0x36: [512], 0x37: [512], 0x3c: [512], 0x3d: [800] }, 3: { 0x26: [380], 0x27: [380], 0x28: [622, 622], 0x29: [512, 512], 0x2b: [512, 512], 0x46: [512, 512], 0x47: [512, 512], 0x4c: [512, 512], 0x4d: [512, 512], 0x31: [555], 0x4e: [512, 512], 0x51: [512, 512], 0x52: [300, 300] }, 5: { 0x26: [380], 0x27: [380], 0x28: [320], 0x2a: [1024], 0x2b: [512], 0x2c: [1024], 0x2d: [320], 0x30: [512], 0x31: [512], 0x32: [512], 0x33: [320], 0x3e: [128], 0x44: [512] } };
const within = (b, x, y, z) => !!b && (x = Math.floor(x)) >= b[0] && x <= b[3] && (y = Math.floor(y)) >= b[1] && y <= b[4] && (z = Math.floor(z)) >= b[2] && z <= b[5]; // 1002a810: whole dots
const deep = b => b && [b[0], b[1], -1e9, b[3], b[4], 1e9]; // exit and checkpoints are met in any lane: 1002a4d0 compares x and y only
const kind = e => e.type >= 0x4000 ? 1 : e.type >= 0x2000 ? 2 : 0;
const lying = b => b.ball === 'rest' || b.ball === 'roll';
const rand = n => Math.floor(Math.random() * n), some = (base, span) => (base + rand(span)) / 256;

class Play extends Game {
  constructor(archive, tables, level, difficulty = 0) {
    super(archive, tables, level, difficulty); this.sounds = []; this.checkpoint = 0; this.invuln = 0; 
    // three lives when a level is started alone; Flow in menu.js puts in the number chosen in the options
    this.stat = { health: 128, max: 128, shown: 0, shownMax: 0, lives: 3, coins: 0, letters: 0, vases: 0, deaths: 0, ammo: [0, 0, 0, 0, 0], gauge: 0, charge: 0, total: this.ents.filter(e => e.pick === 0x18 || e.pick === 0x19).length, over: '' };
    this.panel = archive.get('M:\\LANGUAGE\\SRCLANG\\STPANEL1.DAT');
    this.begin(); if (this.r.ring) this.arenaStart(); if (this.level === 9) this.titansStart(); if (this.level === 11) this.vortexStart();
  }
  spawn() { // adds what the plain viewer lacks: script lists for actors, letters, checkpoints, enemy roles
    this.fx = []; if (this.level === 9) return []; const out = super.spawn(), have = new Set(out.map(e => e.x + ',' + e.y + ',' + e.type)), pt = this.d(0x40), foes = FOES[this.level] || {};
    for (const q of this.map.areas[0].place) {
      const e = pt + q.kind * 10, type = this.t.u16(e + 8), flags = this.t.u16(e + 6), kind = type & 0x7000, base = { x: q.x + this.t.s16(e), y: q.y + this.t.s16(e + 2), z: q.z + this.t.s16(e + 4), type, i: 0, left: 0, frame: 0, flip: !!(flags & 0x1000), tag: flags & 63, mark: flags, wide: !!(flags & 0x40) };
      if (have.has(base.x + ',' + base.y + ',' + type)) continue;
      if (type === 0x200b) { const n = flags & 0x3f, a = this.t.u32(0x100537e0 + n * 4); if (n < 8) out.push({ ...base, letter: n, a, bank: 2 }); }
      else if (kind === 0) { const r = this.d(0x18) + (type & 0xfff) * 16, list = this.t.u32(r + 4), bank = this.t.byte(r + 12); if (list && bank) out.push({ ...base, list, bank, a: this.t.u32(list), i: -1, anim: 0, pairs: true }); else if (type === 4 && this.level === 5) out.push({ ...base, ball: 'rest', crate: true, tall: 48, bank: 0, a: 0, frame: 3, vx: 0, vy: 0 }); else if (type === 0x4c && this.level === 1 || type === 0x48 && this.level === 5) out.push({ ...base, ball: 'rest', crate: type === 0x48, looks: this.t.u32(r) + 4, bank: 0, a: 0, frame: this.t.u16(this.t.u32(r) + 4 + (type === 0x48 ? rand(8) * 2 : 0)), vx: 0, vy: 0 }); else if (!this.t.u32(r) || !bank) out.push({ ...base, a: 0, bank: 0 });
        const me = out[out.length - 1]; const part = this.t.u32(r + 8); if (part) for (let n = 0; n < 24; n++) { const o = part + n * 12, id = this.t.u16(o + 6), k = id & 0x7000; if (!id) break; if (k !== 0x2000 && k !== 0x4000) continue;
          const s = this.d(k === 0x4000 ? 0x20 : 0x28) + (id & 0x1ff) * 8, a = this.t.u32(s); if (a || GRIPS.includes(id) || id === 0x4023) out.push({ ...base, x: base.x + this.t.s16(o), y: base.y + this.t.s16(o + 2), z: base.z + this.t.s16(o + 4), type: id, a, bank: this.t.u16(s + 6) & 255, of: me, ...(id === 0x4023 ? { frame: this.t.s16(o + 8), word: this.t.u16(o + 10) } : id === 0x2027 ? { word: this.t.u16(o + 10) } : {}) }); } }
      else if (GRIPS.includes(type) || this.level === 5 && type === 0x202d) out.push({ ...base, a: 0, bank: 0 });
    }
    if (this.level === 1) for (const id of [0x41, 0x47]) { const two = out.filter(e => e.type === id).sort((a, b) => a.x - b.x); for (const e of two.slice(1)) out.splice(out.indexOf(e), 1); } // 10026640: both ends of a bridge are in the list, it is built once, from the left one
    if (this.level === 1 || this.level === 5) for (const e of [...out]) if (Play.PARENTS[this.level].includes(e.type)) { for (let i = out.length; i--;) if (out[i].of === e) out.splice(i, 1); out.push(...this.kids(e)); } // groups whose parts have handlers of their own: props.js
    this.ents = out; for (const e of out) if (!e.of && (SETTLE[this.level] || []).includes(e.type)) { const y = e.y; this.settle(e); for (const q of out) if (q.of === e) q.y += e.y - y; }
    for (const e of out) { if (e.type === 0x38 && this.level === 5) e.far = true;
      e.hx = e.x; e.hy = e.y; e.hz = e.z; const k = e.type & 0x7000, id = e.type & 0xfff;
      if (k === 0x2000 && [2, 0xb, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d].includes(id)) e.pick = id;
      if (e.pick !== undefined && this.level < 6) { e.cast = 9; if (e.letter === undefined) e.i = (e.x + e.y >> 1) & 7; } if (GRIPS.includes(e.type)) { e.grip = true; if (e.type === 0x202b && this.level === 5) e.frame = 0xb; } if (e.type === 0x200a) { e.exit = true; e.cast = 9; const f = this.floor(e.x, e.y, e.z); if (this.level < 6 && f.down !== null && f.down < 320) e.y += f.down; } // 10013840
      if (e.ball) this.drop(e);
      if (k === 0x4000 && id >= 10 && id <= 15) e.check = id - 10;
      if (e.check !== undefined || [2, 0x12, 0x13, 0x1a, 0x1b, 0x1c, 0x1d].includes(e.pick)) { const f = this.floor(e.x, e.y, e.z); if (f.up !== null && f.up < 40) e.y -= f.up; else if (f.down !== null) e.y += f.down; e.hy = e.y; }
      if (k === 0) { e.base = { ...e }; e.reach = (REACH[this.level] || {})[id]; this.enter(e); }
      if (e.cast === undefined && k === 0) e.cast = (SHADE[this.level] || {})[id];
    }
    for (const e of out) if (e.of && e.of.slab !== undefined) (e.of.parts = e.of.parts || []).push(e);
    return out.filter(e => !(e.of && e.of.slab !== undefined));
  }
  enter(e) {
    const id = e.type & 0xfff, f = (FOES[this.level] || {})[id]; if (f) { e.foe = f; e.hp = f.hp; if (f.bird) this.birdStart(e); if (f.fish) { e.wait = rand(60); this.setAnim(e, 0); } } this.foeStart(e, id); if (this.level === 5 && id >= 0x30 && id <= 0x32) this.setAnim(e, rand(12)); /* 100342f0: also when made again */
  }
  revive(e) { const { base, reach, cast } = e; for (const k in e) delete e[k]; Object.assign(e, base, { base, reach, cast }); this.enter(e); } // made anew at its place, nothing remembered
  // ---- animation ----
  sfx(id, at) { // at: the thing that makes the sound, or its x; see audio.js for the upper bits of id
    if (id < 0) { if (this.sounds) this.sounds.push([id, at]); return; } /* stop it */ id &= 0x1ffff; if (!(id & 0x7ff) || !this.sounds) return; const p = this.p; if (typeof at === 'number') at = { x: at, y: p.y >> 16, z: p.z }; if (!at && id & 0xf800 || at && at === this.hero) at = p; /* on Pegasus his script belongs to a thing without a place */ this.sounds.push(at ? [id, at] : id);
  }
  setAnim(e, n) { let a = this.t.u32(e.list + n * 4); if (!a) { n = this.t.s16(e.list + n * 4 + 4); a = this.t.u32(e.list + n * 4); } e.anim = n; e.a = a; e.i = -1; e.left = 0; }
  pairStep(e) { // sub_100283e0: returns true when the script ends or loops
    if (--e.left >= 0) return false; let done = false;
    for (let n = 0; n < 64; n++) {
      const c = this.t.s16(e.a + ++e.i * 4), v = this.t.s16(e.a + e.i * 4 + 2);
      if (c >= 0) { e.frame = c; e.left = v; return done; }
      if (c === -1 || c === -4) { if (c === -4) { this.setAnim(e, e.anim + 1); if (!e.a) return true; } e.i = -1; if (done && c === -1) return done; done = true; } else if (c === -41) e.st = v; else if (c === -10) this.think(e); else if (c === -11 && this.cue) this.cue(e, v); else if (c === -13) e.on = false; else if (c === -14) e.on = true; else if (c === -15) e.on = !e.on; else if (c === -16) e.pace = v + 1; else if (c === -43) e.run = v / 256; else if (c === -44) e.vy = v / 256; else if (c === -2) e.dir = !e.dir; else if (c === -3) e.flip = !e.flip; else if (c === -40) this.sfx(v & 0xf800 ? v : v | 0x10000, e); /* without flags the sound has no place, 10006da0 */ else if (c === -39) this.sfx(v);
      else if (c === -6 || c === -7) { e.dead = true; return true; } else if (c === -18) e.bank = v & 255; else if (c === -24) e.part = v; else if (c === -32) e.gear = v; else if (c === -46) this.sfx(-0x800, e); /* all sounds of this thing stop, 10007ef6 */ else if (c === -31 && this.shed) this.shed(e, v);
      else if (c === -26) e.x += e.dir ? -v : v; else if (c === -27) e.y += v; else if (c === -28) e.z += v; else if (c === -25) { e.x = e.hx; e.y = e.hy; e.z = e.hz; }
      else if (c === -12) { this.setAnim(e, v); done = true; }
    }
    return done;
  }
  box(e, n = 0) { const b = this.boxAt(e, n, e.flip); return b && b.map(Math.floor); } // Entity_GetHitBox 1002a880: x0, y0, z0, x1, y1, z1 in the world, in whole px
  boxAt(e, n = 0, turned = false) { // the same with the fraction of its place; for things to stand on, where a turned model counts as it is, 1002a220
    const S = e.size === undefined ? 256 : e.size * 256 | 0, grow = v => v * S >> 8; // 10031ec0, 10030e40: boxes grow with the picture
    if (!e.bank && e.frame) { const m = this.map.model(e.frame), b = m && m.boxes[n] && m.boxes[n].map(grow); return b ? [turned ? e.x - b[0] - b[3] : e.x + b[0], e.y + b[1], e.z + b[2], turned ? e.x - b[0] : e.x + b[0] + b[3], e.y + b[1] + b[4], e.z + b[2] + b[5]] : null; }
    const b = this.bank(e.bank), f = b && b.frame(e.frame), q = f && f.boxes[n]; if (!q || q.every(v => !v)) return null;
    const x = grow(q[0]), y = grow(q[1]), z = grow(q[2] >> 1), w = x + grow(q[3] - q[0]); return [e.flip ? e.x - w : e.x + x, e.y + y, e.z + z, e.flip ? e.x - x : e.x + w, e.y + y + grow(q[4] - q[1]), e.z + z + grow((q[5] >> 1) - (q[2] >> 1))];
  }
  body(n = 0) { const p = this.p; return this.box({ bank: p.bank, frame: p.frame, x: p.x >> 16, y: p.y >> 16, z: p.z, flip: p.left }, n); }
  // ---- boulder: actor 2, made by the spawner 0x4c. Walk into it to lift it, sword button to put it down ----
  ballAt(x, y) { const z = this.p.z; return (this.solids || []).find(e => { const b = lying(e) && this.box(e); return within(b, x, y, z); }); }
  drop(b) { const f = super.floor(b.x, b.y, b.z); if (f.down !== null) b.y += f.down - (b.tall || BALL); }
  mapFloor(x, y, z) { return super.floor(x, y, z); } // the map alone
  deckAt(x, y, z) { // 100296e0: the same for boulders, slabs and platforms, whose tops can be stood on; `on` is the nearest of them. `land` and `over` are for the end of a fall (10029870): only what is above, and the distance to anything but a slab is rounded up
    let down = null, up = null, on = null, best = null, over = null, land = null; const put = (top, b) => { const d = top - y; if (d >= 0) { if (down === null || Math.floor(d) < down) { down = Math.floor(d); on = b; } return; } const n = Math.floor(-d), l = b.slab === undefined ? Math.ceil(-d) : n; if (up === null || n < up) { up = n; best = b; } if (land === null || l < land) { land = l; over = b; } };
    for (const b of this.ents || []) { const dx = Math.abs(x - b.x), dz = Math.abs(z - b.z);
      if (lying(b)) { if (b !== this.mover && dx <= (b.tall ? 24 : BALL) && dz <= (b.tall ? 24 : b.crate ? 32 : 28)) put(b.y - (b.tall || BALL), b); }
      else if (b.slab !== undefined && (b.top | 0) < 3) { const q = this.boxAt(b), v = q && z >= q[2] && z <= q[5] ? this.topOf(b, x) : null; if (v !== null) put(v, b); } // 1002a330
      else if (b.deck && !b.gone && b !== this.mover) { const q = this.boxAt(b); if (q && x >= q[0] && x <= q[3] && z >= q[2] && z <= q[5]) put(q[1], b); } }
    return { down, up, land, over, on: up !== null && (down === null || up < down) ? best : on };
  }
  topOf(b, x) { // 10029b70: how high its top is there, whatever the depth; null = beside it
    if (lying(b)) return Math.abs(x - b.x) <= (b.tall ? 24 : BALL) ? b.y - (b.tall || BALL) : null; const q = this.boxAt(b); if (!q || x < q[0] || x > q[3]) return null; if (b.slab === undefined) return q[1];
    const v = (b.top | 0) < 3 ? this.t.byte([0x10051ff8, 0x10052050, 0x100520a8][b.top | 0] + (x - q[0] >> 2)) << 24 >> 24 : 127; return v === 127 ? null : q[1] + v; // 1002a330
  }
  floor(x, y, z) { const f = super.floor(x, y, z), o = this.deckAt(x, y, z); if (o.down !== null && (f.down === null || o.down < f.down)) f.down = o.down; if (o.up !== null && o.up < 40 && (f.up === null || o.up < f.up)) f.up = o.up; return f; }
  get water() { return WATER[this.level] || 0; }
  wall(x, y) { return super.wall(x, y) || (this.p && !this.carry && this.ballAt(x, y - 8)); }
  smash(b) { b.gone = true; if (this.level === 5) return this.breakStone(b); this.sfx(0x8071, b); for (let a = 0x100661a0; this.t.u16(a + 6); a += 12) { const u = some(0x300, 1024), v = some(0x300, 1024), w = some(0x200, 256); this.object(0x403d, b.x + this.t.s16(a), b.y + this.t.s16(a + 2), b.z + this.t.s16(a + 4), { still: true, a: 0, bank: 0, frame: this.t.u16(a + 8), ai: 'piece', dir: !rand(2), near: !rand(2), up: true, mx: [u / 2, u, (0x6000 + rand(0x1000)) / F, 0], my: [v, v, 0, (0x4000 + rand(0x2000)) / F], mz: [w / 2, w, (0x2000 + rand(0x1000)) / F, 0] }); } } // 10020000, 1003fc60, 1003fcf0
  renew(b) { // Spawner_Update 100103c0: made with its place, it makes the thing while that place is just off the screen, and again when it is lost
    if (this.level === 5 && this.p.z > 112 && this.ents.some(e => e.ai === 'minotaur' && e.st === 9)) { b.gone = true; b.looks = 0; return; } // the Minotaur is down: no more blocks, not even the one on his shoulder
    if (!b.maker && !(b.maker = this.wakes(b))) return; const home = { x: b.hx, y: b.hy, z: b.hz }, far = this.off(home, 512);
    if (!b.gone) { if (far && this.off(b, 512)) { b.gone = true; b.maker = false; } return; } // both far away: taken away, and made anew
    if (far) b.maker = false; else if (this.off(home, 48)) { Object.assign(b, { ...home, gone: false, ball: 'rest', turn: 0, vx: 0, vy: 0, frame: this.t.u16(b.looks + (b.crate ? rand(8) * 2 : 0)) }); this.drop(b); if (b.crate) this.fx.push({ ...home, type: 0x202c, bank: 0, a: 0, frame: 0, temp: true, hide: true, ai: 'gravel', wait: 60 }); }
  }
  // ---- places: a new thing takes the first free place of its kind after the last one given out (10026f70, 100275d0, 10027b00). The places are worked through in order: it moves in the same tick unless its place has had its turn, and at one depth the lower place lies on top ----
  resetPlaces() { this.taken = [[], [], []]; const a = [8, 12, 16].map(n => this.d(n)); this.first = [a[0] & 0xffff, a[0] >>> 16, a[1] & 0xffff]; this.last = [a[1] >>> 16, a[2] & 0xffff, a[2] >>> 16]; this.turn = [...this.first]; this.serial = 0; this.taken[2][this.first[2]] = { e: {} }; /* the shadow of Hercules */ for (const e of this.ents) e.place = undefined; }
  live(e) { return !e.gone && !e.asleep && e.awake !== false && !e.anew && !(e.own && e.of && e.of.anew); } // a group is taken away with its parts, 1003cb90, and their places are free
  give(e, of, maker) { // of: the thing whose shadow it is; maker: still has its own place while it makes something, even if it is gone after that; false = no place left, then it is not made
    const k = kind(e), P = this.taken[k], lo = this.first[k], n = this.last[k] - lo;
    for (let i = 0; i < n; i++) {
      const at = lo + (this.turn[k] - lo + i) % n, c = P[at]; if (c && c.no === c.e.no && (c.e === maker || this.live(c.e))) continue; this.turn[k] = at;
      if (of) { P[at] = { e: of, no: of.no, of: true }; of.shadeAt = at; return true; } P[at] = { e, no: e.no = ++this.serial }; e.place = at; e.drawnAt = undefined; if (e.cast >= 0x22) this.give({ type: 0x2000 | e.cast }, e, maker); return true;
    }
    return false;
  }
  arrive(maker) { const l = this.fx; this.fx = []; for (const e of l) if (this.give(e, undefined, maker)) this.ents.push(e); else e.gone = true; } // shortcut: places are given when the maker is done, not while it works; ask for them in fx.push if one that goes first and makes after that ever matters
  stir(e) { // Placement_SpawnNearCamera 10026480, before anything moves: what was taken away is made again just outside the picture
    if (e.ball && e.looks) this.renew(e); if (!this.live(e)) e.place = undefined; if (e.gone) return; const far = Math.abs((e.hx === undefined ? e.x : e.hx) - this.cam.x), wide = (e.base || e).wide ? 661 : 417;
    if (e.asleep) { if (!(far > 191 && far < wide)) return; this.revive(e); } if (e.awake === false) e.awake = this.wakes(e.of || e); if (e.anew && far < wide) { e.anew = false; e.remade = true; }
  }
  wakes(e) { // placed things are made when their place comes near: 100262a0 at the start of a life, 10026480 later, only outside the picture
    const d = e.hx - this.cam.x, wide = e.mark & 0x40; if (this.fresh) return !!(e.mark & 0x800) || d >= (wide ? -660 : -546) && d <= (wide ? 660 : 540); return Math.abs(d) > 191 && Math.abs(d) < (wide ? 661 : 417);
  }
  world() { // everything except Hercules
    const s = this.stat, c = this.cam, me = this.body(), p = this.p;
    this.map.animate(++this.tick); this.street(); this.nessusArena(); if (s.quick) s.quick--;
    if (this.lifeStart) this.lifeStart--; if (!this.r.ring) this.aimNow(); this.slabHit(); const old = this.r.ring || this.level > 5; for (const e of this.ents) this.stir(e);
    if (!old) { for (const e of this.ents) if (e.place === undefined && this.live(e)) this.give(e); this.arrive(); }
    for (const k of [0, 1, 2]) { // 10025d00: actors, then objects, then effects
      if (k === 1) this.usePowers(); if (!old) { for (let at = this.first[k]; at < this.last[k]; at++) { const c = this.taken[k][at]; if (c && !c.of && c.no !== undefined && c.no === c.e.no && this.live(c.e)) { this.moveOne(c.e, me); this.arrive(c.e); } } continue; }
      for (const e of this.ents) if (kind(e) === k) this.moveOne(e, me); // shortcut: in the arenas and the vortex, whose helpers are not all things of the original, a new thing always comes after its maker; give those their own lists before numbering the places
      for (let n = 0, l; n < 9 && (l = this.fx.filter(e => kind(e) === k)).length; n++) { this.fx = this.fx.filter(e => kind(e) !== k); this.ents.push(...l); for (const e of l) this.moveOne(e, me); }
    }
    this.ents = this.ents.filter(e => !(e.temp && e.gone)); this.pounded = this.fresh = false;
  }
  listSolids() { this.solids = this.ents.filter(e => (e.solid || lying(e)) && !e.gone).sort((a, b) => kind(b) - kind(a) || (a.place ?? 0) - (b.place ?? 0)); } // 1002a170 asks the objects first, then the actors, by place
  moveOne(e, me) {
    const c = this.cam;
    const dx = Math.abs(e.x - c.x); if (!this.live(e)) return;
    if (e.reach && !e.asleep && this.off(e, ...e.reach)) { if (!(e.hp > 0) && e.ai === 'skeleton') { Object.assign(e, { x: e.hx, y: e.hy, z: e.hz, anew: true }); this.settle(e); return; } /* only its state is kept: the bones lie at its first place when he comes back */ if (e.hp <= 0 || e.st === 0x23 || e.st === 0x25) e.gone = true; else this.rest(e); return; }
    e.was = [e.x, e.y, kind(e) === 1 && e.was ? e.was[2] : e.z]; if (e.safe) e.safe--; // 100258e0: of an object the depth stays the one it was made at
    if (e.ball) { if (e === this.carry && (this.haul(), e !== this.carry || this.p.pose > 0)) return; if (e.ball === 'roll') this.roll(e); else if (e.ball === 'thrown') this.hurl(e); else if (!e.tall) { const y = e.y; this.settle(e); if (e.y !== y) e.y -= BALL; } return; } // at rest it goes down to the ground of the map, whatever it lies on (10013d70)
    if (e.slab !== undefined) return; if (e.rock) { this.rockHit(e); return; } if (e.column !== undefined || e.boulder) { this.missile(e); return; }
    if (e.exit) this.gateway(e, overlap(me, deep(this.box(e))));
    if (e.ai) { this[e.ai](e); if (e.dead || e.st === 0x23 && dx > 400 && e.ai !== 'nessus') e.gone = true; return; }
    if (e.check !== undefined) { if (e.check !== this.checkpoint && overlap(me, deep(this.box(e)))) { this.checkpoint = e.check; this.sfx(0x28); } const a = e.check === this.checkpoint ? 0x10053370 : 0x100533c8; if (e.a !== a) { e.a = a; e.i = 0; e.left = 0; } } // 100139f0
    if (e.pick !== undefined && this.level < 6) { if (this.again(e, 256)) { e.i = e.letter === undefined ? (e.x + e.y >> 1) & 7 : 0; e.left = 0; } e.disc = e.i; } // 10012c00
    if (e.foe && e.foe.bird) { this.bird(e); return; } if (e.foe && e.foe.fish) this.fish(e); else if (e.pairs) this.pairStep(e); else if (e.a) this.step(e);
    if (e.dead) { e.gone = true; return; }
    if (e.pick !== undefined) { this.swap(e); if (!this.dying && overlap(me, this.box(e))) this.take(e); }
    else if (e.check !== undefined) this.sign9(e);
    else if (e.foe && e.foe.hurt && e.state !== 'dying') {
      const n = e.hp && !e.safe ? this.struck(e) : 0; if (n) { e.hp -= n; e.safe = 10; if (e.hp <= 0) this.kill(e); }
      else if (overlap(me, this.box(e))) this.hurt(e.foe.hurt, e);
    }
  }
  effect(x, y, z, id) { if (this.level === 1 && (id === 0x2d || id === 0x2e)) { y = this.water; z -= 16; } /* 100417e0 */ if (id === 0x2a && this.level === 5) { this.fx.push({ x, y, z, a: this.t.u32(0x1005e678 + rand(3) * 4), bank: 20, i: 0, left: 0, frame: 0, temp: true, type: 0x202a, ai: 'cinder', mix: 1, glow: 160 }); return; } const r = this.d(0x28) + id * 8, a = this.t.u32(r); if (a) this.fx.push({ x, y, z, a, bank: this.t.u16(r + 6) & 255, i: 0, left: 0, frame: 0, temp: true, type: 0x2000 | id, ...(this.level === 1 && id === 0x33 || id === 0x27 ? { mix: 1, glow: 96 } : id === 0x11 ? { mix: 1, glow: 160 } : {}) }); }
  take(e) { // sub_10012ef0
    const s = this.stat, id = e.pick; e.gone = true; let snd = 0x3e; if (this.coach) this.coach.bored = 0;
    if (id === 2) s.max = Math.min(255, s.max + 32); else if (id === 0x12) { s.lives = Math.min(9, s.lives + 1); s.had = 0; snd = 0x3d; } // had: the panel shows the lives even if there are nine already
    else if (id === 0x13) { s.health = Math.min(s.max, s.health + 32); snd = s.quick ? 0x3f : 0x3b; s.quick = s.quick || 50; } else if (id >= 0x14 && id <= 0x17) { const n = [4, 1, 2, 3][id - 0x14]; s.ammo[n] = Math.min(255, s.ammo[n] + 128); } else if (id === 0x18 || id === 0x19) { s.coins++; snd = 0x3f; }
    else if (id === 0xb) { s.letters |= 1 << e.letter; snd = 0x3c; this.name(e.letter); } else if (id >= 0x1a) s.vases |= 1 << (id - 0x1a);
    this.sfx(snd | 0xc000, e); this.effect(e.x, e.y - 8, e.z, 0x11);
  }
  flags(x, y) { return this.flagsAt(x, y, this.p.z); }
  flagsAt(x, y, z) { const e = (this.solids || []).find(e => within(this.box(e), x, y, z)); return this.kindOf(e ? e.solid || 7 : this.attr(Math.floor(x), Math.floor(y), Math.floor(z))); } // things that stand in the way come first (1002a170); 7 = boulders and blocks
  kindOf(n) { const f = this.gate && this.gate[n] || this.t.u16(this.d(0x44) + n * 2); return f & 0x8000 ? 0 : f; }
  // ---- picture ----
  // shadows and reflections: effects 0x22 (1000efe0), 0x23 (1000f0a0) and 0x24 (1000f180). 8 lies at the feet without a look at the ground; only 0x24 knows what can be stood on besides the map
  shadow(e, kind, out) {
    if (kind === 0x24) e.cut = e.above = undefined; /* 1000f1d8: hidden only while it is under water */ const q = this.water, y0 = (e.y | 0) - (kind > 0x22 ? 2 : 0), d = kind === 8 ? e.low | 0 : this[kind === 0x24 ? 'floor' : 'mapFloor'](e.x | 0, y0, e.z | 0).down, size = e.size === undefined ? 1 : e.size; if (d === null || d > 256 || kind === 9 && e.z < -16) return; if (kind === 9) e.low = d; const y = y0 + d, s = { x: e.x, y, z: e.z, type: 0x2000 | kind, mix: 0, glow: 0 };
    if (kind === 0x22) { if (this.level !== 3 || y <= 0x2d8) out.push({ ...s, bank: 39, frame: 9, size: 1 - d / 256, flat: [0, 0] }); return; } /* a card turned with the camera, 10030a20 */ const less = (d >> 1) / 256, own = { ...s, bank: e.bank, frame: e.frame, flip: e.flip, size: size - less, sy: size - less, flat: [-255, 64] };
    if (kind === 8 || kind === 9) { out.push({ ...own, size: 1, sy: 1, flat: [-256, 0] }); return; } // flag 8 of the actor, 10030790: thrown straight back on the ground
    if (kind === 0x23) { out.push({ ...own, glow: 16 }); return; } if (!q || y <= q) { out.push(own); return; }
    const deep = (e.y | 0) - q, wave = n => Math.sin(n * Math.PI / 512); // over water: a wobbling mirror image, and what is under the surface is hidden
    Object.assign(own, { flat: [255, Math.trunc(wave((this.tick & 127) * 8) * 32)], sy: own.sy + (Math.trunc(wave((this.tick + 16) * 16) * 40) + 32) / 256, z: e.z - 4, mix: 1, glow: e.glow === undefined ? 128 : e.glow, y: q }); if (deep > 0) { e.cut = deep; e.above = true; own.y = q + deep - 1; own.cut = deep - 1; } out.push(own);
  }
  look() { // Hercules after a hit: see-through, fading by the table 100552d0, 254 = the next blend
    const p = this.p; p.mix = p.glow = p.cut = p.above = undefined; if (p.weapon === 4) { p.mix = 0; p.glow = this.t.u16(0x100552a8 + (this.golden = (this.golden | 0) - 1 & 15) * 2); return; } /* goes on only while it is chosen */ if (!this.invuln) return; let n = 59 - this.invuln, mix = 1, v = 0; for (let i = 0; i <= n; i++) { v = this.t.u16(0x100552d0 + i * 2); if (v === 0) return; if (v === 0xfe) { mix = 0; n++; } } p.mix = mix; p.glow = v;
  }
  draw() {
    if (this.level === 9) return this.titansDraw(); const all = this.ents, p = this.p; this.look(); this.ents = all.filter(e => !e.gone && !e.hide); const low = [], me = { x: p.x >> 16, y: p.y >> 16, z: p.z, bank: p.bank, frame: p.frame, flip: p.left }; for (const e of this.ents) if (e.cast && (this.r.ring || Math.abs(e.x - this.cam.x) < 400)) { const n = low.length; this.shadow(e, e.cast, low); if (low[n]) low[n].place = e.shadeAt; } { const s = p.state === 'ledge' || p.state === 'grab' ? p.stay : null; if (s) [me.x, me.y] = s; const n = low.length; this.shadow(me, 0x24, low); if (low[n]) low[n].place = 0; } p.cut = me.cut; p.above = me.above; this.ents.unshift(...low); for (const e of [...this.ents]) if (Math.abs(e.x - this.cam.x) < 500) this.trappings(e, this.ents); this.drawPowers();
    const cy = this.cam.y; this.cam.y += Math.floor(this.swayed || 0); /* 10026730 comes after World_SelectVisible: seen a tick later */ const px = super.draw(); this.cam.y = cy; this.ents = all; this.hud(px); this.nameDraw(px); this.bossBar(px); return px;
  }
  hud(px) { // Hud_Draw; later calls lie underneath, so the list is painted backwards
    const s = this.stat, L = [], up = s.gauge * 18 >> 8, hot = s.charge * 20 >> 8, put = (...a) => L.push(a), W = 320, max = Math.max(28, Math.min(255, (s.shownMax * 0x92) >> 8)), now = Math.max(0, Math.min(max - 1, (s.shown * 0x92) >> 8));
    if (up) put(0x116, 0x27 - up, 200, 18 - up, 0x18, up); if (hot) put(0x3f, 0x39 - hot, 0xd0, 38 - hot, 0x18, hot);
    put(0xec, 0x14, 0x88, 0, 0x40, 0x1f); put(max + 0x41, 0x17, 200, 0x50, 0x24, 0x10); put(0x10, 0x14, 0, 0, 0x50, 0x25); put(0x60, 0x24, 0xc0, 0x20, 0x10, 5);
    put(0x2b, 0x17, ...this.icon(s.iconLives || 0x7d), 24, 24); put(0x103, 0x17, ...this.icon(s.iconPower || 0xb9), 24, 24);
    for (let x = 0; x < max - 12; x += 64) put(0x5c + x, 0x1a, 0x18, 0x28, Math.min(64, max - 12 - x), 13);
    for (let x = 0; x < now; x += 24) put(0x52 + x, 0x1d, 0, 0x28, Math.min(24, now - x), 6);
    for (let x = now; x < max;) { const u = x % 24, w = Math.min(24 - u, max - x); put(0x52 + x, 0x1d, u, 0x30, w, 6); x += w; }
    for (const [x, y, u, v, w, h] of L.reverse()) for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const c = this.panel[(v + j) * 256 + u + i]; if (c && x + i < W) px[(y + j) * W + x + i] = c; }
  }
}
const api = { Play, FOES, overlap, within }; if (node) module.exports = api; else root.HercPlay = api;
})(this);
