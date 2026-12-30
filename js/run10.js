// The things of the river of torment, level 10 (ENG3.DLL 10025700-1002a210).
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { LEVELS } = node ? require('./runner.js') : root.HercRunner, { rnd, F } = node ? require('./run.js') : root.HercRun, { X, T, kind, hit, puff, nop, near, gone, inBox, wreck } = node ? require('./runshared.js') : root.HercRunShared, spinner = (node ? require('./run2.js') : root.HercRun2).A[73][1];
const L = LEVELS[10], A = L.A, MODEL = 0x10000040, LIT = 0x80000005 | 0, SPRITE = -2147483648;
const placed = (g, e) => { e.u1 = kind(e); e.path = g.p.path; e.fl = 0x202; e.df = SPRITE; e.st = 8; e.t = 1; e.hit = 0x1e; }; // start of most of them
const flip = e => { if (e.u1) e.df |= 0x10; };
const play = (g, e) => { g.pairs(e); if (!e.gone) gone(g, e); };
const under = (g, e, code) => { if (g.touch(e, g.p)) { hit(g, e, code); return true; } return false; };
const fling = (e, v, ay, by, x = v >> 1) => { e.my = e.vy = v; e.ay = ay; e.by = by; e.mx = x; e.vx = v >> 1; e.bx = 0x100 - rnd(32); e.ax = 0x100 - rnd(32); e.mz = e.vz = x >> 2; e.az = rnd(0x100); e.bz = rnd(0x100); e.dy = 0; };
const HOT = 0x10039f98, ASH = 0x10039fc0, SPLASH = [0x629c, 0x629d, 0x629e, 0x629f, 0x62a0], splash = (g, e) => { if (e.s98) { e.u1 = rnd(5); g.sfx(SPLASH[e.u1], e); } e.s98 = 0; };

