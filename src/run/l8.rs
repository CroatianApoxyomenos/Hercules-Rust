//! The things of the burning Thebes with the cyclops, level 8 (ENG3.DLL 10001aa0-100071a0).
use super::l2::{splinter, tumble};
use super::shared::*;
use super::*;
fn quakes(g: &mut Run, e: Id) { for _ in 0..3 { g.shake = g[e].u2; g[e].u2 += 2; if g[e].u2 > 8 { g[e].u2 = -8; } } }

// ---- the cyclops ----
fn stamp(g: &mut Run, b: Id) { g[b].bank = if g[b].a == 0x10033100 || g[b].a == 0x100331b0 { 7 } else { 5 }; g.pairs(b); }
pub(super) fn begin(g: &mut Run) { // 10003290
    let path = g[g.p].path; if let Some(k) = g.add(0x3c, 0xa20000, 0x1c60000, 0, path) { g[k].path = path; } let b = g.add(0x29, 0xa20000, 0x1c60000, 0, path); g.boss = b; g.now_cam = g.cam.x; g.was_cam = g.cam.x; if let Some(b) = b { put!(g[b], x: g[g.p].x + 0x6800000, st: 0x42); g.anim(b, 4); }
}
pub(super) fn order(g: &mut Run, c: i64) { let Some(b) = g.boss else { return }; match c { 0x53 => g[b].st = 0x42, 0x54 => { g[b].st = 0x44; g.anim(b, 5); } 0x57 => { g[b].st = 0x41; let n = if g[b].u0 != 0 { 2 } else { 0 }; g.anim(b, n); } _ => { g[b].st = 0x43; g.anim(b, 8); } } } // 10017ae0
pub(super) fn cyclops(g: &mut Run) { // 10003610: he stays a fixed way ahead, the ground codes tell him when to stamp, to throw and to hit
    let Some(b) = g.boss else { return }; let mut d = g.now_cam - g.was_cam; if d < -0x180 { d = 0; } if g[b].x > 0x7f7fffff { put!(g[b], path: g[g.p].path + 1, x: 0); } g[b].x += x(d);
    if g[b].st == 0x41 { g[b].mx = 1; stamp(g, b); for (u, a, c, n) in [(0, 0x36, 0x3a, 1), (1, 0x5b, 0x5f, 0)] { if g[b].u0 == u { if g[b].frame == a { g[b].c11e = 1; } if g[b].frame == c { put!(g[b], c11e: 2, u0: n); g.anim(b, 1); g[b].st = 0x45; } } } }
    if g[b].c11e == 1 || g[b].c11e == 2 { if g[b].mz != 0 { quakes(g, b); g[b].mz -= 1; } } else { g[b].mz = 0x50; g.shake = 0; }
    if g[b].st == 0x42 || g[b].st == 0x45 { g[b].mx = 1; if g[b].st == 0x42 { g[b].c11e = 0; } stamp(g, b); if [0xf, 0x21, 0x94, 0x72, 0x2b, 0x4d, 0xa7, 0x36].contains(&g[b].frame) { g.anim(b, 4); } if g[b].frame == 0xc { let n = g.turn; g.turn = (g.turn + 1) % 3; g[b].s98 += 1; g.anim(b, [3, 6, 7][n as usize]); } }
    if g[b].st == 0x44 { stamp(g, b); if g[b].frame == 0x20 && !g.block { let q = &g[b]; let (qx, qy, qz) = (q.x + 0x1000000, q.y, q.z - 0x400000); g.block = g.add(0x38, qx, qy, qz, 0).is_some(); } if g[b].frame == 0x2b { g[b].st = 0x42; } }
    if g[b].st == 0x43 { stamp(g, b); if g[b].frame == 0xa1 && g[b].mx != 0 { g[b].mx = 0; let q = &g[b]; let (qx, qy, qz, path) = (q.x, q.y - 0x1800000, q.z + 0x800000, q.path); g.add(0x30, qx, qy, qz, path); } if g[b].frame == 0xa7 { g.anim(b, 1); g[b].st = 0x42; } }
    if g.state == State::Dying && g[b].st != 0x47 { put!(g[b], st: 0x47, bank: 7); g.anim(b, 1); } if g[b].st == 0x47 { g[b].mx = 1; g.pairs(b); }
}
pub(super) fn voice(g: &mut Run, e: Id) { let Some(b) = g.boss else { return }; if let Some(&n) = usize::try_from(g[b].my).ok().and_then(|n| [0x211, 0x212, 0x22c, 0x22d].get(n)) { g.sfx(n, None); } g[b].my += 1; if g[b].my > 3 { g[e].my = 0; } } // 10006f70

