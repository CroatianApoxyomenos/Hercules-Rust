// Vortex of Souls (level 11): Hades, his fires and the souls round him, added to Play. Numbers and state logic are those of ENG1.DLL.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Play } = node ? require('./titans.js') : root.HercPlay, { overlap } = node ? require('./play.js') : root.HercPlay, F = 65536, HADES = 80;
const rand = n => Math.floor(Math.random() * n), clamp = (v, a, b) => Math.max(a, Math.min(b, v)), older = { update: Play.prototype.update, world: Play.prototype.world, draw: Play.prototype.draw, view: Play.prototype.view, bossBar: Play.prototype.bossBar };
const ACT = { idle: [0x10069be8, 0x10069ca0], turn: [0x10069d58, 0x10069df0], laugh: [0x10069e88, 0x1006a010], cast: [0x1006a198, 0x1006a408], hurt: [0x10069988, 0x10069ab8] }; // scripts of 32-bit values, facing right and left
const DROPS = [0x10069180, 0x10069220, 0x100692b8]; // item list per difficulty (10044120)
const GLOW = { mix: 1, glow: 128, cell: true }; // added to the picture, 0x4000605
const edge = (x, y) => y > 0x2d5 ? clamp(x, 0x121, 0x3e1) : y > 0x25c ? clamp(x, 0xa6, 0x470) : clamp(x, 0x5f, 0x4a2); // the bowl's width at a height (100447c0)
const mul = (a, b, n) => Number(BigInt(a) * BigInt(b) >> BigInt(n)); // 10046580, 10046550: 64 bit product, cut
const far = (a, b) => { a = Math.abs(a); b = Math.abs(b); return Math.max(a, b) + (Math.min(a, b) >> 2) + (Math.min(a, b) >> 3); }; // 1002c030

