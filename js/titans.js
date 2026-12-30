// Titans (level 9), added to Play: Hercules flies on Pegasus while the picture scrolls. Numbers and state logic are those of ENG1.DLL.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Play, overlap } = node ? (require('./arena.js'), require('./play.js')) : root.HercPlay, F = 65536, LEVEL = 9;
const rand = n => Math.floor(Math.random() * n), r256 = n => rand(n) / 256, ADD = 1; // ADD: additive blend table
const ITEM = [0x19, 0x19, 0x18, 0x13, 0x12, 0x1a, 0x1b, 0x1c, 0x1d, 0x1d, 2, 0x15, 0x16, 0x17, 0x14], POWER = { 0x15: 1, 0x16: 2, 0x17: 3, 0x14: 4 }; // items by drop number (10052b90); weapon that a power item feeds
const HERO = { x: 0, list: 0x10063530, bank: 48 }, BODY = { fly: 0x10063318, hurt: 0x10063350, die: 0x100634b0, fall: 0x100634e0 }, WING = { fly: 0x10063338, hurt: 0x10063378, die: 0x100634d8 };
const ROW = [[288, 6, 10], [224, 2, 12], [64, -8, 9], [192, 0, 12], [160, -2, 12], [128, -4, 11], [256, 4, 11], [96, -6, 10]]; // rocks of a shower: x, speeds (10038b30)
const DOLLY = { 70: 128, 71: 64, 72: 32, 73: -32, 74: -64, 75: -128 }, CLOUD = { 64: [0x10064510, 28, 23, 320], 66: [0x100646e0, 14, 15, 320], 67: [0x100647d0, 8, 8, 320] }; // list, rows, turn per tick, gone this far behind
const POOL = { a: [4, 60], o: [5, 40], e: [10, 40] }; // places for actors, objects and effects (10068d78, 100280f0). Actors 2 and 3 are the rain and the scrolling point, objects 0 to 4 belong to Hercules, effects 2 to 9 are the letters of his name (10012960)
const WAVE = { 1: 99, 2: 98, 3: 100, 4: 101, 5: 102, 6: 103 };

const screen = (e, x, y, order, o) => Object.assign(e, { sx: x, sy: y, order }, o); // drawn at a place on the screen, not in the world
const fall = (e, g) => { e.vy += g; e.x += e.vx; e.y += e.vy; e.z += e.vz; }, fall2 = e => { e.vy += 0.5; e.x += e.vx * 2; e.y += e.vy * 2; e.z += e.vz * 2; };
const spin = (e, x, y, z) => { e.ax += x; e.ay += y; e.az += z; };

// what a new actor of each type starts with
const INIT = {
  40(e) { this.titanStart(e, 130, 1); }, 41(e) { this.titanStart(e, 128, 1); },
  42(e) { // 10038f50
    if (this.titanStart(e, 130, 3)) for (const [x, y, size] of [[80, 300, 1.75], [246, 300, 1.75], [168, 290, 1.5]]) this.actor(49, 0, 0, 0, { sx: x, sy: y, size }); this.sfx(0x246); e.mix = ADD;
  },
  43(e) { this.titanStart(e, 80, 1); e.mix = 0; e.size = 1.125; this.sfx(0x256); this.tt.rain.on = true; }, // 10039f20
  44: god, 45: god, 46: god, 47: god, 48: god, 69: god,
  49(e) { screen(e, e.sx, e.sy, 0x4b3, { n: 120, st: 0x36, mix: ADD }); },
  50(e) { this.setAnim(e, 0); e.vy = (rand(0x400) - 0x1400) / 256; e.up = true; e.vx = (0x200 - rand(0x400)) / 256; e.size = 1 + r256(0x80); e.mix = ADD; const n = rand(0x80) >> 4; if (n < 3) this.sfx(0x6a49 + n); }, // 10039460
  51(e) { screen(e, e.sx, e.sy, 0x4b7, { size: 0.125, mix: 3 }); e.vy = (rand(0x300) - 0x600) / 256; e.vx = (0x400 - rand(0x800)) / 256; }, // 100396e0
  52(e) { screen(e, e.sx, e.sy, 0, { size: 1.5, turn: 0x180, n: 0x60, mix: ADD }); }, // 10039870
  53(e) { screen(e, 300, 170, 0, { n: 0 }); this.sfx(0x6a4e); },
  57(e) { screen(e, e.sx, e.sy, 0x4b7, { n: 5, size: 0.875, vx: (160 - e.sx) / 5, vy: 46 }); }, // 10036d10
  58(e) { e.y0 = e.y; },
  59(e) { this.fireballs(e, false); }, 60(e) { e.x -= 624; this.fireballs(e, true); },
  61(e) { e.size = 2; e.mix = ADD; },
  62(e) { // 1003a610: six rocks in a ring, and a cloud
    e.ay = 0; for (let i = 0; i < 6; i++) this.play1(this.actor(63, e.x, e.y + this.t.s16(0x100644f8 + i * 4), e.z, { of: e, angle: i * 1024 / 6 | 0 }), this.t.s16(0x100644fa + i * 4)); this.actor(64, e.x, e.y, e.z);
  },
  63() {}, 55() {}, 68() {}, 97(e) { const T = this.tt; e.n = 0; e.at = this.t.u32(0x10064d28 + T.wave++ * 4); },
  64: cloud, 66: cloud, 67: cloud,
  65(e) { e.y0 = e.y; e.vx = this.tt.speed + (0x400 - rand(0x800)) / 256; e.vy = -21; this.play1(e, rand(6)); }, // 1003a7a0
  70: dolly, 71: dolly, 72: dolly, 73: dolly, 74: dolly, 75: dolly,
  81(e) { if (e.x - this.tt.x < 192) e.gone = true; },
  82: stone, 83: stone,
  86(e) { screen(e, e.sx, e.sy, 4, { size: 1.75, vx: -40, mix: ADD }); }, // 10039c20
  87(e) { Object.assign(e, { size: 2, ax: 0x3c0, ay: 0x300, az: rand(0x400), vx: -12 }); }, 91(e) { Object.assign(e, { size: 2, ax: rand(0x400), ay: rand(0x400), vx: 12 }); },
  92(e) { e.z += 8; this.play1(e, 0); e.wait = 0; e.homing = true; e.gx = e.gy = e.gz = 0; }, // 1003b190
  93(e) { e.z = this.p.z + 8; if (e.x < this.tt.x) { e.gone = true; return; } e.hp = 4; e.gx = e.gy = e.gz = 0; e.wait = 0; this.play1(e, 0); e.st = 0x37; }, // 1003bc20
  98(e) { e.x = this.tt.x + 350; e.y = this.middle(e.x); this.wing(e, 8, i => ({ x: e.x, y: e.y, st: 0x4f, n: i * 128 })); }, // 1003b7f0
  99(e) { // 1003b530
    const k = this.tt.turn++ & 3, y = e.y + [-100, 100, 0, 0][k]; this.wing(e, 6, i => ({ x: e.x + 300 + i * 64, y, st: k === 2 ? 0x10 : 2, prog: k === 3 ? 0x10064db0 : 0x10064d80, wait: 1 + i * 4 }));
  },
  100(e) { const k = this.tt.turn++ & 1, y = (this.p.y >> 16) + (k ? 100 : -100); this.column(e, y, 0, k ? 0x10064ea8 : 0x10064e08); },
  101(e) { this.column(e, this.middle(e.x + 300) - 96, 512, 0x10064f48); },
  102(e) { this.column(e, (this.p.y >> 16) - 100, 0, 0x10065008); }, 103(e) { INIT[102].call(this, e); },
  104(e) { const a = rand(0x400); Object.assign(e, { size: (0x40 + rand(0x180)) / 256, vx: this.tt.speed - r256(0x800), vy: -5 - r256(0x100), vz: 0.5 - r256(0x400) }); e.ax = e.ay = e.az = a; }, // 10038740 (the last rand is written to all three turns)
};
function god(e) { e.z += 12; if (e.type === 48 || e.type === 69) e.flip = e.dir = true; e.st = 0x35; this.setAnim(e, 0); } // 1003abd0
function cloud(e) { e.cloud = CLOUD[e.type]; e.ay = 0; }
function dolly(e) { if (e.x < this.tt.x) e.gone = true; else this.tt.dolly += DOLLY[e.type]; } // 1003b050: the view moves back or closer
function stone(e) { e.y = this.tt.y - 512 + r256(0xc00); Object.assign(e, { size: 2, ax: 0x280, ay: 0x20, sz: rand(0x20) }); } // 10038950