// ---- the river, the bird and the souls ----
A[41] = [(g, e) => { e.st = e.st || 8; e.fl = 0x202; g.fxOn(e, 0x2017); g.anim(e, 0); Object.assign(e, { frame: 0, t: 1, br: 0xfe, mz: 1, c11e: 0, s126: 0, hit: 1 }); }, (g, e) => { // 10025700, 10025770: a bird that drops fire
  if (!e.hit) return; if (e.st === 8) { e.x = g.p.x - 0x1800000; e.y = -0x400000; e.z = rnd(0x100) & 1 ? 0x100000 : -0x100000; e.pal = g.add(0x3f, e.x - 0x400000, e.y, e.z); if (e.pal) e.pal.path = e.path; g.sfx(0x282); e.st = 2; }
  const d = g.diff(e, g.p)[0]; if (d > 600) e.y -= 0x20000; if (d > 0x258) e.st = 0x20; else if (d > 0x19c) e.st = 4;
  if (e.st === 4 && e.s126-- < 0) { if (++e.c11e < 6) { const b = g.add(0x2a, e.x, e.y, e.z); if (b) { g.sfx(0x2a84, e); b.path = e.path; } } e.s126 = 2; }
  const x = e.x; e.x += 0x160000; if (e.pal) { e.pal.x = x - 0xa0000; e.pal.y = e.y; e.pal.z = e.z; } g.pairs(e); if (d > 0x400) { e.hit = 0; if (e.pal) g.free(e.pal); g.free(e); }
}];
A[42] = [(g, e) => { e.st = e.st || 8; Object.assign(e, { c11e: 0, s98: 0, fl: 0x202, df: LIT, br: 0xfe, t: 1, s126: 0x1e, sc: 300, vy: 0xa0000, ay: 0x60000, vz: 0x10000, u1: e.y }); g.anim(e, 1); }, (g, e) => { // 10025960, 100259e0: its fire
  if (e.st & 8) e.st = 2; if (e.st & 2) { const v = T(e.c11e); e.c11e += 0x60; e.y = e.u1 - (v & -64) * 0x400; if (e.c11e > 1999) e.st = 4; }
  if (e.st & 4) { e.y += e.vy; e.hit = g.land2(e) ? 1 : 0; if (e.hit) { e.vz = 0; g.add(0x2b, e.x, e.y, e.z); g.sfx(0xe285, e); g.free(e); return; } } if (e.st & 6) e.z += e.s98 ? e.vz : -e.vz; g.pairs(e);
}];
A[43] = [(g, e) => { e.path = g.p.path; e.fl = 0x202; e.df = LIT; e.br = 0xfe; e.st = 2; e.t = 1; e.u2 = 0; e.hit = 0x1e; g.snap(e); g.anim(e, 3); }, (g, e) => { g.pairs(e); if (e.gone) return; if (!e.u2 && e.i === 10) { g.anim(e, 2); e.i = 0; e.u2 = 1; } under(g, e, 0x30); gone(g, e); }]; // 10025d20, 10025d80: fire on the ground
A[44] = [(g, e) => { Object.assign(e, { fl: 0x202, df: LIT, u2: 0, u0: 0, u1: 1, s126: 0, c11e: 0, t: 1, br: 0, st: 2 }); g.anim(e, 0); }, (g, e) => { // 10025b00, 10025b60: a spirit circling around him
  const p = g.p, d = g.diff(e, p)[0], a = e.c11e &= 0xfff; e.br = d < 0 ? 0x94 : 0x94 - (d * 0x5765 >> 16); if (e.br < 0) e.br &= 0xffff; if (e.u2 > 0xffffff) e.st = 4; if (e.u2 < 1) e.st = 2; if (e.st & 2) e.u2 += 0x20000; if (e.st & 4) e.u2 -= 0x20000;
  e.z = p.z - (T(a) & -32) * 0x800; e.x = p.x - (T(a + 1024) & -32) * 0x800 + e.u2; e.y = p.y - (T(2 * a) & -128) * 0x200 - 0x400000; e.c11e = a + 0x20 & 0xfff; g.pairs(e);
}];
A[45] = [(g, e) => { Object.assign(e, { fl: 0x202, df: LIT, br: 0xfe, u2: 0, s126: 0x1c, c11e: 0, t: 1, st: 2, x: g.p.x + 0x9000000 }); g.anim(e, 1); }, nop]; // 10025cb0
A[67] = [(g, e) => { Object.assign(e, { fl: 0x202, path: g.p.path, df: 0x80000007 | 0, br: 0xb4, st: 2, t: 1, u2: 0, hit: 0x1e }); g.anim(e, 0); e.frame = 0x47; }, (g, e) => { e.br -= 15; e.sc -= 8; if ((e.br & 0xffff) < 0x1f) g.free(e); }]; // 10025e30: what the souls leave behind
A[46] = [(g, e) => { // 10025ec0: four flying souls
  e.st = e.st || 8; Object.assign(e, { u1: 4, frame: 0, fl: 2, hit: 0, c11e: 0x180, t: 1, s98: 0x40, s126: 10, u2: 100 }); g.kidsNew(e);
  for (let i = 0; i < 4; i++) { const k = g.kidAdd(e, 0x29, i * e.c11e * F + e.x, (2 - i) * e.s98 * 0x8000 + e.y, [0, 1, 2, 1][i] * e.s98 * F + e.z); if (!k) continue; g.anim(e, 0); k.a = e.a; k.y -= 0x400000; Object.assign(k, { t: 1, fl: 2, st: 8, dx: 255, dz: 255, df: 0x80000004 | 0, br: 0xfe, sc: 0x180, i: k.i + rnd(10), u0: 0, u1: rnd(16) + 0x18, u2: rnd(F), cb: rnd(F) & 255, mx: rnd(0x80000) + 0x10000, ax: rnd(0x4000) + 0x2000, vx: 0, az: rnd(0x4000) + 0x2000, mz: 0, vz: 0x60 - rnd(32), vy: 0x40 - rnd(16), ay: rnd(0x4000) + 0x2000, my: rnd(0x10000) + 0x20000 }); }
}, (g, e) => { // 10026340
  if (e.path !== g.p.path) { g.free(e); return; } (e.kids || []).forEach((k, i) => { if (!i && e.u2-- < 0) { e.u1 = rnd(4); g.sfx(0xe28e + e.u1, k); e.u2 = 100; } const q = g.add(0x43, k.x + 0x100000, k.y, k.z); if (q) q.path = e.path; g.pairs(k); const a = k.u2; k.x -= k.mx; k.y = (T((a & 0x7ff) * 2 + 1024) * k.vy - 0x40000) * 16; k.u2 = a + 0x20 & 0xfff; k.z = T(a) * k.vz * 16; if (k.y < -0x1000000) k.dy = 0; if (k.y > 0xa0000) k.dy = 255; if (g.diff(k, g.p)[0] < -0x80) k.x = g.p.x + 0x9000000; });
  if (g.surf(g.p) === 0xff86) g.free(e);
}];
A[47] = [(g, e) => { Object.assign(e, { u2: 1, fl: 0x202, df: LIT, st: 8, t: 1, hit: 0x1e }); g.snap(e); g.anim(e, 3); e.c11e = 2; if ((e.path === 3 || e.path === 4) && e.x > 0x74000000) { e.y += rnd(0x80) - rnd(0x40); e.sc = 0x100 - rnd(32); } }, (g, e) => { // 10026550, 10026600: a soul rising out of the river
  e.y -= 0x8000 + rnd(0x8000); g.pairs(e); if (e.gone) return; if (e.st & 8 && e.y < -0x600000) { g.sfx(0xe28f, e); e.st = 2; } if (e.st & 2) { g.anim(e, 4); e.i = 0; e.st = 4; } if (e.st & 4 && e.i > 10) g.free(e);
}];
// ---- rocks and pillars ----
const crumbs = (g, n, at, set, dx, dz) => wreck(g, n, 0x3b, at, set, dx, dz);
A[48] = [(g, e) => { e.df |= MODEL; Object.assign(e, { fl: 0x202, st: 8, s98: 1, u2: 0, hit: 0, c11e: 1, dy: 0, my: 0x1e0000, mx: 0, mz: 0xf0000, vy: 0, ay: 0x20000, by: 0xffff, t: 10, hitGround: 0, frame: 2, ry: 0x100, sc: 0x200, br: 0xfe, u1: 1, u0: rnd(16) + 0x60 }); e.y -= 0x4000000; }, (g, e) => { // 100266a0, 10026770: a falling rock
  const d = g.diff(e, g.p); if (d[0] < 0x484 && e.c11e) { for (let i = 0; i < 5; i++) { const z = X(rnd(15) - rnd(15)) + e.z, y = X(rnd(32) - rnd(32)) + e.y, k = g.add(0x3b, X(rnd(20) - rnd(20)) + e.x, y, z); if (k) { k.my = k.vy = X(20 - rnd(16) + rnd(16)); Object.assign(k, { vx: 0, vz: 0, bank: 4, by: 0x8000, i: 0, mx: 0, mz: 0, sc: rnd(0x40) + 0x100, br: 0xa0, dy: 0 }); } } e.c11e = 0; }
  if (d[0] < 1000 && !e.hit) { g.sfx(0x6280, e); e.st = 4; e.hit = 1; } if (near(d[2], 0x20) && near(d[0], 0x20) && d[1] < 0x20) hit(g, e, 0x31);
  if (e.st & 4) { e.ry += e.u0; if (e.hitGround) { e.u0 >>= 1; if (e.u1) { g.sfx(0xe281, e); e.u1 = 0; } if (e.s98 === 1) { puff(g, e.x - 0x800000, e.y, e.z); wreck(g, 4, 0x4002, () => [e.x, rnd(0x200000) + e.y, rnd(0x200000) + e.z], (k, n) => { if (n === 3) e.s98 = 0; }); } } if (g.bounce2(e)) { e.u0 = 0; e.st = 2; e.frame = 3; } } gone(g, e);
}];
A[59] = [(g, e) => { placed(g, e); e.sc = 0x100; e.frame = 0xd4; e.rz = 0xc0; const v = rnd(0x200000) + 0x200000; fling(e, v, rnd(0x8000) + 0x8000, rnd(0x80) + 0x100); e.s98 = 1; }, (g, e) => { // 10028240, 10028390: crumbs, drops of the river
  if (e.a === HOT && e.hitGround) { e.a = ASH; e.i = 0; } if (e.a === ASH && g.pairs(e)) { g.free(e); return; } if (e.gone) return; if (e.hitGround) splash(g, e); g.bounce(e); gone(g, e);
}];
A[65] = [(g, e) => { e.fl = 2; e.df = SPRITE; e.st = 2; fling(e, rnd(0x100000) + 0x100000, rnd(0x10000) + 0x10000, rnd(0x80) + 0x100); e.s98 = 1; e.u0 = 1; e.hit = rnd(0x40); }, (g, e) => { // 10028f20, 10029040
  if (e.u1 && e.a === HOT) { g.pairs(e); if (e.gone) return; } if (e.hitGround) splash(g, e); if (g.bounce(e)) e.rx = e.ry = e.rz = 0; gone(g, e);
}];
A[52] = [(g, e) => { Object.assign(e, { fl: 0x40202, st: 2, u1: 0x400000, ry: 0x200, sc: 0x300, t: 0, br: 0xfe, s126: 0, hit: 1 }); e.df |= 0x10000000; }, (g, e) => { // 10027130, 10027180: a raft that rocks under him
  e.frame = 1; const p = g.p, d = g.diff(e, p); e.rz = T(e.s126) >> 8; e.s126 = e.s126 + 0x20 & 0xffff; if (p.y < 0x400000) { if (e.rz < 0) e.rz += 2; if (e.rz > 0) e.rz -= 2; if (e.rx < 0) e.rx += 2; if (e.rx > 0) e.rx -= 2; }
  else if (near(d[0], 0x94)) { if (!e.t) { e.u1 = 0x500000; if (e.y > 0x6bffff) e.t = 1; } else e.u1 = 0x400000; e.rx = -(d[0] >> 2); if (near(d[2], 0x54)) e.rz += d[2] >> 2; } if (e.y < e.u1) e.y += e.hit * 0x40000; if (e.u1 < e.y) e.y -= (e.hit & -2) * 0x8000; gone(g, e);
}];
A[53] = [(g, e) => { placed(g, e); e.hit = 0; e.sc = 0x200; g.snap(e); e.y -= 0x400000; e.frame = 0xaf; flip(e); }, (g, e) => { // 100272e0, 10027370: a pillar that falls across the way
  if (e.st & 8 && g.diff(e, g.p)[0] < 0x300) { g.sfx(0xe287, e); for (const [y, w] of [[0x200000, 0x80], [0x600000, 0x80], [0x800000, 0x80], [0xc40000, 0x20]]) { const z = X(rnd(w) - rnd(w)) + e.z, k = puff(g, e.x - 0x400000, e.y - y - rnd(0x200000), z); if (k) { k.br = 0x80; k.df = LIT; } } e.st = 4; e.br = 0xfe; }
  if (e.st & 4) { e.br = Math.max(0x80, e.br - 0x20); if (e.u1 < 2) { e.rz += e.u1 ? -e.hit : e.hit; if (++e.hit > 0x10) e.hit = 0x10; if (e.u1 ? e.rz < -0xff : e.rz > 0xff) e.st = 2; } }
  if (e.st & 2) { g.sfx(0xe288, e); e.frame = 0; if (e.u1) e.z -= 0x1c40000; const k = g.add(0x36, e.x, e.y - 0x600000, e.z + 0xe00000); if (e.u1) { if (k) k.df |= 0x10; e.z += 0x1000000; } for (let i = 0; i < 4; i++) { const q = g.add(0x37, e.x, e.y - 0x600000, X(rnd(0x80)) + e.z); if (q && e.u1) q.df |= 0x10; }
    crumbs(g, 12, () => { const z = X(rnd(0x130)) + e.z; return [e.x, e.y - rnd(0x400000), z]; }, o => { const v = rnd(0x200000) + 0x400000; o.my = v; o.mx = v >> 2; o.mz = v >> 4; }, undefined, e.u1 ? [255, 255, 255, 255] : undefined); e.st = 0x80; } gone(g, e);
}];
const part = (frame, n, back, shift, sc) => [(g, e) => { placed(g, e); if (sc) e.sc = sc; g.snap(e); e.frame = frame; e.rz = 0xc0; const v = rnd(0x200000) + 0x200000; fling(e, v, rnd(0x10000) + 0x10000, rnd(0x80) + 0x100, v >> shift); if (back) e.dx = 255; g.anim(e, n); }, (g, e) => { if (!g.bounce(e)) g.pairs(e); if (!e.gone) gone(g, e); }];
A[54] = [part(0xb1, 0, 0, 3, 0xfa)[0], (g, e) => { if (!g.bounce(e)) { e.rz += 0x10; if (e.hitGround) puff(g, e.x - 0x400000, e.y, e.z); g.pairs(e); if (e.gone) return; } under(g, e, 0x33); gone(g, e); }]; // 100279f0, 10027b50: the head of the pillar
A[55] = [part(0xb2, 1, 1, 3)[0], (g, e) => { if (!g.bounce(e)) { e.rz += 0x10; g.pairs(e); } if (!e.gone) gone(g, e); }]; // 10027c10, 10027d70
A[56] = [part(0xb3, 2, 1, 3)[0], (g, e) => { if (!g.bounce(e)) g.pairs(e); if (!e.gone && e.x < g.p.x - 0x400000) g.free(e); }]; // 10027db0, 10027f10
A[57] = part(0xb3, 3, 1, 1, 0x200); A[58] = part(0xb3, 4, 0, 1); // 10027f50, 100280f0, 100280b0
A[69] = [(g, e) => { // 10029140: a thorn wheel that only the strong can break; the listing shows steps of 0x80000, the code (100292d4) adds 0x200000 and so stops after one
  e.u1 = kind(e); e.st = e.st || 8; e.df |= 0x10000640; Object.assign(e, { frame: 0, fl: 2, hit: 8, c11e: 0x20, t: 0x1e, s98: 1 }); g.kidsNew(e); const k = g.kidAdd(e, 0x2a, e.x, e.y, e.z); if (k) { k.df |= MODEL; Object.assign(k, { frame: 7, fl: 2, u0: rnd(20) + 20, u1: 0, t: 0x1e, st: 2, dx: 255, dz: 0, sc: 0x200, br: 0xfe, my: 0x40000, mx: rnd(0x40000) + 0x60000, mz: rnd(0x40000) + 0x40000, ax: rnd(0x4000) + 0x2000, az: rnd(0x4000) + 0x2000, vx: 0, vz: 0 }); }
}, (g, e) => { // 100292f0
  const p = g.p; for (let i = 0; i < (e.kids || []).length; i++) { const k = e.kids[i];
    if (e.s98) { g.sfx(0x2aa3, k); e.s98 = 0; } k.rx += k.t; if (k.st === 0x20) { if (k.u0-- < 0) k.st = 2; } else { if (k.st & 2) { k.u1 -= 8; if (k.u1 >>> 0 <= rnd(16) - 0x20 >>> 0) k.st = 4; } if (k.st & 4 && (k.u1 += 8) > -1) { k.u0 = rnd(0xa0); k.st = 0x20; k.u1 = 0; } }
    const z = k.z >> 16, c = g.map.surface(k.x >> 16, k.y >> 16, k.z < 1 ? z - e.c11e : z + e.c11e, e.path); if (c === 0x5e) k.dz = 0; if (c === 0x5d) k.dz = 255;
    if (inBox(g, k)) { hit(g, e, 0x26); if (g.power) { puff(g, e.x - 0x400000, e.y, e.z); if (e.u1 && e.path === 0 && !(g.stat.vases & 2)) { const v = g.add(8, p.x, p.y, p.z); if (v) { v.path = e.path; g.anim(v, 5); } } g.sfx(0xe2a8, k); wreck(g, 16, 0x4004, () => { const z = X(rnd(0x100) - rnd(0x100)) + p.z; return [p.x + 0x800000, p.y - X(rnd(0x80)), z]; }, (o, i) => { o.my = o.vy = X(rnd(4) + 16); o.by = 0x28000; o.mx = o.vx = X(rnd(8) + 30); o.ax = 0; o.bx = 0x100; o.az = rnd(32); o.mz = 0x1e0000; o.frame = i & 3 ? 12 : 11; }, [0, 0, 0, 0]); g.free(e); return; } }
    g.snap(k); k.y -= 0x360000; g.moveZ(k); g.moveXY(k); if (k.x < p.x - 0xc40000) { g.kidDrop(e, k); g.free(k); }
  } gone(g, e);
}];
const SIZE = [0x40, 0x40, 0x80, 0xc0, 0x100, 0x140, 0x100, 0xc0, 0x80, 0x40]; A[70] = [(g, e) => { // 100297d0: a rain of twenty rocks
  Object.assign(e, { u1: 20, u2: 0x20000, s98: 1, c11e: 100 }); g.kidsNew(e); for (let i = 0; i < 20; i++) { const k = g.kidAdd(e, 0x2b, e.x - i * 0x800000, -0x1800000, X(rnd(0x100) - rnd(0x100)) + e.z); if (k) { k.df |= MODEL; Object.assign(k, { frame: 7, fl: 2, u0: 1, u1: 0, t: 0x1e, s98: 1, u2: 0x20, sc: SIZE[i % 10], st: 8, dx: 255, dz: 0, my: 0x1e0000, mx: 0, mz: 0xf0000, vy: 0, ay: 0x20000, by: 0xffff }); } }
}, (g, e) => { // 10029a10
  if (g.state === 6) g.shake = 0; else if (e.c11e-- > 0) for (let i = 0; i < 3; i++) { g.shake = e.u2 >> 16; e.u2 += 0x20000; if (e.u2 > 0x80000) e.u2 = -0x80000; }
  for (const k of e.kids || []) { if (e.s98) { g.sfx(0x2a7); e.s98 = 0; } const d = g.diff(k, g.p); if (k.st & 8) { if (k.u0 === 1) { wreck(g, 3, 0x4002, () => [k.x, k.y, k.z], o => Object.assign(o, { my: 0x1e0000, mx: 0, mz: 0, vy: 0, ay: 0x20000, by: 0xffff })); k.u0 = 0; } if (d[0] < 700) k.st = 4; }
    if (k.st & 4) { k.ry += k.u2 * 2; k.rx += k.u2 >> 1; k.rz += k.u2 >> 1; if (k.hitGround) { k.u2 >>= 1; if (k.s98 === 1) { const n = { 0x140: 0xe2a4, 0x100: 0xe2a5, 0xc0: 0xe2a6 }[k.sc]; if (n) g.sfx(n, k); if (k.sc > 0x80) puff(g, k.x - 0x800000, k.y, k.z); wreck(g, 2, 0x4002, () => { const z = rnd(0x200000) + k.z; return [k.x, rnd(0x200000) + k.y, z]; }, nop); k.s98 = 0; } } if (g.bounce2(k)) k.u2 = 0; if (inBox(g, k, d)) hit(g, e, 0x34); /* where it was before this step */ } } gone(g, e);
}];
A[71] = [(g, e) => { e.df |= MODEL; Object.assign(e, { fl: 0x400202, frame: 10, ry: 0x200, sc: 0x180, c11e: 0, s98: 1, br: 0xfe }); e.y -= 0x600000; }, (g, e) => { // 10029e50, 10029ea0: a gate that lifts, with falling water
  if (g.diff(e, g.p)[0] < 0x200) { g.map.scroll(0, 0, -1); if (e.s98) { g.sfx(0x2a2, e); wreck(g, 16, 0x4002, () => { const z = X(rnd(0x100) - rnd(0x100)) + e.z; return [e.x, e.y - X(rnd(0x40)) - 0x800000, z]; }, o => { o.br = 200; o.my >>= 1; o.mx >>= 4; }, [255, 0, 255, 0, 255, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0], [0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0]); e.s98 = 0; } e.y -= X(rnd(4)) + 0x8000; } gone(g, e);
}];
A[72] = [(g, e) => { e.fl = 0x202; e.bank = 0; e.df |= MODEL; e.st = 8; e.frame = 15; e.t = 1; g.snap(e); e.ry = 0x200; e.y += 0x200000; }, spinner]; // 1002a040, 1002a090
A[73] = [(g, e) => { e.fl = 0x202; e.df |= MODEL; e.bank = 0; e.st = 8; e.u1 = kind(e); e.frame = [13, 14, 16][e.u1] || e.frame; e.sc = 300; e.t = 1; g.snap(e); e.ry = 0x200; }, (g, e) => { gone(g, e); }]; // 1002a180, 10013e00