// ---- houses ----
const DOWN: [i64; 4] = [0, -0x80, -0x100, -0x10b];
fn middle(g: &mut Run, e: Id) { let v = |v: i64| v.sh(23) * 0x800000 + 0x400000; let (a, b) = (v(g[e].x), v(g[e].z)); put!(g[e], x: a, z: b, mx: a, mz: b); }
fn floors(g: &mut Run, e: Id, set: impl Fn(&mut Run, Id, usize)) {
    g.kids_new(e); let (ex, ey, ez) = (g[e].x, g[e].y, g[e].z); for (i, (y, frame, t)) in [(0, 1, 1), (-0x800000, 0xb, 1), (-0x1000000, 2, 0), (-0x11b0000, 3, 0)].into_iter().enumerate() { let Some(k) = g.kid_add(e, 0x29, ex, ey + y, ez) else { continue }; put!(g[k], cb: 1, fl: 2, frame: frame, t: t, dx: 0, dz: 0, my: 0xc00000, mx: 0xc00000, mz: 0, vy: 0x100, ay: 0x30000, by: 0, ax: 0, bx: 0, dy: 0, u0: (i != 0) as i64, u1: 1); g[k].df |= MODEL; set(g, k, i); }
}
fn tower(g: &mut Run, e: Id, s: i64) { // 10001fe0, 10002ac0
    if g[e].kids.is_none() || g[e].t == 0 && g.boss.is_none_or(|b| g[b].c11e != 1) { gone(g, e); return; } g[e].t = 1; let p = g.p; let tops = if s < 0 { [3, 0x2a] } else { [0x28, 0x33] }; let u1 = g[e].u1; let stop = if s < 0 { if u1 == 0 || u1 == 3 { 0xdac } else { 0xc00 } } else if u1 == 0 || u1 == 3 { 0x258 } else { 0x400 };
    let mut i = 0; while let Some(k) = g.kid(e, i) { let d = g.diff(k, p); if g.close(k, p, 0x80) { hit(g, e, 2); }
        if g[e].st == 0x20 { let r = g.bounce2(k); if s > 0 && !r { g[k].rz -= 1; }
            if g[k].hit_ground != 0 && !r { if g[k].t != 1 { if s < 0 && tops.contains(&g[k].frame) { g.snd(0xe205, k); } if i == 3 { let q = &g[k]; let (qx, qy, qz) = (q.x - 0x800000, q.y, q.z + s * 0x600000); puff(g, qx, qy, qz); } g[k].t = 1; }
                if g[k].u2 != 1 { if s > 0 && tops.contains(&g[k].frame) { g.snd(0xe205, k); } wreck(g, 6, 0x4003, |g| { let (kx, ky, kz) = (g[k].x, g[k].y, g[k].z); if s < 0 { [kx, ky + x(rnd(32)), kz + x(rnd(32))] } else { [kx, ky - x(rnd(32)), kz + x(rnd(128))] } }, |g, o, j| { let v = rnd(0x300000) + 0x300000; put!(g[o], my: v, mx: v, mz: v >> 1); if j == 0 { g[o].u0 = 1; } g[o].br = if s < 0 { rnd(32) + 0x80 } else { 0x80 - rnd(64) + rnd(64) }; }, &DX, &DZ); g[k].u2 = 1; } }
            if s > 0 && g[k].x < g[p].x - 0x2580000 { g.kid_drop(e, k); g.free(k); } }
        else { if d[0] < (u1 + 7) * 0x80 { g[e].st = 4; } if g[e].st & 4 != 0 { if g[e].s126 == 0 && if s < 0 { tops.contains(&g[k].frame) } else { g[k].frame == 0x33 } { g.snd(0x6204, k); g[e].s126 = 1; } let u = g[e].hit + s * 6 & 0xfff; g[e].hit = u; if if s < 0 { u < 0xe11 } else { u > 399 } { g[k].u0 = 0; }
            let v = if u1 == 1 || u1 == 2 { 0 } else if (u1 == 0) == (s < 0) { -u } else { u }; let l = DOWN[(g[e].u2 & 3) as usize]; let c = (l * t(u + 1024)).sh(12); put!(g[k], rz: u >> 2, rx: v >> 2, z: x((-l * t(u)).sh(12)) + g[e].z, y: x((c * t(v + 1024)).sh(12)) + g[e].y, x: x((c * t(v)).sh(12)) + g[e].x); g[e].u2 = g[e].u2 + 1 & 3; if if s < 0 { u <= stop } else { u >= stop } { g[e].st = 0x20; } } }
        i += 1;
    } gone(g, e);
}
fn collapse(g: &mut Run, e: Id) { // 100067d0, 100066c0
    if g[g.p].x > 0x1000000 { g[e].u0 = 1; } if g[e].u0 != 0 { for k in g.kids(e) {
        if g[e].st & 4 != 0 {
            if g[e].s126 == 0 && g[k].frame == 3 { g.snd(0x6204, k); g[e].s126 = 1; } if g[k].u2 != 0 { let (kx, ky, kz) = (g[k].x, g[k].y, g[k].z); let y = ky + x(rnd(64)); let z = kz + x(rnd(64)); puff(g, kx - 0x800000, y, z); wreck(g, 3, 0x4003, |_| [kx - 0x800000, ky + x(rnd(32)), kz + x(rnd(32))], |g, o, _| { let v = rnd(0x100000) + 0x100000; put!(g[o], my: v, mx: v, mz: v >> 1); g[o].ay >>= 1; g[o].br = rnd(32) + 0x80; g[o].sc = 0x80 - rnd(64); }, &[255], &DZ); g[k].u2 = 0; }
            g[e].hit -= g[e].c11e; let u = g[e].hit; let l = DOWN[(g[e].t & 3) as usize]; put!(g[k], rx: -(u >> 2), z: g[e].z, y: x((l * t(u + 1024)).sh(12)) + g[e].y, x: x((-l * t(u)).sh(12)) + g[e].x); g[e].t = g[e].t + 1 & 3; if u < -900 { g[e].st = 0x20; }
        }
        if g[e].st & 0x20 != 0 { let r = g.bounce2(k); if g[k].hit_ground != 0 && !r && g[e].s126 != 0 { g.snd(0xe205, k); g[e].s126 = 0; } }
    } } gone(g, e);
}
/// Four or more stones around a thing, up to 32 lower and to the side
fn crumble(g: &mut Run, n: usize, ty: i64, e: Id, set: impl FnMut(&mut Run, Id, usize)) { wreck(g, n, ty, |g| { let (ex, ey, ez) = (g[e].x, g[e].y, g[e].z); [ex, ey + rnd(0x200000), ez + rnd(0x200000)] }, set, &DX, &DZ); }
fn turn_back(g: &mut Run, e: Id, n: i64) { let Some(r) = g.map.along(n, g[e].x.sh(16)) else { return }; if g[e].z <= x(r.z0) { put!(g[e], dz: 0, mz: rnd(F) + 0x70000); } if x(r.z1) <= g[e].z { put!(g[e], dz: 255, mz: rnd(F) + 0x70000); } }
fn flee(g: &mut Run, e: Id) { put!(g[e], my: 0x40000, mx: rnd(0x80000) + 0x90000, mz: 0, ax: rnd(0x4000) + 0x2000, az: rnd(0x2000) + 0x2000, vx: 0, vz: 0, dx: 255); }
fn cry(a: i64) -> i64 { match a { 0x10033418 => 0xe21d, 0x100334a8 | 0x100334d0 => 0xe21e, 0x10033448 | 0x10033610 => 0xe21b, 0x100335b0 => 0xe21c, 0x100336e0 => 0xe215, _ => 0 } }
fn ground(g: &Run, e: Id, z: i64) -> i64 { let q = &g[e]; g.map.surface(q.x.sh(16), q.y.sh(16), q.z.sh(16) + z, q.path) }