// one tick of each type
const ACT = {
  40(e) { // Rock: 10038100
    const T = this.tt; if (T.quake) { T.sway = this.s32(0x100638f8 + ++T.quake * 4) / F; if (!T.sway) T.quake = 0; }
    if (e.st === 0x37) { e.n += 4; if (e.n >= 255) this.titanNext(e); }
    else if (e.st === 0x39) { this.pairStep(e); if (++e.n > 200) return this.titanGone(e); }
    else if (e.st === 0xd) { if (this.pairStep(e)) { e.st = 0xe; this.play1(e, 4); } }
    else if (this.pairStep(e)) this.titanNext(e); else if (e.st === 0xe && e.i === 8 && e.left === 1) this.actor(57, 0, 0, e.z, { sx: e.sx + 16, sy: e.sy - 96 });
    e.sx = 400 + (T.titan - this.cam.x) / 6;
  },
  41(e) { // Ice: 10038610
    const end = this.pairStep(e); if (e.st === 0x37) { e.n += 4; if (e.n >= 255) this.titanNext(e); } else if (e.st === 0x39) { if (++e.n > 200) return this.titanGone(e); } else if (end) this.titanNext(e); e.sx = 400 + (this.tt.titan - this.cam.x) / 6;
  },
  42(e) { // Lava: 10039090. Its plain moves run on into the case of the throw, so they are stepped twice
    const T = this.tt;
    if (e.st === 0x37) {
      this.pairStep(e); e.n += 2; if (e.n >= 255) { e.n = 255; this.titanNext(e); } else if (!(e.n & 7) && e.n < 0x90) { this.actor(86, 0, 0, T.z, { sx: 320, sy: 300 - e.n }); this.sfx(0x6a4c + rand(2)); }
    } else if (e.st === 0x39) this.single(e); // 10039090 steps the pairs as single frames here
    else { if (e.st !== 0x31 && this.pairStep(e)) this.titanNext(e); if (this.pairStep(e)) this.titanNext(e); else if (e.i === 13) for (const y of [46, 50, 52, 54]) this.actor(51, 0, 0, 0, { sx: e.sx, sy: e.sy - y }); }
    e.sx = 400 + (T.titan - this.cam.x) / 6; if (e.sx < -40) this.titanGone(e);
  },
  43(e) { // Tornado: 1003a040. Its states 0x2b and 0x2c (grow, shrink) are never entered
    const T = this.tt;
    if (e.st === 0x37) { this.pairStep(e); e.n += 4; if (e.n >= 255) { e.n = 255; this.titanNext(e); } else if (!(e.n & 31)) this.play1(this.actor(87, T.x + 300, T.y + rand(50) + 30 - e.n, T.z), (e.n >> 5) & 3); }
    else if (e.st === 0x39) { this.pairStep(e); if (++e.n > 200) return this.titanGone(e); if (!(e.n & 15) && e.n < 160) this.play1(this.actor(91, T.x - 150, T.y + rand(30) - 300 + e.n * 2, T.z), (e.n >> 4) & 1); }
    else { const n = T.whirl = (T.whirl | 0) + 1; e.sy += this.sin(n * 16) * 1.5; e.size = Math.floor(0x120 + this.sin(n * 8) * 32) / 256; if (this.pairStep(e)) this.titanNext(e); } // 10039ff0
    e.sx = 400 + (T.titan - this.cam.x) / 12; if (e.sx < -40) { T.rain.on = false; if (this.sounds) this.sounds.push(-0x256); this.titanGone(e); }
  },
  44: godStep, 45: godStep, 46: godStep, 47: godStep, 48: godStep,
  69(e) { // Zeus ends the level: 1003adc0
    const T = this.tt; if (e.x - T.x < 200) T.speed = Math.max(0, T.speed - 0x1999 / F); this.pairStep(e);
    if (e.st === 0x2d) { if (--e.n === 16) this.fade = 2; /* the sound goes twice as fast */ if (e.n < 1) this.stat.over = 'Level complete'; } else if (this.touch9(e)) { this.sfx(0x627b, e); e.st = 0x2d; e.n = 0x78; this.play1(e, 1); }
  },
  49(e) { this.single(e); if (e.st === 0x36) { e.sy -= 0.5; if (!--e.n) { e.st = 1; e.n = 480; } } else if (e.st === 1) { if (e.n-- < 0) e.st = 0x1c; } else { if (++e.sy > 300) e.gone = true; if (this.sounds) this.sounds.push(-0x246); } }, // 100393b0
  50(e) { // 10039530
    e.vy += 0.5; if (e.up && e.vy > 0) { e.up = false; this.setAnim(e, 1); } e.y += e.vy; e.x += e.vx; e.z = Math.max(this.p.z, e.z - 2); this.pairStep(e);
    if (this.touch9(e, 3) || this.away(e, 200, 200)) e.gone = true;
  },
  51(e) { e.size += 12 / 256; e.vy += 0x9000 / F; e.sy += e.vy; e.sx += e.vx; this.single(e); if (e.sy > 220 || e.sx > 360 || e.sx < -40) e.gone = true; }, // 10039750
  52(e) { // 100398b0: an arm of 90 px; its tip burns within 50 px
    e.turn -= 8; e.sx -= 2; const [hx, hy] = this.tt.scr; e.order = this.tt.depth; this.single(e);
    const x = Math.floor(e.sx) + Math.floor(this.sin(e.turn) * 90) - hx, y = Math.floor(e.sy) + Math.floor(-this.sin(e.turn + 256) * 90) - hy; if (x * x + y * y < 2500) this.wound(2); if (e.n-- < 0) e.gone = true;
  },
  53(e) { if (++e.n > 800) { e.gone = true; return; } e.sx -= 2; if (e.n < 100 && !(e.n & 7)) this.actor(52, 0, 0, 0, { sx: e.sx + 48, sy: e.sy }); }, // 100399f0
  55(e) { const p = this.p; if (!(this.tick & 31)) this.actor(50, p.x / F + 64, p.y / F + 128, p.z + 128); if (p.x / F - e.x > 256) e.gone = true; }, // 10039a70
  57(e) { e.size += 0x37 / 256; e.sx += e.vx; e.sy += e.vy; this.single(e); if (--e.n < 0) { this.shatter(); this.settle9(); e.gone = true; } }, // 10036d70
  58(e) { fall2(e); if (e.y > e.y0) e.gone = true; }, // 10036e10
  59() {}, 60() {},
  61(e) { this.graze(e); e.x -= 2; this.single(e); if (this.tt.x - e.x > 300) e.gone = true; }, // 10039b00
  62(e) { if (this.tt.x - e.x > 320) e.gone = true; else e.ay += 23; }, // 1003a700
  63(e) { if (e.of.gone) { e.gone = true; return; } const a = e.angle + e.of.ay; e.x = e.of.x + this.sin(a) * 256; e.z = this.p.z + 128 - this.sin(a + 256) * 256; e.ay += 34; }, // 1003a550. It would hurt in state 2, but nothing ever puts a rock of the ring into that state
  64: cloudStep, 66: cloudStep, 67: cloudStep,
  65(e) { fall(e, 0xb000 / F); e.z -= 10; spin(e, 12, 2, 1); this.stoneHit(e); if (e.y > e.y0) e.gone = true; }, // 1003a810
  68(e) { const T = this.tt; if (!(this.tick & 13) && rand(0x8000) < 0x3000) this.actor(65, e.x + r256(0x6000), T.y + 150, T.z + 512); if (T.x - e.x > 160) e.gone = true; }, // 1003a980
  70: dollyStep, 71: dollyStep, 72: dollyStep, 73: dollyStep, 74: dollyStep, 75: dollyStep,
  81(e) { // 10038b30
    const i = Math.trunc(Math.floor(e.x - this.tt.x) / 64) + 3; if (!(this.tick & 15) && i >= 0 && i < 8) { const [dx, vx, vy] = ROW[i]; this.actor(this.tick & 16 ? 82 : 83, e.x + dx, e.y, e.z, { vx, vy }); } if (this.p.x / F - e.x > 304) e.gone = true;
  },
  82: stoneStep, 83: stoneStep,
  86(e) { // 10039c50 with the test on the screen, 1003c510
    const [hx, hy] = this.tt.scr, p = this.p; this.me = this.box({ bank: 48, frame: p.frame, x: hx, y: hy, z: 0 }); if (overlap(this.me, this.box9({ ...e, x: e.sx, y: e.sy, z: 0 }))) this.wound(2); // his box is left at his place on the screen, so nothing after the wave touches him in this tick
    e.sx += e.vx; this.single(e); if (e.sx < -50) e.gone = true;
  },
  87(e) { this.stoneHit(e); fall(e, 0.75); spin(e, -12, 0, 20); if (this.tt.x - e.x > 300) e.gone = true; }, 91(e) { this.stoneHit(e); fall(e, 0.75); spin(e, 12, 0, 20); if (e.x - this.tt.x > 300) e.gone = true; }, // 1003aa70, 1003ab50
  92(e) { // harpy: 1003b310
    const T = this.tt; if (!(this.tick & 15) && rand(0x8000) < 600) this.sfx(0x25b + rand(2), e);
    if (e.st === 0x23) { e.vy += 0.5; e.y += e.vy; if (this.pairStep(e)) { e.gone = true; return; } }
    else if (e.st === 0x40) { e.x += T.speed; if (--e.n < 0) e.st = 2; }
    else {
      if (e.st === 0x10) this.level1(e); else if (e.st === 0x4f) { e.n += 8; e.x = e.of.x + this.sin(e.n + 256) * 128; e.y = e.of.y - this.sin(e.n) * 128; }
      if (this.pairStep(e) && e.st === 9) { this.play1(e, 0); e.st = 2; } this.program(e); this.glide9(e); this.harpyHit(e);
    }
    if (T.x - e.x > 400) { e.gone = true; if (e.st !== 0x23) e.of.left--; }
  },
  93(e) { // spy: 1003bde0. The scrolling stops for the fight and starts again when the spy is beaten
    const T = this.tt;
    if (e.st === 0x37) { e.x = T.x + 272; this.pairStep(e); T.speed -= 0x888 / F; if (T.speed < 2) { e.st = 0x15; this.sfx(0x25f); } }
    else if (e.st === 0x15) { e.x = T.x + 272; this.pairStep(e); T.speed -= 0x888 / F; if (T.speed < 0) { T.speed = 0; this.play1(e, 0); e.st = 0x50; } }
    else if (e.st === 0x50) { e.x -= 2; this.level1(e); if (e.x - T.x < 144) { e.st = 2; this.play1(e, 0); e.prog = 0x100651f8; e.wait = 1; } else this.pairStep(e); }
    else if (e.st === 0x24) { if (this.pairStep(e)) { e.prog = 0x100652e8; e.wait = 1; e.st = 2; this.play1(e, 0); } }
    else if (e.st === 0x23) { if (T.speed < 4) T.speed += 0x1111 / F; e.vy += 0.5; e.y += e.vy; this.pairStep(e); if (e.y - T.y > 300) { T.speed = 4; e.gone = true; } }
    else { if (e.st === 2) this.level1(e); this.pairStep(e); this.spyHit(e); this.program(e); this.glide9(e); }
  },
  97(e) { // 1003ba00: list of (wave, ticks) pairs
    if (--e.n >= 0) return; const T = this.tt, k = this.s32(e.at); if (!k) { e.gone = e.done = true; return; } this.actor(WAVE[k], T.x + (k === 1 ? 0 : 300), T.y, this.p.z); e.n = this.s32(e.at + 4); e.at += 8;
  },
  98: lead, 99: lead, 100: lead, 101: lead, 102: lead, 103: lead,
  104(e) { fall2(e); spin(e, 6, 10, 14); if (e.y - this.tt.y > 100) e.gone = true; }, // 100387f0
};
function godStep(e) { // 1003ac80: touched, the god rises and leaves items
  const end = this.pairStep(e); if (e.st === 0x35) { if (this.touch9(e)) { this.sfx(0x627b, e); e.st = 0x2d; this.play1(e, 1); } } else if (e.st === 0x2d) { if (end) { e.st = 2; this.play1(e, 2); } }
  else { e.x += 6; e.y -= 6; if (end) this.maybeDrop(e); if (!(this.tick & 9)) this.maybeDrop(e); if (this.p.y / F - e.y > 400) e.gone = e.done = true; }
  if (this.away(e, 512, 512)) e.gone = e.done = true;
}
function cloudStep(e) { e.ay -= e.cloud[2]; if (this.tt.x - e.x > e.cloud[3]) e.gone = true; }
function dollyStep(e) { if (e.x < this.tt.x) e.gone = true; } // 1003b170
function stoneStep(e) { // 100389c0
  const y = this.p.y / F; if (!e.told && y - e.y < 32) { e.told = true; this.sfx(0x243 + rand(3), e); } e.az += e.sz; e.x += e.vx; e.y += e.vy; this.single(e);
  if (this.struck9(e)) { this.burst9(e); this.maybeDrop(e); this.sfx(0x243, { x: e.x, y: e.y, z: e.z }); /* it is gone already, so the sound is not tied to it */ } else if (this.touch9(e, 2)) this.burst9(e); else if (e.y - y > 512) e.gone = true;
}
function lead(e) { e.x += this.tt.speed / 2; if (e.left < 1) e.gone = true; } // 1003b980

