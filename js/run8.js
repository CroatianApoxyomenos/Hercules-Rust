// The things of the burning Thebes with the cyclops, level 8 (ENG3.DLL 10001aa0-100071a0).
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { LEVELS } = node ? require('./runner.js') : root.HercRunner, { rnd, F } = node ? require('./run.js') : root.HercRun, { X, T, kind, hit, shade, puff, sky, nop, near, gone, inBox, wreck } = node ? require('./runshared.js') : root.HercRunShared;
const L = LEVELS[8], A = L.A, O = L.O, MODEL = 0x10000040, same = (g, e) => e.path === g.p.path;
const quakes = (g, e) => { for (let i = 0; i < 3; i++) { g.shake = e.u2; e.u2 += 2; if (e.u2 > 8) e.u2 = -8; } };

// ---- the cyclops ----
const step = (g, b) => { b.bank = b.a === 0x10033100 || b.a === 0x100331b0 ? 7 : 5; g.pairs(b); };
A[41] = [(g, e) => { Object.assign(e, { s98: 0x50, mz: 0x50, fl: 0x202, df: -2147483648, mode: 6, zs: 0x7fa, t: 0, u2: 0, c11e: 0, u1: 0, my: 0, mx: 1, u0: 1 }); g.nextAnim(e); e.frame = 0x2c; }, nop]; // 10003200
L.start = g => { const p = g.p, far = g.add(0x3c, 0xa20000, 0x1c60000, 0, p.path); if (far) far.path = p.path; const b = g.boss = g.add(0x29, 0xa20000, 0x1c60000, 0, p.path); g.turn = g.turn | 0; g.wasCam = g.nowCam = g.cam.x; if (b) { b.x = p.x + 0x6800000; b.st = 0x42; g.anim(b, 4); } }; // 10003290
L.order = (g, c) => { const b = g.boss; if (!b) return; if (c === 0x53) b.st = 0x42; if (c === 0x54) { b.st = 0x44; g.anim(b, 5); } if (c === 0x57) { b.st = 0x41; g.anim(b, b.u0 ? 2 : 0); } if (c === 0x5b) { b.st = 0x43; g.anim(b, 8); } }; // 10017ae0
const HOME = [0xf, 0x21, 0x94, 0x72, 0x2b, 0x4d, 0xa7, 0x36];
L.tick = g => { // 10003610: he stays a fixed way ahead, the ground codes tell him when to stamp, to throw and to hit
  const b = g.boss, p = g.p; let d = g.nowCam - g.wasCam; if (d < -0x180) d = 0; if (b.x > 0x7f7fffff) { b.path = p.path + 1; b.x = 0; } b.x += X(d);
  if (b.st === 0x41) { b.mx = 1; step(g, b); for (const [u, a, c, n] of [[0, 0x36, 0x3a, 1], [1, 0x5b, 0x5f, 0]]) if (b.u0 === u) { if (b.frame === a) b.c11e = 1; if (b.frame === c) { b.c11e = 2; b.u0 = n; g.anim(b, 1); b.st = 0x45; } } }
  if (b.c11e === 1 || b.c11e === 2) { if (b.mz) { quakes(g, b); b.mz--; } } else { b.mz = 0x50; g.shake = 0; }
  if (b.st === 0x42 || b.st === 0x45) { b.mx = 1; if (b.st === 0x42) b.c11e = 0; step(g, b); if (HOME.includes(b.frame)) g.anim(b, 4); if (b.frame === 0xc) { const n = g.turn; g.turn = (g.turn + 1) % 3; b.s98++; g.anim(b, [3, 6, 7][n]); } }
  if (b.st === 0x44) { step(g, b); if (b.frame === 0x20 && !g.block) { g.block = g.add(0x38, b.x + 0x1000000, b.y, b.z - 0x400000); } if (b.frame === 0x2b) b.st = 0x42; }
  if (b.st === 0x43) { step(g, b); if (b.frame === 0xa1 && b.mx) { b.mx = 0; g.add(0x30, b.x, b.y - 0x1800000, b.z + 0x800000, b.path); } if (b.frame === 0xa7) { g.anim(b, 1); b.st = 0x42; } }
  if (g.state === 6 && b.st !== 0x47) { b.st = 0x47; b.bank = 7; g.anim(b, 1); } if (b.st === 0x47) { b.mx = 1; g.pairs(b); }
};
L.camera = g => { g.wasCam = g.nowCam; g.nowCam = g.cam.x; }; // 1001b9f0
L.call[3] = (g, e) => { const b = g.boss, n = [0x211, 0x212, 0x22c, 0x22d][b.my]; if (n) g.sfx(n); if (++b.my > 3) e.my = 0; }; // 10006f70: his voice
A[60] = [(g, e) => { Object.assign(e, { fl: 0x202, df: -2147483648, mode: 6, zs: 0x7da, t: 0, u2: 0, c11e: 0, u1: 0, u0: 0, frame: 0 }); g.fxOn(e, 0x2002); e.x = g.p.x + 0x6800000; }, (g, e) => { // 10004b60: the picture of the town far away
  let d = g.nowCam - g.wasCam; if (d < -0x80) d = 0; if (e.x > 0x7f7fffff) { e.x = 0; e.path = g.p.path + 1; } e.frame = 0xf0; e.x += X(d);
}];

