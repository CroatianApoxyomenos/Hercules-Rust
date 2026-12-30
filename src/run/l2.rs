//! The things of the Gauntlet, level 2 (ENG3.DLL 1000d280-10013ea0).
use super::shared::*;
use super::*;
/// A part of a thing, a model, y above and z beside it
fn part(g: &mut Run, e: Id, ty: i64, y: i64, z: i64, set: impl FnOnce(&mut Run, Id)) -> Option<Id> { let q = &g[e]; let (ex, ey, ez) = (q.x, q.y + y, q.z + z); let k = g.kid_add(e, ty, ex, ey, ez)?; g[k].df |= MODEL; set(g, k); Some(k) }
fn drop_all(g: &mut Run, l: [Option<Id>; 2]) { for k in l.into_iter().flatten() { g.free(k); } }
/// A pot man breaks: eight pieces fly off, numbers = their pictures
fn bits(g: &mut Run, e: Id, frames: [i64; 8]) {
    puff(g, g[e].x - 0x400000, g[e].y + 0x80000, g[e].z); for (i, f) in frames.into_iter().enumerate() { let (ex, ey, ez, path) = (g[e].x, g[e].y, g[e].z, g[e].path); let y = ey - x(rnd(0x80)); let z = ez + x(rnd(0x20) - rnd(0x20)); if let Some(k) = g.add(0x4001, ex, y, z, path) { put!(g[k], bank: 3, my: x(rnd(4) + 16), by: 0x28000, mx: x(rnd(8) + 30), ax: 0, bx: 0x100, dy: 255, az: rnd(0x20), mz: 0x1e0000, frame: f, dx: 0, dz: if i & 2 != 0 { 255 } else { 0 }, vy: g[k].my, vx: g[k].mx >> 2); } }
}
const POTS: [i64; 8] = [0x26b, 0x26c, 0x26e, 0x270, 0x26c, 0x26d, 0x26f, 0x271]; const POTS2: [i64; 8] = [0x274, 0x275, 0x277, 0x279, 0x275, 0x276, 0x278, 0x27a];
fn dusts(g: &mut Run, e: Id) { let (x, y, z, path) = (g[e].x, g[e].y, g[e].z, g[e].path); let a = g.add(0x4a, x, y, z - 0x100000, path); let b = g.add(0x4a, x, y, z + 0x100000, path); put!(g[e], d1: a, d2: b); if let Some(a) = a { g[a].df |= 0x10; } }
fn dusts_at(g: &mut Run, e: Id) { let (Some(a), Some(b)) = (g[e].d1, g[e].d2) else { return }; put!(g[a], x: g[e].x, y: g[e].y, z: g[e].z - 0x100000); put!(g[b], x: g[e].x, y: g[e].y, z: g[e].z + 0x100000); }
fn dusts_off(g: &mut Run, e: Id) { for k in [g[e].d1, g[e].d2].into_iter().flatten() { g[k].u2 = 1; } put!(g[e], d1: None, d2: None); }
fn spill(g: &mut Run, k: Id) { for i in 0..8 { let v = rnd(0x200000) + 0x300000; let (kx, ky, kz) = (g[k].x, g[k].y, g[k].z); let y = ky + rnd(0x200000); let z = kz + rnd(0x200000); if let Some(o) = g.add(0x4002, kx, y, z, 0) { put!(g[o], my: v, mx: v, mz: v >> 1, dx: if i & 1 != 0 { 0 } else { 255 }, dz: if i & 2 != 0 { 255 } else { 0 }); } } }
pub(super) fn tumble(g: &mut Run, e: Id) {
    let v = rnd(0x200000) + 0x200000; put!(g[e], my: v, vy: v, ay: rnd(0x6000) + 0x8fff, by: rnd(0x6000) + 0xffff); let v = (rnd(65536) & 0xbcf) + (rnd(65536) & 0xbcf) * 2; put!(g[e], mx: v * 0x80, vx: v * 0x1000, bx: rnd(0x1000) + 0x1000, ax: rnd(0x1000) + 0x1000); let w = (rnd(65536) & 0xfff) * 0x100 - (rnd(65536) & 0xfff) * 0x80; put!(g[e], mz: w, vz: w * 0x20, az: rnd(0x140) - 0x500, bz: rnd(0x1000) - 0x1000, dy: 0);
}
/// 10001190: the count is that of the start, so behind the last part follow what the list still holds from before; its test for 0xff compares a byte with -1 and never holds
fn apart(g: &mut Run, e: Id, i: usize, w: i64) { let mut l = g.kids(e); l.extend(g[e].rest.iter()); let a = l[i]; for &b in &l[i + 1..] { let d = g.diff(a, b); g[a].u2 = 0; if near(d[2], w) && near(d[0], w) { g[a].u2 = 0x18; if g[a].dz & 255 == 0 { g[b].dz = 0; g[a].dz = 255; } } } }
/// A rolling stone turns, waits and turns back
pub(super) fn sway(g: &mut Run, k: Id) { let q = &mut g[k]; if q.st == 0x20 { q.u0 -= 1; if q.u0 + 1 < 0 { q.st = 2; } return; } if q.st & 2 != 0 { q.u1 -= 8; if q.u1 as u32 <= (rnd(16) - 0x20) as u32 { q.st = 4; } } if q.st & 4 != 0 { q.u1 += 8; if q.u1 >= 0 { put!(g[k], u0: rnd(0xa0), st: 0x20, u1: 0); } } }
const DOWN: [i64; 4] = [0, -0x78, -0xf4, 0];
fn hang(g: &mut Run, e: Id, k: Id, i: usize, len: i64) { let u = g[e].hit; let l = if i == 3 { len } else { DOWN[i] }; put!(g[k], rz: u >> 2, x: g[e].x, z: x((-l * t(u)).sh(12)) + g[e].z, y: x((l * t(u + 1024)).sh(12)) + g[e].y - 0x800000); } // 10011b90, 10012aa0
fn chain(g: &mut Run, e: Id, last: i64, all: bool) { g.kids_new(e); for (i, y) in [0, 0x780000, 0xf40000, 0x1b80000].into_iter().enumerate() { let v = if i & 1 != 0 { 0xf00000 } else { 0xc00000 }; let k = part(g, e, 0x2a, y, 0, |g, k| put!(g[k], frame: if i == 3 { last } else { 0xc }, dx: 0, dz: 0, my: v, mx: v, mz: 0, vy: 0x100, ay: 0x30000, by: 0, ax: 0, bx: 0, dy: 0, u2: if i != 0 { 0 } else { 1 })); if let Some(k) = k { if all || i == 3 { g.fx_on(k, 0x2002); } } } }
fn ring(g: &mut Run, e: Id, df: i64) { put!(g[e], fl: 0x202, st: 8, t: 1, s126: 0, hit: 0, br: 0xfe, s98: 1, u2: 1, df: df); }
/// One of the clothes on the line, i places back
fn cloth(g: &mut Run, e: Id, i: i64) -> Option<Id> { let q = &g[e]; let (ex, ey, ez) = (q.x, q.y, q.z); let k = g.add(0x45, ex, ey, ez, 0)?; g[k].boss = Some(e); if i != 0 { g[k].z -= i * 0x800000; g[k].y -= [0, 0x400000, 0x800000, 0xc40000, 0x1000000][i as usize]; } Some(k) }
fn turned(g: &mut Run, e: Id) { g[e].df |= 0x10; }
/// The four colours of the watchers' clothes are lost on the PC, where every picture has one palette
fn robe() -> i64 { rnd(3) }

