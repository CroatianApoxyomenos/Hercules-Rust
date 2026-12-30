// The things of the Gauntlet, level 2 (ENG3.DLL 1000d280-10013ea0).
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { LEVELS, s16 } = node ? require('./runner.js') : root.HercRunner, { rnd, F } = node ? require('./run.js') : root.HercRun, { X, T, kind, hit, shade, puff, sky, nop } = node ? require('./runshared.js') : root.HercRunShared;
const L = LEVELS[2], A = L.A, O = L.O, near = (v, a, b = a) => v > -a && v < b, MODEL = 0x10000040, same = (g, e) => e.path === g.p.path;
const gone = (g, e, m) => { if (g.far(e, m)) { g.free(e); return true; } return false; };
const leave = [nop, (g, e) => { gone(g, e); }];
const kid = (g, e, type, y, z, set) => { const k = g.kidAdd(e, type, e.x, e.y + y, e.z + z); if (k) { k.df |= MODEL; Object.assign(k, set); } return k; };
const helper = (g, e, kind, type, x, y, z, set) => g.add((kind ? 0x4000 : 0) | type, x, y, z, e.path, undefined, k => Object.assign(k, set));
const drop = (g, ...l) => { for (const k of l) if (k) g.free(k); };
// a pot man breaks: eight pieces fly off, numbers = their pictures
const bits = (g, e, frames) => { puff(g, e.x - 0x400000, e.y + 0x80000, e.z); frames.forEach((f, i) => { const k = g.add(0x4001, e.x, e.y - X(rnd(0x80)), e.z + X(rnd(0x20) - rnd(0x20)), e.path); if (k) Object.assign(k, { bank: 3, my: X(rnd(4) + 16), by: 0x28000, mx: X(rnd(8) + 30), ax: 0, bx: 0x100, dy: 255, az: rnd(0x20), mz: 0x1e0000, frame: f, dx: 0, dz: i & 2 ? 255 : 0 }), k.vy = k.my, k.vx = k.mx >> 2; }); };
const POTS = [0x26b, 0x26c, 0x26e, 0x270, 0x26c, 0x26d, 0x26f, 0x271], POTS2 = [0x274, 0x275, 0x277, 0x279, 0x275, 0x276, 0x278, 0x27a];
const dusts = (g, e) => { e.d1 = g.add(0x4a, e.x, e.y, e.z - 0x100000, e.path); e.d2 = g.add(0x4a, e.x, e.y, e.z + 0x100000, e.path); if (e.d1) e.d1.df |= 0x10; };
const dustsAt = (g, e) => { if (!e.d1 || !e.d2) return; e.d1.x = e.d2.x = e.x; e.d1.y = e.d2.y = e.y; e.d1.z = e.z - 0x100000; e.d2.z = e.z + 0x100000; };
const dustsOff = e => { if (e.d1) e.d1.u2 = 1; if (e.d2) e.d2.u2 = 1; e.d1 = e.d2 = null; };
const spill = (g, k) => { for (let i = 0; i < 8; i++) { const v = rnd(0x200000) + 0x300000; const o = g.add(0x4002, k.x, k.y + rnd(0x200000), k.z + rnd(0x200000)); if (o) Object.assign(o, { my: v, mx: v, mz: v >> 1, dx: i & 1 ? 0 : 255, dz: i & 2 ? 255 : 0 }); } };

O[41] = [(g, e) => { e.fl = 2; e.bank = 0; e.df |= MODEL; e.frame = 1; e.ry = 0x200; }, (g, e) => { e.frame = 1; gone(g, e); }]; // 1000f3a0
O[47] = [(g, e) => { e.fl = 2; e.bank = 0; e.df |= MODEL; e.rz = 0x100; e.sc = 0x200; e.br = 0x76; }, (g, e) => { e.frame = 0x11; gone(g, e); }]; // 1000f400
O[45] = [(g, e) => { // 1000f650
  e.fl = 2; e.df |= MODEL; e.my = e.vy = rnd(0x200000) + 0x200000; e.ay = rnd(0x6000) + 0x8fff; e.by = rnd(0x6000) + 0xffff; const v = (rnd(65536) & 0xbcf) + (rnd(65536) & 0xbcf) * 2; e.mx = v * 0x80; e.vx = v * 0x1000; e.bx = rnd(0x1000) + 0x1000; e.ax = rnd(0x1000) + 0x1000; const w = (rnd(65536) & 0xfff) * 0x100 - (rnd(65536) & 0xfff) * 0x80; e.mz = w; e.vz = w * 0x20; e.az = rnd(0x140) - 0x500; e.bz = rnd(0x1000) - 0x1000; e.dy = 0;
}, (g, e) => { gone(g, e); }];
O[46] = [(g, e) => { e.fl = 0x202; e.frame = 0; e.st = 8; }, (g, e) => { // 1000e790: shot of the archer, flies to where he was
  const p = g.p; e.path = p.path; let d; if (e.st & 8) { d = g.diff(e, p); e.u0 = d[0] - 0x40; e.u1 = d[1]; e.u2 = d[2]; e.st = 2; } if (!(e.st & 2)) return; g.add(0x2015, e.x, e.y - 0x200000, e.z); e.x -= 0x100000; e.y -= Math.trunc(e.u1 * F / 16); e.z -= Math.trunc(X(e.u2) / (e.u0 || 1)) * 16; d = g.diff(e, p); if (near(d[2], 0x10) && near(d[0], 0x10)) hit(g, e, 0x24); if (Math.abs(e.z) > 0x2800000 || e.x < p.x - 0x1800000 || e.x > p.x + 0x4000000) g.free(e);
}];