// ---- houses ----
const DOWN = [0, -0x80, -0x100, -0x10b], STORE = [[0, 1, 1], [-0x800000, 0xb, 1], [-0x1000000, 2, 0], [-0x11b0000, 3, 0]];
const middle = e => { e.x = (e.x >> 23) * 0x800000 + 0x400000; e.z = (e.z >> 23) * 0x800000 + 0x400000; e.mx = e.x; e.mz = e.z; };
const floors = (g, e, set) => { g.kidsNew(e); STORE.forEach(([y, frame, t], i) => { const k = g.kidAdd(e, 0x29, e.x, e.y + y, e.z); if (!k) return; Object.assign(k, { cb: 1, fl: 2, frame, t, dx: 0, dz: 0, my: 0xc00000, mx: 0xc00000, mz: 0, vy: 0x100, ay: 0x30000, by: 0, ax: 0, bx: 0, dy: 0, u0: i ? 1 : 0, u1: 1 }); k.df |= MODEL; set(k, i); }); };
const tower = s => [(g, e) => { // 10001aa0 (falls to the left, s = -1), 10002580 (to the right)
  Object.assign(e, { hit: 0, c11e: 0, s126: 0, fl: 2, u0: -4, u2: 0, t: 0, u1: kind(e), st: 2 }); middle(e); floors(g, e, (k, i) => { k.u2 = i ? 0 : 1; if (i) k.vy = 0x900; if (i === 3) Object.assign(k, { frame: s < 0 ? e.u1 ? 0x2a : 3 : e.u1 ? 0x33 : 0x28, dz: 255, my: 0x1200000, mx: 0x1200000, mz: 0x200000, vz: 0, vy: 0x2300, az: 0, bx: 0 }); });
}, (g, e) => { // 10001fe0, 10002ac0
  if (!e.kids || !e.t && (!g.boss || g.boss.c11e !== 1)) { gone(g, e); return; } e.t = 1; const p = g.p, tops = s < 0 ? [3, 0x2a] : [0x28, 0x33], stop = s < 0 ? [0xdac, 0xc00, 0xc00, 0xdac][e.u1] || 0xc00 : [0x258, 0x400, 0x400, 0x258][e.u1] || 0x400;
  for (let i = 0; i < (e.kids || []).length; i++) { const k = e.kids[i]; const d = g.diff(k, p); if (g.near(k, p, 0x80)) hit(g, e, 2);
    if (e.st === 0x20) { const r = g.bounce2(k); if (s > 0 && !r) k.rz--; if (k.hitGround && !r) { if (k.t !== 1) { if (s < 0 && tops.includes(k.frame)) g.sfx(0xe205, k); if (i === 3) puff(g, k.x - 0x800000, k.y, k.z + s * 0x600000); k.t = 1; }
        if (k.u2 !== 1) { if (s > 0 && tops.includes(k.frame)) g.sfx(0xe205, k); wreck(g, 6, 0x4003, () => s < 0 ? [k.x, k.y + X(rnd(32)), k.z + X(rnd(32))] : [k.x, k.y - X(rnd(32)), k.z + X(rnd(128))], (o, j) => { const v = rnd(0x300000) + 0x300000; o.my = o.mx = v; o.mz = v >> 1; if (!j) o.u0 = 1; o.br = s < 0 ? rnd(32) + 0x80 : 0x80 - rnd(64) + rnd(64); }); k.u2 = 1; } } if (s > 0 && k.x < p.x - 0x2580000) { g.kidDrop(e, k); g.free(k); } }
    else { if (d[0] < (e.u1 + 7) * 0x80) e.st = 4; if (e.st & 4) { if (!e.s126 && (s < 0 ? tops.includes(k.frame) : k.frame === 0x33)) { g.sfx(0x6204, k); e.s126 = 1; } const u = e.hit = e.hit + s * 6 & 0xfff; if (s < 0 ? u < 0xe11 : u > 399) k.u0 = 0;
      const v = e.u1 === 1 || e.u1 === 2 ? 0 : (e.u1 === 0) === (s < 0) ? -u : u, l = DOWN[e.u2], c = l * T(u + 1024) >> 12; k.rz = u >> 2; k.rx = v >> 2; k.z = X(-l * T(u) >> 12) + e.z; k.y = X(c * T(v + 1024) >> 12) + e.y; k.x = X(c * T(v) >> 12) + e.x; e.u2 = e.u2 + 1 & 3; if (s < 0 ? u <= stop : u >= stop) e.st = 0x20; } }
  } gone(g, e);
}];
A[43] = tower(-1); A[46] = tower(1);
A[69] = [(g, e) => { // 100062f0: a house that falls towards him
  Object.assign(e, { hit: 0, c11e: rnd(12) + 8, s126: 0, fl: 2, u0: 0, u2: 0, u1: kind(e), st: 4 }); middle(e); floors(g, e, (k, i) => { k.u2 = 1; if (i !== 3) return; k.fl = 0x400002; k.dz = 255; if (e.z > 0x15e0000) { k.frame = 4; k.y -= 0x410000; } if (e.z < 0) k.frame = 0x28; if (e.z < -0x1000000) { k.frame = 0x29; k.y -= 0x410000; } });
}, (g, e) => { // 100067d0, 100066c0
  if (g.p.x > 0x1000000) e.u0 = 1; if (e.u0) for (const k of e.kids || []) {
    if (e.st & 4) { if (!e.s126 && k.frame === 3) { g.sfx(0x6204, k); e.s126 = 1; } if (k.u2) { puff(g, k.x - 0x800000, k.y + X(rnd(64)), k.z + X(rnd(64))); wreck(g, 3, 0x4003, () => [k.x - 0x800000, k.y + X(rnd(32)), k.z + X(rnd(32))], o => { const v = rnd(0x100000) + 0x100000; o.my = o.mx = v; o.mz = v >> 1; o.ay >>= 1; o.br = rnd(32) + 0x80; o.sc = 0x80 - rnd(64); }, [255, 255, 255, 255]); k.u2 = 0; }
      e.hit -= e.c11e; const u = e.hit, l = DOWN[e.t]; k.rx = -(u >> 2); k.z = e.z; k.y = X(l * T(u + 1024) >> 12) + e.y; k.x = X(-l * T(u) >> 12) + e.x; e.t = e.t + 1 & 3; if (u < -900) e.st = 0x20; }
    if (e.st & 0x20) { const r = g.bounce2(k); if (k.hitGround && !r && e.s126) { g.sfx(0xe205, k); e.s126 = 0; } } } gone(g, e);
}];
const TILE = 0x10034f98; A[57] = [(g, e) => { // 10003ef0: the road sinks, plate by plate
  if (!e.st) e.st = 8; e.frame = 0; e.fl = 0x40002; e.df |= MODEL; e.hit = 0; e.c11e = 6; e.s98 = 1; e.u2 = 0; g.kidsNew(e); for (let i = 0; i < 18; i++) { const k = g.kidAdd(e, 0x2f, e.x - (i / 3 | 0) * 0x800000, 0x1800000, e.z + i % 3 * 0x800000); if (!k) continue; Object.assign(k, { frame: g.t.s16(TILE + i * 4), fl: 2, st: 2, vy: X(rnd(3) + 1), dx: 255, dz: 0, ry: 0, sc: 0x200, u0: 1, u1: rnd(0x28) + 2 }); k.df |= MODEL; e.s98 = 2; }
}, (g, e) => { // 10004100
  if (g.diff(e, g.p)[0] < 0x400) { quakes(g, e); if (e.s98 && e.kids && e.kids.length) { g.sfx(0x213); e.s98 = 0; } (e.kids || []).forEach((k, i) => { if ([15, 12, 1, 4].includes(i)) return; if (--k.u1 < 1 && k.u0) { puff(g, k.x, k.y + 0x200000, k.z); k.u0 = 0; } k.br -= 3; k.y += k.vy; if ((k.br & 0xffff) < 0x33) k.br = 0x32; if (k.y > 0x1bfffff) k.vy = 0; }); } gone(g, e);
}];
const tumble = k => { k.my = k.vy = rnd(0x200000) + 0x200000; k.ay = rnd(0x6000) + 0x8fff; k.by = rnd(0x6000) + 0xffff; const v = (rnd(F) & 0xbcf) + (rnd(F) & 0xbcf) * 2; k.mx = v * 0x80; k.vx = v * 0x1000; k.bx = rnd(0x1000) + 0x1000; k.ax = rnd(0x1000) + 0x1000; const w = (rnd(F) & 0xfff) * 0x100 - (rnd(F) & 0xfff) * 0x80; k.mz = w; k.vz = w * 0x20; k.az = rnd(0x140) - 0x500; k.bz = rnd(0x1000) - 0x1000; k.dy = 0; };
A[58] = [(g, e) => { // 100042a0: what he throws, eight stones in a cube
  if (!e.st) e.st = 8; e.frame = 0; e.fl = 2; e.df |= MODEL; g.kidsNew(e); for (let i = 0; i < 8; i++) { const k = g.kidAdd(e, 0x31, e.x - (i >> 2) * 0x800000, e.y - (i >> 1 & 1) * 0x800000, e.z + (i & 1) * 0x800000); if (!k) continue; k.frame = 1; k.fl = 2; k.df |= MODEL; k.st = 2; tumble(k); }
}, (g, e) => { if (g.diff(e, g.p)[0] < 0x100) for (const k of (e.kids || []).slice()) { if (k.gone) continue; k.rx += rnd(0x18); k.rz += rnd(0x18); k.ry += rnd(0x18); if (g.bounce2(k)) g.free(k); } }]; // 100044e0
A[42] = [(g, e) => { // 10004580: a block falling from above
  e.fl = 0x400202; e.df |= MODEL; e.u1 = rnd(5); e.st = 8; e.s98 = 1; e.u2 = 0; e.hit = 0; e.y = (e.src || e).y - 0x1000000; e.c11e = 0x10; e.dy = 0; e.cb = 2; e.my = 0xf00000; e.mx = 0; e.mz = 0xf0000; e.vy = 0; e.ay = 0x20000; e.by = 0xffff; e.t = 10; e.hitGround = 0;
}, (g, e) => { // 10004650
  e.frame = e.st & 8 ? 0 : [2, 1, 11, 33, 36][e.u1]; const d = g.diff(e, g.p); if (d[0] < 0x400 && !e.hit) { e.st = 4; e.hit = 1; } if (near(d[2], 0x36) && d[0] > -10 && d[0] < 0x60 && d[1] < 0x18) hit(g, e, 0x200);
  if (e.st & 4) { e.ry += e.c11e; e.rx += rnd(e.c11e * 2); e.rz += rnd(e.c11e * 2); if (e.hitGround) { g.shake = 4; e.c11e = Math.trunc(e.c11e / 2); if (e.t !== 1) { puff(g, e.x - 0x800000, e.y, e.z); e.t = 1; } if (e.s98 === 1) { g.sfx(0xe206, e); g.sfx(0xe207, e); wreck(g, 8, 0x4003, () => [e.x, e.y + rnd(0x200000), e.z + rnd(0x200000)], (k, n) => { if (n % 4 === 3) e.s98 = 0; }); } } if (g.bounce2(e)) { e.st = 2; g.shake = 0; } } gone(g, e);
}];
A[48] = [(g, e) => { // 10003340: a ball he rolls down the road
  Object.assign(e, { fl: 0x202, dx: 255, st: 8, hit: 0, c11e: 0x10, dy: 0, my: 0xff00000, mx: 0, mz: 0, vy: 0, ay: 0xf000, by: 0, u0: 0x200000, u1: 0x10, t: 1, sc: 0x200, hitGround: 0, frame: 0x21 }); e.df |= MODEL; g.fxOn(e, 0x2002);
}, (g, e) => { // 100033f0
  const p = g.p, d = g.diff(e, p); e.hitGround = 0; if (e.st & 8) { e.s98 = g.angle(p.x, p.z, e.x, e.z); e.st = 2; }
  if (d[0] < 0x578) { if (near(d[2], 0x36) && near(d[0], 0x80)) hit(g, e, 2); if (g.bounce2(e)) { e.u0 = e.u1 = 0; e.hitGround = 0; } if (e.hitGround) { e.u0 >>= 3; if (e.t === 1) { g.sfx(0xe206, e); wreck(g, 4, 0x4002, () => [e.x, e.y + rnd(0x200000), e.z + rnd(0x200000)], (o, n) => { o.sc += 0x80; if (n === 3) e.t = 0; }); } } e.ry += e.u1; } e.x -= e.u0; e.rx += e.u1; e.ry += e.u1; e.rz += e.u1; e.z = 0x400000; gone(g, e);
}];
A[67] = [(g, e) => { Object.assign(e, { fl: 0x202, dx: 255, my: 0xff00000, mx: 0, mz: 0, vy: 0x40000, ay: 0xf000, by: 0, u1: kind(e), st: 8, frame: 2, rz: 0x100, u2: 0 }); e.df |= MODEL; }, (g, e) => { // 10005e50: the load of the flying woman
  const d = g.diff(e, g.p); // before he moves it
  if (e.st & 4) { e.rx += 0x20; e.x -= 0x40000; if (g.bounce2(e)) e.st = 0x20; if (e.hitGround && e.u2 !== 1) { g.sfx(0xe206, e); puff(g, e.x - 0x800000, e.y, e.z); wreck(g, 16, 0x4002, () => [e.x, e.y + X(rnd(32)), e.z + X(rnd(32))], o => { const v = rnd(0x300000) + 0x300000; o.my = o.mx = v; o.mz = v >> 1; o.br = rnd(32) + 0x80; }); e.u2 = 1; } }
  if (e.st & 0x20) { e.rx += 0x20; e.x -= 0x40000; } if (near(d[2], 0x40) && d[0] > -0x20 && d[0] < 0x40 && d[1] < 0x20) hit(g, e, 0x200); gone(g, e);
}];
A[72] = [(g, e) => { e.fl = 0x400202; e.df |= MODEL; e.u1 = kind(e); e.st = 8; e.frame = 0x34; e.ry = 0x200; e.sc = 0x200; e.u2 = 0; e.cb = 2; g.snap(e); e.y -= 0x200000; }, (g, e) => { // 10006c20: a barrier only the strong can break
  if (inBox(g, e)) { hit(g, e, 0x36); if (g.power) { puff(g, e.x + 0x1000000, e.y, e.z); g.sfx(0x22b); wreck(g, 16, 0x4004, () => [e.x + 0x800000, e.y + X(rnd(64) - rnd(64)), e.z + X(rnd(128) - rnd(128))], o => { o.my = o.vy = X(rnd(4) + 16); o.by = 0x28000; o.mx = o.vx = X(rnd(8) + 30); o.ax = 0; o.bx = 0x100; o.az = rnd(0x80); o.mz = 0x1e0000; }, [0, 0, 0, 0]); g.free(e); return; } } gone(g, e);
}];