const more = {
  // ---- 10044120 with VORTEX_actor40_init; also after every lost life, as the whole level is reset ----
  vortexStart() {
    const p = this.p, dir = rand(2), z = 128; p.x = 309 * F; p.y = 544 * F; p.z = z; this.zoom = this.zoomTo = 0; this.reached = this.saved = false; this.fx = []; this.ents = [];
    this.boss = { foe: null, health: 255, fade: true }; this.drops = { at: 0, list: DROPS[this.difficulty | 0], num: 1, den: 1 };
    const v = this.vt = { rain: 0, rainX: 309, gift: 0, ball: false, hold: 0, clock: 0, won: false, gone: false, say: 0, wait: 0, last: 0, taunt: this.vt ? this.vt.taunt : 0 /* 1007029c outlasts a life */, talk: 0, path: null };
    v.path = this.route(0x100696e8); v.lord = this.boss.foe = this.fire('lord', 309 + 64, 544, z, { type: 0, dir, hp: 200, guard: 0, frame: 0x86 }); v.glow = this.fire('still', 0, 0, z, { type: 0, ...GLOW }); this.act(v.lord, 'idle', 0);
    this.fire('aura', 309 + 64, 544, z, { frame: 0x9c }); for (let i = 0; i < 30; i++) this.soul(this.fire('ghost', 0, 0, z, GLOW), true); this.sfx(0x2c0); [this.cam.x, this.cam.y] = this.camAt; this.follow(); // Level_Reset 1001f320
  },
  still() {},
  fire(run, x, y, z, o) { const e = { x, y, z, run, ai: 'still', bank: HADES, a: 0, frame: 0, left: 0, size: 1, type: 0x2000, temp: true, ...o }; this.ents.push(e); return e; }, // everything here is moved by vortexTick, not by Play.world. Type 0 = actor, 0x2000 = effect
  reel(e, ticks, last, first) { if (--e.left > 0) return false; e.left = ticks; if (++e.frame <= last) return false; e.frame = first; return true; },
  view() { const v = older.view.call(this); if (this.vt) v.z += this.zoom; return v; },
  update(k) { if (this.vt && this.vt.won && this.stat.health < 11) this.stat.health = 10; older.update.call(this, k); }, // 10015780: beaten Hades cannot kill him any more; before the test for death
  world() { if (this.vt) this.vortexTick(); older.world.call(this); },
  draw() { const all = this.ents, v = this.vt; if (v) this.ents = all.filter(e => e !== v.lord && e !== v.glow).concat(v.lord, v.glow); const px = older.draw.call(this); this.ents = all; return px; }, // Hades lies over the actors made after him, his glow over him (10005370)
  vortexTick() { // 10044240, then the handlers
    const v = this.vt, p = this.p, s = this.stat, dead = p.state === 'dead' || s.health <= 0; if (v.won && s.health < 11) s.health = 10; // 10015780: he cannot die any more
    this.vortexTalk(dead && !v.won); this.vortexZoom(); v.clock--; if (!rand(150)) this.sfx(0x2cc + rand(4)); if (v.won && v.clock < 1) this.reached = true;
    for (const e of this.ents) if (e.run && !e.type && !e.gone) this[e.run](e, dead && !v.won);
    for (const e of this.ents) if (e.run && e.type && !e.gone) this[e.run](e); // 10020300: level, actors, effects; what is made in this tick already moves
  },
  vortexTalk(dead) {
    const v = this.vt; if (v.talk > 0) { v.talk--; return; } if (v.say === 0) { v.say = 1; return; } if (v.say > 1) return;
    if (dead) { this.lordSay(rand(2) ? 0x74 : 0x6f); v.say++; } else if (v.won) { this.lordSay(rand(2) ? 0x6d : 0x42); v.say++; }
    else if (--v.wait < 1) { v.wait = 120 + rand(240); let n = rand(4); if (n === v.last && --n < 0) n = 3; v.last = n; this.lordSay([0x41, 0x6c, 0x40, 0x6e][n]); }
  },
  lordSay(id) { if (this.vt.talk > 0) return; const f = 'Q:\\PC_' + (id + 1000) + '.ESF'; if (!this.ar.has(f)) return; const u = this.ar.get(f), d = new DataView(u.buffer, u.byteOffset); this.speech = id + 1000; this.vt.talk = Math.ceil(d.getUint32(4, true) / 2 / d.getUint16(8, true) / 0.033) + (id > 0x6b ? 13 : 0); }, // one speech at a time, 00401dd0; audio.js holds as long
  vortexZoom() { // the camera steps back while Hades is outside the picture (10044240, 10026730, 1002fb70)
    const L = this.vt.lord, hx = this.p.x >> 16, hy = this.p.y >> 16, cx = this.cam.x - 0x60, cy = this.cam.y - 0x3c, dx = Math.floor(L.x) - hx, dy = Math.floor(L.y) - hy;
    const room = Math.min(cx - hx + 0x140, hx - cx, hy - cy, cy - hy + 0xf0), need = Math.max(...[[-22, -80], [22, -80], [22, 0], [-22, 0]].map(([a, b]) => far((dx + a) * F, (dy + b) * F) >> 16));
    let z = room < need ? Math.max(-256, (room - need) * 2) : 0; if (cx + z < 0x40) z = 0x40 - cx; if (cx - z > 0x400) z = cx - 0x400;
    const d = this.zoomTo - z; if (Math.abs(d) > 16) this.zoomTo -= d >> 3; else if (d > 0) this.zoomTo -= (d >> 1) + (d & 1); else if (d < 0) this.zoomTo += (d & 1) - (d >> 1);
  },
  deepen() { if (!this.vt) return 0; const g = (this.zoomTo - this.zoom) * 2; let n = 0; while (n < 20 && this.t.u16(0x1005e0a8 + n * 2) < Math.abs(g)) n++; this.zoom += g < 1 ? -n : n; return n; }, // step in depth of 1002fb70, called by follow

  // ---- Hades: 100447c0 ----
  act(e, name, next) { e.at = ACT[name][e.dir]; e.next = next; e.st = 1; e.left = 0; },
  lord(e, dead) {
    const v = this.vt, p = this.p, dx = Math.floor(e.x - p.x / F), dy = Math.floor(e.y - p.y / F), side = dx >= 0 ? 1 : 0; let lit = false;
    for (let n = 0; n < 200; n++) {
      if (e.st === 2) { e.st = 0; e.dir ^= 1; }
      else if (e.st === 0) {
        if (e.dir !== side) this.act(e, 'turn', 2);
        else if (dx * dx + dy * dy < 0x24001 && !v.won) { const cast = rand(2) && !v.ball; this.act(e, cast ? 'cast' : 'idle', 0); if (cast) v.hold = -1; }
        else this.act(e, rand(2) ? 'laugh' : 'idle', 0);
      } else {
        if (--e.left > 0) break; const c = this.s32(e.at); e.at += 4;
        if (c === 0) e.st = e.next; else if (c === -1) { this.sfx(this.s32(e.at), e); e.at += 4; } else if (c === -2) { lit = true; v.glow.frame = this.s32(e.at); e.at += 4; }
        else if (c === -3) { this.cast(e); v.hold = 1; } else if (c === -4) e.at += 4; // -4 changes the PlayStation palette; DrawOTag of the PC version takes nothing but the fog level from it (0040d420)
        else { e.frame = c; e.left = this.s32(e.at); e.at += 4; e.lit = lit; break; }
      }
    }
    if (v.hold >= 0) { let at = this.along(v.path); while (!at) { v.path = this.route(0x100696e8); v.gone = v.won; at = this.along(v.path); } if (!v.gone) { const [x, y, z] = at.map(Math.floor); e.y = y; e.x = edge(x, y); if (v.won) e.z = z; } }
    Object.assign(v.glow, { x: e.x, y: e.y, z: e.z }); if (!e.lit) v.glow.frame = 0;
    if (--v.rain < 1) { v.rain = 15 + rand(90); this.rainDrop(); v.rainX = p.x >> 16; }
    if (--v.gift < 1) { v.gift = 240 + rand(240); const left = !rand(2); this.item(left ? 0x4a6 : 0x56, 0x60, p.z, 11 + rand(4) | (left ? 0x40 : 0x20)); }
    if (e.guard) e.guard--; if (!e.guard && !dead && !v.won) this.lordHit(e);
    if (v.won) { this.fire('spark1', e.x + rand(64) - 32, e.y + rand(64) - 32, e.z, { frame: 0x2ad, ...GLOW }); if (!(v.clock & 7)) this.fire('aura', e.x, e.y, e.z, { frame: 0x9c, ...GLOW, rise: true }); }
  },
  lordHit(e) {
    const p = this.p, v = this.vt; const q = this.box(e), shot = this.powerHit(q); if (!shot && !overlap(this.body(1), q)) return; const n = shot ? 2 : this.blow(q); if (!shot && !n) this.blowSound(p.spent); // 10019b40, 1001ab50. A blow counts once, but goes on throwing him back
    if (n) { e.hp -= n; const d = Math.floor(256 / Math.floor(200 / n)); this.boss.health = e.hp < 1 ? 0 : Math.max(1, this.boss.health - d); }
    this.act(e, 'hurt', 0); v.hold = 0; e.guard = 8; const item = this.nextDrop(); if (item) this.item(e.x, e.y, p.z, item | 0x200 | (e.x > 640 ? 0x40 : 0x20));
    if (e.hp < 1) { e.hp = 1; v.clock = 300; v.won = this.saved = true; v.path = this.spiral(e); }
  },
  // ---- his path: a smooth curve through records (x, y, z, ticks), numbers 2 to 20 (10045010) ----
  route(a) { const P = []; for (let i = 2; i < 22; i++) P[i] = [0, 1, 2, 3].map(k => this.s32(a + i * 16 + k * 4) / (k < 3 ? F : 1)); P[1] = P[2]; P[22] = P[21]; return { P, i: 2, left: 0 }; },
  along(q) {
    if (q.left) { q.left--; for (const v of q.v) for (let n = 0; n < 3; n++) v[n] += v[n + 1]; } // steps of differences, whose lost bits add up as in the original
    else {
      if (q.i > 20) return null; const i = q.i++, h = Math.floor(0x40000000 / ((q.left = q.P[i][3]) + 1)), h2 = mul(h, h, 30), h3 = mul(h2, h, 30);
      q.v = [0, 1, 2].map(j => { const [a, b, c, d] = [-1, 0, 1, 2].map(n => q.P[i + n][j] * F), m = (v, k) => mul(v, k * F, 16), A = m(b, 1.5) + m(d, 0.5) + m(c, -1.5) + m(a, -0.5), B = m(d, -0.5) + m(b, -2.5) + m(c, 2) + a, d3 = mul(m(A, 6), h3, 30); return [b, mul(m(c, 0.5) + m(a, -0.5), h, 30) + mul(B, h2, 30) + mul(A, h3, 30), mul(m(B, 2), h2, 30) + d3, d3]; });
    }
    return q.v.map(v => v[0] / F);
  },
  spiral(e) { // 10045780: beaten, he is whirled round Hercules and upwards
    const x0 = this.p.x >> 16, y0 = this.p.y >> 16, z = this.p.z, dx = Math.floor(e.x), dy = Math.floor(e.y), P = [, , [dx, dy, e.z, Math.max(2, far(dx - x0, dy - y0) >> 4)], [x0, y0, z, 16]]; let x = x0, y = y0, w = 128, s = 1, up = -16;
    for (let i = 4; i < 21; i++) { P[i] = [edge(x, y), y, z, 16]; x = s * w + x0; y += up; w += 32; s = -s; up -= 8; } P[21] = [512, 128, 0, 16]; P[1] = P[2]; P[22] = P[21]; return { P, i: 2, left: 0 }; // the last y is a depth in the original too
  },
  // ---- fires ----
  singe(e, cls) { // 10045bf0: one touch in eight hurts, and then Hades mocks
    if (!overlap(this.body(), this.box(e)) || rand(8) || !this.hurt(cls, e)) return false;
    const v = this.vt; let n = rand(5); if (n === v.taunt && --n < 0) n = 4; v.taunt = n; if (n < 4) this.lordSay([0x70, 0x71, 0x73, 0x75][n]); else this.sfx(0x4acb, v.lord); return true;
  },
  rainDrop() { // falls where Hercules stood at the drop before, but always on solid ground
    const x = this.vt.rainX, R = [0, 1, 2, 3, 4, 5].map(i => [this.s32(0x10069358 + i * 4), this.s32(0x10069370 + i * 4)]); let best = R[0], d = 1e9;
    for (const r of R) { const m = Math.min(Math.abs(x - r[0]), Math.abs(x - r[1])); if (m < d) { d = m; best = r; } } this.fire('ember', clamp(x, ...best), 64, this.p.z, { type: 0, frame: 0x188, vy: 0, ...GLOW });
  },
  ember(e) { // actor 41
    let end = this.vt.won; if (!e.heard && e.left && this.inPicture(e)) { e.heard = true; this.sounds.push([0xcac1, e, this.vt.lord]); } // heard once its picture is on the screen
    this.reel(e, 1, 0x18f, 0x188);
    if (!e.landed) { const f = this.floor(e.x, e.y, e.z).down; if (f === null || e.vy < f) { e.y += e.vy; e.vy = Math.min(8, e.vy + 1); } else { e.y += f; const q = this.fire('flame', e.x, e.y, e.z, { frame: 0x183, ...GLOW, loops: 3 }); const n = rand(4); if (n < 3) this.sounds.push([0x4ac2 + n, q, this.vt.lord]); e.landed = true; } }
    else { e.size -= 24 / 256; if (e.size < 25 / 256) end = true; }
    this.singe(e, 0x12); if (end) e.gone = true;
  },
  flame(e) { // effect 42: flares up, burns three rounds, dies down
    let end = this.vt.won; if (--e.left < 1) { e.left = 3; const f = ++e.frame; if (!e.st) { if (f > 0x187) { e.frame = 0x174; e.st = 1; } } else if (e.st === 1) { if (f > 0x17d) { if (--e.loops) e.frame = 0x174; else e.st = 2; } } else if (f > 0x182) end = true; }
    this.singe(e, 0x11); if (end) e.gone = true;
  },
  cast(e) { this.vt.ball = true; const q = this.fire('ball', e.x + (e.dir ? -120 : 120), e.y - 16, e.z, { type: 0, frame: 0x1d0, way: e.dir ? 512 : 0, turn1: 1, speed: 16, life: 240, back: e.dir, ang: 0, ...GLOW }); this.sounds.push([0x4ac9, q, e]); }, // 100075e3: the sound starts at Hades and moves over to the ball
  ball(e) { // actor 42: steers towards Hercules, a little sharper every tick
    const v = this.vt, p = this.p; let end = v.won; if (v.clock & 1) this.fire('trail', e.x, e.y, e.z, { frame: 0x1c8, ...GLOW }); this.reel(e, 2, 0x1d3, 0x1d0);
    const away = this.aim(Math.floor(e.x - p.x / F), Math.floor(e.y - p.y / F)), d = ((e.way - away + 512) & 1023) - 512; e.way += clamp(d, -e.turn1, e.turn1); if (e.turn1 < 32) e.turn1++;
    e.x += this.sin(e.way + 256) * e.speed; e.y += this.sin(e.way) * e.speed; if (!(v.clock & 1) && e.speed > 10) e.speed--; e.ang += e.back ? -128 : 128;
    if (this.floor(e.x | 0, (e.y | 0) - 40, e.z).down === null || this.flagsAt(e.x, e.y, e.z) & 1) end = true; if (--e.life === 0) end = true; if (this.singe(e, 3)) end = true;
    if (end) { if (e.life) this.sfx(0xc2ca, e); e.gone = true; v.ball = false; }
  },
  aim(x, y) { const a = Math.abs(x), b = Math.abs(y), T = (m, n) => this.t.s16(0x10068d78 + ((m * 512 / n) | 0) * 2); let v = a === b ? a && 128 : b < a ? T(b, a) : 256 - T(a, b); if (x < 0) v = 512 - v; return y < 0 ? 1024 - v : v; }, // 10046110
  trail(e) { if (this.reel(e, 2, 0x1cf, 0x1cf) || this.vt.won) e.gone = true; }, // effect 44
  aura(e) { const L = this.vt.lord; this.reel(e, 3, 0xb1, 0x9c); if (!e.rise) { e.x = L.x; e.y = L.y; e.z = L.z; } else { e.y--; e.size -= 6 / 256; if (e.size < 9 / 256) e.gone = true; } }, // effect 41
  spark1(e) { this.reel(e, 3, 0x2b9, 0x2ad); e.y += 2; e.size -= 6 / 256; if (e.size < 9 / 256) e.gone = true; }, // effect 45
  // ---- souls: effect 43. Six moves from 10069388: first frame, end, rounds, moves that may follow ----
  soul(e, first) { Object.assign(e, { frame: 0x1c7, left: 0, move: 0, rounds: 1, x: 64 + rand(0x4c0), y: 208 + rand(0x2b0), z: this.p.z + (rand(2) ? -24 - rand(128) : 24 + rand(256)), flip: !!rand(2), pace: 2 + rand(8), down: false }); e.glow = first ? rand(0x60) & 0xfe : 0; },
  ghost(e) {
    if (!e.down) { if (++e.glow === 0x60) e.down = true; } else if (--e.glow === 0) { if (this.vt.won) { e.gone = true; return; } this.soul(e); }
    const g = (m, k) => this.s32(0x10069388 + m * 16 + k * 4);
    if (--e.left < 1) { e.left = 3; if (++e.frame >= g(e.move, 1)) { const old = e.move; if (--e.rounds === 0) { let n = rand(6); while (!(g(old, 3) >> n & 1)) n = (n + 5) % 6; e.move = n; e.rounds = g(n, 2) || 2 + rand(16); if (old === 0) e.flip = !e.flip; if (old === 5) this.soul(e); } e.frame = g(e.move, 0); } }
    if (e.move === 1) e.x += e.flip ? -e.pace : e.pace; else if (e.move > 3) e.y -= e.pace;
  },
};
for (const k in more) if (Play.prototype[k] && !older[k]) throw new Error('Name used twice: ' + k);
Object.assign(Play.prototype, more);
if (node) module.exports = { Play, overlap };
})(this);