A[41] = [(g, e) => { // 1000d280: a stamping block
  e.fl = 2; e.st = 8; e.df |= MODEL; e.hit = 0; e.sc = 0x200; e.my = rnd(0x100000) + 0xffffff; e.mx = e.mz = e.vy = 0; e.ay = rnd(0x20000) + 0x20000; e.u2 = 1; e.s98 = 1; e.u0 = 1; e.y -= 0x800000; e.by = 0xffff; e.k1 = helper(g, e, 1, 41, e.x, e.y - 0x800000, e.z); if (e.k1) e.k1.sc = 600; e.k2 = helper(g, e, 1, 41, e.x, e.y - 0x1000000, e.z); e.dy = 0; e.hitGround = 0; g.fxOn(e, 0x2002);
}, (g, e) => { // 1000d410
  const p = g.p, tie = () => { for (const [k, y] of [[e.k1, 0x400000], [e.k2, 0x800000]]) if (k) { k.x = e.x; k.y = e.y - y; k.z = e.z; } }, press = d => { if (same(g, e) && near(d[2], 0x80) && near(d[0], 0x80) && near(d[1], 0xc0)) hit(g, e, 0x21); };
  e.frame = 2; if (g.diff(e, p)[0] < 0x4c8 && !e.hit) { e.st = 4; e.hit = 1; }
  if (e.st & 4) { if (e.s98) { g.sfx(0x609d, e); e.s98 = 0; } e.ry += 4; if (e.hitGround) { if (e.u0) { g.sfx(0xe09e, e); e.u0 = 0; } g.shake = rnd(6) - rnd(6); /* 1000d3d0: the last offset stays */ if (e.u2) { for (const z of [-0x400000, 0, 0x400000]) { const q = puff(g, e.x - 0xc40000, e.y + 0x800000, e.z + z); if (q) q.sc = 0x200; } e.u2 = 0; } } if (g.bounce2(e)) e.st = 2; tie(); press(g.diff(e, p)); if (e.x < p.x - 0x400000) { drop(g, e.k1, e.k2); g.free(e); } }
  if (e.st & 2) { const d = g.diff(e, p); if (!e.s98) { g.sfx(0x609c, e); e.s98 = 1; } e.u0 = 1; e.hitGround = 0; if (e.src && e.src.y < e.y) e.y -= 0x80000; else { e.st = 4; if (g.diff(e, p)[0] < 0) { e.st = 8; return; } } tie(); press(d); if (g.far(e)) { drop(g, e.k1, e.k2); g.free(e); } }
}];

const beam = (s) => [(g, e) => { // 1000d7d0, 1000e020: a pillar of four pieces that sways and falls across the road, to the left or to the right
  Object.assign(e, { hit: 0x800, s126: 0x800, st: 0, c11e: 0, s98: 0, u1: 4, u2: s < 0 ? 1 : 0, t: 0, mz: 1, mx: 1, my: 1, fl: 2 }); g.kidsNew(e);
  [0, -0x400000, -0x800000, -0xc00000].forEach((y, i) => { const v = i & 1 ? 0xf00000 : 0xc00000, k = kid(g, e, 0x2a, y, 0, { frame: 3, dx: 0, dz: 0, my: v, mx: v, mz: 0, vy: 0x100, ay: 0x30000, by: 0, ax: 0, bx: 0, dy: 0, u2: s > 0 && !i ? 1 : 0 }); if (k && i) g.fxOn(k, 0x2002); });
}, (g, e) => { // 1000dc20, 1000e2f0
  const p = g.p, K = (e.kids || []).slice(), place = (k, i) => { const u = e.hit, l = e.t * 0x40; e.t = e.t + 1 & 3; /* 1000dae0: counts its calls, not the parts */ k.rz = u >> 2; k.x = e.x; k.z = X(-l * T(u) >> 12) + e.z; k.y = X(l * T(u + 1024) >> 12) + e.y; return !e.u2 && u > 0xbff || e.u2 === 1 && u < 0x401; };
  K.forEach((k, i) => { const last = i === 3;
    if (e.st === 0x20 || e.st === 8) { if (e.st & 0x20) { const r = g.bounce2(k); if (last && r && e.my) { g.sfx(0x6099, k); e.my = 0; } const d = g.diff(k, p); if (same(g, e) && near(d[2], 0x24) && d[0] > 0 && d[0] < 0x20 && near(d[1], 0x20, 0x18)) hit(g, e, 2); if (k.hitGround && !r) { k.frame = 6; k.ry += 0x10; if (k.u2 !== 1) { puff(g, k.x - 0x800000, k.y, k.z); spill(g, k); k.u2 = 1; } } if (k.x < p.x - 0xc00000 && e.c11e === 3) e.st = 8; } }
    else { if (g.diff(k, p)[0] < 0x280) e.st = 4; else { const old = e.hit; e.hit = (T(e.s126) * 0x30 >> 12) + 0x800; const u = s < 0 ? old : e.hit; if (last) { if ((u & 0xfff) > 0x800 && e.mz) { e.mz = 0; g.sfx(0x6096, k); } if ((u & 0xfff) < 0x800 && !e.mz) { e.mz = 1; g.sfx(0x6097, k); } } place(k, i); e.s126 = s16(e.s126 + 0x20); }
      if (e.st & 4) { if (last && e.mx) { g.sfx(0x6098, k); e.mx = 0; } e.hit = s16(e.hit + s * (e.u1 >> 16)); if (e.u1 < 0x140000) e.u1 += 0x4000; if (place(k, i)) e.st = 0x20; } }
  }); gone(g, e);
}];
A[42] = beam(1); A[53] = beam(-1);