// ---- people and beasts ----
A[45] = [(g, e) => { if (!e.st) e.st = 8; e.hit = kind(e); g.anim(e, 5); e.fl = 0x202; g.fxOn(e, 0x2017); if (e.hit < 2) { e.st = 8; e.frame = 0x55; } e.t = 1; e.sc = 300; e.s98 = 1; }, (g, e) => { // 100023a0
  if (e.s98) { g.sfx(0x2a16, e); e.s98 = 0; } if (g.diff(e, g.p)[0] < 0x300 && e.st & 8) { e.st = 2; g.pairs(e); } if (e.st & 2) { e.df &= ~0x10; e.z += 0x80000; g.pairs(e); } const c = g.map.surface(e.x >> 16, e.y >> 16, e.z >> 16, e.path); if (c === 0x5e) e.st = 2; if (c === 0x5d) e.st = 4; if (g.touch(e, g.p)) hit(g, e, 0x400); if (e.st & 4) return void g.free(e); g.snap(e); gone(g, e);
}];
A[47] = [(g, e) => { // 10002eb0: a burning man with his two flames
  if (!e.st) e.st = 8; e.frame = 0; e.fl = 2; e.hit = 0; e.t = 1; g.kidsNew(e); for (let i = 0; i < 3; i++) { const k = g.kidAdd(e, 0x30, e.x, e.y, e.z); if (!k) continue; Object.assign(k, { t: 1, fl: 2, st: 2, u1: 0, u0: 1, dx: 255, dz: 0, mx: 0x70000, ax: 0x3000, vx: 0, vz: 0, az: 0, bz: 0x6000, mz: 0x90000, u2: 1 }); g.anim(e, i); k.a = e.a; if (!i) { e.head = k; g.snap(k); } else { k.z += i === 1 ? 0x100000 : -0x100000; k.df = (i === 1 ? 0x80000004 : 0x80000014) | 0; } }
}, (g, e) => { // 10003020
  const q = e.head; (e.kids || []).slice().forEach((k, i) => { const cry = k.a === 0x10033710; if (k.u2 === 1 && cry) { g.sfx(0x2a16, k); k.u2 = 0; } g.pairs(k); if (k.gone) return; const d = g.diff(k, g.p)[0]; if (!i && g.touch(k, g.p)) hit(g, k, 0x400); k.az = 0; if (k.st & 2) k.dz = 255; if (k.st & 4) k.dz = 0; if (!i) { g.collide(k, g.haz); g.snap(k); k.dx = 255; g.moveZ(k); g.moveXY(k); } else if (q) { if (k.u1) k.frame = 0; k.x = q.x; k.y = q.y; k.z = q.z + (i === 1 ? 0x200000 : -0x200000); }
    if (d < -0x20) { if (k.u0) { k.df = 0x80000005 | 0; k.br = 0x40; k.u0 = 0; if (cry) g.sfx(rnd(2) ? 0x6217 : 0x6218, k); } k.br -= 4; } }); gone(g, e, 0);
}];
A[53] = [(g, e) => { // 10003bf0: rats
  if (!e.st) e.st = 8; e.u1 = kind(e); e.fl = 2; e.hit = 0; e.t = 0; const q = e.src || e; g.kidsNew(e); [0xb, 0xd, 0xe].forEach((n, i) => { const k = g.kidAdd(e, 0x2c, i * 0x200000 + q.x, q.y, X(rnd(32) * i) + q.z); if (!k) return; Object.assign(k, { t: 1, fl: 2, st: 2, dx: 255, dz: 0, my: 0, mx: 0, mz: rnd(0x40000) + 0x40000, ax: 0x2000, vx: 0, az: rnd(0xa000) + 0x3000 }); k.vz = k.mz; g.fxOn(k, 0x2002); g.anim(e, n); k.a = e.a; });
}, (g, e) => { const z = (e.src || e).z; (e.kids || []).slice().forEach((k, i) => { if (i === 2) k.df |= 0x10; g.pairs(k); if (k.gone) return; if (g.map.surface(k.x >> 16, k.y >> 16, k.z >> 16, k.path) === 0x5e) { k.dz = 0; k.st = 2; } else if (z + 0x3800000 < k.z) k.z = z; g.snap(k); k.dx = 255; g.moveZ(k); g.moveXY(k); }); gone(g, e); }];
A[59] = [(g, e) => { // 100048e0
  e.fl = 0x202; e.u1 = kind(e); e.st = 4; e.y = 0x1c00000; if (e.u1 === 1) { e.my = e.vy = rnd(0x100000) + 0x200000; e.ay = rnd(0x6000) + 0x8fff; e.by = rnd(0x6000) + 0xffff; e.mx = e.vx = 0; e.bx = rnd(0x1000) + 0x1000; e.ax = rnd(0x1000) + 0x1000; const v = ((rnd(F) & 0x14ff) - (rnd(F) & 0x14ff)) * 0x100; e.mz = v; e.vz = v * 0x20; e.az = rnd(2000) - 0x2000; e.bz = rnd(0x1000) - 0x1000; e.dy = 0; g.anim(e, 1); } e.t = 1; g.snap(e);
}, (g, e) => { // 10004a40
  const p = g.p, d = g.diff(e, p); if (e.u1 === 0 && near(d[2], 0x20) && near(d[0], 0x20) && d[1] < 0x20) { p.hp = 10; g.power = 1; g.free(e); return; }
  if (e.u1 === 1) { if (near(d[2], 0x20) && near(d[0], 0x20)) { if (!(e.st & 2)) g.stat.health += 2; e.st = 2; } if (e.st & 2 && (g.bounce(e) || Math.abs(e.z) > 0x1800000 || e.y > 0x2000000)) { g.free(e); return; } } g.pairs(e); if (!e.gone && e.x < p.x - 0x800000) g.free(e);
}];
A[61] = [(g, e) => { e.hit = kind(e); e.fl = 0x202; e.df = -2147483648; g.fxOn(e, 0x2017); e.u2 = 0; e.s126 = 0x20; e.c11e = 0; e.t = 1; e.st = 2; e.x = g.p.x + 0x9000000; g.anim(e, 0); }, (g, e) => { // 10004c10: bats circling around him
  if (e.c11e > 0xffe) e.s126 += 4; const u = e.c11e & 0xfff; e.z = (e.src || e).z + (T(u) * e.s126 & -4096) * -0x20; e.c11e = u + 0x4a; e.y = g.p.y + (T(u + 1024) * e.s126 & -4096) * -0x10 - 0x600000; e.x -= 0x60000; g.pairs(e); if (e.gone) return; if (g.touch(e, g.p)) hit(g, e, 0x800); gone(g, e);
}];
A[62] = [(g, e) => { // 10004dc0: a harpy with a load
  if (!e.st) e.st = 8; e.frame = 0; e.u1 = kind(e); e.fl = 2; e.hit = 0; e.t = 1; g.kidsNew(e); const k = g.kidAdd(e, 0x32, e.x, e.y, e.z); if (!k) return; Object.assign(k, { t: 1, u0: 0, fl: 2, st: 8, cb: 1, dx: 255, dz: 255, my: 0x40000, mx: rnd(0x80000) + 0x90000, mz: 0, ax: rnd(0x4000) + 0x2000, az: rnd(0x2000) + 0x2000, vx: 0, vz: 0 }); g.fxOn(k, 0x2017); g.anim(e, 0); k.a = e.a;
}, (g, e) => { // 10005070
  const y0 = (e.src || e).y; for (const k of (e.kids || []).slice()) { k.mz = rnd(F) + 0x10000; const d = g.diff(k, g.p)[0]; if (e.c11e-- < 0) { g.sfx(rnd(0x100) & 1 ? 0x6222 : 0x6223, k); e.c11e = 100; } if (k.st & 8) { e.load = g.add(0x43, k.x, k.y, k.z, e.path); if (e.load) k.st = 4; } const q = e.load; if (k.st & 4 && q) { q.x = k.x; q.y = k.y + 0x600000; q.z = k.z; if (d < 0x300) { q.st = 4; g.sfx(0x6224, k); k.st = 2; } } g.pairs(k);
    if (d < 900) k.y = Math.min(0x1800000, k.y + X(rnd(7) + 7)); else { k.y = T(k.u0) * 0x400 + y0; k.u0 += 0x80; } if (d < 0x100) { k.z += k.z < 0 ? -0x50000 : 0x50000; k.y -= 0x120000; } if (g.touch(k, g.p)) hit(g, k, 4); const c = g.map.surface(k.x >> 16, k.y >> 16, (k.z >> 16) + 0x20, k.path); if (c === 0x5e) { k.dz = 0; k.mz = rnd(F) + 0x60000; } if (c === 0x5d) { k.dz = 255; k.mz = rnd(F) + 0x60000; } g.moveZ(k); g.moveXY(k); if (gone(g, e)) return; }
}];
const turnBack = (g, e, t) => { const r = g.map.along(t, e.x >> 16); if (!r) return; if (e.z <= X(r.z0)) { e.dz = 0; e.mz = rnd(F) + 0x70000; } if (X(r.z1) <= e.z) { e.dz = 255; e.mz = rnd(F) + 0x70000; } };
const flee = (e, a = 0x90000) => { e.my = 0x40000; e.mx = rnd(0x80000) + a; e.mz = 0; e.ax = rnd(0x4000) + 0x2000; e.az = rnd(0x2000) + 0x2000; e.vx = e.vz = 0; e.dx = 255; };
A[63] = [(g, e) => { Object.assign(e, { st: 2, c11e: 8, u1: 0x18, s126: 0, s98: 0, u0: 0, u2: 0, hit: 0 }); }, (g, e) => { // 100053a0: sends people running at him, 0x6e, 0x6f and 0x70 on the ground change how many
  const p = g.p; e.hit++; if (e.st & 2) { if (rnd(6)) { let n = 0; do { if (++e.u2 > 0x20) return; const k = g.add(0x4033, p.x + X(rnd(0x180) + 0x680), 0x1c00000, X(rnd(0x80) - rnd(0x80))); if (k) { k.path = e.path; k.boss = e; const was = e.s126; k.dz = rnd(2); e.s126 = rnd(11); if (was === e.s126) e.s126++; if (e.s126 > 10) e.s126 = 0; e.s98 = was; g.anim(e, e.s126 === 5 || e.s126 === 7 ? 6 : e.s126); k.a = e.a; k.i = -1; } n++; } while (n < rnd(6)); } e.st = 4; }
  if (e.st & 4 && e.c11e-- < 0) { e.st = 2; e.c11e = e.u1; } const c = g.surf(p); if (c === 0x6e) e.c11e = e.u1 = 0x40; else if (c === 0x6f) e.c11e = e.u1 = 0x20; else if (c === 0x70) g.free(e);
}];
const CRY = { 0x10033418: 0xe21d, 0x100334a8: 0xe21e, 0x100334d0: 0xe21e, 0x10033448: 0xe21b, 0x100335b0: 0xe21c, 0x100336e0: 0xe215, 0x10033610: 0xe21b };
O[51] = [(g, e) => { e.fl = 0x202; e.df = -2147483648; flee(e); e.u1 = 0; e.u2 = 1; e.br = 0x80; e.st = 8; g.snap(e); shade(g, e); }, (g, e) => { // 100056a0, 10005760: one of the people
  const p = g.p; e.s98++; e.mz = rnd(F) + 0x10000; if (e.boss && e.boss.hit & 1) g.collide(e, g.haz); const d = g.diff(e, p); if (d.every(v => near(v, 0x20))) hit(g, e, 4); e.dx = 255; turnBack(g, e, [2, 5, 8][e.path] || 0); g.moveZ(e); g.moveXY(e); e.y = 0x1c00000; g.pairs(e); if (e.gone) return; if (e.x < p.x + 0x1000000) { if (e.st & 8 && CRY[e.a]) g.sfx(CRY[e.a], e); e.st = 4; } if (g.far(e)) { if (e.boss) e.boss.u2--; g.free(e); }
}];
A[65] = [(g, e) => { e.u1 = kind(e); e.path = g.p.path; e.fl = 0x202; e.df = -2147483648; e.c11e = 0; }, (g, e) => { const p = g.p; e.frame = 0; g.target = e; p.x = e.x; p.y = e.y; p.z = e.z; if (g.state !== 6) g.die(); }]; // 100059d0: a place where he is lost
A[66] = [(g, e) => { // 10005a20: people who wait at the side and then run
  e.fl = 0x202; e.df = -2147483648; e.u1 = kind(e); e.st = 8; flee(e); e.dx = 0; e.my = e.mx = 0; e.c11e = rnd(0x80); const right = (e.src || e).z > 0; if (e.u1 === 0) { if (right) e.df |= 0x10; g.anim(e, 0xd); } if (e.u1 === 1) { if (!right) e.df |= 0x10; g.anim(e, 0xc); } if (e.u1 === 2) { if (right) e.df |= 0x10; g.anim(e, 0xb); } g.snap(e); shade(g, e);
}, (g, e) => { // 10005b40
  if (e.st & 8) { const left = (e.src || e).z < 0; e.hit = left ? 0 : 1; e.mz = X(rnd(3) + 3); e.dz = left ? 0 : 255; e.st = 2; }
  if (e.st & 2) { const z = e.z >> 16, c = g.map.surface(e.x >> 16, e.y >> 16, e.hit ? z - e.c11e - 0x80 : z + e.c11e + 0x100, e.path); if (c === (e.hit ? 0x5e : 0x5d)) { e.dz = e.hit ? 0 : 255; e.st = 4; } }
  if (e.st & 4) { if (e.u1 < 3) g.anim(e, [0, 8, 1][e.u1]); flee(e); e.st = 0x20; } if (e.st & 0x20) { e.mz = rnd(F) + 0x10000; if (g.touch(e, g.p)) hit(g, e, 4); turnBack(g, e, 0); } g.moveZ(e); g.moveXY(e); g.pairs(e); if (!e.gone) gone(g, e);
}];
A[68] = [(g, e) => { e.fl = 0x202; e.df = -2147483648; e.st = 2; e.my = e.vy = rnd(0x200000) + 0x400000; e.ay = rnd(F) + 0x10000; e.by = rnd(0x80) + 0x100; e.mx = e.vx = e.my >> 1; e.bx = 0x100 - rnd(32); e.ax = 0x100 - rnd(32); e.mz = e.vz = e.mx >> 2; e.az = rnd(0x100); e.bz = rnd(0x100); e.dy = 0; }, (g, e) => { // 10006150
  if (!g.bounce(e)) { e.rx += rnd(64); e.ry += rnd(64); e.rz += rnd(64); } else e.rx = e.ry = e.rz = 0; if (!near(g.diff(e, g.p)[1], 0x12d) || g.far(e)) g.free(e);
}];
A[70] = [(g, e) => { e.fl = 0x202; e.df = 0x80000005 | 0; e.br = 0xfe; e.st = 2; e.t = 1; e.hit = 0x1e; e.sc = 0x180; g.snap(e); g.anim(e, 0); }, (g, e) => { g.pairs(e); if (!e.gone && e.x < g.p.x - 0xc00000) g.free(e); }]; // 10006aa0: fire
A[71] = [(g, e) => { e.fl = 0x202; e.st = 4; e.hit = rnd(8); g.anim(e, rnd(0x100) & 1 ? 0 : 1); g.snap(e); shade(g, e); e.u1 = e.y; e.s126 = rnd(0xfff); e.c11e = rnd(32) + 32; e.sc = 0x180; e.i = rnd(8); }, (g, e) => { e.z += X(e.hit + 3); const v = T(e.s126) * e.c11e; e.s126 += 0x20; e.y = e.u1 - v * 16 - 0x280000; g.pairs(e); if (!e.gone) gone(g, e); }]; // 10006af0: birds
const FLAG = [256, 192, 256, 128, 0]; A[73] = [(g, e) => { e.fl = 2; e.df |= MODEL; e.u1 = kind(e); e.st = 4; e.frame = 0x2d; e.frame2 = 0x2e; e.ry = 0x200; e.mode = 3; e.hit = 0; e.s126 = 0; e.s98 = 8; }, (g, e) => { // 10007040: a door that swings
  e.c11e = FLAG[e.hit]; if (e.s126-- < 0) { if (e.lerp < e.c11e) e.lerp += e.s98; if (e.c11e < e.lerp) e.lerp -= e.s98; } if (e.lerp === e.c11e) { if (++e.hit === 2) e.s126 = 2; e.s98 = [8, 16, 32, 16, 4][rnd(5)]; if (e.hit === 5) e.hit = 0; }
}];
L.sky = (g, V) => { sky(g, V, 6, 0xa8, 0xc0); }; // 100071a0
if (node) module.exports = L;
})(this);