pub(super) fn start(g: &mut Run, kd: i64, n: i64, e: Id) {
    let q = &g[e]; let (ex, ey, ez, path) = (q.x, q.y, q.z, q.path); match (kd, n) {
        (1, 41) => { put!(g[e], fl: 2, bank: 0, frame: 1, ry: 0x200); g[e].df |= MODEL; } // 1000f3a0
        (1, 47) => { put!(g[e], fl: 2, bank: 0, rz: 0x100, sc: 0x200, br: 0x76); g[e].df |= MODEL; } // 1000f400
        (1, 45) => { g[e].fl = 2; g[e].df |= MODEL; tumble(g, e); } // 1000f650
        (1, 46) => put!(g[e], fl: 0x202, frame: 0, st: 8),
        (0, 41) => { // 1000d280: a stamping block
            put!(g[e], fl: 2, st: 8, hit: 0, sc: 0x200, my: rnd(0x100000) + 0xffffff, mx: 0, mz: 0, vy: 0, ay: rnd(0x20000) + 0x20000, u2: 1, s98: 1, u0: 1, by: 0xffff); g[e].df |= MODEL; g[e].y -= 0x800000; let y = g[e].y; let k = g.add(0x4029, ex, y - 0x800000, ez, path); g[e].k1 = k; if let Some(k) = k { g[k].sc = 600; } let k = g.add(0x4029, ex, y - 0x1000000, ez, path); put!(g[e], k2: k, dy: 0, hit_ground: 0); g.fx_on(e, 0x2002);
        }
        (0, 42 | 53) => { // 1000d7d0, 1000e020: a pillar of four pieces that sways and falls across the road, to the left or to the right
            let right = n == 42; put!(g[e], hit: 0x800, s126: 0x800, st: 0, c11e: 0, s98: 0, u1: 4, u2: if right { 0 } else { 1 }, t: 0, mz: 1, mx: 1, my: 1, fl: 2); g.kids_new(e);
            for i in 0..4 { let v = if i & 1 != 0 { 0xf00000 } else { 0xc00000 }; let k = part(g, e, 0x2a, i * -0x400000, 0, |g, k| put!(g[k], frame: 3, dx: 0, dz: 0, my: v, mx: v, mz: 0, vy: 0x100, ay: 0x30000, by: 0, ax: 0, bx: 0, dy: 0, u2: if right && i == 0 { 1 } else { 0 })); if let (Some(k), true) = (k, i != 0) { g.fx_on(k, 0x2002); } }
        }
        (0, 49) => { put!(g[e], fl: 2, bank: 0, rx: -0x400, st: 8, hit: 0, u1: kind(g, e), mz: 1, sc: 0x180); g[e].df |= MODEL; match g[e].u1 { 0 => g[e].frame = 5, 1 => g[e].frame = 10, _ => {} } g.snap(e); g[e].y += 0x100000; }
        (0, 64) => { put!(g[e], frame: 0, fl: 2, hit: rnd(0x800)); g.anim(e, 0); put!(g[e], st: 8, sc: 0x168, c11e: 0, s126: 1, s98: 1); g.fx_on(e, 0x2017); }
        (0, 65) => { put!(g[e], fl: 2, hit: 0, frame: 0x27d); g[e].df |= 0x80000; g.fx_on(e, 0x2017); g[e].sc = 400; } // 1000ee00
        (0, 44) => { put!(g[e], fl: 2, st: 2, t: 1, c11e: 1, hit: 0, s126: 8, u1: 1); g.anim(e, 4); g.pairs(e); g[e].y = 0x1c00000; g.snap(e); shade(g, e); }
        (0, 46) => { // 1000f460: four turning blades
            g[e].s98 = 1; if g[e].st == 0 { g[e].st = 8; } put!(g[e], frame: 0, fl: 2, hit: 0); g[e].df |= MODEL; g.snap(e); g[e].y -= 0x140000; g.kids_new(e); for (y, z, dx, dz) in [(0, 0, 0, 255), (-0x500000, 0, 0, 0), (0, -0x500000, 0, 255), (-0x500000, -0x500000, 255, 255)] { if let Some(k) = part(g, e, 0x2d, y, z, |g, k| put!(g[k], frame: 0x17, dx: dx, dz: dz)) { g[k].u1 = if g[k].z < 0 { -0x20 } else { 0x20 }; } }
        }
        (0, 47 | 48) => { // 1000f980 (s = -1), 1000fec0 (s = 1): a log on ropes that sweeps the road
            let s = if n == 47 { -1 } else { 1 }; put!(g[e], fl: if s < 0 { 2 } else { 0x202 }, bank: 0, frame: 9, hit: 0, u1: kind(g, e), s126: -1, st: 2, vz: 0, u0: 1, s98: 0, u2: 1); g[e].df |= MODEL; g.fx_on(e, 0x2002); let a = g.add(0x402f, ex, ey, ez + s * 0xc00000, path); let b = g.add(0x402f, ex, ey, ez + s * 0x1c00000, path); put!(g[e], k1: a, k2: b);
        }
        (0, 63) => { put!(g[e], fl: 0x202, frame: 0x10, bank: 0, hit: 0, c11e: 0, sc: 0x140, s98: 1); g[e].df |= MODEL; }
        (0, 43) => { // 10010370: rolling stones, one big or many small
            let u = kind(g, e); g[e].u1 = u; if g[e].st == 0 { g[e].st = 8; } put!(g[e], hit: 8, frame: 0, fl: 2, c11e: if u != 0 { 0x20 } else { 0 }, t: 0x1e, s98: 1); g[e].df |= MODEL; g.kids_new(e);
            for i in 0..u { let Some(k) = g.kid_add(e, 0x2b, ex - i * 0x800000, ey, ez) else { continue }; put!(g[k], frame: 0xd, fl: 2, u0: rnd(0x14) + 0x14, u1: 0, t: rnd(16) + 0x14, st: 2, dx: 255, dz: 0, sc: if u == 1 { 0x200 } else { 0x100 }, my: 0x40000, mx: rnd(0x40000) + 0x60000, mz: rnd(0x40000) + 0x40000, ax: rnd(0x4000) + 0x2000, az: rnd(0x4000) + 0x2000, vx: 0, vz: 0); g[k].df |= MODEL; g.fx_on(k, 0x2002); if i & 1 != 0 { g[k].dz = 255; g[k].x -= 0x400000; } }
        }
        (0, 45) => { // 10010b10: four pot men in a row
            if g[e].st == 0 { g[e].st = 8; } put!(g[e], u1: 4, frame: 0, fl: 2, hit: 0, c11e: 0x180, t: 1, s98: 0x40); g.kids_new(e); for z in [0, 2, 4, 5] { let Some(k) = g.kid_add(e, 0x2c, ex, ey, z * 0x400000 + ez) else { continue }; put!(g[k], t: 1, fl: 2, st: 2, cb: 0, dx: 255, dz: 255, u0: 0, u1: 1, s98: 0, my: 0x40000, mx: rnd(0x80000) + 0x50000, mz: 0, ax: rnd(0x4000) + 0x2000, az: rnd(0x2000) + 0x2000, vx: 0, vz: 0); g.fx_on(k, 0x2017); g.anim(e, 1); g[k].a = g[e].a; }
        }
        (0, 50) => { put!(g[e], fl: 0x202, st: 2, t: 1, hit: rnd(2) - rnd(2)); g.fx_on(e, 0x2018); put!(g[e], s126: 0, y: 0x1e80000); if let Some((p, i)) = g[e].src { g.recs[p][i].y = 0x1e80000; } g.anim(e, 0); }
        (0, 51) => { put!(g[e], fl: 2, st: 2, t: 1, hit: 0x1e); g.fx_on(e, 0x2018); put!(g[e], y: 0x1e10000, s98: 1); g.anim(e, 1); }
        (0, 54) => { put!(g[e], fl: 0x202, u2: 0xb40000); g.snap(e); g[e].frame = 0x2b; } (0, 61) => { g[e].fl = 0x202; g.snap(e); g[e].frame = 0; }
        (0, 55) => { put!(g[e], hit: 0x800, s126: 0x800, c11e: 0, s98: 0, u1: 4, u2: 0, t: 0, u0: rnd(6) + 12, mz: 1, mx: 1, fl: 2, st: 8); chain(g, e, 0xb, true); }
        (0, 62) => { put!(g[e], u1: kind(g, e), c11e: 0, hit: 0x800, s126: 0x800, s98: 0, u2: 0, t: 0, fl: 2, st: 8, mx: 1, mz: 1, my: 1); let last = if g[e].u1 != 0 { 0x16 } else { 0x15 }; chain(g, e, last, false); if let Some(k) = g.kid(e, 3) { g[k].sc = 400; } }
        (0, 56) => { put!(g[e], fl: 0x202, st: 8, t: 1, s126: 0, hit: 0x1e); g.fx_on(e, 0x2017); g[e].y -= 0x200000; g.anim(e, 0); }
        (0, 57) => { put!(g[e], fl: 0x202, df: 0x80000007, br: 0xfe, st: 2, t: 1, hit: 0x1e); g.snap(e); g.anim(e, 1); }
        (0, 58) => { put!(g[e], bank: 3, u1: kind(g, e), fl: 0x202, t: 1, vx: 0, mx: 0, ax: 0, vz: 0, mz: 0, az: 0, s126: 0, u0: 0, u2: 1, st: 2); g.anim(e, 0); g.snap(e); shade(g, e); }
        (0, 59) => { put!(g[e], fl: 0x40202, st: 8, hit: 0); g[e].df |= MODEL; } (0, 66) => put!(g[e], fl: 0x202, df: SPRITE), // 100121c0, 10012190
        (0, 60) => { ring(g, e, 0x80080005); g.anim(e, 2); } (0, 76) => { ring(g, e, 0x80000005); g[e].c11e = 0x34; g[e].y -= 0x800000; g.anim(e, 3); }
        (0, 72) => { put!(g[e], fl: 0x202, bank: 0, frame: 0x18, c11e: 0x10); g[e].df |= MODEL; g.snap(e); g[e].sc = 0x200; g[e].y -= 0x1000000; put!(g[e], hit: 0xc0, s98: 1, st: 8); }
        (0, 67) => { g[e].s98 = robe(); g[e].br += rnd(0x20); put!(g[e], fl: 0x202, st: 2, t: 1, s126: 0x14, c11e: 0, hit: rnd(0x78), u0: rnd(0x80) + 0x40, u2: 1); g.snap(e); shade(g, e); g.anim(e, 0); }
        (0, 68) => { g[e].fl = 0x202; g.fx_on(e, 0x2017); put!(g[e], st: 8, t: 1, c11e: 1, hit: 10, mx: ex, s98: 1, s126: 8, mz: 0); g.anim(e, 4); g.snap(e); }
        (0, 70) => put!(g[e], fl: 0x202, st: 8),
        (0, 69) => { put!(g[e], fl: 0x202, st: 2, frame: 1); g.snap(e); g[e].sc = 0x200; g[e].y += 0x400000; g[e].c11e = rnd(0x40) + 0x40; }
        (0, 71) => { let u = kind(g, e); g[e].u1 = u; if u != 0 { turned(g, e); } g[e].s126 = robe(); g[e].br += rnd(0x40); put!(g[e], s98: rnd(0x28) + 200, fl: 0x202, st: 8); g.snap(e); g.anim(e, 2); shade(g, e); g[e].i += rnd(5); g[e].c11e = rnd(0x14); }
        (0, 73) => { put!(g[e], fl: 0x202, bank: 0, st: 8, frame: 0x19, sc: 0x180, t: 1); g[e].df |= MODEL; g.snap(e); g[e].y += 0x200000; }
        (0, 74) => { put!(g[e], fl: 0x202, st: 8, u2: 0, df: 0x80000004); g.anim(e, 0); }
        (0, 75) => { put!(g[e], fl: 0x202, bank: 0, st: 8, u1: kind(g, e)); g[e].df |= MODEL; if g[e].u1 < 3 { g[e].frame = 0x1c + g[e].u1; } put!(g[e], sc: 300, t: 1); g.snap(e); put!(g[e], ry: 0x200, z: 0); } // 10013d70: gates
        _ => {}
    }
}