// ---- those who wait beside the way ----
const COAT = 3; const thug = (g, e) => { placed(g, e); g.snap(e); g.nextAnim(e); }; // the four coats of 1c differ only in the palette, which the PC version does not use
A[49] = [(g, e) => { placed(g, e); e.br = 0xfe; g.fxOn(e, 0x2017); g.snap(e); g.nextAnim(e); g.anim(e, 0); e.s126 = 1; e.c11e = rnd(COAT); flip(e); }, (g, e) => { // 10026b80, 10026c60: walks up and strikes
  const d = g.diff(e, g.p)[0]; if (e.st & 8) { e.x -= 0x60000; if (d < 0x140) e.st = 2; } if (e.st & 2) { g.anim(e, 1); e.i = 0; e.st = 4; } if (e.st & 4 && e.i === 5) { g.anim(e, 2); e.i = 0; e.st = 0x80; } g.pairs(e); if (e.gone) return; under(g, e, 4); g.snap(e); gone(g, e);
}];
A[50] = [(g, e) => { thug(g, e); g.anim(e, 0); flip(e); }, (g, e) => { const d = g.diff(e, g.p)[0]; if (e.st & 8) { e.x -= 0x20000; if (d < 0x140) e.st = 2; } if (e.st & 2) e.st = 4; if (e.st & 4 && e.i === 5) e.st = 0x80; under(g, e, 4); play(g, e); }]; // 10026d50, 10026de0
L.call[3] = (g, e) => { const k = g.add(0x44, e.x, e.y, e.z); if (k && e.u1) k.df |= 0x10; }; // 10026eb0: his blow
A[68] = [(g, e) => { Object.assign(e, { path: g.p.path, fl: 0x202, df: LIT, br: 0x40, st: 2, t: 1, u2: 0, hit: 0x1e }); g.anim(e, 7); }, (g, e) => { if (g.pairs(e)) g.free(e); if (!e.gone) gone(g, e); }]; // 10026af0, 10026b40
A[51] = [(g, e) => { thug(g, e); g.anim(e, 4); e.s98 = 1; e.u2 = 1; flip(e); e.c11e = rnd(COAT); e.y = -0x1800000; }, (g, e) => { // 10026f00, 10026fe0: jumps down in front of him
  const d = g.diff(e, g.p)[0]; if (e.st & 8 && d < 0x3c4) e.st = 4; if (e.st & 4) { if (e.u2) { g.sfx(0x62a1, e); e.u2 = 0; } e.y += 0x120000; if (g.land(e)) { g.sfx(0x629b, e); e.st = 2; } } if (e.st & 2) { g.anim(e, 5); e.i = 0; e.st = 0x80; } if (e.st & 0x80 && e.i === 0x10) { g.anim(e, 2); e.i = 0; e.st = 0x20; } if (under(g, e, 0x2f) && e.s98) { g.sfx(0x6282, e); e.s98 = 0; } play(g, e);
}];
A[61] = [(g, e) => { placed(g, e); e.sc = 0x100; e.br = 0x80; e.df = 0x80000600 | 0; g.snap(e); g.anim(e, 1); flip(e); }, (g, e) => { // 100287b0, 10028840: a mouth in the wall that spits fire
  g.pairs(e); if (e.gone) return; e.br = 0x80; if (e.i === 9) { const k = g.add(0x3e, e.x, e.y - 0x200000, e.z + (e.u1 ? 0x400000 : -0x400000)); if (k) { k.path = e.path; if (e.u1) { k.rz += 0x200; k.df &= ~0x10; } } } under(g, e, 2); gone(g, e);
}];
A[62] = [(g, e) => { e.st = e.st || 2; e.fl = 0x202; e.df = LIT; e.rz = -0x100; g.anim(e, 2); }, (g, e) => { g.pairs(e); if (e.gone) return; const d = g.diff(e, g.p); if (near(d[2], 0x40) && near(d[0], 0x30) && d[1] < 0x1e) hit(g, e, 0x2e); if (e.i === 7) g.free(e); }]; // 10028960, 100289a0
A[63] = [(g, e) => { e.st = e.st || 2; e.fl = 0x202; e.df = LIT; e.br = 0xfe; g.anim(e, 3); }, (g, e) => { g.pairs(e); }]; // 10028a40: the glow of the bird
A[64] = [(g, e) => { e.st = e.st || 8; e.fl = 0x202; e.df = 0x90000640 | 0; e.frame = 6; e.br = 0x80; g.snap(e); e.y += 0xc0000; }, (g, e) => { // 10028a90, 10028ae0: a bone pillar that breaks when touched
  if (e.path !== g.p.path) { g.free(e); return; } const d = g.diff(e, g.p); if (e.st & 8 && near(d[2], 0x3c) && near(d[0], 0x10) && d[1] < 0x1e) { puff(g, e.x, e.y, e.z); e.st = 2; e.frame = 0; hit(g, e, 0x32); }
  if (e.st & 2) { g.sfx(0xe286, e); wreck(g, 8, 0x41, () => [e.x, e.y - X(rnd(0x40)), e.z], (o, i) => { o.frame = 0x136 + i; const v = rnd(0x200000) + 0x300000; o.my = v; o.sc = 0x80; o.mx = o.mz = v >> 2; }); crumbs(g, 12, () => { const z = X(rnd(0x40) - rnd(0x40)) + e.z; return [e.x, e.y - X(rnd(0x60)), z]; }, (o, i) => { o.my = 0x400000; o.mx = 0x200000; o.mz = 0x80000; o.br = 0x80 - rnd(0x40); o.dy = 0; o.sc = 0x100 - rnd(100); o.frame = [0x138, 0x13b, 0x13d, 0x13c][i & 3]; }, [0, 0, 0, 0], e.u1 ? [255, 255, 255, 255] : undefined); e.st = 4; } gone(g, e);
}];
A[66] = [(g, e) => { e.fl = 0x202; e.df = LIT; e.br = 0xfe; g.snap(e); g.anim(e, 4); }, (g, e) => { if (g.pairs(e)) g.free(e); }]; // 100279a0
A[60] = [(g, e) => { e.u1 = e.src ? kind(e) : ((g.recs[e.path] || [])[0] || { f: 0 }).f & 255; e.path = g.p.path; e.fl = 0x202; e.df = SPRITE; e.c11e = 0; }, (g, e) => { // 100284a0, 100284f0: he falls into the river
  const p = g.p; e.frame = 0; g.target = e; p.mx = p.vx = 0; if (p.y <= 0xa9ffff) return; p.x = (e.x >> 23) * 0x800000; p.s126 = 1; if (g.state === 6) return;
  crumbs(g, 24, () => { const z = X(rnd(16) - rnd(16)) + p.z; return [X(rnd(4) - rnd(4)) + p.x, p.y - 0x100000, z]; }, o => { const v = rnd(0x400) + 0x100000; o.my = o.vy = v; o.mx = v >> 2; o.mz = v >> 4; o.bank = 4; o.by = 0x18000; o.a = HOT; o.i = 0; o.bx *= 2; o.sc = rnd(0x40) + 0x80; o.br = rnd(0x40) + 0x80; o.dy = 255; o.u1 = 1; o.frame = 0x152; }, [0, 255, 0, 255], e.u1 ? [255, 255, 255, 255] : undefined); g.die();
}];
if (node) module.exports = L;
})(this);