pub(super) fn start(g: &mut Run, kd: i64, n: i64, e: Id) {
    let p = g.p; let q = &g[e]; let (ex, ey, ez) = (q.x, q.y, q.z); match (kd, n) {
        (0, 41) => { put!(g[e], s98: 0x50, mz: 0x50, fl: 0x202, df: SPRITE, mode: 6, zs: 0x7fa, t: 0, u2: 0, c11e: 0, u1: 0, my: 0, mx: 1, u0: 1); g.next_anim(e); g[e].frame = 0x2c; } // 10003200
        (0, 60) => { put!(g[e], fl: 0x202, df: SPRITE, mode: 6, zs: 0x7da, t: 0, u2: 0, c11e: 0, u1: 0, u0: 0, frame: 0); g.fx_on(e, 0x2002); g[e].x = g[p].x + 0x6800000; }
        (0, 43 | 46) => { // 10001aa0 (falls to the left), 10002580 (to the right)
            let left = n == 43; put!(g[e], hit: 0, c11e: 0, s126: 0, fl: 2, u0: -4, u2: 0, t: 0, u1: kind(g, e), st: 2); middle(g, e); let u = g[e].u1; floors(g, e, |g, k, i| { g[k].u2 = (i == 0) as i64; if i != 0 { g[k].vy = 0x900; } if i == 3 { put!(g[k], frame: match (left, u != 0) { (true, true) => 0x2a, (true, false) => 3, (false, true) => 0x33, _ => 0x28 }, dz: 255, my: 0x1200000, mx: 0x1200000, mz: 0x200000, vz: 0, vy: 0x2300, az: 0, bx: 0); } });
        }
        (0, 69) => { // 100062f0: a house that falls towards him
            put!(g[e], hit: 0, c11e: rnd(12) + 8, s126: 0, fl: 2, u0: 0, u2: 0, u1: kind(g, e), st: 4); middle(g, e); let z = g[e].z; floors(g, e, |g, k, i| { g[k].u2 = 1; if i != 3 { return; } put!(g[k], fl: 0x400002, dz: 255); if z > 0x15e0000 { g[k].frame = 4; g[k].y -= 0x410000; } if z < 0 { g[k].frame = 0x28; } if z < -0x1000000 { g[k].frame = 0x29; g[k].y -= 0x410000; } });
        }
        (0, 57) => { // 10003ef0: the road sinks, plate by plate
            if g[e].st == 0 { g[e].st = 8; } put!(g[e], frame: 0, fl: 0x40002, hit: 0, c11e: 6, s98: 1, u2: 0); g[e].df |= MODEL; g.kids_new(e); for i in 0..18 { let Some(k) = g.kid_add(e, 0x2f, ex - i / 3 * 0x800000, 0x1800000, ez + i % 3 * 0x800000) else { continue }; put!(g[k], frame: g.t16(0x10034f98 + i * 4), fl: 2, st: 2, vy: x(rnd(3) + 1), dx: 255, dz: 0, ry: 0, sc: 0x200, u0: 1, u1: rnd(0x28) + 2); g[k].df |= MODEL; g[e].s98 = 2; }
        }
        (0, 58) => { if g[e].st == 0 { g[e].st = 8; } put!(g[e], frame: 0, fl: 2); g[e].df |= MODEL; g.kids_new(e); for i in 0..8 { let Some(k) = g.kid_add(e, 0x31, ex - (i >> 2) * 0x800000, ey - (i >> 1 & 1) * 0x800000, ez + (i & 1) * 0x800000) else { continue }; put!(g[k], frame: 1, fl: 2, st: 2); g[k].df |= MODEL; tumble(g, k); } } // 100042a0: what he throws, eight stones in a cube
        (0, 42) => { g[e].df |= MODEL; put!(g[e], fl: 0x400202, u1: rnd(5), st: 8, s98: 1, u2: 0, hit: 0, y: g.home(e)[1] - 0x1000000, c11e: 0x10, dy: 0, cb: 2, my: 0xf00000, mx: 0, mz: 0xf0000, vy: 0, ay: 0x20000, by: 0xffff, t: 10, hit_ground: 0); } // 10004580: a block falling from above
        (0, 48) => { put!(g[e], fl: 0x202, dx: 255, st: 8, hit: 0, c11e: 0x10, dy: 0, my: 0xff00000, mx: 0, mz: 0, vy: 0, ay: 0xf000, by: 0, u0: 0x200000, u1: 0x10, t: 1, sc: 0x200, hit_ground: 0, frame: 0x21); g[e].df |= MODEL; g.fx_on(e, 0x2002); } // 10003340: a ball he rolls down the road
        (0, 67) => { put!(g[e], fl: 0x202, dx: 255, my: 0xff00000, mx: 0, mz: 0, vy: 0x40000, ay: 0xf000, by: 0, u1: kind(g, e), st: 8, frame: 2, rz: 0x100, u2: 0); g[e].df |= MODEL; }
        (0, 72) => { put!(g[e], fl: 0x400202, u1: kind(g, e), st: 8, frame: 0x34, ry: 0x200, sc: 0x200, u2: 0, cb: 2); g[e].df |= MODEL; g.snap(e); g[e].y -= 0x200000; }
        // ---- people and beasts ----
        (0, 45) => { if g[e].st == 0 { g[e].st = 8; } g[e].hit = kind(g, e); g.anim(e, 5); g[e].fl = 0x202; g.fx_on(e, 0x2017); if g[e].hit < 2 { put!(g[e], st: 8, frame: 0x55); } put!(g[e], t: 1, sc: 300, s98: 1); }
        (0, 47) => { // 10002eb0: a burning man with his two flames
            if g[e].st == 0 { g[e].st = 8; } put!(g[e], frame: 0, fl: 2, hit: 0, t: 1); g.kids_new(e); for i in 0..3 { let Some(k) = g.kid_add(e, 0x30, ex, ey, ez) else { continue }; put!(g[k], t: 1, fl: 2, st: 2, u1: 0, u0: 1, dx: 255, dz: 0, mx: 0x70000, ax: 0x3000, vx: 0, vz: 0, az: 0, bz: 0x6000, mz: 0x90000, u2: 1); g.anim(e, i); g[k].a = g[e].a; if i == 0 { g[e].head = Some(k); g.snap(k); } else { g[k].z += if i == 1 { 0x100000 } else { -0x100000 }; g[k].df = if i == 1 { 0x80000004 } else { 0x80000014 }; } }
        }
        (0, 53) => { // 10003bf0: rats
            if g[e].st == 0 { g[e].st = 8; } put!(g[e], u1: kind(g, e), fl: 2, hit: 0, t: 0); let q = g.home(e); g.kids_new(e); for (i, n) in [(0, 0xb), (1, 0xd), (2, 0xe)] { let z = x(rnd(32) * i) + q[2]; let Some(k) = g.kid_add(e, 0x2c, i * 0x200000 + q[0], q[1], z) else { continue }; put!(g[k], t: 1, fl: 2, st: 2, dx: 255, dz: 0, my: 0, mx: 0, mz: rnd(0x40000) + 0x40000, ax: 0x2000, vx: 0, az: rnd(0xa000) + 0x3000, vz: g[k].mz); g.fx_on(k, 0x2002); g.anim(e, n); g[k].a = g[e].a; }
        }
        (0, 59) => { // 100048e0
            put!(g[e], fl: 0x202, u1: kind(g, e), st: 4, y: 0x1c00000); if g[e].u1 == 1 { let v = rnd(0x100000) + 0x200000; put!(g[e], my: v, vy: v, ay: rnd(0x6000) + 0x8fff, by: rnd(0x6000) + 0xffff, mx: 0, vx: 0, bx: rnd(0x1000) + 0x1000, ax: rnd(0x1000) + 0x1000); let v = ((rnd(F) & 0x14ff) - (rnd(F) & 0x14ff)) * 0x100; put!(g[e], mz: v, vz: v * 0x20, az: rnd(2000) - 0x2000, bz: rnd(0x1000) - 0x1000, dy: 0); g.anim(e, 1); } g[e].t = 1; g.snap(e);
        }
        (0, 61) => { put!(g[e], hit: kind(g, e), fl: 0x202, df: SPRITE); g.fx_on(e, 0x2017); put!(g[e], u2: 0, s126: 0x20, c11e: 0, t: 1, st: 2, x: g[p].x + 0x9000000); g.anim(e, 0); }
        (0, 62) => { // 10004dc0: a harpy with a load
            if g[e].st == 0 { g[e].st = 8; } put!(g[e], frame: 0, u1: kind(g, e), fl: 2, hit: 0, t: 1); g.kids_new(e); let Some(k) = g.kid_add(e, 0x32, ex, ey, ez) else { return }; put!(g[k], t: 1, u0: 0, fl: 2, st: 8, cb: 1, dx: 255, dz: 255, my: 0x40000, mx: rnd(0x80000) + 0x90000, mz: 0, ax: rnd(0x4000) + 0x2000, az: rnd(0x2000) + 0x2000, vx: 0, vz: 0); g.fx_on(k, 0x2017); g.anim(e, 0); g[k].a = g[e].a;
        }
        (0, 63) => put!(g[e], st: 2, c11e: 8, u1: 0x18, s126: 0, s98: 0, u0: 0, u2: 0, hit: 0),
        (1, 51) => { put!(g[e], fl: 0x202, df: SPRITE); flee(g, e); put!(g[e], u1: 0, u2: 1, br: 0x80, st: 8); g.snap(e); shade(g, e); } // 100056a0
        (0, 65) => put!(g[e], u1: kind(g, e), path: g[p].path, fl: 0x202, df: SPRITE, c11e: 0),
        (0, 66) => { // 10005a20: people who wait at the side and then run
            put!(g[e], fl: 0x202, df: SPRITE, u1: kind(g, e), st: 8); flee(g, e); put!(g[e], dx: 0, my: 0, mx: 0, c11e: rnd(0x80)); let right = g.home(e)[2] > 0; let u = g[e].u1; if (0..3).contains(&u) { if right == (u != 1) { g[e].df |= 0x10; } g.anim(e, 0xd - u); } g.snap(e); shade(g, e);
        }
        (0, 68) => { put!(g[e], fl: 0x202, df: SPRITE, st: 2); let v = rnd(0x200000) + 0x400000; put!(g[e], my: v, vy: v, ay: rnd(F) + 0x10000, by: rnd(0x80) + 0x100, mx: v >> 1, vx: v >> 1, bx: 0x100 - rnd(32), ax: 0x100 - rnd(32), mz: v >> 3, vz: v >> 3, az: rnd(0x100), bz: rnd(0x100), dy: 0); }
        (0, 70) => { put!(g[e], fl: 0x202, df: 0x80000005, br: 0xfe, st: 2, t: 1, hit: 0x1e, sc: 0x180); g.snap(e); g.anim(e, 0); }
        (0, 71) => { put!(g[e], fl: 0x202, st: 4, hit: rnd(8)); let n = if rnd(0x100) & 1 != 0 { 0 } else { 1 }; g.anim(e, n); g.snap(e); shade(g, e); put!(g[e], u1: g[e].y, s126: rnd(0xfff), c11e: rnd(32) + 32, sc: 0x180, i: rnd(8)); }
        (0, 73) => { put!(g[e], fl: 2, u1: kind(g, e), st: 4, frame: 0x2d, frame2: 0x2e, ry: 0x200, mode: 3, hit: 0, s126: 0, s98: 8); g[e].df |= MODEL; }
        _ => {}
    }
}