A[49] = [(g, e) => { e.fl = 2; e.df |= MODEL; e.bank = 0; e.rx = -0x400; e.st = 8; e.hit = 0; e.u1 = kind(e); e.mz = 1; e.frame = e.u1 === 0 ? 5 : e.u1 === 1 ? 10 : e.frame; e.sc = 0x180; g.snap(e); e.y += 0x100000; }, (g, e) => { // 1000e700: a wooden figure that stands up and shoots
  const p = g.p; let d = g.diff(e, p); if (gone(g, e)) return; if (same(g, e) && near(d[2], 0x10) && near(d[0], 0x20)) hit(g, e, 2);
  if (e.st & 8) { e.rx = 0xf18; if (d[0] < 0x400) e.st = 2; if (e.x < p.x - 0xc00000) { e.st = 0x20; g.gone(e); return; } }
  if (e.st & 2) { if (e.mz) { g.sfx(0x6089, e); e.mz = 0; } e.rx += 0x18; if (e.rx > 0xfff) e.st = 0x40; } if (e.st & 4) { e.rx -= 0x18; if (e.rx < 0xf19) e.st = 8; }
  if (e.st & 0x40) { e.ry = -g.angle(e.x, e.z, p.x, p.z); if (d[0] > 0x80 && near(d[2], 0xec)) { if (e.c11e > 9) { g.add(0x402e, e.x, e.y - 0x200000, e.z - 0x80000); g.sfx(0x288a + rnd(3), e); e.c11e = 0; } e.c11e++; } }
}];
A[64] = [(g, e) => { e.frame = 0; e.fl = 2; e.hit = rnd(0x800); g.anim(e, 0); e.st = 8; e.sc = 0x168; e.c11e = 0; e.s126 = 1; e.s98 = 1; g.fxOn(e, 0x2017); }, (g, e) => { // 1000ebe0: somebody swinging on a rope
  const p = g.p, d = g.diff(e, p), r = T(e.hit) * 0x5a >> 12, w = (T(r) << 8 >> 12) * 4; e.st = r >= 0 ? 4 : 2; if (r > 0x58 && e.s126) { e.s126 = 0; g.sfx(0x6081, e); } if (r < -0x58 && !e.s126) { e.s126 = 1; g.sfx(0x6082, e); } if (e.st & 4) e.c11e = 1; e.hit = e.hit + 0x30 & 0xfff; g.pairs(e); e.rz = r;
  if (same(g, e) && w - 0x10 < d[2] && d[2] < w + 0x10 && near(d[0], 0x40)) { hit(g, e, 0x23); if (e.s98) { g.sfx(0x6080, p); e.s98 = 0; } } gone(g, e);
}];
A[65] = [(g, e) => { e.fl = 2; e.hit = 0; e.df |= 0x80000; e.frame = 0x27d; g.fxOn(e, 0x2017); e.sc = 400; }, nop]; // 1000ee00
A[44] = [(g, e) => { e.fl = 2; e.st = 2; e.t = 1; e.c11e = 1; e.hit = 0; e.s126 = 8; e.u1 = 1; g.anim(e, 4); g.pairs(e); e.y = 0x1c00000; g.snap(e); shade(g, e); }, (g, e) => { // 1000ee40: a pot man rolling from side to side
  const p = g.p, d = g.diff(e, p); e.s98 = 1; if (e.hit && e.c11e) { g.anim(e, 3); e.c11e = 0; } g.pairs(e); if (e.u1) { g.sfx(0x28a6, e); dusts(g, e); e.u1 = 0; }
  if (e.st & 2) { if (e.c11e) e.z += X(e.s126); if (e.z > 0xc1ffff) e.st = 4; e.x += T(e.z >> 16) * 0xa0 & -65536; } if (e.st & 4) { if (e.c11e) e.z -= X(e.s126); if (e.z < -0xc1ffff) e.st = 2; e.x -= T(-e.z >> 16) * 0xa0 & -65536; }
  if (e.c11e && same(g, e) && near(d[2], 0x20) && near(d[0], 0x20)) { hit(g, e, 0x22); g.sfx(0xe0a7, e); dustsOff(e); bits(g, e, POTS); g.free(e); return; } dustsAt(g, e); if (g.far(e)) { dustsOff(e); g.free(e); }
}];
A[46] = [(g, e) => { // 1000f460: four turning blades
  e.s98 = 1; if (!e.st) e.st = 8; e.frame = 0; e.fl = 2; e.df |= MODEL; e.hit = 0; g.snap(e); e.y -= 0x140000; g.kidsNew(e); for (const [y, z, dx, dz] of [[0, 0, 0, 255], [-0x500000, 0, 0, 0], [0, -0x500000, 0, 255], [-0x500000, -0x500000, 255, 255]]) { const k = kid(g, e, 0x2d, y, z, { frame: 0x17, dx, dz }); if (k) k.u1 = k.z < 0 ? -0x20 : 0x20; }
}, (g, e) => { // 1000f7b0
  const p = g.p; (e.kids || []).slice().forEach((k, i) => { if (!i && k.u1 === 0x20 && e.s98) { g.sfx(0x28a5, k); e.s98 = 0; } if (e.st & 2) { if (k.u1 > 0) k.u1--; else if (k.u1 < 0) k.u1++; k.ry += k.u1; } const d = g.diff(k, p); if (e.st & 8) { k.ry += k.u1; if (same(g, e) && near(d[2], 0x36) && near(d[0], 0x40)) hit(g, e, 0x2b); } else if (e.st & 2 && near(d[2], 0x40) && near(d[0], 0x40)) hit(g, e, 0x2b); }); gone(g, e);
}];
const roller = s => [(g, e) => { // 1000f980 (s = -1), 1000fec0 (s = 1): a log on ropes that sweeps the road
  e.fl = s < 0 ? 2 : 0x202; e.df |= MODEL; e.bank = 0; e.frame = 9; e.hit = 0; e.u1 = kind(e); e.s126 = -1; e.st = 2; e.vz = 0; e.u0 = 1; e.s98 = 0; e.u2 = 1; g.fxOn(e, 0x2002); e.k1 = helper(g, e, 1, 47, e.x, e.y, e.z + s * 0xc00000); e.k2 = helper(g, e, 1, 47, e.x, e.y, e.z + s * 0x1c00000);
}, (g, e) => { // 1000fab0, 1000ffd0
  const p = g.p, q = e.src || e, d = g.diff(e, p)[0]; e.sc = 0x2a0; e.frame = 9; if (e.s126 === -1) { e.w1 = g.add(0x3f, q.x - 0x400000, q.y, q.z + s * 0x1000000, e.path); if (e.w1) e.w1.c11e = 1; e.w2 = g.add(0x3f, q.x - 0xc40000, q.y, q.z + s * 0x1600000, e.path); if (e.w2) e.w2.c11e = s < 0 ? 2 : 3; e.s126 = 1; } e.s98 = 1;
  if (s > 0) { e.rz = 0x200; e.dz = 255; }
  if (s < 0 ? q.z + 0xac0000 <= e.z : e.z <= q.z - 0xac0000) { e.st = 4; if (s < 0 && e.u2) { if (d > 0x180) { puff(g, e.x - 0x800000, e.y + 0x400000, e.z + 0x300000); puff(g, e.x - 0x800000, X(rnd(16) + 0x54 - rnd(16)) + e.y, X(rnd(16) + 0x30 - rnd(16)) + e.z); } e.u2 = 0; } }
  if (s < 0 ? e.z <= q.z + 0x200000 : q.z - 0x200000 <= e.z) { e.st = 2; if (s < 0) e.u2 = 1; if (d < 0) { e.st = 8; e.az = e.mz = 0; } }
  if (e.st & 6) { const out = e.st & 2; if (s > 0) { if (out && e.u2) { g.sfx(0x60a3, e); e.u2 = 0; } else if (!out && !e.u2) { g.sfx(0xe0a4, e); e.u2 = 1; } } const f = e.u1 ? 2 : 1; e.az = out ? 0x24000 * f : -0x2000 * f; e.mz = out ? 0x240000 * f : -0x40000 * f; e.rx = s16(((q.z >> 16) - (e.z >> 16)) * 2); if (e.w1) e.w1.rz = e.rx; if (e.w2) e.w2.rz = e.rx; }
  g.moveZ(e); for (const [k, z] of [[e.k1, 0xc00000], [e.k2, 0x1c00000]]) if (k) { k.x = e.x; k.y = e.y; k.z = e.z + s * z; k.rx = e.rx; } if (same(g, e) && near(p.z - e.z, 0x540000) && near(p.x - e.x, 0x4e8000, 0x358000)) hit(g, e, 0x28); if (g.far(e)) { drop(g, e.k1, e.k2); g.free(e); }
}];
A[47] = roller(-1); A[48] = roller(1);
A[63] = [(g, e) => { e.fl = 0x202; e.frame = 0x10; e.df |= MODEL; e.bank = 0; e.hit = e.c11e = 0; e.sc = 0x140; e.s98 = 1; }, (g, e) => { // 10012e40: cog wheels
  const behind = e.x < g.p.x - 0x800000; let k = 0; if (!e.c11e) { k = e.u1 = kind(e); if (k) e.rz -= k === 5 ? 0 : 8; if (k === 1) { e.frame = 0x14; if (e.s98) { g.sfx(0x289b, e); e.s98 = 0; } } else if (k === 2) ; else if (k === 3) { e.sc = 200; e.ry = 0x300; } else if (k === 4) { e.sc = 200; e.ry = 0x11e; } else { e.rz -= 8; e.sc = 400; e.ry = 0x11e; gone(g, e); return; } if (behind) g.free(e); return; }
  if (e.c11e === 2) { e.sc = 0x100; e.ry = 0x300; if (behind) g.free(e); return; } if (e.c11e === 3) { e.sc = 0x100; e.ry = 0x100; } gone(g, e);
}];