const more = {
  titansStart() { // 100374c0, 1003c170, 1003aef0; also after every lost life
    const p = this.p, a = this.t.u32(0x1005a690 + LEVEL * 0x18 + 12) + this.checkpoint * 24, x = this.t.u16(a), y = this.t.u16(a + 2), z = this.t.byte(a + 4) * 128, first = !this.spots;
    this.tick = -1; this.empty9(); this.stat.ammo = [0, 0, 0, 0, 0]; if (first) { this.stat.total = 0; this.vase = 1; this.given = 0; this.spots = this.map.areas[0].place.map(q => { const e = this.d(0x40) + q.kind * 10, type = this.t.u16(e + 8); if (type === 0x2018) this.stat.total++; return { x: q.x + this.t.s16(e), y: q.y + this.t.s16(e + 2), z: q.z + this.t.s16(e + 4), type, flags: this.t.u16(e + 6) }; }); }
    for (const q of this.spots) { q.live = null; if (q.flags & 0x200) q.used = false; }
    Object.assign(p, { x: x * F, y: y * F, z, vx: 0, vy: 0, left: false, state: 'fly', weapon: 0 }); this.cam = { x, y, z: 0 }; this.shake = 0;
    const old = this.tt || {}; this.stat.shown = 0; // the bar fills again (10011fc0); the two counters run on
    this.tt = { x, y, z, speed: 4, dolly: 0, wave: this.s32(0x10065580 + this.checkpoint * 4), turn: old.turn | 0, whirl: old.whirl | 0, titan: 0, quake: 0, sway: 0, safe: 0, calm: 5, depth: 0, aims: [], shots: [], bolt: null, left: 125, leftGoal: 125, leftUp: 0, wait: 100, right: 185, rightGoal: 185, rightUp: 0, gauge: 0, scr: [0, 0], rain: old.rain ? Object.assign(old.rain, { on: false }) : { on: false, count: 10, wind: 0, goal: 0, x, y, drops: Array.from({ length: 224 }, () => [120 - rand(240), 0, 60 - rand(120)]) } };
    this.tt.lives = this.stat.lives; this.hero = { ...HERO }; this.horse = { bank: 48 }; this.wings = { bank: 48 }; this.ride('fly'); this.heroAnim(0); this.word = null; this.near9(-386, 700); this.follow9(); this.near9(-386, 700); // Level_Reset 1001f320 looks around twice, before and after the camera has moved
  },
  // ---- places: a new thing takes the first free place after the last one given out (10026f70, 100275d0, 10027b00); the places are worked through in order, so it moves in the same tick unless its place has had its turn ----
  empty9() { this.pool = { a: [], o: [], e: [] }; this.turn9 = { a: 0, o: 0, e: 0 }; this.ents = []; this.fx = []; },
  seat(e, q = e.thrown || e.ball || e.type >> 12 === 4 ? 'o' : e.type < 0x2000 ? 'a' : 'e') {
    const P = this.pool[q], [lo, hi] = POOL[q], n = hi - lo; for (let i = 0; i < n; i++) { const at = lo + (this.turn9[q] + i) % n, o = P[at]; if (o && !(o.host || o).gone) continue; P[at] = e; this.turn9[q] = at - lo; if (e.thrown) this.seat({ type: 0x2023, host: e }); return; } e.gone = true; // an item brings its shadow, which never shows here but needs a place
  },
  settle9() { const l = this.fx; this.fx = []; for (const e of l) if (!e.gone) this.seat(e); },
  list9() { this.settle9(); this.ents = ['a', 'o', 'e'].flatMap(q => this.pool[q].filter(e => e && !e.gone && !e.host)); },
  // ---- animation ----
  play1(e, n) { this.setAnim(e, n); this.pairStep(e); },
  single(e) { // Anim_Step on a script of single frames behind their common time; true when it starts again
    if (e.i && e.left-- > 0) return false; let end = false; e.i = e.i || 0;
    for (let n = 0; n < 40; n++) { const c = this.t.s16(e.a + ++e.i * 2); if (c >= 0) { e.frame = c; e.left = this.t.s16(e.a); return end; } if (c === -1) { e.i = 0; end = true; } else if (c === -6) { e.gone = true; return true; } else if (c === -40) this.sfx(this.t.s16(e.a + ++e.i * 2)); else if (c === -31) e.i++; }
    return end;
  },
  heroAnim(n) { this.play1(this.hero, n); this.p.frame = this.hero.frame; this.p.bank = 48; },
  ride(name) { for (const [e, S] of [[this.horse, BODY], [this.wings, WING]]) { e.a = S[name]; e.i = 0; if (name !== 'die' || e !== this.horse) this.single(e); } }, // 10037080 leaves the first step of the body to 10037390
  // ---- world ----
  actor(id, x, y, z, o) { const r = this.d(0x18) + id * 16, e = { type: id, x, y, z, a: this.t.u32(r), list: this.t.u32(r + 4), bank: this.t.byte(r + 12), i: 0, left: 0, frame: 0, vx: 0, vy: 0, vz: 0, ax: 0, ay: 0, az: 0, size: 1, n: 0, st: 2, temp: true, ...o }; this.fx.push(e); if (!e.bank && e.list) this.play1(e, 0); INIT[id].call(this, e); return e; }, // its place comes before those of its children
  curve(i, x) { // 10020ea0: ceiling (0) and floor (1) of the flight, lines in MAP_PSX.BIN
    const v = this.map.v, u = k => v.getUint16(k, true), e = this.map.blocks + 4 * (u(12) + u(14) + u(16) + u(18) + i), o = e + v.getInt32(e, true), n = u(o); let q = o + 4; x = Math.max(0, Math.floor(x)); while (q < o + 4 + (n - 2) * 16 && u(q + 16) <= x) q += 16; const x0 = u(q), y0 = u(q + 2); const x1 = u(q + 16); return y0 + (x1 === x0 ? 0 : (y0 - u(q + 18)) * Math.trunc((x - x0) * F / (x0 - x1)) >> 16);
  },
  middle(x) { return Math.trunc((this.curve(0, x) + this.curve(1, x)) / 2); }, // 1003c1e0
  place(x, y, z) { const c = this.cam, q = 320 / Math.max(24, z - c.z); return [160 + (x - c.x) * q, 128 + (y - c.y) * q]; },
  away(e, a, b) { if (this.tt.calm || !e.scr) return false; const [x, y] = e.scr; return y < -b || y > 239 + b || x < -a || x > 319 + a; }, // 1002aa30: by its place in the last picture; never in the first four ticks
  near9(lo, hi, gap) { // 100262a0 (all around the start) and 10026480 (just outside the screen)
    for (const q of this.spots) {
      const d = q.x - this.cam.x + 160; if (q.used || q.live && !q.live.gone || d < lo || d > hi || gap && d > -32 && d < 352) continue; const id = q.type & 0xfff, k = q.type & 0x7000; let e;
      if (!q.type) continue; if (k === 0) { if (!INIT[id]) continue; e = this.actor(id, q.x, q.y, q.z); }
      else if (k === 0x2000) { const r = this.d(0x28) + id * 8, letter = q.flags & 0x3f; e = { ...q, pick: id, bank: 2, a: id === 0xb ? this.t.u32(0x100537e0 + letter * 4) : this.t.u32(r), letter, i: 0, left: 0, frame: 0 }; if (id === 0x12 && this.stat.lives >= 9 || id === 2 && this.stat.max >= 255) { e.pick = 0x13; e.a = 0x10053550; } if (id !== 0xb) e.i = q.x + q.y >> 1 & 7; this.fx.push(e); } // 10012c00
      else { e = { ...q, check: id - 10, bank: 2, a: id - 10 === this.checkpoint ? 0x10053370 : 0x100533c8, i: 0, left: 0, frame: 0 }; this.step(e); this.fx.push(e); } // 10013990
      q.live = e; e.spot = q; this.settle9();
    }
  },
  box9(e) { return e.frame ? this.box({ ...e, x: Math.floor(e.x), y: Math.floor(e.y), z: Math.floor(e.z) }) : null; }, // 1002a880: whole pixels, and nothing before the first picture
  touch9(e, cls) { const hit = overlap(this.me, this.box9(e)); if (hit && cls !== undefined) this.wound(cls); return hit; },
  graze(e) { if (this.p.state !== 'hurt' && this.p.state !== 'dead') this.touch9(e, 2); }, // 1003c4d0
  struck9(e) { return !!this.blow && overlap(this.blow, this.box9(e)); },
  shot(e) { // Entity_HitTest 10026de0: lightning, fireballs, then the sword
    const b = this.box9(e), T = this.tt; if (!b) return false; if (T.bolt) { const i = T.bolt.slice(0, T.reach).findIndex(q => overlap([q.x - 8, q.y - 8, this.p.z - 16, q.x + 8, q.y + 24, this.p.z + 16], b)); if (i >= 0) { T.reach = i + 1; return true; } }
    const f = T.shots.find(q => q.x >= b[0] && q.x <= b[3] && q.y >= b[1] && q.y <= b[4] && q.z >= b[2] && q.z <= b[5]);
    if (f) { if (f.ball === 5) this.fireOut(f); else f.gone = true; return true; } if (this.blow && overlap(this.blow, b)) { this.sfx(0x6010); return true; } return false;
  },
  drop9(x, y, z, bits) { // Item_Drop 100131c0: low four bits are the item, 0xe0 its side, 0x200 a steady 3 px
    const s = this.stat; let n = bits & 15; if (n === 4 && (s.lives >= 9 || this.given > (this.difficulty | 0 ? 0 : 1))) n = 3; if (n === 4) this.given++;
    if (n === 9) { n = this.vase < 5 ? 4 + this.vase++ : 2; if (n > 4 && s.vases >> (n - 5) & 1) n = 2; } if (n === 10 && s.max >= 255) n = 3; const id = ITEM[n]; if (id === 0x18 || id === 0x19) s.total++;
    const top = (0x500 + rand(256)) / 256, side = bits & 0xe0 ? (bits & 0xe0) >> 6 ? -1 : 1 : 0; this.fx.push({ x, y, z: (z + 64) & ~127, type: 0x2000 | id, pick: id, a: this.t.u32(0x10052b94 + n * 8), bank: 2, i: 0, left: 0, frame: 0, thrown: 250, vx: side * (bits & 0x200 ? 3 : (128 + rand(512)) / 256), vy: -top, top, g: (0x4000 + rand(0x1000)) / F });
  },
  aimDrop(e, n) { const x = e.scr ? e.scr[0] : 0; this.drop9(e.x, e.y - 32, e.z, n | (x < 0x29 ? 0x20 : x > 0xc8 ? 0x240 : 0)); }, // 1003c410
  maybeDrop(e) { const n = rand(0x8000); if (n < 0x3000) this.aimDrop(e, n < 0x800 ? 3 : 1); }, // 1003c490
  item9(e) { // placed items and letters (10012d80), thrown items (10013570)
    const dead = this.p.state === 'dead', hit = !e.thrown && this.touch9(e); if (hit && !dead) { const n = this.fx.length; this.take(e); if (e.spot) e.spot.used = true; const f = this.fx.splice(n)[0], at = this.pool.e.indexOf(e); if (f && at >= 0) { f.frame = e.frame; this.pool.e[at] = f; } return; } // the item itself turns into the flash, which starts in the next tick
    if (!e.thrown) { if (!hit && this.away(e, 256, Infinity)) e.gone = true; e.halo = e.i; this.step(e); return; }
    this.step(e); e.halo = e.i; {
      if (e.vy < 0) { e.vx = Math.sign(e.vx) * Math.max(0, Math.abs(e.vx) - 1 / 16); e.vy = Math.min(0, e.vy + e.g); } else e.vy = Math.min(e.top, e.vy + e.g); // 1002bc50, 1002b4c0: falls no faster than it rose
      e.x += this.tt.speed + e.vx; e.y += e.vy; if (e.vy < -2 || e.vy < 0 && !(this.tick & 3)) for (const n of [0, 1]) this.spark(e.x + rand(12) - 6, e.y + 2, e.z, n, 0x100535b0);
    }
    if (this.touch9(e)) { if (!dead) this.take(e); } else if (!--e.thrown) { this.effect(e.x, e.y - 16, e.z, 0x11); this.settle9(); e.gone = true; } else if (this.away(e, 256, Infinity)) e.gone = true;
  },
  spark(x, y, z, drift, a) { this.fx.push({ type: 0x2010, x, y, z, a, drift, sway: 0, bank: 2, i: 0, left: 0, frame: 0, temp: true, mix: ADD, lit: 0x80, turn: rand(1024) }); }, // effect 16: 10012a10
  sparkle(e) { e.y += e.drift; e.turn += 4; e.x += { 2: 2, 4: 1, 10: -2, 12: -1 }[++e.sway & 15] | 0; e.lit = Math.max(1, e.lit - 12); this.single(e); }, // 10012b00
  post(e) { // 100139f0; the flame that is lit gives off sparks
    const LIT = 0x10053370, own = e.check === this.checkpoint, turn = a => { e.a = a; e.i = e.left = 0; }, flat = b => b && [b[0], b[1], 0, b[3], b[4], 0]; /* 1002a4d0: at any depth */ if (e.a !== LIT) { if (own || overlap(flat(this.me), flat(this.box9(e)))) { this.checkpoint = e.check; this.sfx(0x28); turn(LIT); } } else if (!own) turn(0x100533c8);
    this.step(e); if (this.away(e, 320, Infinity)) e.gone = true; if (e.check !== this.checkpoint) return;
    const q = this.bank(e.bank).frame(e.frame), x = e.x + (q ? e.flip ? -q.ox : q.ox : 0), y = e.y + (q ? q.oy : 0), s = (n, r, a) => this.spark(x + rand(r), y + rand(r), e.z, n, a); s(2, 5, 0x100535b0); if (this.tick & 1) { s(0, 2, 0x100535a8); s(1, 5, 0x100535b0); }
  },
  // ---- Hercules on Pegasus ----
  titansTick(k) {
    const p = this.p, T = this.tt, s = this.stat, c = this.cam; if (s.over) return; this.keys = k; if (!++this.tick) T.lives = s.lives; if (T.calm) T.calm--; T.swayed = T.sway; this.settle9(); T.scr = this.place(p.x >> 16, p.y >> 16, p.z).map(Math.floor); for (const e of this.ents) if (e.frame && (e.sx !== undefined || e.z - c.z >= 32)) e.scr = (e.sx === undefined ? this.place(e.x, e.y, e.z) : [e.sx, e.sy]).map(Math.floor); /* +0xc, as last drawn */ this.follow9(); // before everything that moves, 10020300
    this.near9(-256, 576, true); this.list9(); T.aims = this.ents.filter(e => e.homing);
    if (T.safe) T.safe--; this.dialTick(k); if (s.quick) s.quick--; this.fly9(k); this.steer(k); if (this.tt !== T) return; // a new life has begun
    this.nameTick(); this.me = this.body(0); this.blow = p.state === 'dead' ? null : this.body(1); this.settle9(); T.shots = this.pool.o.filter(e => e && !e.gone && e.ball); // start of 10025d00
    // 1003af20: the point that the view follows. It moves on by itself and holds Hercules within -112..160
    T.rain.x = T.x; T.rain.y = T.y; T.x += T.speed; if (T.dolly) { const d = Math.sign(T.dolly) * 2; T.z += d; T.dolly -= d; } p.x = Math.round(Math.max(T.x - 112, Math.min(T.x + 160, p.x / F)) * F); const y = p.y / F; T.y = Math.min(Math.max(y, Math.min(y + 160, T.y)), this.curve(1, T.x) - 16);
    const move = e => { if (e.sx !== undefined) e.x = c.x; if (e.pick !== undefined) this.item9(e); else if (e.check !== undefined) this.post(e); else if (e.drift !== undefined) this.sparkle(e); else if (e.ball) this.fireFly(e); else if (ACT[e.type] && !e.puff) ACT[e.type].call(this, e); else if (this.single(e) && e.once || e.trace && !e.frame) e.gone = true; if (e.gone && e.done && e.spot) e.spot.used = true; };
    for (const q of ['a', 'o', 'e']) { if (q === 'o' && T.bolt) this.boltShape(); const P = this.pool[q]; for (let i = POOL[q][0]; i < POOL[q][1]; i++) { const e = P[i]; if (e && !e.gone && !e.host) { move(e); this.settle9(); } } }
    this.list9(); T.wingKey = T.depth - 2; T.depth = Math.floor((p.z - c.z) / 2); this.rain();
    for (let i = 0; i < 2; i++) s.shown += Math.sign(s.health - s.shown); for (let i = 0; i < 3; i++) s.shownMax += Math.sign(s.max - s.shownMax);
  },
  fly9(k) { // 100377f0, held between the two lines by 10037770
    const p = this.p, T = this.tt; if (p.state === 'dead' && this.hero.anim !== 8) { p.x -= 2 * F; p.y += 3 * F; return; } let vx = p.vx / F, vy = p.vy / F;
    if (k.down && vy < 7.5) vy += 2; if (k.up && vy > -7.5) vy -= 2; const y = p.y / F, x = p.x / F; p.y = Math.max(this.curve(0, x), Math.min(this.curve(1, x) - 64, y)) * F; if (vy < 1 / F ? !k.down : !k.up) vy = Math.sign(vy) * Math.max(0, Math.abs(vy) - 1);
    if (k.right && vx < T.speed + 7.5) vx += 2; if (k.left && vx > T.speed - 7.5) vx -= 2; if (vx > T.speed ? !k.left : !k.right) vx = vx > T.speed ? Math.max(T.speed, vx - 1) : Math.min(T.speed, vx + 1); p.vx = vx * F; p.vy = vy * F; p.x += p.vx; p.y += p.vy;
  },
  steer(k) { // 100379e0; p.weapon: 0 sword, 1 lightning, 2 fireball, 3 and 4 do nothing on this level
    const p = this.p, T = this.tt, s = this.stat, end = this.pairStep(this.hero), go = (state, n) => { p.state = state; this.heroAnim(n); }; p.frame = this.hero.frame;
    if (p.state === 'fly') { if (k.sword) { if (p.weapon === 0) go('sword', 2); else if (p.weapon === 1) go('aim', 3); else if (p.weapon === 2) go('hurl', 6); } }
    else if (p.state === 'dead') { if (end && T.end === 2) { this.fade = 1; this.sfx(-0x800); } if (end && T.end-- < 1) { s.deaths++; if (s.lives < 1) s.over = 'Game over'; else { s.health = 128; this.titansStart(); return; } } }
    else if (p.state === 'hurt') { if (end) { go('fly', 0); this.ride('fly'); T.safe = 15; } }
    else if (p.state === 'sword' || p.state === 'lower') { if (end) { go('fly', 0); this.hero.i = Math.max(0, this.wings.i - 1); } } // 100372b0 keeps the seat in step with the wings
    else if (p.state === 'aim') { if (end) { go('bolt', 4); T.bolt = []; T.wave0 = 1; this.drain(1); T.from = [(p.x >> 16) + 52, (p.y >> 16) - 20]; } }
    else if (p.state === 'bolt') { if (!k.sword || p.weapon !== 1) { go('lower', 5); this.unbolt(); } else { this.drain(1); T.from = [(p.x >> 16) + 52, (p.y >> 16) - 20]; } }
    else if (p.state === 'hurl') { if (end) { go('hurled', 7); this.fireStart(); this.drain(12); } }
    else if (p.state === 'hurled' && end) go('lower', 5);
    if (this.single(this.horse) && p.state === 'dead' && this.horse.a === BODY.die) { this.horse.a = BODY.fall; this.horse.i = 0; this.single(this.horse); } if (p.state !== 'dead') this.single(this.wings);
  },
  drain(n) { const s = this.stat, w = this.p.weapon; s.ammo[w] -= n; if (s.ammo[w] < 1) { s.ammo[w] = 0; this.p.weapon = 0; if (w === 1) this.unbolt(); } },
  unbolt() { if (this.tt.bolt && this.sounds) this.sounds.push(-0x26); this.tt.bolt = null; }, // 1001a410; the drain is 100371a0, 10019f50
  wound(cls) { // 10037e30
    const p = this.p, s = this.stat, T = this.tt; if (p.state === 'dead' || T.safe) return; this.unbolt(); if (p.state === 'hurt') return;
    s.health -= this.t.u32(0x10055348 + (cls + (this.difficulty | 0) * 8) * 4) & 0xffff; if (s.health < 1) return this.fallen(); this.sfx(0x6278 + rand(2)); p.state = 'hurt'; this.heroAnim(1); this.ride('hurt');
  },
  fallen() { const s = this.stat; s.health = 0; if (!s.endless) s.lives--; this.sfx(0x601c); this.p.state = 'dead'; this.tt.end = 3; this.heroAnim(8); this.ride('die'); }, // 10037080
  follow9() { // camera flags 0x5e: two steps per tick, by way of the tables that other levels use too
    const c = this.cam, T = this.tt, ease = (tab, d) => { let n = 0; while (n < 20 && this.t.u16(tab + n * 2) < Math.abs(d)) n++; return d < 1 ? -n : n; }, A = this.map.areas[0];
    for (let i = 0; i < 2; i++) { c.x += ease(0x1005e058, ((T.x | 0) - c.x) * 2 + 60); const n = ease(0x1005e0a8, (T.z - 320 - c.z) * 2); c.z += n; if (!(i && n & 1)) c.y += ease(0x1005e080, ((T.y | 0) - c.y) * 4 - 272); } c.x = Math.max(160, Math.min(A.w * 64 - 160, c.x)); c.y = Math.max(124, Math.min(A.h * 64 - 64, c.y));
  },
  // ---- lightning and fireball ----
  boltShape() { // 1001a5a0: twenty pieces of 16 px, each turned a little against the one before. It runs after the actors, so what they touch is the shape of the tick before; the picture (100304f0) puts a piece one turn further than its box
    const T = this.tt, L = T.bolt = [], [X, Y] = T.from, step = (q, a) => { q.x += this.sine(a - 0x200) * 2 >> 12; q.y -= this.sine(a - 0x100) * 2 >> 12; }, line = (a, bends) => { const q = { x: X, y: Y }; return bends.map((w, i) => { a -= w; if (i) step(q, a); return { dx: q.x, dy: q.y, a }; }); };
    if (T.wave0 === 1) { const e = { type: 0x2004, trace: line(0x2ff, this.bends || Array(20).fill(0)), a: this.t.u32(this.d(0x28) + 4 * 8), bank: 2, i: 0, left: 0, frame: 0 }; this.single(e); this.fx.push(e); } // effect 4 (1001a950), to be seen for two ticks: it has the bends of the shot before
    this.bends = []; let phase = this.tick * 128; const pace = (this.sine(this.tick * 16) * 0x7e >> 16) + 0xbc; for (let i = 0; i < 20; i++) { this.bends.push(this.sine(phase) * 36 >> 16); phase += pace; }
    const at = { x: X, y: Y }; let f = this.t.s16(0x100554f0 + 2 + (T.wave0++ >> 1) % 8 * 2); for (const q of line(0x300, this.bends)) { L.push({ ...q, x: at.x, y: at.y, f }); step(at, q.a); if (++f > 20) f = 5; } T.reach = 20;
  },
  fireStart() { // 10019f50
    const p = this.p, r = this.d(0x20) + 5 * 8, e = { type: 0x4005, ball: 5, x: p.x / F + 60, y: p.y / F - 24, z: p.z, a: this.t.u32(r), bank: 2, i: 0, left: 0, frame: 0, turn: 0, vx: 10, vy: 0, back: false, up: true, mix: ADD, lit: 0xe0, card: true, order: this.tt.depth - 16 }; e.at = this.aim9(e); this.fx.push(e); this.sounds.push([0x4811, e, p]); // heard at him first, then it goes with the ball
  },
  aim9(e) { // 1002aea0
    let far = 320, best = null; for (const q of this.tt.aims) { if (Math.abs(Math.floor(q.z) - e.z) >= 48) continue; const x = Math.abs(Math.floor(e.x) - Math.floor(q.x)), y = Math.abs(Math.floor(e.y) - Math.floor(q.y)), n = Math.min(x, y), d = Math.max(x, y) + (n >> 2) + (n >> 3); if (d < far) { far = d; best = q; } } return best;
  },
  fireFly(e) { // 1001a0f0 with the homing of 1002b5e0, which tests both speeds against the limit for x; the burst is 1000ee70
    const i0 = e.i; this.single(e); if (e.ball !== 5) { if (this.away(e, 132, 132)) e.gone = true; return; } e.turn -= 128; const id = this.d(0x28) + 3 * 8; if (i0 && e.i !== i0) this.fx.push({ type: 0x2003, x: e.x, y: e.y, z: e.z, a: this.t.u32(id), bank: 2, i: 0, left: 0, frame: 0, puff: true, mix: ADD, lit: 0xa0, turn: (this.tick & 7) << 7, card: true, order: this.tt.depth - 16 });
    if (e.at && (e.at.gone || !e.at.homing)) e.at = null; else if (!e.at) e.at = this.aim9(e); const q = e.at, b = q && this.box(q);
    if (q) for (const [k, side, v, m, more, less, max] of [['x', 'back', b ? b[0] + (b[3] - b[0] >> 1) : q.x, 'vx', 0.625, 0.9375, 15], ['y', 'up', b ? b[1] + (b[4] - b[1] >> 1) : q.y, 'vy', 0.5, 0.625, 10]]) { e[m] += (e[side] ? v <= e[k] : v >= e[k]) ? more : -less; if (e[m] < 0) { e[m] = 0; e[side] = !e[side]; } if (e[m] > 15) e[m] = max; }
    else e.vx = Math.min(15, e.vx + 0.625); e.x += e.back ? -e.vx : e.vx; e.y += e.up ? -e.vy : e.vy; const m = q ? 256 : 64; if (this.away(e, m, m)) e.gone = true;
  },
  fireOut(e) { e.ball = 9; e.a = this.t.u32(this.d(0x20) + 9 * 8); e.i = 0; this.single(e); }, // 10030290
  // ---- the four titans in the background ----
  titanStart(e, y, n) { if (e.type !== 40 && this.tt.titan) { e.gone = true; return false; } screen(e, 400, y, 0x4bb, { st: 0x37, n: 0 }); this.play1(e, n); this.tt.titan = this.cam.x; if (e.type === 40) this.tt.quake = 0; return true; },
  titanNext(e) { // 10037fe0, 100384c0, 10038ea0, 10039dc0
    const n = rand(0x8000), go = (st, a) => { e.st = st; this.play1(e, a); }; if (e.sx < 0) { e.n = 0; return go(0x39, 1); }
    if (e.type === 43) { if (n < 0x2000) go(0x2e, 1); else if (n < 0x7000) { go(0x32, 2); this.sfx(0x257 + rand(4)); } else go(0x34, 4); return; }
    if (n < 0x3000) go(0x2e, 1); else if (e.type === 41) { if (rand(0x8000) < 0x4000) go(0x2f, 2); else go(0x30, 3); } else if (n < 0x6000) go(0x1a, 2); else go(e.type === 40 ? 0xd : 0x31, 3);
  },
  titanGone(e) { this.tt.titan = 0; e.gone = e.done = true; }, // 10037fa0, 10038490
  shatter() { // 10036e90: the thrown rock breaks in front of the view
    const T = this.tt; this.sfx(0x252); for (const [rows, k, vx, vy, vz] of [[6, 1, 0x400, () => (-0xc00 - rand(0x180)) / 256, -2], [12, 2, 0xc00, () => (-0x200 - rand(0x200)) / 256, -1]]) for (let i = 0; i < rows; i++) { const o = j => this.t.s16(0x100632b8 + i * 8 + j * 2) * k; this.play1(this.actor(58, T.x + 48 + o(0), T.y + 80 + o(1), T.z + 380 + o(2), { vx: (vx / 2 - rand(vx)) / 256, vy: vy(), vz }), i & 7); }
    T.quake = 1;
  },
  fireballs(e, back) { this.sfx(0x6a4e); for (let i = 0; i < 3; i++) this.actor(61, e.x, e.y - i * 80, e.z, { flip: back }); }, // 10039b60
  // ---- rocks ----
  burst9(e) { // 10038880
    this.sfx(0x242, e); const n = rand(0x8000); for (let i = 0; i < 12; i++) { const o = j => this.t.s16(0x10063c80 + i * 8 + j * 2); this.play1(this.actor(104, e.x + o(0), e.y + o(1), e.z + o(2)), (n + i) & 3); } this.settle9(); e.gone = true;
  },
  stoneHit(e) { if (this.struck9(e)) { e.vy = 0; this.maybeDrop(e); this.sfx(0x243, e); } else if (this.touch9(e, 2)) { e.vy = 0; this.sfx(0x243, e); } }, // 10039d40
  // ---- harpies and spies ----
  wing(e, n, make) { e.left = n; for (let i = 0; i < n; i++) { const o = make(i); const h = this.actor(92, o.x, o.y, (o.z || 0) + this.p.z, { of: e }); delete o.z; Object.assign(h, o); } },
  column(e, y, z, prog) { this.wing(e, 6, i => ({ x: e.x + 300, y, z, st: 0x40, n: i * 8, prog, wait: 1 + i * 4 })); }, // 1003b640, 1003b730, 1003b8b0
  level1(e) { const d = e.y - this.p.y / F; if (Math.abs(d) > 8) e.y -= Math.sign(d) * 2; }, // 1003c5c0
  program(e) { // 1003c230: (ticks, command, value) numbers; negative ticks go straight on
    if (!e.wait || --e.wait) return; let a = e.prog;
    do { e.wait = this.s32(a); const c = this.s32(a + 4), v = this.s32(a + 8); if (!c) { e.wait = 0; return; } a += c === 4 ? 8 : 12; if (c === 5) this.play1(e, v); else if (c === 9) a = v; else if (c === 10) e.st = v; else if (c !== 4) e[{ 1: 'vx', 2: 'vy', 3: 'vz', 6: 'gx', 7: 'gy', 8: 'gz' }[c]] = v / F; } while (e.wait < 0); e.prog = a;
  },
  glide9(e) { e.vx += e.gx; e.x += this.tt.speed / 2 + e.vx; e.vy += e.gy; e.y += e.vy; e.vz += e.gz; e.z += e.vz; if (e.vy < 0) e.y = Math.max(e.y, this.curve(0, e.x)); else e.y = Math.min(e.y, this.curve(1, e.x) - 64); }, // 1003c330
  harpyHit(e) { // 1003b200
    if (!this.shot(e)) return this.graze(e); this.sfx(0x25d + rand(2), e); this.maybeDrop(e); const r = this.d(0x20) + 42 * 8; this.fx.push({ type: 0x402a, x: e.x, y: e.y, z: e.z, a: this.t.u32(r), bank: this.t.u16(r + 6) & 255, i: 0, left: 0, frame: 0, puff: true, once: true, size: 1.5 });
    e.homing = false; e.st = 0x23; e.vy = 0; this.play1(e, 1); if (e.of.left === 1) this.aimDrop(e, this.s32(0x100655a8 + (this.cycle = (this.cycle === undefined ? 0 : this.cycle + 1) % 10) * 4)); e.of.left--; // 1003c460: the last of a group leaves the next item of a list, whose counter 100655a4 starts at -1
  },
  spyHit(e) { // 1003bcb0
    if (e.st === 0x22) return this.graze(e); if (!this.shot(e)) return; this.sfx(0x264 + rand(2), e); this.drop9(e.x, e.y, e.z, 0x241); e.vy = 0; this.play1(e, 2); e.st = 0x24; if (--e.hp < 1) { this.drop9(e.x, e.y, e.z, 0x24a); this.drop9(e.x + 32, e.y - 40, e.z, 0x243); e.st = 0x23; e.vy = -8; }
  },
  // ---- rain: actor 56 (1003a390, 1003a340) ----
  rain() { const R = this.tt.rain; if (!R.on) { R.wind = 0; R.count = 10; return; } R.wind += Math.sign(R.goal - R.wind) * Math.min(2, Math.abs(R.goal - R.wind)); if (--R.count < 1) { R.count = rand(16) + 1; R.goal = this.s32(0x10064478 + rand(8) * 4); } for (let i = 0; i < 4; i++) R.drops[(i + this.tick * 8) % 224] = [120 - rand(240), 0, 60 - rand(120)]; },
  rainDraw(r) { // 10002920, header 100644d0: thin triangles from each drop up to the top edge; the third corner's height is never written, so it stays 0. 100027a0 cuts the 224 of the header to 20 and turns them slowly
    const T = this.tt, R = T.rain; if (!R.on) return; const S = { w: 1, px: this.column = this.column || new Uint8Array(256) };
    for (let y = 0; y < 256; y++) { const k = (y - this.tick * 12 & 255) >> 1, n = Math.min(2, k / 42 | 0), q = k - n * 42; S.px[y] = q < 4 && this.t.u32(0x1006449c + (n * 4 + q) * 4) ? 255 : 0; } // 10002500, 10002ac0: three dashes of light
    r.points({ V: R.drops.slice(0, 20) }, { x: R.x + 32, y: R.y + 32, z: this.p.z, size: 2.25, ay: this.tick / 8 }).forEach((q, i) => { if (!q || q[1] <= 0) return; const x = Math.round(q[0]), c = i * 68 % 171, x1 = x - Math.trunc(q[2] / 1024) + 2; r.list.push({ key: q[2] / 2, draw: () => r.tri([x, q[1]], [x1, q[1]], [x + R.wind, 0], [0, c + 85], [0, c + 85], [0, c], S, ADD * F, 0, 0, 0x40 * r.dusk >> 7) }); });
  },
  // ---- picture ----
  strips(px) { // 1003c600: far, middle and near land, 512 px round
    const v = this.map.vram, x0 = this.cam.x; for (const [div, y0, h, at] of [[12, 0, 128, [0, 0x8000]], [6, 112, 80, [14 * F, 15 * F]], [3, 152, 88, [14 * F + 0x8000, 15 * F + 0x8000]]]) for (let y = 0; y < h; y++) for (let x = 0; x < 320; x++) { const u = (x + Math.floor(x0 / div)) & 511, c = v[at[u >> 8] + y * 256 + (u & 255)]; if (c) px[(y0 + y) * 320 + x] = c; }
  },
  titansDraw() {
    const r = this.r, p = this.p, T = this.tt, c = this.cam, x = p.x / F, y = p.y / F;
    r.begin({ x: c.x, y: c.y + (T.swayed || 0), z: c.z, h: 320, cx: 160, cy: 128, pz: p.z, py: p.y >> 16 }); this.strips(r.px); r.tint = this.map.u8[0x2c]; const lit = v => r.tint * (v || 0x80) >> 7; r.world(); // 100311a0: light of the level times +0x4a, seen on blended things only
    // Sprites_Build 10003a50: at one depth effects lie under objects, those under actors and Hercules; the first place lies on top, and models over everything
    const twice = (...a) => { r.sprite(...a); r.sprite(...a); }, at = (b, f, mix, card) => { const q = this.bank(b).frame(f); if (q) r.sprite(q, x, y, p.z, false, 1, mix, card); return !!q; }, CARD = { flat: [0, 0] }, mine = e => e.type < 0x2000, L = [...this.ents].reverse(), solids = L.filter(e => !e.bank);
    const him = () => { if (at(48, this.wings.frame, undefined, CARD)) r.list[r.list.length - 1].key = T.wingKey; at(48, this.horse.frame, undefined, CARD); if (T.bolt) for (const q of T.bolt) twice(this.bank(2).frame(q.f), q.dx, q.dy, p.z, false, 1, ADD, lit(0xe0), 1, q.a); }; // the lightning is laid on twice, 100304f0
    for (const e of [...L.filter(e => e.bank && !mine(e)), null, ...L.filter(e => e.bank && mine(e)), 0, ...solids]) {
      if (e === null) { him(); continue; } if (e === 0) { const h = this.hero.frame; at(48, h); if (h > 83 && h < 89 && this.hero.anim === 2) at(48, h + 44, ADD); continue; }
      if (e.trace) { e.trace.forEach((q, i) => twice(this.bank(2).frame(e.frame + (i & 1)), q.dx, q.dy, p.z, false, 1, ADD, lit(0xe0), 1, q.a)); continue; }
      if (e.cloud) { const [a, n] = e.cloud, s = this.sin(e.ay), k = this.sin(e.ay + 256); for (let i = 0; i < n; i++) { const q = a + i * 16, X = this.s32(q) / F, Z = this.s32(q + 8) / F, f = this.t.s16(q + 12); if (f > 0) twice(this.bank(48).frame(f), e.x + X * k + Z * s, e.y + this.s32(q + 4) / F, e.z + Z * k - X * s, false, 1, { 5: ADD, 4: 0, 7: 3 }[this.t.u16(q + 14) & 7]); } continue; } // 100304f0
      if (!e.frame || e.gone) continue; if (!e.bank) { if (e.st !== undefined) r.solid(this.map.model(e.frame), e); continue; } const f = this.bank(e.bank).frame(e.frame); if (!f) continue;
      const mix = POWER[e.pick] ? ADD : e.mix, L = lit(POWER[e.pick] ? 0xa0 : e.lit || e.glow); if (e.sx !== undefined) r.list.push({ key: e.order, sp: f, p: [e.sx, e.sy, 320], mirror: e.flip, size: e.size, mix, lit: L, turn: e.turn }); else { const n = r.list.length; r.sprite(f, e.x, e.y, e.z, e.flip, e.size, mix, e.card ? { flat: [0, 0], ang: e.turn, lit: L, sy: e.size } : L, e.size, e.turn); if (e.order !== undefined && r.list.length > n) r.list[n].key = e.order; }
      if (POWER[e.pick]) r.sprite(this.bank(2).frame(this.t.s16(0x100534d0 + e.halo * 2)), e.x, e.y, e.z, false, 1, ADD); // glow behind a power item (10013570)
    }
    this.rainDraw(r); const px = r.end(); this.hud(px); this.dials(px); this.nameDraw(px); return px;
  },
  dialTick(k) { // 10012040: twelve pictures from one face to the next; the weapon only changes while its dial rests
    const T = this.tt, s = this.stat, p = this.p, spin = (v, goal, up) => { if (v === goal) return v; v += up ? 1 : -1; return v % 12 ? v : goal + (up ? -5 : 6); }, face = n => this.t.s16(0x10055310 + n * 2), steps = v => Math.min(16, v + 7 >> 4);
    if (s.lives > T.lives && T.wait > 10) T.wait = 10; if (!--T.wait) { T.leftUp = s.lives > T.lives || T.leftGoal === 125 ? 1 : 0; T.leftGoal = T.leftUp ? this.t.s16(0x10055330 + s.lives * 2) : 125; T.lives = s.lives; T.wait = 127; }
    if (p.state !== 'dead' && T.right % 12 === 5 && (k.weapon || k.prev)) { const old = p.weapon; T.rightUp = k.prev ? 1 : 0; do p.weapon = (p.weapon + (k.prev ? 4 : 1)) % 5; while (p.weapon && !s.ammo[p.weapon]); if (p.weapon !== old) this.sfx(0x27); }
    if (p.state !== 'dead' && T.right % 12 === 5) T.rightGoal = face(p.weapon);
    this.dialBeat = (this.dialBeat | 0) + 1; if (this.dialBeat & 1) T.left = spin(T.left, T.leftGoal, T.leftUp); T.right = spin(T.right, T.rightGoal, T.rightUp);
    const d = (p.weapon ? steps(s.ammo[p.weapon]) : 16) - steps(T.gauge); if (d < 0) T.gauge = Math.max(0, T.gauge - 16); else if (d > 0) T.gauge = T.gauge + 16 > 254 ? 255 : T.gauge + 16;
  },
  dials(px) { // 10032bd0: the right dial shows the weapon, its bolt fills with what is left of the power; the left dial shows Hercules and the number of lives in turn
    const T = this.tt, put = (x, y, u, v, W, H) => { for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) { const c = this.panel[(v + j) * 256 + u + i]; if (c) px[(y + j) * 320 + x + i] = c; } }, cell = n => [this.t.byte(0x1005dd80 + n * 2) * 24, this.t.byte(0x1005dd81 + n * 2) * 24 + 56];
    put(0x103, 0x17, ...cell(T.right), 24, 24); put(0x2b, 0x17, ...cell(T.left), 24, 24); const h = T.gauge * 18 >> 8; if (h) put(0x116, 0x27 - h, 200, 18 - h, 24, h);
  },
};
Object.assign(Play.prototype, more); if (node) module.exports = { Play };
})(this);