pub(super) fn tick(g: &mut Run, kd: i64, n: i64, e: Id) {
    let p = g.p; match (kd, n) {
        (0, 60) => { let mut d = g.now_cam - g.was_cam; if d < -0x80 { d = 0; } if g[e].x > 0x7f7fffff { put!(g[e], x: 0, path: g[p].path + 1); } g[e].frame = 0xf0; g[e].x += x(d); } // 10004b60: the picture of the town far away
        (0, 43) => tower(g, e, -1), (0, 46) => tower(g, e, 1), (0, 69) => collapse(g, e),
        (0, 57) => { // 10004100
            if g.diff(e, p)[0] < 0x400 { quakes(g, e); if g[e].s98 != 0 && g[e].kids.as_ref().is_some_and(|l| !l.is_empty()) { g.sfx(0x213, None); g[e].s98 = 0; } for (i, k) in g.kids(e).into_iter().enumerate() { if [15, 12, 1, 4].contains(&i) { continue; } g[k].u1 -= 1; if g[k].u1 < 1 && g[k].u0 != 0 { let q = &g[k]; let (qx, qy, qz) = (q.x, q.y + 0x200000, q.z); puff(g, qx, qy, qz); g[k].u0 = 0; } let q = &mut g[k]; q.br -= 3; q.y += q.vy; if q.br & 0xffff < 0x33 { q.br = 0x32; } if q.y > 0x1bfffff { q.vy = 0; } } } gone(g, e);
        }
        (0, 58) => if g.diff(e, p)[0] < 0x100 { for k in g.kids(e) { if g[k].gone { continue; } g[k].rx += rnd(0x18); g[k].rz += rnd(0x18); g[k].ry += rnd(0x18); if g.bounce2(k) { g.free(k); } } }, // 100044e0
        (0, 42) => { // 10004650
            g[e].frame = if g[e].st & 8 != 0 { 0 } else { [2, 1, 11, 33, 36][g[e].u1.clamp(0, 4) as usize] }; let d = g.diff(e, p); if d[0] < 0x400 && g[e].hit == 0 { put!(g[e], st: 4, hit: 1); } if near(d[2], 0x36) && d[0] > -10 && d[0] < 0x60 && d[1] < 0x18 { hit(g, e, 0x200); }
            if g[e].st & 4 != 0 { let c = g[e].c11e; g[e].ry += c; g[e].rx += rnd(c * 2); g[e].rz += rnd(c * 2); if g[e].hit_ground != 0 { g.shake = 4; g[e].c11e /= 2; if g[e].t != 1 { let q = &g[e]; let (qx, qy, qz) = (q.x - 0x800000, q.y, q.z); puff(g, qx, qy, qz); g[e].t = 1; } if g[e].s98 == 1 { g.snd(0xe206, e); g.snd(0xe207, e); crumble(g, 8, 0x4003, e, |g, _, n| if n % 4 == 3 { g[e].s98 = 0; }); } } if g.bounce2(e) { g[e].st = 2; g.shake = 0; } } gone(g, e);
        }
        (0, 48) => { // 100033f0
            let d = g.diff(e, p); g[e].hit_ground = 0; if g[e].st & 8 != 0 { let (a, b) = (&g[p], &g[e]); let v = g.angle(a.x, a.z, b.x, b.z); put!(g[e], s98: v, st: 2); }
            if d[0] < 0x578 { if near(d[2], 0x36) && near(d[0], 0x80) { hit(g, e, 2); } if g.bounce2(e) { put!(g[e], u0: 0, u1: 0, hit_ground: 0); } if g[e].hit_ground != 0 { g[e].u0 >>= 3; if g[e].t == 1 { g.snd(0xe206, e); crumble(g, 4, 0x4002, e, |g, o, n| { g[o].sc += 0x80; if n == 3 { g[e].t = 0; } }); } } g[e].ry += g[e].u1; } let q = &mut g[e]; q.x -= q.u0; q.rx += q.u1; q.ry += q.u1; q.rz += q.u1; q.z = 0x400000; gone(g, e);
        }
        (0, 67) => { // 10005e50: the load of the flying woman
            let d = g.diff(e, p); // before he moves it
            if g[e].st & 4 != 0 { g[e].rx += 0x20; g[e].x -= 0x40000; if g.bounce2(e) { g[e].st = 0x20; } if g[e].hit_ground != 0 && g[e].u2 != 1 { g.snd(0xe206, e); let (ex, ey, ez) = (g[e].x, g[e].y, g[e].z); puff(g, ex - 0x800000, ey, ez); wreck(g, 16, 0x4002, |_| [ex, ey + x(rnd(32)), ez + x(rnd(32))], |g, o, _| { let v = rnd(0x300000) + 0x300000; put!(g[o], my: v, mx: v, mz: v >> 1, br: rnd(32) + 0x80); }, &DX, &DZ); g[e].u2 = 1; } }
            if g[e].st & 0x20 != 0 { g[e].rx += 0x20; g[e].x -= 0x40000; } if near(d[2], 0x40) && d[0] > -0x20 && d[0] < 0x40 && d[1] < 0x20 { hit(g, e, 0x200); } gone(g, e);
        }
        (0, 72) => { // 10006c20: a barrier only the strong can break
            let d = g.diff(e, p); if in_box(g, e, d) { hit(g, e, 0x36); if g.power { let (ex, ey, ez) = (g[e].x, g[e].y, g[e].z); puff(g, ex + 0x1000000, ey, ez); g.sfx(0x22b, None); wreck(g, 16, 0x4004, |_| [ex + 0x800000, ey + x(rnd(64) - rnd(64)), ez + x(rnd(128) - rnd(128))], |g, o, _| splinter(g, o, 0x80), &[0], &DZ); g.free(e); return; } } gone(g, e);
        }
        (0, 45) => { // 100023a0
            if g[e].s98 != 0 { g.snd(0x2a16, e); g[e].s98 = 0; } if g.diff(e, p)[0] < 0x300 && g[e].st & 8 != 0 { g[e].st = 2; g.pairs(e); } if g[e].st & 2 != 0 { g[e].df &= !0x10; g[e].z += 0x80000; g.pairs(e); } let c = ground(g, e, 0); if c == 0x5e { g[e].st = 2; } if c == 0x5d { g[e].st = 4; } if g.touch(e, p) { hit(g, e, 0x400); } if g[e].st & 4 != 0 { return g.free(e); } g.snap(e); gone(g, e);
        }
        (0, 47) => { // 10003020
            let q = g[e].head; for (i, k) in g.kids(e).into_iter().enumerate() {
                let cry = g[k].a == 0x10033710; if g[k].u2 == 1 && cry { g.snd(0x2a16, k); g[k].u2 = 0; } g.pairs(k); if g[k].gone { continue; } let d = g.diff(k, p)[0]; if i == 0 && g.touch(k, p) { hit(g, k, 0x400); } g[k].az = 0; if g[k].st & 2 != 0 { g[k].dz = 255; } if g[k].st & 4 != 0 { g[k].dz = 0; }
                if i == 0 { let l = g.haz.clone(); g.collide(k, l); g.snap(k); g[k].dx = 255; g.move_z(k); g.move_xy(k); } else if let Some(q) = q { if g[k].u1 != 0 { g[k].frame = 0; } put!(g[k], x: g[q].x, y: g[q].y, z: g[q].z + if i == 1 { 0x200000 } else { -0x200000 }); }
                if d < -0x20 { if g[k].u0 != 0 { put!(g[k], df: 0x80000005, br: 0x40, u0: 0); if cry { let n = if rnd(2) != 0 { 0x6217 } else { 0x6218 }; g.snd(n, k); } } g[k].br -= 4; }
            } gone_at(g, e, 0);
        }
        (0, 53) => { let z = g.home(e)[2]; for (i, k) in g.kids(e).into_iter().enumerate() { if i == 2 { g[k].df |= 0x10; } g.pairs(k); if g[k].gone { continue; } if ground(g, k, 0) == 0x5e { put!(g[k], dz: 0, st: 2); } else if z + 0x3800000 < g[k].z { g[k].z = z; } g.snap(k); g[k].dx = 255; g.move_z(k); g.move_xy(k); } gone(g, e); }
        (0, 59) => { // 10004a40
            let d = g.diff(e, p); if g[e].u1 == 0 && near(d[2], 0x20) && near(d[0], 0x20) && d[1] < 0x20 { g[p].hp = 10; g.power = true; g.free(e); return; }
            if g[e].u1 == 1 { if near(d[2], 0x20) && near(d[0], 0x20) { if g[e].st & 2 == 0 { g.stat.health += 2; } g[e].st = 2; } if g[e].st & 2 != 0 && (g.bounce(e) || g[e].z.abs() > 0x1800000 || g[e].y > 0x2000000) { g.free(e); return; } } g.pairs(e); if !g[e].gone { behind(g, e, 0x800000); }
        }
        (0, 61) => { // 10004c10: bats circling around him
            if g[e].c11e > 0xffe { g[e].s126 += 4; } let u = g[e].c11e & 0xfff; let r = g[e].s126; put!(g[e], z: g.home(e)[2] + (t(u) * r & -4096) * -0x20, c11e: u + 0x4a, y: g[p].y + (t(u + 1024) * r & -4096) * -0x10 - 0x600000); g[e].x -= 0x60000; g.pairs(e); if g[e].gone { return; } if g.touch(e, p) { hit(g, e, 0x800); } gone(g, e);
        }
        (0, 62) => { // 10005070
            let y0 = g.home(e)[1]; for k in g.kids(e) {
                g[k].mz = rnd(F) + 0x10000; let d = g.diff(k, p)[0]; g[e].c11e -= 1; if g[e].c11e + 1 < 0 { let n = if rnd(0x100) & 1 != 0 { 0x6222 } else { 0x6223 }; g.snd(n, k); g[e].c11e = 100; } if g[k].st & 8 != 0 { let (kx, ky, kz, path) = (g[k].x, g[k].y, g[k].z, g[e].path); let q = g.add(0x43, kx, ky, kz, path); g[e].load = q; if q.is_some() { g[k].st = 4; } } if let (true, Some(q)) = (g[k].st & 4 != 0, g[e].load) { put!(g[q], x: g[k].x, y: g[k].y + 0x600000, z: g[k].z); if d < 0x300 { g[q].st = 4; g.snd(0x6224, k); g[k].st = 2; } } g.pairs(k);
                if d < 900 { let v = x(rnd(7) + 7); g[k].y = (g[k].y + v).min(0x1800000); } else { g[k].y = t(g[k].u0) * 0x400 + y0; g[k].u0 += 0x80; } if d < 0x100 { g[k].z += if g[k].z < 0 { -0x50000 } else { 0x50000 }; g[k].y -= 0x120000; } if g.touch(k, p) { hit(g, k, 4); } let c = ground(g, k, 0x20); if c == 0x5e { put!(g[k], dz: 0, mz: rnd(F) + 0x60000); } if c == 0x5d { put!(g[k], dz: 255, mz: rnd(F) + 0x60000); } g.move_z(k); g.move_xy(k); if gone(g, e) { return; }
            }
        }
        (0, 63) => { // 100053a0: sends people running at him, 0x6e, 0x6f and 0x70 on the ground change how many
            g[e].hit += 1; if g[e].st & 2 != 0 { if rnd(6) != 0 { let mut n = 0; loop {
                g[e].u2 += 1; if g[e].u2 > 0x20 { return; } let qx = g[p].x + x(rnd(0x180) + 0x680); let z = x(rnd(0x80) - rnd(0x80)); if let Some(k) = g.add(0x4033, qx, 0x1c00000, z, 0) { put!(g[k], path: g[e].path, boss: Some(e)); let was = g[e].s126; g[k].dz = rnd(2); g[e].s126 = rnd(11); if was == g[e].s126 { g[e].s126 += 1; } if g[e].s126 > 10 { g[e].s126 = 0; } g[e].s98 = was; let m = g[e].s126; g.anim(e, if m == 5 || m == 7 { 6 } else { m }); put!(g[k], a: g[e].a, i: -1); } n += 1; if n >= rnd(6) { break; }
            } } g[e].st = 4; }
            if g[e].st & 4 != 0 { g[e].c11e -= 1; if g[e].c11e + 1 < 0 { put!(g[e], st: 2, c11e: g[e].u1); } } let c = g.surf(p, 0, 0); if c == 0x6e { put!(g[e], u1: 0x40, c11e: 0x40); } else if c == 0x6f { put!(g[e], u1: 0x20, c11e: 0x20); } else if c == 0x70 { g.free(e); }
        }
        (1, 51) => { // 10005760: one of the people
            g[e].s98 += 1; g[e].mz = rnd(F) + 0x10000; if g[e].boss.is_some_and(|b| g[b].hit & 1 != 0) { let l = g.haz.clone(); g.collide(e, l); } let d = g.diff(e, p); if d.iter().all(|&v| near(v, 0x20)) { hit(g, e, 4); } g[e].dx = 255; let n = match g[e].path { 0 => 2, 1 => 5, 2 => 8, _ => 0 }; turn_back(g, e, n); g.move_z(e); g.move_xy(e); g[e].y = 0x1c00000; g.pairs(e); if g[e].gone { return; }
            if g[e].x < g[p].x + 0x1000000 { let c = cry(g[e].a); if g[e].st & 8 != 0 && c != 0 { g.snd(c, e); } g[e].st = 4; } if g.far(e, 0x100) { if let Some(b) = g[e].boss { g[b].u2 -= 1; } g.free(e); }
        }
        (0, 65) => { g[e].frame = 0; g.target = e; put!(g[p], x: g[e].x, y: g[e].y, z: g[e].z); if g.state != State::Dying { g.die(); } } // 100059d0: a place where he is lost
        (0, 66) => { // 10005b40
            if g[e].st & 8 != 0 { let left = g.home(e)[2] < 0; put!(g[e], hit: if left { 0 } else { 1 }, mz: x(rnd(3) + 3), dz: if left { 0 } else { 255 }, st: 2); }
            if g[e].st & 2 != 0 { let right = g[e].hit != 0; let v = g[e].c11e; let c = ground(g, e, if right { -v - 0x80 } else { v + 0x100 }); if c == if right { 0x5e } else { 0x5d } { put!(g[e], dz: if right { 0 } else { 255 }, st: 4); } }
            if g[e].st & 4 != 0 { let u = g[e].u1; if u < 3 { g.anim(e, [0, 8, 1][u.max(0) as usize]); } flee(g, e); g[e].st = 0x20; } if g[e].st & 0x20 != 0 { g[e].mz = rnd(F) + 0x10000; if g.touch(e, p) { hit(g, e, 4); } turn_back(g, e, 0); } g.move_z(e); g.move_xy(e); g.pairs(e); if !g[e].gone { gone(g, e); }
        }
        (0, 68) => { if !g.bounce(e) { whirl(g, e, 64); } else { still(g, e); } if !near(g.diff(e, p)[1], 0x12d) || g.far(e, 0x100) { g.free(e); } } // 10006150
        (0, 70) => { g.pairs(e); if !g[e].gone { behind(g, e, 0xc00000); } } // 10006aa0: fire
        (0, 71) => { g[e].z += x(g[e].hit + 3); let v = t(g[e].s126) * g[e].c11e; g[e].s126 += 0x20; g[e].y = g[e].u1 - v * 16 - 0x280000; g.pairs(e); if !g[e].gone { gone(g, e); } } // 10006af0: birds
        (0, 73) => { // 10007040: a door that swings
            let c = [256, 192, 256, 128, 0][g[e].hit.clamp(0, 4) as usize]; g[e].c11e = c; g[e].s126 -= 1; if g[e].s126 + 1 < 0 { if g[e].lerp < c { g[e].lerp += g[e].s98; } if c < g[e].lerp { g[e].lerp -= g[e].s98; } } if g[e].lerp == c { g[e].hit += 1; if g[e].hit == 2 { g[e].s126 = 2; } g[e].s98 = [8, 16, 32, 16, 4][rnd(5) as usize]; if g[e].hit == 5 { g[e].hit = 0; } }
        }
        _ => {}
    }
}