const apart = (g, L, i, w) => { const K = [...L, ...L.rest || []], a = K[i]; for (let j = i + 1; j < K.length; j++) { const b = K[j], d = g.diff(a, b); a.u2 = 0; if (near(d[2], w) && near(d[0], w)) { a.u2 = 0x18; if (!(a.dz & 255)) { b.dz = 0; a.dz = 255; } } } }; // 10001190: the count is that of the start, so behind the last part follow what the list still holds from before; its test for 0xff compares a byte with -1 and never holds
A[43] = [(g, e) => { // 10010370: rolling stones, one big or many small
  e.u1 = kind(e); if (!e.st) e.st = 8; e.hit = 8; e.frame = 0; e.fl = 2; e.df |= MODEL; e.c11e = e.u1 ? 0x20 : 0; e.t = 0x1e; e.s98 = 1; g.kidsNew(e);
  for (let i = 0; i < e.u1; i++) { const k = g.kidAdd(e, 0x2b, e.x - i * 0x800000, e.y, e.z); if (!k) continue; Object.assign(k, { frame: 0xd, fl: 2, u0: rnd(0x14) + 0x14, u1: 0, t: rnd(16) + 0x14, st: 2, dx: 255, dz: 0, sc: e.u1 === 1 ? 0x200 : 0x100, my: 0x40000, mx: rnd(0x40000) + 0x60000, mz: rnd(0x40000) + 0x40000, ax: rnd(0x4000) + 0x2000, az: rnd(0x4000) + 0x2000, vx: 0, vz: 0 }); k.df |= MODEL; g.fxOn(k, 0x2002); if (i & 1) { k.dz = 255; k.x -= 0x400000; } }
}, (g, e) => { // 10010590
  const p = g.p, big = e.u1 === 1; for (let i = 0; i < (e.kids || []).length; i++) { const k = e.kids[i]; if (e.s98) { g.sfx(big ? 0x2892 : 0x2893, k); e.s98 = 0; } k.rx += k.t; if (k.st === 0x20) { if (k.u0-- < 0) k.st = 2; } else { if (k.st & 2) { k.u1 -= 8; if (k.u1 >>> 0 <= rnd(16) - 0x20 >>> 0) k.st = 4; } if (k.st & 4) { k.u1 += 8; if (k.u1 >= 0) { k.u0 = rnd(0xa0); k.st = 0x20; k.u1 = 0; } } }
    apart(g, e.kids, i, 0x30); const z = k.z >> 16, c = g.map.surface(k.x >> 16, k.y >> 16, z + (k.z < 1 ? -e.c11e : e.c11e), e.path); if (c === 0x5e) k.dz = 0; else if (c === 0x5d) k.dz = 255; const d = g.diff(k, p);
    if (same(g, e)) { if (big) { if (near(d[2], 0x40) && near(d[0], 0x60) && near(d[1], 0x50)) { hit(g, e, 0x26); if (g.power) { puff(g, e.x - 0x400000, e.y, e.z); if (!(g.stat.vases & 8) && e.path) { const v = g.add(8, p.x, p.y, p.z, e.path); if (v) g.anim(v, 5); } g.sfx(0xe0a9, k); for (let j = 0; j < 16; j++) { const o = g.add(0x4004, p.x + 0x800000, p.y - X(rnd(0x80)), p.z + X(rnd(0x100) - rnd(0x100))); if (o) { o.my = o.vy = X(rnd(4) + 16); o.by = 0x28000; o.mx = o.vx = X(rnd(8) + 30); o.ax = 0; o.bx = 0x100; o.az = rnd(0x20); o.mz = 0x1e0000; o.frame = j & 3 ? 0x1b : 0x1a; o.dx = 0; o.dz = j & 2 ? 255 : 0; } } g.free(e); return; } } } else if (g.near(k, p, 0x40)) hit(g, e, 0x27); }
    g.snap(k); k.dx = 255; k.y -= big ? 0x280000 : 0x40000; g.moveZ(k); g.moveXY(k); if (g.far(k, 0)) { g.kidDrop(e, k); g.free(k); }
  } gone(g, e, 0);
}];
A[45] = [(g, e) => { // 10010b10: four pot men in a row
  if (!e.st) e.st = 8; e.u1 = 4; e.frame = 0; e.fl = 2; e.hit = 0; e.c11e = 0x180; e.t = 1; e.s98 = 0x40; g.kidsNew(e); for (const z of [0, 2, 4, 5]) { const k = g.kidAdd(e, 0x2c, e.x, e.y, z * 0x400000 + e.z); if (!k) continue; Object.assign(k, { t: 1, fl: 2, st: 2, cb: 0, dx: 255, dz: 255, u0: 0, u1: 1, s98: 0, my: 0x40000, mx: rnd(0x80000) + 0x50000, mz: 0, ax: rnd(0x4000) + 0x2000, az: rnd(0x2000) + 0x2000, vx: 0, vz: 0 }); g.fxOn(k, 0x2017); g.anim(e, 1); k.a = e.a; }
}, (g, e) => { // 10010df0
  const p = g.p; for (let i = 0; i < (e.kids || []).length; i++) { const k = e.kids[i]; k.mz = rnd(0x10000) + 0x40000; if (k.st) { g.sfx(0x28a6, k); dusts(g, k); k.st = 0; } if (e.kids.includes(k)) apart(g, e.kids, e.kids.indexOf(k), 0x20); g.collide(k, g.soft); g.collide(k, g.haz); const d = g.diff(k, p);
    if (same(g, e) && !k.cb && near(d[2], 0x10) && near(d[0], 0x10, 0x20)) { hit(g, e, 0x22); k.cb = 1; dustsOff(k); bits(g, k, POTS2); g.unlink(k); g.sfx(0xe0a7, k); g.kidDrop(e, k); g.free(k); continue; }
    if (!same(g, e)) continue; /* they stand still until he is on their way */ const c = g.map.surface(k.x >> 16, k.y >> 16, (k.z >> 16) + (k.z < 0 ? 0 : 0x20), k.path); if (c === 0x5e) { k.dz = 0; k.mz = rnd(0x10000) + 0x60000; } if (c === 0x5d) { k.dz = 255; k.mz = rnd(0x10000) + 0x60000; } g.snap(k); k.dx = 255; g.moveZ(k); g.moveXY(k); g.pairs(k); dustsAt(g, k); if (g.far(e)) { for (const q of e.kids) dustsOff(q); g.free(e); return; } }
}];
A[50] = [(g, e) => { e.fl = 0x202; e.st = 2; e.t = 1; e.hit = rnd(2) - rnd(2); g.fxOn(e, 0x2018); e.s126 = 0; e.y = 0x1e80000; if (e.src) e.src.y = e.y; g.anim(e, 0); }, (g, e) => { // 100113f0: a fish jumping out of the water
  const q = e.src || e, i = e.i; if (i < 6 || i > 0x11) e.y = q.y; else { e.x -= 0x40000; e.z += X(e.hit); e.y = q.y - (T(e.s126) * 0xa40 & -65536); e.s126 += 0x46; } if (i === 0x1a) { e.x = q.x; e.z = q.z; e.y = q.y; e.hit = rnd(2) - rnd(2); e.s126 = 0; } if (g.touch(e, g.p)) hit(g, e, 0x2a); g.pairs(e); if (!e.gone) gone(g, e);
}];
A[51] = [(g, e) => { e.fl = 2; e.st = 2; e.t = 1; e.hit = 0x1e; g.fxOn(e, 0x2018); e.y = 0x1e10000; e.s98 = 1; g.anim(e, 1); }, (g, e) => { const q = e.src || e; e.z = q.z; if (e.i >= 0xe && e.i < 0x16) { if (e.s98) { e.s98 = 0; e.z = q.z - 0x640000; } } else if (e.i >= 0x16) e.s98 = 1; if (g.touch(e, g.p)) hit(g, e, 0x2a); g.pairs(e); if (!e.gone) gone(g, e); }]; // 100115e0
A[54] = [(g, e) => { e.fl = 0x202; e.u2 = 0xb40000; g.snap(e); e.frame = 0x2b; }, nop]; A[61] = [(g, e) => { e.fl = 0x202; g.snap(e); e.frame = 0; }, nop];
const DOWN = [0, -0x78, -0xf4, 0], hang = (e, k, i, len) => { const u = e.hit, l = i === 3 ? len : DOWN[i]; k.rz = u >> 2; k.x = e.x; k.z = X(-l * T(u) >> 12) + e.z; k.y = X(l * T(u + 1024) >> 12) + e.y - 0x800000; }; // 10011b90, 10012aa0
const chain = (g, e, last, all) => { g.kidsNew(e); [0, 0x780000, 0xf40000, 0x1b80000].forEach((y, i) => { const v = i & 1 ? 0xf00000 : 0xc00000, k = kid(g, e, 0x2a, y, 0, { frame: i === 3 ? last : 0xc, dx: 0, dz: 0, my: v, mx: v, mz: 0, vy: 0x100, ay: 0x30000, by: 0, ax: 0, bx: 0, dy: 0, u2: i ? 0 : 1 }); if (k && (all || i === 3)) g.fxOn(k, 0x2002); return k; }); };
A[55] = [(g, e) => { Object.assign(e, { hit: 0x800, s126: 0x800, c11e: 0, s98: 0, u1: 4, u2: 0, t: 0, u0: rnd(6) + 12, mz: 1, mx: 1, fl: 2, st: 8 }); chain(g, e, 0xb, 1); }, (g, e) => { // 10011760: an axe on a chain
  const p = g.p; let k; (e.kids || []).forEach((q, i) => { k = q; e.hit = (T(e.s126) << 9 >> 12) + 0x800; if (q.frame === 0xb) { if (e.hit < 0x800 && e.mz) { e.mz = 0; e.mx = 1; g.sfx(0x6094, q); } if (e.hit > 0x800 && e.mx) { e.mz = 1; e.mx = 0; g.sfx(0x6095, q); } } hang(e, q, i, -0x1b4); e.s126 = s16(e.s126 + e.u0); }); if (k && k.frame === 0xb && same(g, e) && near(p.z - k.z, 0x820000) && near(p.x - k.x, 0x80000)) hit(g, e, 0x2c); gone(g, e);
}];
A[62] = [(g, e) => { Object.assign(e, { u1: kind(e), c11e: 0, hit: 0x800, s126: 0x800, s98: 0, u2: 0, t: 0, fl: 2, st: 8, mx: 1, mz: 1, my: 1 }); chain(g, e, e.u1 ? 0x16 : 0x15, 0); const k = e.kids[3]; if (k) k.sc = 400; }, (g, e) => { // 10012500: a ball or a ram on a chain
  const p = g.p; (e.kids || []).forEach((k, i) => { const d = g.diff(k, p); /* where it was before it swings on */ if (e.st & 8) { const u = e.s126 & 0xfff; e.hit = (T(e.s126) << 9 >> 12) + 0x800; e.s126 = u; if (!e.u1) { if (e.hit > 0x7ff) e.hit = -e.hit; } else { if (u && u < 0x800 && e.mz) { g.sfx(0x60a0, k); e.mz = 0; } if (u > 0x7ff && !e.mz) { g.sfx(0x60a0, k); e.mz = 1; } if (u > 0x400 && u < 0xc00 && e.my) { g.sfx(0x609f, k); e.my = 0; } if (u > 0xbff && !e.my) { g.sfx(0x609f, k); e.my = 1; } if (e.hit < 0x801) e.hit = -e.hit; } hang(e, k, i, -0x198); if (!e.s98) e.s126 += 12; }
    if (k.frame === 0x15 && same(g, e)) { const b = g.boxOf(k, 1); if (b && near(d[2], b[3] - b[0] >> 1) && near(d[0], b[5] - b[2] >> 1) && near(d[1], b[4] - b[1])) hit(g, e, 0x25); } }); gone(g, e);
}];
A[56] = [(g, e) => { e.fl = 0x202; e.st = 8; e.t = 1; e.s126 = 0; e.hit = 0x1e; g.fxOn(e, 0x2017); e.y -= 0x200000; g.anim(e, 0); }, (g, e) => { // 10011d30: the target inside a ring
  const p = g.p; if (e.st & 2) { g.anim(e, 1); e.i = 0; e.df = 0x80000004 | 0; g.sfx(0x603e, p); const v = g.add(8, p.x, p.y, p.z, e.path); if (v) { v.mx = 0x160000; v.my = 0x100000; g.anim(v, 1); } e.st = 4; } if (!(e.st & 4) || e.i !== 0x14) { g.pairs(e); if (e.gone || !g.far(e)) return; } g.free(e);
}];
A[57] = [(g, e) => { e.fl = 0x202; e.df = 0x80000007 | 0; e.br = 0xfe; e.st = 2; e.t = 1; e.hit = 0x1e; g.snap(e); g.anim(e, 1); }, (g, e) => { g.pairs(e); if (e.x < g.p.x - 0xc00000) g.free(e); }]; // 10011e50
A[58] = [(g, e) => { e.bank = 3; e.u1 = kind(e); e.fl = 0x202; e.t = 1; e.vx = e.mx = e.ax = e.vz = e.mz = e.az = 0; e.s126 = 0; e.u0 = 0; e.u2 = 1; e.st = 2; g.anim(e, 0); g.snap(e); shade(g, e); }, (g, e) => { // 10011ef0: Philoctetes tells how he is doing
  const s = g.stat; if (g.diff(e, g.p)[0] < 0x280 && e.u2) { const say = (n, st) => { g.speech = 1000 + n; e.st = st; }; if (e.path > 6) say(0x1b, 0x100); if (!e.path) say(0x19, 0x10); if (e.path && e.path < 7) { const h = s.health, m = s.max; if (h === m) say(0x1b, 0x10); if (h < m && h > m >> 1) say(0x1a, 8); if (h <= m >> 1 && h > m >> 2) say(0x16, 8); if (h <= m >> 2 && h > 0) say(0x1c, 4); } e.u2 = 0; }
  if (e.st & 2) g.pairs(e); for (const [b, n] of [[4, 1], [8, 2], [0x10, 3], [0x100, 4]]) if (e.st & b) { g.anim(e, n); e.st = 0x20; } if (e.st & 0x20 && g.pairs(e)) e.st = 0x40; if (e.st & 0x40) { g.anim(e, 0); e.st = 0x80; } if (e.st & 0x80) g.pairs(e); if (!e.gone) gone(g, e);
}];
A[59] = [(g, e) => { e.fl = 0x40202; e.st = 8; e.df |= MODEL; e.hit = 0; }, (g, e) => { e.frame = 0x12; }]; A[66] = [(g, e) => { e.fl = 0x202; e.df = -2147483648; }, (g, e) => { e.frame = 0x119; }]; // 100121c0, 10012190
const RING = { fl: 0x202, st: 8, t: 1, s126: 0, hit: 0, br: 0xfe, s98: 1, u2: 1 };
A[60] = [(g, e) => { Object.assign(e, RING); e.df = 0x80080005 | 0; g.anim(e, 2); }, (g, e) => { // 10012200: a ring to jump through, going up and down
  const p = g.p, q = e.src || e; if (e.s98) { g.sfx(0x289a, e); e.s98 = 0; } if (e.st & 8) { e.k1 = g.add(0x38, e.x, e.y, e.z, e.path); e.k2 = g.add(0x41, e.x, e.y - 0x12e0000, e.z, e.path); e.st = 2; } if (e.st & 2) e.y -= 0x20000; if (e.st & 4) e.y += 0x20000; if (e.y < q.y - 0x200000) e.st = 4; if (e.y > q.y + 0x200000) e.st = 2;
  if (e.k1) e.k1.y = e.y - 0x1360000; if (e.k2) e.k2.y = e.y - 0x14a0000; e.br = e.hit = (T(e.s126) * 0x30 >> 12) + 0xc4; e.s126 += 0x20; g.pairs(e); const d = g.diff(e, p); if (same(g, e) && near(d[2], 0x38) && near(d[0], 0x10) && near(d[1], 0x46, 0x5f)) { if (Math.abs(d[2]) > 0x27 || d[1] < 8 || d[1] > 0x4b) hit(g, e, 0x40); else if (e.u2) { if (e.k1) e.k1.st = 2; p.u0++; e.u2 = 0; } } if (g.far(e)) { drop(g, e.k1, e.k2); g.free(e); }
}];
A[76] = [(g, e) => { Object.assign(e, RING); e.c11e = 0x34; e.df = 0x80000005 | 0; e.y -= 0x800000; g.anim(e, 3); }, (g, e) => { // 10013e30: a ring swinging on a rope
  const p = g.p, q = e.src || e, dx = g.diff(e, p)[0]; if (e.s98) { e.k1 = g.add(0x38, e.x, e.y, e.z, e.path); e.k2 = g.add(0x41, e.x, e.y + 0x340000, e.z + 0x80000, e.path); if (e.k2) { e.k2.frame = 0x27c; e.k2.sc -= 0x40; } g.sfx(0x289a, e); e.s98 = 0; }
  e.rz = T(e.s126) << 6 >> 12; e.s126 = e.s126 + e.c11e & 0xffff; if (e.k1) { e.k1.y = e.y; e.k1.rz = T(e.s126) * 0x35 >> 12; } e.hit = T(e.s126) * 0x35 >> 12; if (e.k2) e.k2.rz = e.hit; g.pairs(e); const z = (q.z >> 16) - (T(e.s126) << 6 >> 12), y = e.y >> 16;
  if (same(g, e) && p.z > X(z - 0x46) && p.z < X(z + 0x46) && p.y > X(y + 0xba) && p.y < X(y + 0x246) && near(dx, 0x20)) { if (p.z > X(z - 0x36) && p.z < X(z + 0x36) && p.y > X(y + 0xca) && p.y < X(y + 0x136)) { if (e.u2) { if (e.k1) e.k1.st = 2; p.u0++; e.u2 = 0; } } else hit(g, e, 0x40); } if (g.far(e)) { drop(g, e.k1, e.k2); g.free(e); }
}];
A[72] = [(g, e) => { e.fl = 0x202; e.bank = 0; e.df |= MODEL; e.frame = 0x18; e.c11e = 0x10; g.snap(e); e.sc = 0x200; e.y -= 0x1000000; e.hit = 0xc0; e.s98 = 1; e.st = 8; }, (g, e) => { // 10012be0: a wind mill
  const p = g.p; e.rz -= e.c11e; const a = (e.rz & 0x3ff) * 4, c = T(a + 1024) * e.hit * 16, s = T(a) * e.hit * 16; if (e.s98) { g.sfx(0x28a2, e); e.s98 = 0; } if (c >> 16 === e.hit || -c >> 16 === e.hit) g.sfx(0x60a1, e);
  if (same(g, e)) for (const k of [1, -1]) if (near(p.z - (e.z + k * s), 0x400000) && near(p.y - Math.abs(k * c - e.y), 0x6e0000) && near(p.x - e.x, 0x5e0000)) { hit(g, e, 0x2d); e.st = 2; } if (e.st & 2) e.c11e = 8; gone(g, e);
}];
const robe = (g, e) => rnd(3); // the four colours of the watchers' clothes are lost on the PC, where every picture has one palette
A[67] = [(g, e) => { e.s98 = robe(); e.br += rnd(0x20); e.fl = 0x202; e.st = 2; e.t = 1; e.s126 = 0x14; e.c11e = 0; e.hit = rnd(0x78); e.u0 = rnd(0x80) + 0x40; e.u2 = 1; g.snap(e); shade(g, e); g.anim(e, 0); }, (g, e) => { // 10013010: watchers walking up and down
  const z0 = (e.src || e).z; g.snap(e);
  if (e.st & 2) { if (--e.s126 < 0) { e.c11e = 2; e.st = 0x20; g.anim(e, 2); } if (z0 + X(e.u0) < e.z) e.st = 4; g.pairs(e); e.z += X(e.u2); } if (e.st & 0x20 && g.pairs(e)) { e.s126 = rnd(0x78); if (e.c11e & 10) { g.anim(e, 0); e.st = e.c11e; } } if (e.st & 4) { g.anim(e, 1); e.st = 0x10; }
  if (e.st & 0x10 && g.pairs(e)) { if (z0 < e.z) { e.st = 8; e.df |= 0x10; } if (e.z < z0) { e.st = 2; e.df &= ~0x10; } g.anim(e, 0); } if (e.st & 8) { if (--e.s126 < 0) { e.c11e = 8; e.st = 0x20; g.anim(e, 2); } if (e.z < z0 - 0x200000) e.st = 4; g.pairs(e); e.z -= X(e.u2); } if (e.st & 0x40) { g.pairs(e); if (e.a === 0x100355b0) e.x += 0x30000; }
  if (g.diff(e, g.p)[0] < 0x200 && e.st !== 0x40) { e.st = 0x40; if (rnd(0x100) & 5) g.sfx(0x6083, e); g.anim(e, 3); } if (!e.gone) gone(g, e);
}];
A[68] = [(g, e) => { e.fl = 0x202; g.fxOn(e, 0x2017); e.st = 8; e.t = 1; e.c11e = 1; e.hit = 10; e.mx = e.x; e.s98 = 1; e.s126 = 8; e.mz = 0; g.anim(e, 4); g.snap(e); }, (g, e) => { // 10013330: a pot man coming straight at him
  const p = g.p; if (e.s98) { g.sfx(0x28a6, e); dusts(g, e); e.s98 = 0; } const d = g.diff(e, p);
  if (e.st & 8) { if (--e.hit < 0) { e.u0 = p.x; e.u1 = p.y; e.u2 = p.z; e.hit = 5; } if (e.mz < e.u2) e.mz += 0x30000; if (e.u2 < e.mz) e.mz -= 0x30000; e.x = e.mx; e.z = e.mz; e.c11e = 0x40; e.mx -= 0x80000; if (same(g, e) && near(d[2], 0x20) && near(d[0], 0x20)) { hit(g, e, 0x22); g.sfx(0xe0a7, e); e.st = 2; } g.pairs(e); }
  if (e.st & 2) { dustsOff(e); bits(g, e, POTS); g.free(e); return; } g.snap(e); dustsAt(g, e); if (g.far(e)) { dustsOff(e); g.free(e); }
}];
A[70] = [(g, e) => { e.fl = 0x202; e.st = 8; }, (g, e) => { // 10013840: washing on a moving line
  g.map.scroll(1, 0, 1); const one = i => { const k = g.add(0x45, e.x, e.y, e.z, 0); if (k) { k.boss = e; if (i) { k.z -= i * 0x800000; k.y -= [0, 0x400000, 0x800000, 0xc40000, 0x1000000][i]; } } return k; }; if (e.st & 8) { for (let i = 0; i < 5; i++) { const k = one(i); if (k && !i) { k.a = 0x100355d0; k.i = 0; } } e.st = 2; } if (e.st & 4) { one(0); e.st = 2; } gone(g, e);
}];
A[69] = [(g, e) => { e.fl = 0x202; e.st = 2; e.frame = 1; g.snap(e); e.sc = 0x200; e.y += 0x400000; e.c11e = rnd(0x40) + 0x40; }, (g, e) => { e.z -= 0x20000; e.y -= 0x10000; if (e.a === 0x100355d0) g.pairs(e); e.rz = e.hit = T(e.s126) * 0x4c >> 12; e.s126 = e.c11e + e.s126 & 0xffff; if (e.z < -0x2000000) { if (e.boss) e.boss.st = 4; g.free(e); } }]; // 10013a40
A[71] = [(g, e) => { e.u1 = kind(e); if (e.u1) e.df |= 0x10; e.s126 = robe(); e.br += rnd(0x40); e.s98 = rnd(0x28) + 200; e.fl = 0x202; e.st = 8; g.snap(e); g.anim(e, 2); shade(g, e); e.i += rnd(5); e.c11e = rnd(0x14); }, (g, e) => { if (!e.s126 && e.s98-- < 0) { g.sfx(0x6083, e); e.s98 = rnd(0x28) + 200; } if (e.c11e-- < 0 && g.pairs(e)) e.c11e = rnd(0x1e); if (!e.gone) gone(g, e); }]; // 10013b30: cheering watchers
A[73] = [(g, e) => { e.fl = 0x202; e.bank = 0; e.df |= MODEL; e.st = 8; e.frame = 0x19; e.sc = 0x180; e.t = 1; g.snap(e); e.y += 0x200000; }, (g, e) => { // 10013cb0, 1002a090: a post that starts to spin when touched
  const d = g.diff(e, g.p); if (same(g, e) && near(d[2], 0x20) && near(d[0], 0x20)) e.st = 2; if (e.st & 2) { e.ry += 0x30; e.rx = T(e.s126) << 6 >> 12; e.s126 += 0x20; if (e.t) { hit(g, e, 0x35); e.t = 0; } } gone(g, e);
}];
A[74] = [(g, e) => { e.fl = 0x202; e.st = 8; e.u2 = 0; e.df = 0x80000004 | 0; g.anim(e, 0); }, (g, e) => { g.pairs(e); if (!e.gone && (e.u2 || g.far(e))) g.free(e); }]; // 10013d00: dust at the feet of the pot men
A[75] = [(g, e) => { e.fl = 0x202; e.df |= MODEL; e.bank = 0; e.st = 8; e.u1 = kind(e); if (e.u1 < 3) e.frame = 0x1c + e.u1; e.sc = 300; e.t = 1; g.snap(e); e.ry = 0x200; e.z = 0; }, leave[1]]; // 10013d70: gates
L.sky = (g, V) => { const [y, put] = sky(g, V, 10, 0x108, 256); let [lo, hi, on] = g.edges || [0x1e0, 0, 0]; // 1001b7f0: measured by the two effects themselves, with the view of the last picture
  if (!on) return; if (lo === 0x1e0) lo = 0; if (hi < lo || hi > 240) hi = 240; const keep = V.px.slice(); put(y + 256, 256, 1); for (let i = 0; i < V.px.length; i++) { const r = i / 320 | 0; if (r < Math.max(0, lo) || r >= hi) V.px[i] = keep[i]; } }; // 10016c40
L.tick = g => { g.edges = [0x1e0, 0, 0]; };
if (node) module.exports = L; else root.HercRun2 = L;
})(this);
