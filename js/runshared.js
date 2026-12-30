// Things all three running levels have: pickups, shadows, checkpoints, stones and dust, the camera actors (ENG3.DLL 10014190-100168f0, 1001aac0).
(function (root) {
'use strict';
const node = typeof module !== 'undefined', R = node ? require('./runner.js') : root.HercRunner, { rnd, F } = node ? require('./run.js') : root.HercRun, { LEVELS, s16 } = R, nop = () => {}, X = v => v * F;
const T = i => Math.round(Math.sin((i & 4095) * Math.PI / 2048) * 4096); // table 100407b4, read a quarter turn back
const kind = e => e.src ? e.src.f & 255 : 0;
const hit = (g, e, code) => { const p = g.p; p.hit = code; p.foe = e; if (g.state !== 5) g.strike(); }; // the common "he touched me" of every handler
const shade = (g, e) => { const d = g.floor(e).down; if (d === 0x7fff) return; if (d < 0x101) { e.gy = d; e.df |= 8; } else e.df &= ~8; }; // 10015340
const puff = (g, x, y, z) => g.add(0x2016, x, y, z);
const near = (v, a, b = a) => v > -a && v < b;
const gone = (g, e, m) => { if (g.far(e, m)) { g.free(e); return true; } return false; };
const inBox = (g, e, d = g.diff(e, g.p)) => { const b = g.boxOf(e, 1); return !!b && near(d[2], b[3] - b[0] >> 1) && near(d[0], b[5] - b[2] >> 1) && near(d[1], b[4] - b[1]); }; // with 10024870
const wreck = (g, n, type, at, set, dx = [255, 0, 255, 0], dz = [0, 0, 255, 255]) => { for (let i = 0; i < n; i++) { const [x, y, z] = at(i), k = g.add(type, x, y, z); if (k) { set(k, i); k.dx = dx[i % dx.length]; k.dz = dz[i % dz.length]; } } };
// ---- stones and dust ----
const o1 = [(g, e) => { // 10014c30
  e.u0 = 0; e.fl = 2; e.my = e.vy = rnd(0x200000) + 0x200000; e.ay = rnd(0x10000) + 0x10000; e.by = rnd(0x80) + 0x100; e.mx = e.my >> 1; e.vx = e.my >> 1; e.bx = 0x100 - rnd(0x20); e.ax = 0x100 - rnd(0x20); e.mz = e.mx >> 2; e.vz = e.mx >> 2; e.az = rnd(0x100); e.bz = rnd(0x100); e.dy = 0; e.t = rnd(0x20); g.fxOn(e, 0x2017);
}, (g, e) => { e.rz += e.t; if (g.bounce(e)) { e.t >>= 1; e.u0 = 0; } if (e.x < g.p.x - 0x200000) g.free(e); }];
const stone = (g, e) => { e.u0 = 0; e.s98 = 0; e.path = g.p.path; e.fl = 2; e.my = e.vy = rnd(0x200000) + 0x200000; e.ay = rnd(0x10000) + 0x10000; e.by = rnd(0x80) + 0x100; e.mx = e.vx = e.my >> 1; e.bx = 0x100 - rnd(0x20); e.ax = 0x100 - rnd(0x20); e.mz = e.vz = e.mx >> 2; e.az = rnd(0x100); e.bz = rnd(0x100); e.dy = 0; e.t = 1; e.sc = 600 - rnd(400); };
const o2 = [(g, e) => { if (g.level === 8) { e.bank = 6; e.df = -2147483648; e.a = 0x10037658; } else e.df |= 0x10000040; stone(g, e); if (g.level !== 8) e.frame = 4; }, // 10014d90
  (g, e) => { // 10014f00
    if (g.level === 8) { if (!g.bounce(e)) g.pairs(e); else e.u0 = 0; } else if (!g.bounce2(e)) { e.rx += rnd(0x40); e.ry += rnd(0x40); e.rz += rnd(0x40); } else e.rx = e.ry = e.rz = 0;
    if (e.gone) return; if (e.hitGround) { if (e.u2) return g.free(e); if (e.sc > 0x60) e.sc >>= 1; } if (e.x < g.p.x - 0x800000) g.free(e);
  }];
const o3 = [(g, e) => { e.bank = 6; e.df = -2147483648; e.a = 0x10037658; stone(g, e); }, (g, e) => { if (!g.bounce(e)) g.pairs(e); else e.u0 = 0; if (e.hitGround && e.sc > 0x60) e.sc >>= 1; if (e.x < g.p.x - 0x200000) g.free(e); }]; // 10014fd0
const o4 = [(g, e) => { e.df = 0x90000040 | 0; stone(g, e); e.mz = e.mx; e.vz = e.mx >> 1; e.dy = 255; e.u1 = rnd(0x20) + 0x10; e.frame = 0x25; }, // 10015170
  (g, e) => { if (!g.bounce2(e)) { e.ry += e.u1; e.rz += e.u1; e.rx += e.u1; } else { e.ry >>= 1; e.rz >>= 1; e.rx >>= 1; e.u0 = 0; } if (e.hitGround && e.sc > 0x60) e.sc >>= 1; if (e.x < g.p.x - 0x200000) g.free(e); }];
// ---- effects ----
const marker = add => e => (e.type + add & 15); // number of the pedestal or checkpoint, from its type
const spot = marker(5), post = marker(6);
const e51 = [(g, e) => { if (g.level === 8) e.bank = 6; e.fl = 0x802; e.a = spot(e) === g.reached ? 0x10037b24 : 0x10037b28; g.rewind(e); g.single(e); g.snap(e); }, // 10014190
  (g, e) => { if (e.a === 0x10037b28) { if (g.touch(e, g.p)) { e.a = 0x10037b24; g.reached = spot(e); g.rewind(e); } } else if (g.reached !== spot(e)) { e.a = 0x10037b28; g.rewind(e); } g.single(e); }];
const BLOB = { 2: { 2: [0xcd, 0x300, 0x80000], 3: [0xcf, 200, 0], 6: [0xcf, 0x200, 0], 9: [0xcd, 0x200, 0x100000, 1], 11: [0xce, 0x200, -0x400000], 13: [0xcf, 0x200, -0x80000, 1], 18: [0xcd, 0x200, -0x400000] }, 8: { 1: [0xcd, 0x200, 0x200000], 2: [0xcd, 0x200, 0x200000], 3: [0xcd, 0x200, 0x400000], 11: [0xcd, 0x200, 0x200000], 33: [0xcd, 0x200, -0x200000] } };
const e2 = [(g, e) => { e.fl = 0x10000; if (g.level === 2) e.br = 0x50; if (g.level === 8) e.br = 0; e.sc = 300; e.bank = 1; }, (g, e) => { // 10014270, 100142b0: round shadow under a model
  const q = e.link; if (!q) return; e.z = q.z; e.y = q.y - 0x80000; e.x = q.x + 0x40000; e.df = 0x80000004 | 0; e.path = q.path; const d = s16(g.floor(e).down); if (d > 0x200) { e.df &= 0x7fffffff; if (e.sc < 0) e.sc = 0; return; } e.y += d * F; if (!(q.df & 0x10000000)) return;
  e.sc = 0x300 - d; const b = (BLOB[g.level] || {})[q.frame]; if (b) { e.bank = 1; e.frame = b[0]; e.sc = b[1] - d; if (b[2]) e.x = q.x + b[2]; if (b[3]) g.snap(e); } if (e.sc < 0) e.sc = 0;
}];
const copy = (e, q, keep) => { e.df = q.df & 0x10 | e.df & keep | -2147483648; e.bank = q.bank; e.frame = q.frame; };
const e23 = [(g, e) => { e.fl = 0x10000; e.mode = 5; e.df |= 0x84; e.br = 0; e.frame = 0; e.bank = 0; }, (g, e) => { // 100145a0: shadow of a picture, laid on the ground
  const q = e.link; if (!q) return; e.x = q.x; e.y = q.y - 0x20000; e.z = q.z; copy(e, q, 0xf3ffffef); e.frame2 = q.frame2; e.df |= q.df & 0x8000000 | 0x4000000; e.path = q.path; e.br = 0; const d = s16(g.floor(e).down); if (d > 0x100) { e.df &= 0x7fffffff; return; } e.y += d * F; e.ys = e.sc = q.sc - (d >> 1); e.ry = 0x40; e.rx = q.rx - 0xff;
}];
const e24 = [(g, e) => { e.fl = 0x10000; e.mode = 5; e.df |= 0x684; e.br = 0; }, (g, e) => { // 10014820: shadow of Hercules, or his mirror image in the water
  const q = e.link, W = g.deep; if (!q) return; e.path = g.p.path; if (!(q.fl & 8)) { e.x = q.x; e.y = q.y; } e.y -= 0x20000; e.z = q.z; copy(e, q, 0xffffffef); e.br = q.br; q.df &= 0xfff8ffff; e.df &= 0xfff8fffe; let d = s16(g.floor(e).down);
  const lay = n => { e.y += n; e.ys = e.sc = q.sc - (n >> 17); e.ry = 0x40; e.rx = q.rx - 0xff; }; if (d <= 0x100) lay(d * F); else { e.df &= 0x7fffffff; const n = Math.max(0, (W + 0x20) * F - e.y); if (n < 0x100 * F) { lay(n); e.df |= -2147483648; } }
  if (e.y > W * F) { e.rx = q.rx + 255; e.ry = g.wob; e.df |= 1; e.ys += g.wob2 + 0x20; e.z = q.z - 0x40000; const n = (q.y >> 16) - W; if (n < 1) { e.y = W * F; return; } q.lim = n; e.df |= 0x50000; q.df |= 0x30000; e.lim = q.lim - 1; e.y = (W + e.lim) * F; return; } e.br = 0; e.lim = 0; q.lim = 0; e.rx = q.rx - 255;
}];
const e21 = [(g, e) => { e.df = 0x80000005 | 0; e.frame = 0xc; e.fl = 0x202; e.path = g.p.path; e.sc = 0x80; e.br = 0x80; g.fxOn(e, 0x2017); }, (g, e) => { if (e.frame > 0xb || Math.abs(e.z) > 0x1800000 || e.x < g.p.x - 0xc00000) return g.free(e); e.frame++; }]; // 10014a80
const PUFF = { 2: [3, 0x25c, 0x268], 8: [0, 0xd1, 0xdd], 10: [4, 0xb4, 0xc0] };
const e22 = [(g, e) => { const q = PUFF[g.level]; if (q[0]) e.bank = q[0]; e.frame = q[1]; e.df = 0x80000007 | 0; e.fl = 2; e.sc = 0x180; e.t = 1; e.br = 200; e.path = g.p.path; }, (g, e) => { if (e.frame > PUFF[g.level][2]) return g.free(e); e.frame++; }]; // 10014b30: a cloud of smoke
const surfaceLine = [nop, (g, e) => { g.snap(e); const w = g.win(e.path), x = e.x >> 16; if (w && x < w[0]) return g.free(e); const q = g.edges; if (q && g.view.k !== undefined && g.project(e, g.view)) { q[2] = 1; if (e.type === 25) q[1] = Math.max(q[1], e.sy); else q[0] = Math.min(q[0], e.sy); } }]; // 1001b890, 1001b8c0: near and far edge of the water, used by the sky
const ground = g => g.level === 10 ? -0x100000 : 0x1a00000;
const e11 = [(g, e) => { e.fl = 2; e.a = post(e) === g.reached ? 0x10037ba8 : 0x10037c00; e.st = 1; g.rewind(e); g.single(e); e.y = ground(g); shade(g, e); }, (g, e) => { // 100165f0: the checkpoints
  const d = g.diff(e, g.p)[0]; if (e.a === 0x10037c00) { if (d > 699 || e.path !== g.p.path) { e.st += 4; shade(g, e); } else { if (e.st) { g.sfx(0x6028, e); e.st = 0; } e.a = 0x10037ba8; g.reached = post(e); g.rewind(e); } } else if (g.reached !== post(e)) { e.a = 0x10037c00; g.rewind(e); }
  if (g.reached === post(e) && g.tick & 1) { const f = g.bank(e.bank).frame(e.frame), dx = f ? (e.df & 16 ? -f.ox : f.ox) : 0, dy = f ? f.oy : 0; /* 10023a20 */ for (let i = 0; i < 3; i++) g.add(0x201b, e.x, X(rnd(3) + dy) + e.y, X(rnd(3) + dx) + e.z, e.path, i); } g.single(e); if (g.far(e)) g.free(e);
}];
const DRIFT = [0, 0, 2, 0, 1, 0, 0, 0, 0, 0, -2, 0, -1, 0, 0, 0], e27 = [(g, e) => { e.df |= 5; e.rz += rnd(0x400); e.br = 0x80; e.bank = 1; e.a = 0x10037c30; e.i = 0; }, (g, e) => { e.y += e.st * F; e.st++; e.rz += 4; e.z += DRIFT[e.st & 15] * 0x20000; e.br = e.br < 0x11 ? 0 : e.br - 0x10; g.single(e); if (e.br < 1) g.free(e); }]; // 100168b0 (the script frees it in the original as well)
// ---- actors ----
const piece = g => { // which quarter of the vase of the level: 10015680
  const n = g.p.path, s = g.stat; g.found = (g.found | 0) + 1; if (g.level === 2) s.vases |= [1, 2, 2, 4, 4, 4, 4, 8, 8, 8, 8][n]; else if (g.level === 8) s.vases |= [0, 1, 2, 4, 8][g.found] || 0; else s.vases |= [1, 4, 4, 8, 8][n];
};
const heal = g => { g.stat.health = Math.min(g.stat.max, g.stat.health + 0x20); };
const letter = n => g => { g.letterN = n; g.letterShow = 1; g.stat.letters |= 1 << n; };
const TAKE = [[0x603e, g => { g.gain = 1; g.p.inv = 200; }], [0x603b, heal], [0x603f, g => { g.stat.coins++; }], [0x602c, g => { g.p.hp = 0x56; g.power = 1; g.face = 1; }], [0x603f, g => { g.bags = (g.bags | 0) + 1; }], [0x603e, piece], [0x603d, g => { g.stat.lives++; g.lifeGot = 1; }], [0x603d, g => { g.stat.max = Math.min(255, g.stat.max + 0x20); }], ...[0, 1, 2, 3, 4, 5, 6, 7].map(n => [0x603c, letter(n)])];
const A6 = [0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 11, 16], GLOW = { 2: 0x20, 8: 0x40, 10: 0x80 };
const a6 = [(g, e) => { // 10015440
  e.fl = 2; e.u1 = kind(e); e.df = -2147483648; e.st = 8; e.my = (rnd(0x100000) + 0xf00000) >>> 5; e.mx = e.mz = e.vy = 0; e.ay = e.by = 0x14000; g.snap(e); shade(g, e); if (e.src) e.src.y = e.y; e.y0 = e.y; if (g.stat.lives > 8 && e.u1 === 6) e.u1 = 1; const k = e.u1; if (k === 0) e.y -= 0x100000; if (k === 2 || k === 4) e.bank = 2; if (k === 4) e.sc = 0xc0; if (k > 7) e.bank = 8; if (k < 16) g.anim(e, A6[k]);
}, (g, e) => { // 10015680
  const k = e.u1; if (e.st & 8 && k < 16 && g.touch(e, g.p)) { g.sfx(TAKE[k][0], g.p); TAKE[k][1](g); e.st = 2; if (k === 3) e.df = 0x84000005 | 0; }
  if (e.st & 4) { e.df = 0x84000005 | 0; e.br = GLOW[g.level]; if (k !== 3 && k !== 0 && k !== 1) g.take(e); if (g.pairs(e)) { g.free(e); return; } }
  if (e.st & 2) { e.y -= 0x80000; if (e.y < e.y0) { e.sc = 0x100; e.bank = 1; g.anim(e, 7); e.st = 4; } g.pairs(e); } if (e.st & 8) g.pairs(e); if (!e.gone && g.far(e)) g.free(e);
}];
const a8 = [(g, e) => { // 10015e90: a thing that jumps out of something broken; the script says what it is
  e.u1 = 0; e.fl = 2; e.df = -2147483648; e.st = 8; g.fxOn(e, 0x2017); e.my = e.vy = (rnd(4) + 0x10) * F; e.ax = e.mz = e.vz = e.az = e.bz = 0; e.by = 0x10000; e.mx = e.vx = 0x1e0000; e.bx = 0x80; e.dy = 255;
}, (g, e) => { // 10015f30
  if (e.st & 8) { if (g.bounce(e) && g.touch(e, g.p)) { if (e.a === 0x100375f0) { e.st = 2; g.sfx(0x603c, g.p); if (g.level === 10) { g.found = (g.found | 0) + 1; if (g.p.path === 0) g.stat.vases |= 2; } else piece(g); } if (e.a === 0x10037618) { g.stat.lives++; g.lifeGot = 1; g.sfx(0x603d, g.p); e.st = 2; } if (e.a === 0x10037678 && e.st & 8) { heal(g); g.sfx(0x603b, g.p); e.st = 2; } } g.pairs(e); }
  if (e.st & 4) { e.df = 0x84000005 | 0; e.br = GLOW[g.level]; if (g.pairs(e)) return g.gone(e); } if (e.st & 2) { e.y -= 0x80000; e.sc = 0x100; e.bank = 1; g.anim(e, 7); e.st = 4; g.pairs(e); } if (!e.gone && g.far(e)) g.free(e);
}];
const flight = a => [(g, e) => { e.frame = 0; e.df = 0; e.fl = 2; e.link = g.p; e.f0 = a; e.f4 = -1; g.target = e; }, (g, e) => { g.scene(e); if (e.gone) { if (g.target === e) g.target = g.p; return; } g.quake.push(s16(e.t8e | 0)); g.yawTo.push(e.t90 | 0); }]; // 1001aac0, 1001ab20
const a4 = [(g, e) => { e.frame = 0; e.df = 0; e.fl = 2; e.st = 4; g.target = e; e.trail = Array(5).fill([e.x, e.y, e.z, e.path]); }, (g, e) => { const p = g.p; e.trail.push([p.x, p.y, p.z, p.path]); [e.x, e.y, e.z, e.path] = e.trail.shift(); }]; // 100146d0: camera that follows his way of five ticks ago
const LAST = { 2: 0x3bffffff, 8: 0x777fffff, 10: 0x73ffffff }, WALK = [0x10037c38, 0x10037ca0, 0x10037cd8], a7 = [(g, e) => { // 10016240: end of the level, the camera slows down and he runs on
  const p = g.p; e.u1 = kind(e); e.fl = 2; e.path = p.path; e.df = -2147483648; g.state = 10; g.setScript(0x10037ca0, 1); e.mx = p.mx; e.vx = p.vx; e.ax = e.bx = e.vz = e.mz = e.az = e.bz = 0; e.s98 = 1; g.walk = 1;
}, (g, e) => { // 10016320
  const p = g.p, L = g.level, d = g.diff(e, p)[0]; e.frame = 0; g.target = e; g.want = 0x140; const mid = L === 8 ? -0x400000 : 0; if (L === 8 && e.y > 0x17f0000) e.y -= 0x10000; if (WALK.includes(p.a)) { if (e.z > mid) e.z -= 0x20000; if (e.z < mid) e.z += 0x20000; p.z = e.z; }
  e.mz = 0; g.moveXY(e); e.mx -= L === 10 ? 0x4000 : 0x2000; if (L === 8 ? e.mx <= 0 : e.mx < 1 || (L === 2 ? d > -3 : d >= 5)) e.mx = 0; if (p.x > LAST[L]) g.finish();
}];
for (const L of Object.values(LEVELS)) {
  Object.assign(L.A, { 2: flight(0x100381d8), 3: flight(0x10038210), 4: a4, 6: a6, 7: a7, 8: a8 }); Object.assign(L.O, { 1: o1, 2: o2, 3: o3, 4: o4 }); Object.assign(L.E, { 2: e2, 41: e2, 21: e21, 61: e21, 22: e22, 62: e22, 23: e23, 63: e23, 24: e24, 25: surfaceLine, 26: surfaceLine, 27: e27 });
  for (let i = 11; i < 21; i++) L.E[i] = e11; for (let i = 51; i < 61; i++) L.E[i] = e51;
}
// Sky: 100071a0 and 10016c40; the lower copy is the mirror image between the two edges of the water
const sky = (g, V, part, up, high) => { const u = ((V.a >> 1) + (g.cam.z >> 4)) & 511, y = -69 - Math.trunc(g.cam.y / part) - up + g.cam.high, x = u < 255 ? 256 - u : 512 - u, base = 14 * 65536, put = (yy, h, two) => { V.box(0, yy, x, h, u & 255, 0, base); V.box(x, yy, 256, h, 0, 0, base); if (x < 64 && !two) V.box(x + 256, yy, 64 - x, h, 0, 0, base); }; put(y, high); return [y, put]; };
const api = { X, T, kind, hit, shade, puff, sky, nop, piece, heal, near, gone, inBox, wreck }; if (node) module.exports = api; else root.HercRunShared = api;
})(this);