pub(super) fn tick(g: &mut Run, kd: i64, n: i64, e: Id) {
    let p = g.p; match (kd, n) {
        (1, 41) => { g[e].frame = 1; gone(g, e); } (1, 47) => { g[e].frame = 0x11; gone(g, e); } (1, 45) | (0, 75) => { gone(g, e); }
        (1, 46) => { // 1000e790: shot of the archer, flies to where he was
            g[e].path = g[p].path; if g[e].st & 8 != 0 { let d = g.diff(e, p); put!(g[e], u0: d[0] - 0x40, u1: d[1], u2: d[2], st: 2); } if g[e].st & 2 == 0 { return; } let q = &g[e]; let (qx, qy, qz) = (q.x, q.y - 0x200000, q.z); g.add(0x2015, qx, qy, qz, 0); let q = &mut g[e]; q.x -= 0x100000; q.y -= q.u1 * F / 16; q.z -= x(q.u2) / if q.u0 != 0 { q.u0 } else { 1 } * 16; let d = g.diff(e, p); if near(d[2], 0x10) && near(d[0], 0x10) { hit(g, e, 0x24); } let (q, px) = (&g[e], g[p].x); if q.z.abs() > 0x2800000 || q.x < px - 0x1800000 || q.x > px + 0x4000000 { g.free(e); }
        }
        (0, 41) => stamp(g, e), (0, 42) => beam(g, e, 1), (0, 53) => beam(g, e, -1),
        (0, 49) => { // 1000e700: a wooden figure that stands up and shoots
            let d = g.diff(e, p); if gone(g, e) { return; } if same(g, e) && near(d[2], 0x10) && near(d[0], 0x20) { hit(g, e, 2); }
            if g[e].st & 8 != 0 { g[e].rx = 0xf18; if d[0] < 0x400 { g[e].st = 2; } if g[e].x < g[p].x - 0xc00000 { g[e].st = 0x20; g.vanish(e); return; } }
            if g[e].st & 2 != 0 { if g[e].mz != 0 { g.snd(0x6089, e); g[e].mz = 0; } g[e].rx += 0x18; if g[e].rx > 0xfff { g[e].st = 0x40; } } if g[e].st & 4 != 0 { g[e].rx -= 0x18; if g[e].rx < 0xf19 { g[e].st = 8; } }
            if g[e].st & 0x40 != 0 { let (a, b) = (&g[e], &g[p]); let v = -g.angle(a.x, a.z, b.x, b.z); g[e].ry = v; if d[0] > 0x80 && near(d[2], 0xec) { if g[e].c11e > 9 { let q = &g[e]; let (qx, qy, qz) = (q.x, q.y - 0x200000, q.z - 0x80000); g.add(0x402e, qx, qy, qz, 0); g.snd(0x288a + rnd(3), e); g[e].c11e = 0; } g[e].c11e += 1; } }
        }
        (0, 64) => { // 1000ebe0: somebody swinging on a rope
            let d = g.diff(e, p); let r = t(g[e].hit) * 0x5a >> 12; let w = (t(r) << 8 >> 12) * 4; g[e].st = if r >= 0 { 4 } else { 2 }; if r > 0x58 && g[e].s126 != 0 { g[e].s126 = 0; g.snd(0x6081, e); } if r < -0x58 && g[e].s126 == 0 { g[e].s126 = 1; g.snd(0x6082, e); } if g[e].st & 4 != 0 { g[e].c11e = 1; } g[e].hit = g[e].hit + 0x30 & 0xfff; g.pairs(e); g[e].rz = r;
            if same(g, e) && w - 0x10 < d[2] && d[2] < w + 0x10 && near(d[0], 0x40) { hit(g, e, 0x23); if g[e].s98 != 0 { g.snd(0x6080, p); g[e].s98 = 0; } } gone(g, e);
        }
        (0, 44) => { // 1000ee40: a pot man rolling from side to side
            let d = g.diff(e, p); g[e].s98 = 1; if g[e].hit != 0 && g[e].c11e != 0 { g.anim(e, 3); g[e].c11e = 0; } g.pairs(e); if g[e].u1 != 0 { g.snd(0x28a6, e); dusts(g, e); g[e].u1 = 0; }
            let q = &mut g[e]; if q.st & 2 != 0 { if q.c11e != 0 { q.z += x(q.s126); } if q.z > 0xc1ffff { q.st = 4; } q.x += t(q.z.sh(16)) * 0xa0 & -65536; } if q.st & 4 != 0 { if q.c11e != 0 { q.z -= x(q.s126); } if q.z < -0xc1ffff { q.st = 2; } q.x -= t((-q.z).sh(16)) * 0xa0 & -65536; }
            if g[e].c11e != 0 && same(g, e) && near(d[2], 0x20) && near(d[0], 0x20) { hit(g, e, 0x22); g.snd(0xe0a7, e); dusts_off(g, e); bits(g, e, POTS); g.free(e); return; } dusts_at(g, e); if g.far(e, 0x100) { dusts_off(g, e); g.free(e); }
        }
        (0, 46) => { // 1000f7b0
            for (i, k) in g.kids(e).into_iter().enumerate() { if i == 0 && g[k].u1 == 0x20 && g[e].s98 != 0 { g.snd(0x28a5, k); g[e].s98 = 0; } let st = g[e].st; if st & 2 != 0 { let q = &mut g[k]; q.u1 -= q.u1.signum(); q.ry += q.u1; } let d = g.diff(k, p); if st & 8 != 0 { g[k].ry += g[k].u1; if same(g, e) && near(d[2], 0x36) && near(d[0], 0x40) { hit(g, e, 0x2b); } } else if st & 2 != 0 && near(d[2], 0x40) && near(d[0], 0x40) { hit(g, e, 0x2b); } } gone(g, e);
        }
        (0, 47) => roller(g, e, -1), (0, 48) => roller(g, e, 1), (0, 63) => cog(g, e), (0, 43) => stones(g, e), (0, 45) => pots(g, e),
        (0, 50) => { // 100113f0: a fish jumping out of the water
            let q = g.home(e); let i = g[e].i; if !(6..=0x11).contains(&i) { g[e].y = q[1]; } else { let has = g[e].src.is_some(); let m = &mut g[e]; m.x -= 0x40000; m.z += x(m.hit); m.y = if has { q[1] } else { m.y } - (t(m.s126) * 0xa40 & -65536); m.s126 += 0x46; } if i == 0x1a { let q = g.home(e); put!(g[e], x: q[0], z: q[2], y: q[1], hit: rnd(2) - rnd(2), s126: 0); } if g.touch(e, p) { hit(g, e, 0x2a); } g.pairs(e); if !g[e].gone { gone(g, e); }
        }
        (0, 51) => { let z = g.home(e)[2]; g[e].z = z; let i = g[e].i; if (0xe..0x16).contains(&i) { if g[e].s98 != 0 { put!(g[e], s98: 0, z: z - 0x640000); } } else if i >= 0x16 { g[e].s98 = 1; } if g.touch(e, p) { hit(g, e, 0x2a); } g.pairs(e); if !g[e].gone { gone(g, e); } } // 100115e0
        (0, 55) => { // 10011760: an axe on a chain
            let mut last = None; for (i, q) in g.kids(e).into_iter().enumerate() { last = Some(q); g[e].hit = (t(g[e].s126) << 9 >> 12) + 0x800; if g[q].frame == 0xb { if g[e].hit < 0x800 && g[e].mz != 0 { put!(g[e], mz: 0, mx: 1); g.snd(0x6094, q); } if g[e].hit > 0x800 && g[e].mx != 0 { put!(g[e], mz: 1, mx: 0); g.snd(0x6095, q); } } hang(g, e, q, i, -0x1b4); g[e].s126 = s16(g[e].s126 + g[e].u0); }
            if let Some(k) = last { if g[k].frame == 0xb && same(g, e) && near(g[p].z - g[k].z, 0x820000) && near(g[p].x - g[k].x, 0x80000) { hit(g, e, 0x2c); } } gone(g, e);
        }
        (0, 62) => { // 10012500: a ball or a ram on a chain
            for (i, k) in g.kids(e).into_iter().enumerate() {
                let d = g.diff(k, p); /* where it was before it swings on */ if g[e].st & 8 != 0 { let u = g[e].s126 & 0xfff; g[e].hit = (t(g[e].s126) << 9 >> 12) + 0x800; g[e].s126 = u; if g[e].u1 == 0 { if g[e].hit > 0x7ff { g[e].hit = -g[e].hit; } } else { if u != 0 && u < 0x800 && g[e].mz != 0 { g.snd(0x60a0, k); g[e].mz = 0; } if u > 0x7ff && g[e].mz == 0 { g.snd(0x60a0, k); g[e].mz = 1; } if u > 0x400 && u < 0xc00 && g[e].my != 0 { g.snd(0x609f, k); g[e].my = 0; } if u > 0xbff && g[e].my == 0 { g.snd(0x609f, k); g[e].my = 1; } if g[e].hit < 0x801 { g[e].hit = -g[e].hit; } } hang(g, e, k, i, -0x198); if g[e].s98 == 0 { g[e].s126 += 12; } }
                if g[k].frame == 0x15 && same(g, e) && in_box(g, k, d) { hit(g, e, 0x25); }
            } gone(g, e);
        }
        (0, 56) => { // 10011d30: the target inside a ring
            if g[e].st & 2 != 0 { g.anim(e, 1); put!(g[e], i: 0, df: 0x80000004); g.snd(0x603e, p); let (q, path) = (&g[p], g[e].path); let (qx, qy, qz) = (q.x, q.y, q.z); if let Some(v) = g.add(8, qx, qy, qz, path) { put!(g[v], mx: 0x160000, my: 0x100000); g.anim(v, 1); } g[e].st = 4; } if g[e].st & 4 == 0 || g[e].i != 0x14 { g.pairs(e); if g[e].gone || !g.far(e, 0x100) { return; } } g.free(e);
        }
        (0, 57) => { g.pairs(e); behind(g, e, 0xc00000); } // 10011e50
        (0, 58) => { // 10011ef0: Philoctetes tells how he is doing
            if g.diff(e, p)[0] < 0x280 && g[e].u2 != 0 { let path = g[e].path; let say = |g: &mut Run, n: i32, st: i64| { g.speech = 1000 + n; g[e].st = st; }; if path > 6 { say(g, 0x1b, 0x100); } if path == 0 { say(g, 0x19, 0x10); } if path != 0 && path < 7 { let (h, m) = (g.stat.health, g.stat.max); if h == m { say(g, 0x1b, 0x10); } if h < m && h > m >> 1 { say(g, 0x1a, 8); } if h <= m >> 1 && h > m >> 2 { say(g, 0x16, 8); } if h <= m >> 2 && h > 0 { say(g, 0x1c, 4); } } g[e].u2 = 0; }
            if g[e].st & 2 != 0 { g.pairs(e); } for (b, n) in [(4, 1), (8, 2), (0x10, 3), (0x100, 4)] { if g[e].st & b != 0 { g.anim(e, n); g[e].st = 0x20; } } if g[e].st & 0x20 != 0 && g.pairs(e) { g[e].st = 0x40; } if g[e].st & 0x40 != 0 { g.anim(e, 0); g[e].st = 0x80; } if g[e].st & 0x80 != 0 { g.pairs(e); } if !g[e].gone { gone(g, e); }
        }
        (0, 59) => g[e].frame = 0x12, (0, 66) => g[e].frame = 0x119, (0, 60) => hoop(g, e), (0, 76) => swing(g, e),
        (0, 72) => { // 10012be0: a wind mill
            g[e].rz -= g[e].c11e; let a = (g[e].rz & 0x3ff) * 4; let r = g[e].hit; let c = t(a + 1024) * r * 16; let s = t(a) * r * 16; if g[e].s98 != 0 { g.snd(0x28a2, e); g[e].s98 = 0; } if c.sh(16) == r || (-c).sh(16) == r { g.snd(0x60a1, e); }
            if same(g, e) { for k in [1, -1] { let (q, h) = (&g[e], &g[p]); if near(h.z - (q.z + k * s), 0x400000) && near(h.y - (k * c - q.y).abs(), 0x6e0000) && near(h.x - q.x, 0x5e0000) { hit(g, e, 0x2d); g[e].st = 2; } } } if g[e].st & 2 != 0 { g[e].c11e = 8; } gone(g, e);
        }
        (0, 67) => watcher(g, e),
        (0, 68) => { // 10013330: a pot man coming straight at him
            if g[e].s98 != 0 { g.snd(0x28a6, e); dusts(g, e); g[e].s98 = 0; } let d = g.diff(e, p);
            if g[e].st & 8 != 0 { g[e].hit -= 1; if g[e].hit < 0 { put!(g[e], u0: g[p].x, u1: g[p].y, u2: g[p].z, hit: 5); } let q = &mut g[e]; if q.mz < q.u2 { q.mz += 0x30000; } if q.u2 < q.mz { q.mz -= 0x30000; } q.x = q.mx; q.z = q.mz; q.c11e = 0x40; q.mx -= 0x80000; if same(g, e) && near(d[2], 0x20) && near(d[0], 0x20) { hit(g, e, 0x22); g.snd(0xe0a7, e); g[e].st = 2; } g.pairs(e); }
            if g[e].st & 2 != 0 { dusts_off(g, e); bits(g, e, POTS); g.free(e); return; } g.snap(e); dusts_at(g, e); if g.far(e, 0x100) { dusts_off(g, e); g.free(e); }
        }
        (0, 70) => { g.map.scroll(1, 0, 1); if g[e].st & 8 != 0 { for i in 0..5 { let k = cloth(g, e, i); if let (Some(k), 0) = (k, i) { put!(g[k], a: 0x100355d0, i: 0); } } g[e].st = 2; } if g[e].st & 4 != 0 { cloth(g, e, 0); g[e].st = 2; } gone(g, e); } // 10013840: washing on a moving line
        (0, 69) => { g[e].z -= 0x20000; g[e].y -= 0x10000; if g[e].a == 0x100355d0 { g.pairs(e); } let v = t(g[e].s126) * 0x4c >> 12; put!(g[e], hit: v, rz: v, s126: g[e].c11e + g[e].s126 & 0xffff); if g[e].z < -0x2000000 { if let Some(b) = g[e].boss { g[b].st = 4; } g.free(e); } } // 10013a40
        (0, 71) => { if g[e].s126 == 0 { g[e].s98 -= 1; if g[e].s98 + 1 < 0 { g.snd(0x6083, e); g[e].s98 = rnd(0x28) + 200; } } g[e].c11e -= 1; if g[e].c11e + 1 < 0 && g.pairs(e) { g[e].c11e = rnd(0x1e); } if !g[e].gone { gone(g, e); } } // 10013b30: cheering watchers
        (0, 73) => spinner(g, e),
        (0, 74) => { g.pairs(e); if !g[e].gone && (g[e].u2 != 0 || g.far(e, 0x100)) { g.free(e); } } // 10013d00: dust at the feet of the pot men
        _ => {}
    }
}
fn stamp(g: &mut Run, e: Id) { // 1000d410
    let p = g.p; fn tie(g: &mut Run, e: Id) { for (k, y) in [(g[e].k1, 0x400000), (g[e].k2, 0x800000)] { if let Some(k) = k { put!(g[k], x: g[e].x, y: g[e].y - y, z: g[e].z); } } } let press = |g: &mut Run, d: [i64; 3]| if same(g, e) && near(d[2], 0x80) && near(d[0], 0x80) && near(d[1], 0xc0) { hit(g, e, 0x21); };
    g[e].frame = 2; if g.diff(e, p)[0] < 0x4c8 && g[e].hit == 0 { put!(g[e], st: 4, hit: 1); }
    if g[e].st & 4 != 0 {
        if g[e].s98 != 0 { g.snd(0x609d, e); g[e].s98 = 0; } g[e].ry += 4; if g[e].hit_ground != 0 { if g[e].u0 != 0 { g.snd(0xe09e, e); g[e].u0 = 0; } g.shake = rnd(6) - rnd(6); /* 1000d3d0: the last offset stays */ if g[e].u2 != 0 { for z in [-0x400000, 0, 0x400000] { let q = &g[e]; let (qx, qy, qz) = (q.x - 0xc40000, q.y + 0x800000, q.z + z); if let Some(q) = puff(g, qx, qy, qz) { g[q].sc = 0x200; } } g[e].u2 = 0; } }
        if g.bounce2(e) { g[e].st = 2; } tie(g, e); let d = g.diff(e, p); press(g, d); if g[e].x < g[p].x - 0x400000 { let l = [g[e].k1, g[e].k2]; drop_all(g, l); g.free(e); }
    }
    if g[e].st & 2 != 0 {
        let d = g.diff(e, p); if g[e].s98 == 0 { g.snd(0x609c, e); g[e].s98 = 1; } put!(g[e], u0: 1, hit_ground: 0); if g[e].src.is_some() && g.home(e)[1] < g[e].y { g[e].y -= 0x80000; } else { g[e].st = 4; if g.diff(e, p)[0] < 0 { g[e].st = 8; return; } } tie(g, e); press(g, d); if g.far(e, 0x100) { let l = [g[e].k1, g[e].k2]; drop_all(g, l); g.free(e); }
    }
}
fn beam(g: &mut Run, e: Id, s: i64) { // 1000dc20, 1000e2f0
    let p = g.p; let place = |g: &mut Run, k: Id| { let u = g[e].hit; let l = g[e].t * 0x40; g[e].t = g[e].t + 1 & 3; /* 1000dae0: counts its calls, not the parts */ put!(g[k], rz: u >> 2, x: g[e].x, z: x((-l * t(u)).sh(12)) + g[e].z, y: x((l * t(u + 1024)).sh(12)) + g[e].y); g[e].u2 == 0 && u > 0xbff || g[e].u2 == 1 && u < 0x401 };
    for (i, k) in g.kids(e).into_iter().enumerate() { let last = i == 3;
        if g[e].st == 0x20 || g[e].st == 8 { if g[e].st & 0x20 != 0 { let r = g.bounce2(k); if last && r && g[e].my != 0 { g.snd(0x6099, k); g[e].my = 0; } let d = g.diff(k, p); if same(g, e) && near(d[2], 0x24) && d[0] > 0 && d[0] < 0x20 && within(d[1], 0x20, 0x18) { hit(g, e, 2); } if g[k].hit_ground != 0 && !r { g[k].frame = 6; g[k].ry += 0x10; if g[k].u2 != 1 { let q = &g[k]; let (qx, qy, qz) = (q.x - 0x800000, q.y, q.z); puff(g, qx, qy, qz); spill(g, k); g[k].u2 = 1; } } if g[k].x < g[p].x - 0xc00000 && g[e].c11e == 3 { g[e].st = 8; } } }
        else {
            if g.diff(k, p)[0] < 0x280 { g[e].st = 4; } else { let old = g[e].hit; g[e].hit = (t(g[e].s126) * 0x30 >> 12) + 0x800; let u = if s < 0 { old } else { g[e].hit }; if last { if u & 0xfff > 0x800 && g[e].mz != 0 { g[e].mz = 0; g.snd(0x6096, k); } if (u & 0xfff) < 0x800 && g[e].mz == 0 { g[e].mz = 1; g.snd(0x6097, k); } } place(g, k); g[e].s126 = s16(g[e].s126 + 0x20); }
            if g[e].st & 4 != 0 { if last && g[e].mx != 0 { g.snd(0x6098, k); g[e].mx = 0; } g[e].hit = s16(g[e].hit + s * g[e].u1.sh(16)); if g[e].u1 < 0x140000 { g[e].u1 += 0x4000; } if place(g, k) { g[e].st = 0x20; } }
        }
    } gone(g, e);
}
fn roller(g: &mut Run, e: Id, s: i64) { // 1000fab0, 1000ffd0
    let p = g.p; let d = g.diff(e, p)[0]; put!(g[e], sc: 0x2a0, frame: 9); let path = g[e].path;
    if g[e].s126 == -1 { let q = g.home(e); let w = g.add(0x3f, q[0] - 0x400000, q[1], q[2] + s * 0x1000000, path); g[e].w1 = w; if let Some(w) = w { g[w].c11e = 1; } let w = g.add(0x3f, q[0] - 0xc40000, q[1], q[2] + s * 0x1600000, path); g[e].w2 = w; if let Some(w) = w { g[w].c11e = if s < 0 { 2 } else { 3 }; } g[e].s126 = 1; } g[e].s98 = 1;
    if s > 0 { put!(g[e], rz: 0x200, dz: 255); } let qz = g.home(e)[2]; let ez = g[e].z;
    if if s < 0 { qz + 0xac0000 <= ez } else { ez <= qz - 0xac0000 } { g[e].st = 4; if s < 0 && g[e].u2 != 0 { if d > 0x180 { let (ex, ey) = (g[e].x - 0x800000, g[e].y); puff(g, ex, ey + 0x400000, ez + 0x300000); let y = x(rnd(16) + 0x54 - rnd(16)) + ey; let z = x(rnd(16) + 0x30 - rnd(16)) + ez; puff(g, ex, y, z); } g[e].u2 = 0; } }
    if if s < 0 { ez <= qz + 0x200000 } else { qz - 0x200000 <= ez } { g[e].st = 2; if s < 0 { g[e].u2 = 1; } if d < 0 { put!(g[e], st: 8, az: 0, mz: 0); } }
    if g[e].st & 6 != 0 { let out = g[e].st & 2 != 0; if s > 0 { if out && g[e].u2 != 0 { g.snd(0x60a3, e); g[e].u2 = 0; } else if !out && g[e].u2 == 0 { g.snd(0xe0a4, e); g[e].u2 = 1; } } let f = if g[e].u1 != 0 { 2 } else { 1 }; put!(g[e], az: if out { 0x24000 * f } else { -0x2000 * f }, mz: if out { 0x240000 * f } else { -0x40000 * f }, rx: s16((qz.sh(16) - ez.sh(16)) * 2)); let rx = g[e].rx; for w in [g[e].w1, g[e].w2].into_iter().flatten() { g[w].rz = rx; } }
    g.move_z(e); for (k, z) in [(g[e].k1, 0xc00000), (g[e].k2, 0x1c00000)] { if let Some(k) = k { put!(g[k], x: g[e].x, y: g[e].y, z: g[e].z + s * z, rx: g[e].rx); } } if same(g, e) && near(g[p].z - g[e].z, 0x540000) && within(g[p].x - g[e].x, 0x4e8000, 0x358000) { hit(g, e, 0x28); } if g.far(e, 0x100) { let l = [g[e].k1, g[e].k2]; drop_all(g, l); g.free(e); }
}
fn cog(g: &mut Run, e: Id) { // 10012e40: cog wheels
    let back = g[e].x < g[g.p].x - 0x800000; let c = g[e].c11e;
    if c == 0 { let k = kind(g, e); g[e].u1 = k; if k != 0 { g[e].rz -= if k == 5 { 0 } else { 8 }; } match k { 1 => { g[e].frame = 0x14; if g[e].s98 != 0 { g.snd(0x289b, e); g[e].s98 = 0; } } 2 => {} 3 => put!(g[e], sc: 200, ry: 0x300), 4 => put!(g[e], sc: 200, ry: 0x11e), _ => { g[e].rz -= 8; put!(g[e], sc: 400, ry: 0x11e); gone(g, e); return; } } if back { g.free(e); } return; }
    if c == 2 { put!(g[e], sc: 0x100, ry: 0x300); if back { g.free(e); } return; } if c == 3 { put!(g[e], sc: 0x100, ry: 0x100); } gone(g, e);
}
fn stones(g: &mut Run, e: Id) { // 10010590
    let p = g.p; let big = g[e].u1 == 1; let mut i = 0; while let Some(k) = g.kid(e, i) {
        if g[e].s98 != 0 { g.snd(if big { 0x2892 } else { 0x2893 }, k); g[e].s98 = 0; } g[k].rx += g[k].t; sway(g, k); apart(g, e, i, 0x30); let q = &g[k]; let z = q.z.sh(16); let c = g[e].c11e; let c = g.map.surface(q.x.sh(16), q.y.sh(16), z + if q.z < 1 { -c } else { c }, g[e].path); if c == 0x5e { g[k].dz = 0; } else if c == 0x5d { g[k].dz = 255; } let d = g.diff(k, p);
        if same(g, e) { if big { if near(d[2], 0x40) && near(d[0], 0x60) && near(d[1], 0x50) {
            hit(g, e, 0x26); if g.power { let q = &g[e]; let (qx, qy, qz, path) = (q.x - 0x400000, q.y, q.z, q.path); puff(g, qx, qy, qz); let (hx, hy, hz) = (g[p].x, g[p].y, g[p].z); if g.stat.vases & 8 == 0 && path != 0 { if let Some(v) = g.add(8, hx, hy, hz, path) { g.anim(v, 5); } } g.snd(0xe0a9, k);
                for j in 0..16 { let y = hy - x(rnd(0x80)); let z = hz + x(rnd(0x100) - rnd(0x100)); if let Some(o) = g.add(0x4004, hx + 0x800000, y, z, 0) { splinter(g, o, 0x20); put!(g[o], frame: if j & 3 != 0 { 0x1b } else { 0x1a }, dx: 0, dz: if j & 2 != 0 { 255 } else { 0 }); } } g.free(e); return; }
        } } else if g.close(k, p, 0x40) { hit(g, e, 0x27); } }
        g.snap(k); g[k].dx = 255; g[k].y -= if big { 0x280000 } else { 0x40000 }; g.move_z(k); g.move_xy(k); if g.far(k, 0) { g.kid_drop(e, k); g.free(k); } i += 1;
    } gone_at(g, e, 0);
}
/// A piece of something he broke with his strength flies ahead
pub(super) fn splinter(g: &mut Run, o: Id, az: i64) { let v = x(rnd(4) + 16); put!(g[o], my: v, vy: v, by: 0x28000); let v = x(rnd(8) + 30); put!(g[o], mx: v, vx: v, ax: 0, bx: 0x100, az: rnd(az), mz: 0x1e0000); }
fn pots(g: &mut Run, e: Id) { // 10010df0
    let p = g.p; let mut i = 0; while let Some(k) = g.kid(e, i) { i += 1;
        g[k].mz = rnd(0x10000) + 0x40000; if g[k].st != 0 { g.snd(0x28a6, k); dusts(g, k); g[k].st = 0; } apart(g, e, i - 1, 0x20); let l = g.soft.clone(); g.collide(k, l); let l = g.haz.clone(); g.collide(k, l); let d = g.diff(k, p);
        if same(g, e) && g[k].cb == 0 && near(d[2], 0x10) && within(d[0], 0x10, 0x20) { hit(g, e, 0x22); g[k].cb = 1; dusts_off(g, k); bits(g, k, POTS2); g.unlink(k); g.snd(0xe0a7, k); g.kid_drop(e, k); g.free(k); continue; }
        if !same(g, e) { continue; } /* they stand still until he is on their way */ let q = &g[k]; let c = g.map.surface(q.x.sh(16), q.y.sh(16), q.z.sh(16) + if q.z < 0 { 0 } else { 0x20 }, q.path); if c == 0x5e { put!(g[k], dz: 0, mz: rnd(0x10000) + 0x60000); } if c == 0x5d { put!(g[k], dz: 255, mz: rnd(0x10000) + 0x60000); } g.snap(k); g[k].dx = 255; g.move_z(k); g.move_xy(k); g.pairs(k); dusts_at(g, k); if g.far(e, 0x100) { for q in g.kids(e) { dusts_off(g, q); } g.free(e); return; }
    }
}
fn hoop(g: &mut Run, e: Id) { // 10012200: a ring to jump through, going up and down
    let p = g.p; if g[e].s98 != 0 { g.snd(0x289a, e); g[e].s98 = 0; } let (ex, ey, ez, path) = (g[e].x, g[e].y, g[e].z, g[e].path); if g[e].st & 8 != 0 { let a = g.add(0x38, ex, ey, ez, path); let b = g.add(0x41, ex, ey - 0x12e0000, ez, path); put!(g[e], k1: a, k2: b, st: 2); } if g[e].st & 2 != 0 { g[e].y -= 0x20000; } if g[e].st & 4 != 0 { g[e].y += 0x20000; } if g[e].y < g.home(e)[1] - 0x200000 { g[e].st = 4; } if g[e].y > g.home(e)[1] + 0x200000 { g[e].st = 2; }
    if let Some(k) = g[e].k1 { g[k].y = g[e].y - 0x1360000; } if let Some(k) = g[e].k2 { g[k].y = g[e].y - 0x14a0000; } let v = (t(g[e].s126) * 0x30 >> 12) + 0xc4; put!(g[e], hit: v, br: v); g[e].s126 += 0x20; g.pairs(e); let d = g.diff(e, p);
    if same(g, e) && near(d[2], 0x38) && near(d[0], 0x10) && within(d[1], 0x46, 0x5f) { if d[2].abs() > 0x27 || d[1] < 8 || d[1] > 0x4b { hit(g, e, 0x40); } else if g[e].u2 != 0 { if let Some(k) = g[e].k1 { g[k].st = 2; } g[p].u0 += 1; g[e].u2 = 0; } } if g.far(e, 0x100) { let l = [g[e].k1, g[e].k2]; drop_all(g, l); g.free(e); }
}
fn swing(g: &mut Run, e: Id) { // 10013e30: a ring swinging on a rope
    let p = g.p; let dx = g.diff(e, p)[0]; let (ex, ey, ez, path) = (g[e].x, g[e].y, g[e].z, g[e].path); if g[e].s98 != 0 { let a = g.add(0x38, ex, ey, ez, path); let b = g.add(0x41, ex, ey + 0x340000, ez + 0x80000, path); put!(g[e], k1: a, k2: b); if let Some(k) = b { g[k].frame = 0x27c; g[k].sc -= 0x40; } g.snd(0x289a, e); g[e].s98 = 0; }
    g[e].rz = t(g[e].s126) << 6 >> 12; g[e].s126 = g[e].s126 + g[e].c11e & 0xffff; let v = t(g[e].s126) * 0x35 >> 12; if let Some(k) = g[e].k1 { put!(g[k], y: g[e].y, rz: v); } g[e].hit = v; if let Some(k) = g[e].k2 { g[k].rz = v; } g.pairs(e); let z = g.home(e)[2].sh(16) - (t(g[e].s126) << 6 >> 12); let y = g[e].y.sh(16); let (pz, py) = (g[p].z, g[p].y);
    if same(g, e) && pz > x(z - 0x46) && pz < x(z + 0x46) && py > x(y + 0xba) && py < x(y + 0x246) && near(dx, 0x20) { if pz > x(z - 0x36) && pz < x(z + 0x36) && py > x(y + 0xca) && py < x(y + 0x136) { if g[e].u2 != 0 { if let Some(k) = g[e].k1 { g[k].st = 2; } g[p].u0 += 1; g[e].u2 = 0; } } else { hit(g, e, 0x40); } } if g.far(e, 0x100) { let l = [g[e].k1, g[e].k2]; drop_all(g, l); g.free(e); }
}
fn watcher(g: &mut Run, e: Id) { // 10013010: watchers walking up and down
    let z0 = g.home(e)[2]; g.snap(e); let wait = |g: &mut Run, st: i64| { g[e].s126 -= 1; if g[e].s126 < 0 { put!(g[e], c11e: st, st: 0x20); g.anim(e, 2); } };
    if g[e].st & 2 != 0 { wait(g, 2); if z0 + x(g[e].u0) < g[e].z { g[e].st = 4; } g.pairs(e); g[e].z += x(g[e].u2); } if g[e].st & 0x20 != 0 && g.pairs(e) { g[e].s126 = rnd(0x78); if g[e].c11e & 10 != 0 { g.anim(e, 0); g[e].st = g[e].c11e; } } if g[e].st & 4 != 0 { g.anim(e, 1); g[e].st = 0x10; }
    if g[e].st & 0x10 != 0 && g.pairs(e) { let q = &mut g[e]; if z0 < q.z { q.st = 8; q.df |= 0x10; } if q.z < z0 { q.st = 2; q.df &= !0x10; } g.anim(e, 0); } if g[e].st & 8 != 0 { wait(g, 8); if g[e].z < z0 - 0x200000 { g[e].st = 4; } g.pairs(e); g[e].z -= x(g[e].u2); } if g[e].st & 0x40 != 0 { g.pairs(e); if g[e].a == 0x100355b0 { g[e].x += 0x30000; } }
    if g.diff(e, g.p)[0] < 0x200 && g[e].st != 0x40 { g[e].st = 0x40; if rnd(0x100) & 5 != 0 { g.snd(0x6083, e); } g.anim(e, 3); } if !g[e].gone { gone(g, e); }
}
pub(super) fn spinner(g: &mut Run, e: Id) { let d = g.diff(e, g.p); if same(g, e) && near(d[2], 0x20) && near(d[0], 0x20) { g[e].st = 2; } if g[e].st & 2 != 0 { g[e].ry += 0x30; g[e].rx = t(g[e].s126) << 6 >> 12; g[e].s126 += 0x20; if g[e].t != 0 { hit(g, e, 0x35); g[e].t = 0; } } gone(g, e); } // 10013cb0, 1002a090: a post that starts to spin when touched
/// 10016c40; 1001b7f0: the edges of the water are measured by the two effects themselves, with the view of the last picture
pub(super) fn sky(g: &mut Run) {
    let y = shared::sky(g, 10, 0x108, 256); let [mut lo, mut hi, on] = g.edges.unwrap_or([0x1e0, 0, 0]); if on == 0 { return; } if lo == 0x1e0 { lo = 0; } if hi < lo || hi > 240 { hi = 240; } let keep = g.view.ras.px.clone(); crate::hd::rows(lo, hi); sky_at(g, y + 256, 256, true); crate::hd::rows(0, 240); for (i, c) in g.view.ras.px.iter_mut().enumerate() { let r = i as i64 / 320; if r < lo.max(0) || r >= hi { *c = keep[i]; } }
}
