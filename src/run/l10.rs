//! The things of the river of torment, level 10 (ENG3.DLL 10025700-1002a210).
use super::l2::{spinner, splinter, sway};
use super::shared::*;
use super::*;
const LIT: i64 = 0x80000005 - (1 << 32); const LOW: i64 = 0x80000004 - (1 << 32); const HOT: i64 = 0x10039f98; const ASH: i64 = 0x10039fc0;
fn placed(g: &mut Run, e: Id) { put!(g[e], u1: kind(g, e), path: g[g.p].path, fl: 0x202, df: SPRITE, st: 8, t: 1, hit: 0x1e); } // start of most of them
fn flip(g: &mut Run, e: Id) { if g[e].u1 != 0 { g[e].df |= 0x10; } }
fn play(g: &mut Run, e: Id) { g.pairs(e); if !g[e].gone { gone(g, e); } }
fn under(g: &mut Run, e: Id, code: i64) -> bool { if g.touch(e, g.p) { hit(g, e, code); return true; } false }
fn fling(g: &mut Run, e: Id, v: i64, ay: i64, by: i64, x: i64) { put!(g[e], my: v, vy: v, ay: ay, by: by, mx: x, vx: v >> 1, bx: 0x100 - rnd(32), ax: 0x100 - rnd(32), mz: x >> 2, vz: x >> 2, az: rnd(0x100), bz: rnd(0x100), dy: 0); }
fn splash(g: &mut Run, e: Id) { if g[e].s98 != 0 { let n = rnd(5); g[e].u1 = n; g.snd(0x629c + n, e); } g[e].s98 = 0; }
/// Crumbs of rock: like stones, but another thing
fn crumbs(g: &mut Run, n: usize, at: impl FnMut(&mut Run) -> [i64; 3], set: impl FnMut(&mut Run, Id, usize), dx: &[i64], right: bool) { wreck(g, n, 0x3b, at, set, dx, if right { &[255] } else { &DZ }); }
fn pillar(g: &mut Run, e: Id, frame: i64, n: i64, back: bool, shift: u32, sc: i64) { placed(g, e); if sc != 0 { g[e].sc = sc; } g.snap(e); put!(g[e], frame: frame, rz: 0xc0); let v = rnd(0x200000) + 0x200000; let ay = rnd(0x10000) + 0x10000; let by = rnd(0x80) + 0x100; fling(g, e, v, ay, by, v >> shift); if back { g[e].dx = 255; } g.anim(e, n); }
fn thug(g: &mut Run, e: Id) { placed(g, e); g.snap(e); g.next_anim(e); } // the four coats of 1c differ only in the palette, which the PC version does not use
const COAT: i64 = 3; const SIZE: [i64; 10] = [0x40, 0x40, 0x80, 0xc0, 0x100, 0x140, 0x100, 0xc0, 0x80, 0x40];
pub(super) fn blow(g: &mut Run, e: Id) { let (x, y, z) = (g[e].x, g[e].y, g[e].z); if let Some(k) = g.add(0x44, x, y, z, 0) { if g[e].u1 != 0 { g[k].df |= 0x10; } } } // 10026eb0

pub(super) fn start(g: &mut Run, kd: i64, n: i64, e: Id) {
    if kd != 0 { return; } let p = g.p; let q = &g[e]; let (ex, ey, ez) = (q.x, q.y, q.z); match n {
        41 => { if g[e].st == 0 { g[e].st = 8; } g[e].fl = 0x202; g.fx_on(e, 0x2017); g.anim(e, 0); put!(g[e], frame: 0, t: 1, br: 0xfe, mz: 1, c11e: 0, s126: 0, hit: 1); }
        42 => { if g[e].st == 0 { g[e].st = 8; } put!(g[e], c11e: 0, s98: 0, fl: 0x202, df: LIT, br: 0xfe, t: 1, s126: 0x1e, sc: 300, vy: 0xa0000, ay: 0x60000, vz: 0x10000, u1: ey); g.anim(e, 1); }
        43 => { put!(g[e], path: g[p].path, fl: 0x202, df: LIT, br: 0xfe, st: 2, t: 1, u2: 0, hit: 0x1e); g.snap(e); g.anim(e, 3); }
        44 => { put!(g[e], fl: 0x202, df: LIT, u2: 0, u0: 0, u1: 1, s126: 0, c11e: 0, t: 1, br: 0, st: 2); g.anim(e, 0); }
        45 => { put!(g[e], fl: 0x202, df: LIT, br: 0xfe, u2: 0, s126: 0x1c, c11e: 0, t: 1, st: 2, x: g[p].x + 0x9000000); g.anim(e, 1); } // 10025cb0
        67 => { put!(g[e], fl: 0x202, path: g[p].path, df: LIT | 2, br: 0xb4, st: 2, t: 1, u2: 0, hit: 0x1e); g.anim(e, 0); g[e].frame = 0x47; }
        46 => { // 10025ec0: four flying souls
            if g[e].st == 0 { g[e].st = 8; } put!(g[e], u1: 4, frame: 0, fl: 2, hit: 0, c11e: 0x180, t: 1, s98: 0x40, s126: 10, u2: 100); g.kids_new(e);
            for (i, z) in [0, 1, 2, 1].into_iter().enumerate() { let i = i as i64; let Some(k) = g.kid_add(e, 0x29, i * 0x180 * F + ex, (2 - i) * 0x40 * 0x8000 + ey, z * 0x40 * F + ez) else { continue }; g.anim(e, 0); g[k].a = g[e].a; g[k].y -= 0x400000; put!(g[k], t: 1, fl: 2, st: 8, dx: 255, dz: 255, df: LOW, br: 0xfe, sc: 0x180, i: g[k].i + rnd(10), u0: 0, u1: rnd(16) + 0x18, u2: rnd(F), cb: rnd(F) & 255, mx: rnd(0x80000) + 0x10000, ax: rnd(0x4000) + 0x2000, vx: 0, az: rnd(0x4000) + 0x2000, mz: 0, vz: 0x60 - rnd(32), vy: 0x40 - rnd(16), ay: rnd(0x4000) + 0x2000, my: rnd(0x10000) + 0x20000); }
        }
        47 => { put!(g[e], u2: 1, fl: 0x202, df: LIT, st: 8, t: 1, hit: 0x1e); g.snap(e); g.anim(e, 3); g[e].c11e = 2; if (g[e].path == 3 || g[e].path == 4) && g[e].x > 0x74000000 { g[e].y += rnd(0x80) - rnd(0x40); g[e].sc = 0x100 - rnd(32); } }
        48 => { g[e].df |= MODEL; put!(g[e], fl: 0x202, st: 8, s98: 1, u2: 0, hit: 0, c11e: 1, dy: 0, my: 0x1e0000, mx: 0, mz: 0xf0000, vy: 0, ay: 0x20000, by: 0xffff, t: 10, hit_ground: 0, frame: 2, ry: 0x100, sc: 0x200, br: 0xfe, u1: 1, u0: rnd(16) + 0x60, y: ey - 0x4000000); }
        59 => { placed(g, e); put!(g[e], sc: 0x100, frame: 0xd4, rz: 0xc0); let v = rnd(0x200000) + 0x200000; let ay = rnd(0x8000) + 0x8000; let by = rnd(0x80) + 0x100; fling(g, e, v, ay, by, v >> 1); g[e].s98 = 1; }
        65 => { put!(g[e], fl: 2, df: SPRITE, st: 2); let v = rnd(0x100000) + 0x100000; let ay = rnd(0x10000) + 0x10000; let by = rnd(0x80) + 0x100; fling(g, e, v, ay, by, v >> 1); put!(g[e], s98: 1, u0: 1, hit: rnd(0x40)); }
        52 => { put!(g[e], fl: 0x40202, st: 2, u1: 0x400000, ry: 0x200, sc: 0x300, t: 0, br: 0xfe, s126: 0, hit: 1); g[e].df |= 0x10000000; }
        53 => { placed(g, e); put!(g[e], hit: 0, sc: 0x200); g.snap(e); g[e].y -= 0x400000; g[e].frame = 0xaf; flip(g, e); }
        54 => pillar(g, e, 0xb1, 0, false, 3, 0xfa), 55 => pillar(g, e, 0xb2, 1, true, 3, 0), 56 => pillar(g, e, 0xb3, 2, true, 3, 0), 57 => pillar(g, e, 0xb3, 3, true, 1, 0x200), 58 => pillar(g, e, 0xb3, 4, false, 1, 0),
        69 => { // 10029140: a thorn wheel that only the strong can break; the listing shows steps of 0x80000, the code (100292d4) adds 0x200000 and so stops after one
            g[e].u1 = kind(g, e); if g[e].st == 0 { g[e].st = 8; } g[e].df |= 0x10000640; put!(g[e], frame: 0, fl: 2, hit: 8, c11e: 0x20, t: 0x1e, s98: 1); g.kids_new(e); if let Some(k) = g.kid_add(e, 0x2a, ex, ey, ez) { g[k].df |= MODEL; put!(g[k], frame: 7, fl: 2, u0: rnd(20) + 20, u1: 0, t: 0x1e, st: 2, dx: 255, dz: 0, sc: 0x200, br: 0xfe, my: 0x40000, mx: rnd(0x40000) + 0x60000, mz: rnd(0x40000) + 0x40000, ax: rnd(0x4000) + 0x2000, az: rnd(0x4000) + 0x2000, vx: 0, vz: 0); }
        }
        70 => { // 100297d0: a rain of twenty rocks
            put!(g[e], u1: 20, u2: 0x20000, s98: 1, c11e: 100); g.kids_new(e); for i in 0..20 { let z = x(rnd(0x100) - rnd(0x100)) + ez; if let Some(k) = g.kid_add(e, 0x2b, ex - i * 0x800000, -0x1800000, z) { g[k].df |= MODEL; put!(g[k], frame: 7, fl: 2, u0: 1, u1: 0, t: 0x1e, s98: 1, u2: 0x20, sc: SIZE[i as usize % 10], st: 8, dx: 255, dz: 0, my: 0x1e0000, mx: 0, mz: 0xf0000, vy: 0, ay: 0x20000, by: 0xffff); } }
        }
        71 => { g[e].df |= MODEL; put!(g[e], fl: 0x400202, frame: 10, ry: 0x200, sc: 0x180, c11e: 0, s98: 1, br: 0xfe, y: ey - 0x600000); }
        72 => { put!(g[e], fl: 0x202, bank: 0); g[e].df |= MODEL; put!(g[e], st: 8, frame: 15, t: 1); g.snap(e); g[e].ry = 0x200; g[e].y += 0x200000; } // 1002a040
        73 => { g[e].fl = 0x202; g[e].df |= MODEL; put!(g[e], bank: 0, st: 8, u1: kind(g, e)); if let Some(&f) = [13, 14, 16].get(g[e].u1 as usize) { g[e].frame = f; } put!(g[e], sc: 300, t: 1); g.snap(e); g[e].ry = 0x200; } // 1002a180
        // ---- those who wait beside the way ----
        49 => { placed(g, e); g[e].br = 0xfe; g.fx_on(e, 0x2017); g.snap(e); g.next_anim(e); g.anim(e, 0); put!(g[e], s126: 1, c11e: rnd(COAT)); flip(g, e); }
        50 => { thug(g, e); g.anim(e, 0); flip(g, e); }
        68 => { put!(g[e], path: g[p].path, fl: 0x202, df: LIT, br: 0x40, st: 2, t: 1, u2: 0, hit: 0x1e); g.anim(e, 7); }
        51 => { thug(g, e); g.anim(e, 4); put!(g[e], s98: 1, u2: 1); flip(g, e); put!(g[e], c11e: rnd(COAT), y: -0x1800000); }
        61 => { placed(g, e); put!(g[e], sc: 0x100, br: 0x80, df: SPRITE | 0x600); g.snap(e); g.anim(e, 1); flip(g, e); }
        62 => { if g[e].st == 0 { g[e].st = 2; } put!(g[e], fl: 0x202, df: LIT, rz: -0x100); g.anim(e, 2); }
        63 => { if g[e].st == 0 { g[e].st = 2; } put!(g[e], fl: 0x202, df: LIT, br: 0xfe); g.anim(e, 3); }
        64 => { if g[e].st == 0 { g[e].st = 8; } put!(g[e], fl: 0x202, df: SPRITE | 0x10000640, frame: 6, br: 0x80); g.snap(e); g[e].y += 0xc0000; }
        66 => { put!(g[e], fl: 0x202, df: LIT, br: 0xfe); g.snap(e); g.anim(e, 4); }
        60 => { let u = if g[e].src.is_some() { kind(g, e) } else { g.recs.get(g[e].path as usize).and_then(|l| l.first()).map_or(0, |r| r.f) & 255 }; put!(g[e], u1: u, path: g[p].path, fl: 0x202, df: SPRITE, c11e: 0); }
        _ => {}
    }
}

pub(super) fn tick(g: &mut Run, kd: i64, n: i64, e: Id) {
    if kd != 0 { return; } let p = g.p; match n {
        41 => { // 10025770: a bird that drops fire
            if g[e].hit == 0 { return; } if g[e].st == 8 { put!(g[e], x: g[p].x - 0x1800000, y: -0x400000, z: if rnd(0x100) & 1 != 0 { 0x100000 } else { -0x100000 }); let q = &g[e]; let (qx, qy, qz, path) = (q.x - 0x400000, q.y, q.z, q.path); let k = g.add(0x3f, qx, qy, qz, 0); g[e].pal = k; if let Some(k) = k { g[k].path = path; } g.sfx(0x282, None); g[e].st = 2; }
            let d = g.diff(e, p)[0]; if d > 600 { g[e].y -= 0x20000; } if d > 0x258 { g[e].st = 0x20; } else if d > 0x19c { g[e].st = 4; }
            if g[e].st == 4 { g[e].s126 -= 1; if g[e].s126 + 1 < 0 { g[e].c11e += 1; if g[e].c11e < 6 { let q = &g[e]; let (qx, qy, qz, path) = (q.x, q.y, q.z, q.path); if let Some(b) = g.add(0x2a, qx, qy, qz, 0) { g.snd(0x2a84, e); g[b].path = path; } } g[e].s126 = 2; } }
            let qx = g[e].x; g[e].x += 0x160000; if let Some(k) = g[e].pal { put!(g[k], x: qx - 0xa0000, y: g[e].y, z: g[e].z); } g.pairs(e); if d > 0x400 { g[e].hit = 0; if let Some(k) = g[e].pal { g.free(k); } g.free(e); }
        }
        42 => { // 100259e0: its fire
            if g[e].st & 8 != 0 { g[e].st = 2; } if g[e].st & 2 != 0 { let v = t(g[e].c11e); g[e].c11e += 0x60; g[e].y = g[e].u1 - (v & -64) * 0x400; if g[e].c11e > 1999 { g[e].st = 4; } }
            if g[e].st & 4 != 0 { g[e].y += g[e].vy; let r = g.land2(e); g[e].hit = r as i64; if r { g[e].vz = 0; let q = &g[e]; let (qx, qy, qz) = (q.x, q.y, q.z); g.add(0x2b, qx, qy, qz, 0); g.snd(0xe285, e); g.free(e); return; } } if g[e].st & 6 != 0 { let q = &mut g[e]; q.z += if q.s98 != 0 { q.vz } else { -q.vz }; } g.pairs(e);
        }
        43 => { g.pairs(e); if g[e].gone { return; } if g[e].u2 == 0 && g[e].i == 10 { g.anim(e, 2); put!(g[e], i: 0, u2: 1); } under(g, e, 0x30); gone(g, e); } // 10025d80: fire on the ground
        44 => { // 10025b60: a spirit circling around him
            let d = g.diff(e, p)[0]; let a = g[e].c11e & 0xfff; g[e].c11e = a; let q = &mut g[e]; q.br = if d < 0 { 0x94 } else { 0x94 - (d * 0x5765).sh(16) }; if q.br < 0 { q.br &= 0xffff; } if q.u2 > 0xffffff { q.st = 4; } if q.u2 < 1 { q.st = 2; } if q.st & 2 != 0 { q.u2 += 0x20000; } if q.st & 4 != 0 { q.u2 -= 0x20000; }
            put!(g[e], z: g[p].z - (t(a) & -32) * 0x800, x: g[p].x - (t(a + 1024) & -32) * 0x800 + g[e].u2, y: g[p].y - (t(2 * a) & -128) * 0x200 - 0x400000, c11e: a + 0x20 & 0xfff); g.pairs(e);
        }
        67 => { g[e].br -= 15; g[e].sc -= 8; if g[e].br & 0xffff < 0x1f { g.free(e); } } // 10025e30: what the souls leave behind
        46 => { // 10026340
            if !same(g, e) { g.free(e); return; } for (i, k) in g.kids(e).into_iter().enumerate() {
                if i == 0 { g[e].u2 -= 1; if g[e].u2 + 1 < 0 { let n = rnd(4); g[e].u1 = n; g.snd(0xe28e + n, k); g[e].u2 = 100; } } let q = &g[k]; let (kx, ky, kz) = (q.x + 0x100000, q.y, q.z); if let Some(q) = g.add(0x43, kx, ky, kz, 0) { g[q].path = g[e].path; } g.pairs(k);
                let q = &mut g[k]; let a = q.u2; q.x -= q.mx; q.y = (t((a & 0x7ff) * 2 + 1024) * q.vy - 0x40000) * 16; q.u2 = a + 0x20 & 0xfff; q.z = t(a) * q.vz * 16; if q.y < -0x1000000 { q.dy = 0; } if q.y > 0xa0000 { q.dy = 255; } if g.diff(k, p)[0] < -0x80 { g[k].x = g[p].x + 0x9000000; }
            } if g.surf(p, 0, 0) == 0xff86 { g.free(e); }
        }
        47 => { // 10026600: a soul rising out of the river
            g[e].y -= 0x8000 + rnd(0x8000); g.pairs(e); if g[e].gone { return; } if g[e].st & 8 != 0 && g[e].y < -0x600000 { g.snd(0xe28f, e); g[e].st = 2; } if g[e].st & 2 != 0 { g.anim(e, 4); put!(g[e], i: 0, st: 4); } if g[e].st & 4 != 0 && g[e].i > 10 { g.free(e); }
        }
        48 => rock(g, e),
        59 => { if g[e].a == HOT && g[e].hit_ground != 0 { put!(g[e], a: ASH, i: 0); } if g[e].a == ASH && g.pairs(e) { g.free(e); return; } if g[e].gone { return; } if g[e].hit_ground != 0 { splash(g, e); } g.bounce(e); gone(g, e); } // 10028240, 10028390: crumbs, drops of the river
        65 => { if g[e].u1 != 0 && g[e].a == HOT { g.pairs(e); if g[e].gone { return; } } if g[e].hit_ground != 0 { splash(g, e); } if g.bounce(e) { still(g, e); } gone(g, e); } // 10028f20, 10029040
        52 => { // 10027180: a raft that rocks under him
            g[e].frame = 1; let d = g.diff(e, p); let py = g[p].y; let q = &mut g[e]; q.rz = t(q.s126) >> 8; q.s126 = q.s126 + 0x20 & 0xffff;
            if py < 0x400000 { if q.rz < 0 { q.rz += 2; } if q.rz > 0 { q.rz -= 2; } if q.rx < 0 { q.rx += 2; } if q.rx > 0 { q.rx -= 2; } } else if near(d[0], 0x94) { if q.t == 0 { q.u1 = 0x500000; if q.y > 0x6bffff { q.t = 1; } } else { q.u1 = 0x400000; } q.rx = -(d[0] >> 2); if near(d[2], 0x54) { q.rz += d[2] >> 2; } }
            if q.y < q.u1 { q.y += q.hit * 0x40000; } if q.u1 < q.y { q.y -= (q.hit & -2) * 0x8000; } gone(g, e);
        }
        53 => { // 10027370: a pillar that falls across the way
            if g[e].st & 8 != 0 && g.diff(e, p)[0] < 0x300 { g.snd(0xe287, e); for (y, w) in [(0x200000, 0x80), (0x600000, 0x80), (0x800000, 0x80), (0xc40000, 0x20)] { let z = x(rnd(w) - rnd(w)) + g[e].z; let (qx, qy) = (g[e].x - 0x400000, g[e].y - y - rnd(0x200000)); if let Some(k) = puff(g, qx, qy, z) { put!(g[k], br: 0x80, df: LIT); } } put!(g[e], st: 4, br: 0xfe); }
            let u = g[e].u1; if g[e].st & 4 != 0 { let q = &mut g[e]; q.br = (q.br - 0x20).max(0x80); if u < 2 { q.rz += if u != 0 { -q.hit } else { q.hit }; q.hit = (q.hit + 1).min(0x10); if if u != 0 { q.rz < -0xff } else { q.rz > 0xff } { q.st = 2; } } }
            if g[e].st & 2 != 0 {
                g.snd(0xe288, e); g[e].frame = 0; if u != 0 { g[e].z -= 0x1c40000; } let (qx, qy, qz) = (g[e].x, g[e].y - 0x600000, g[e].z); let k = g.add(0x36, qx, qy, qz + 0xe00000, 0); if u != 0 { if let Some(k) = k { g[k].df |= 0x10; } g[e].z += 0x1000000; } let qz = g[e].z; for _ in 0..4 { let z = x(rnd(0x80)) + qz; let q = g.add(0x37, qx, qy, z, 0); if let (Some(q), true) = (q, u != 0) { g[q].df |= 0x10; } }
                crumbs(g, 12, |g| { let z = x(rnd(0x130)) + g[e].z; [g[e].x, g[e].y - rnd(0x400000), z] }, |g, o, _| { let v = rnd(0x200000) + 0x400000; put!(g[o], my: v, mx: v >> 2, mz: v >> 4); }, &DX, u != 0); g[e].st = 0x80;
            } gone(g, e);
        }
        54 => { if !g.bounce(e) { g[e].rz += 0x10; if g[e].hit_ground != 0 { let q = &g[e]; let (qx, qy, qz) = (q.x - 0x400000, q.y, q.z); puff(g, qx, qy, qz); } g.pairs(e); if g[e].gone { return; } } under(g, e, 0x33); gone(g, e); } // 100279f0, 10027b50: the head of the pillar
        55 => { if !g.bounce(e) { g[e].rz += 0x10; g.pairs(e); } if !g[e].gone { gone(g, e); } } // 10027c10, 10027d70
        56 => { if !g.bounce(e) { g.pairs(e); } if !g[e].gone { behind(g, e, 0x400000); } } // 10027db0, 10027f10
        57 | 58 => { if !g.bounce(e) { g.pairs(e); } if !g[e].gone { gone(g, e); } } // 10027f50, 100280f0, 100280b0
        69 => wheel(g, e), 70 => rain(g, e),
        71 => { // 10029ea0: a gate that lifts, with falling water
            if g.diff(e, p)[0] < 0x200 { g.map.scroll(0, 0, -1); if g[e].s98 != 0 { g.snd(0x2a2, e); wreck(g, 16, 0x4002, |g| { let z = x(rnd(0x100) - rnd(0x100)) + g[e].z; [g[e].x, g[e].y - x(rnd(0x40)) - 0x800000, z] }, |g, o, _| { let q = &mut g[o]; q.br = 200; q.my >>= 1; q.mx >>= 4; }, &[255, 0, 255, 0, 255, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0]); g[e].s98 = 0; } g[e].y -= x(rnd(4)) + 0x8000; } gone(g, e);
        }
        72 => spinner(g, e), 73 => { gone(g, e); } // 10013e00
        49 => { // 10026c60: walks up and strikes
            let d = g.diff(e, p)[0]; if g[e].st & 8 != 0 { g[e].x -= 0x60000; if d < 0x140 { g[e].st = 2; } } if g[e].st & 2 != 0 { g.anim(e, 1); put!(g[e], i: 0, st: 4); } if g[e].st & 4 != 0 && g[e].i == 5 { g.anim(e, 2); put!(g[e], i: 0, st: 0x80); } g.pairs(e); if g[e].gone { return; } under(g, e, 4); g.snap(e); gone(g, e);
        }
        50 => { let d = g.diff(e, p)[0]; let q = &mut g[e]; if q.st & 8 != 0 { q.x -= 0x20000; if d < 0x140 { q.st = 2; } } if q.st & 2 != 0 { q.st = 4; } if q.st & 4 != 0 && q.i == 5 { q.st = 0x80; } under(g, e, 4); play(g, e); } // 10026d50, 10026de0
        68 => { if g.pairs(e) { g.free(e); } if !g[e].gone { gone(g, e); } } // 10026af0, 10026b40
        51 => { // 10026fe0: jumps down in front of him
            let d = g.diff(e, p)[0]; if g[e].st & 8 != 0 && d < 0x3c4 { g[e].st = 4; } if g[e].st & 4 != 0 { if g[e].u2 != 0 { g.snd(0x62a1, e); g[e].u2 = 0; } g[e].y += 0x120000; if g.land(e) { g.snd(0x629b, e); g[e].st = 2; } } if g[e].st & 2 != 0 { g.anim(e, 5); put!(g[e], i: 0, st: 0x80); } if g[e].st & 0x80 != 0 && g[e].i == 0x10 { g.anim(e, 2); put!(g[e], i: 0, st: 0x20); } if under(g, e, 0x2f) && g[e].s98 != 0 { g.snd(0x6282, e); g[e].s98 = 0; } play(g, e);
        }
        61 => { // 10028840: a mouth in the wall that spits fire
            g.pairs(e); if g[e].gone { return; } g[e].br = 0x80; if g[e].i == 9 { let q = &g[e]; let right = q.u1 != 0; let (qx, qy, qz, path) = (q.x, q.y - 0x200000, q.z + if right { 0x400000 } else { -0x400000 }, q.path); if let Some(k) = g.add(0x3e, qx, qy, qz, 0) { g[k].path = path; if right { g[k].rz += 0x200; g[k].df &= !0x10; } } } under(g, e, 2); gone(g, e);
        }
        62 => { g.pairs(e); if g[e].gone { return; } let d = g.diff(e, p); if near(d[2], 0x40) && near(d[0], 0x30) && d[1] < 0x1e { hit(g, e, 0x2e); } if g[e].i == 7 { g.free(e); } } // 100289a0
        63 => { g.pairs(e); } // 10028a40: the glow of the bird
        64 => { // 10028ae0: a bone pillar that breaks when touched
            if !same(g, e) { g.free(e); return; } let d = g.diff(e, p); let (ex, ey, ez) = (g[e].x, g[e].y, g[e].z); if g[e].st & 8 != 0 && near(d[2], 0x3c) && near(d[0], 0x10) && d[1] < 0x1e { puff(g, ex, ey, ez); put!(g[e], st: 2, frame: 0); hit(g, e, 0x32); }
            if g[e].st & 2 != 0 { g.snd(0xe286, e); wreck(g, 8, 0x41, |_| [ex, ey - x(rnd(0x40)), ez], |g, o, i| { let v = rnd(0x200000) + 0x300000; put!(g[o], frame: 0x136 + i as i64, my: v, sc: 0x80, mx: v >> 2, mz: v >> 2); }, &DX, &DZ); let right = g[e].u1 != 0; crumbs(g, 12, |_| { let z = x(rnd(0x40) - rnd(0x40)) + ez; [ex, ey - x(rnd(0x60)), z] }, |g, o, i| put!(g[o], my: 0x400000, mx: 0x200000, mz: 0x80000, br: 0x80 - rnd(0x40), dy: 0, sc: 0x100 - rnd(100), frame: [0x138, 0x13b, 0x13d, 0x13c][i & 3]), &[0], right); g[e].st = 4; } gone(g, e);
        }
        66 => if g.pairs(e) { g.free(e); }, // 100279a0
        60 => { // 100284f0: he falls into the river
            g[e].frame = 0; g.target = e; put!(g[p], mx: 0, vx: 0); if g[p].y <= 0xa9ffff { return; } put!(g[p], x: g[e].x.sh(23) * 0x800000, s126: 1); if g.state == State::Dying { return; }
            let right = g[e].u1 != 0; crumbs(g, 24, |g| { let z = x(rnd(16) - rnd(16)) + g[p].z; [x(rnd(4) - rnd(4)) + g[p].x, g[p].y - 0x100000, z] }, |g, o, _| { let v = rnd(0x400) + 0x100000; put!(g[o], my: v, vy: v, mx: v >> 2, mz: v >> 4, bank: 4, by: 0x18000, a: HOT, i: 0, bx: g[o].bx * 2, sc: rnd(0x40) + 0x80, br: rnd(0x40) + 0x80, dy: 255, u1: 1, frame: 0x152); }, &[0, 255], right); g.die();
        }
        _ => {}
    }
}
fn rock(g: &mut Run, e: Id) { // 10026770: a falling rock
    let d = g.diff(e, g.p); if d[0] < 0x484 && g[e].c11e != 0 { for _ in 0..5 { let z = x(rnd(15) - rnd(15)) + g[e].z; let y = x(rnd(32) - rnd(32)) + g[e].y; let qx = x(rnd(20) - rnd(20)) + g[e].x; if let Some(k) = g.add(0x3b, qx, y, z, 0) { let v = x(20 - rnd(16) + rnd(16)); put!(g[k], my: v, vy: v, vx: 0, vz: 0, bank: 4, by: 0x8000, i: 0, mx: 0, mz: 0, sc: rnd(0x40) + 0x100, br: 0xa0, dy: 0); } } g[e].c11e = 0; }
    if d[0] < 1000 && g[e].hit == 0 { g.snd(0x6280, e); put!(g[e], st: 4, hit: 1); } if near(d[2], 0x20) && near(d[0], 0x20) && d[1] < 0x20 { hit(g, e, 0x31); }
    if g[e].st & 4 != 0 { g[e].ry += g[e].u0; if g[e].hit_ground != 0 { g[e].u0 >>= 1; if g[e].u1 != 0 { g.snd(0xe281, e); g[e].u1 = 0; } if g[e].s98 == 1 { let q = &g[e]; let (qx, qy, qz) = (q.x, q.y, q.z); puff(g, qx - 0x800000, qy, qz); wreck(g, 4, 0x4002, |_| [qx, rnd(0x200000) + qy, rnd(0x200000) + qz], |g, _, n| if n == 3 { g[e].s98 = 0; }, &DX, &DZ); } } if g.bounce2(e) { put!(g[e], u0: 0, st: 2, frame: 3); } } gone(g, e);
}
fn wheel(g: &mut Run, e: Id) { // 100292f0
    let p = g.p; let mut i = 0; while let Some(k) = g.kid(e, i) { i += 1;
        if g[e].s98 != 0 { g.snd(0x2aa3, k); g[e].s98 = 0; } g[k].rx += g[k].t; sway(g, k); let (q, c) = (&g[k], g[e].c11e); let c = g.map.surface(q.x.sh(16), q.y.sh(16), q.z.sh(16) + if q.z < 1 { -c } else { c }, g[e].path); if c == 0x5e { g[k].dz = 0; } if c == 0x5d { g[k].dz = 255; }
        let d = g.diff(k, p); if in_box(g, k, d) { hit(g, e, 0x26); if g.power {
            let q = &g[e]; let (qx, qy, qz) = (q.x - 0x400000, q.y, q.z); puff(g, qx, qy, qz); let (hx, hy, hz) = (g[p].x, g[p].y, g[p].z); if g[e].u1 != 0 && g[e].path == 0 && g.stat.vases & 2 == 0 { if let Some(v) = g.add(8, hx, hy, hz, 0) { g[v].path = g[e].path; g.anim(v, 5); } }
            g.snd(0xe2a8, k); wreck(g, 16, 0x4004, |_| { let z = x(rnd(0x100) - rnd(0x100)) + hz; [hx + 0x800000, hy - x(rnd(0x80)), z] }, |g, o, i| { splinter(g, o, 32); g[o].frame = if i & 3 != 0 { 12 } else { 11 }; }, &[0], &DZ); g.free(e); return;
        } }
        g.snap(k); g[k].y -= 0x360000; g.move_z(k); g.move_xy(k); if g[k].x < g[p].x - 0xc40000 { g.kid_drop(e, k); g.free(k); }
    } gone(g, e);
}
fn rain(g: &mut Run, e: Id) { // 10029a10
    if g.state == State::Dying { g.shake = 0; } else { g[e].c11e -= 1; if g[e].c11e + 1 > 0 { for _ in 0..3 { g.shake = g[e].u2.sh(16); g[e].u2 += 0x20000; if g[e].u2 > 0x80000 { g[e].u2 = -0x80000; } } } }
    for k in g.kids(e) {
        if g[e].s98 != 0 { g.sfx(0x2a7, None); g[e].s98 = 0; } let d = g.diff(k, g.p); if g[k].st & 8 != 0 { if g[k].u0 == 1 { wreck(g, 3, 0x4002, |g| [g[k].x, g[k].y, g[k].z], |g, o, _| put!(g[o], my: 0x1e0000, mx: 0, mz: 0, vy: 0, ay: 0x20000, by: 0xffff), &DX, &DZ); g[k].u0 = 0; } if d[0] < 700 { g[k].st = 4; } }
        if g[k].st & 4 != 0 {
            let q = &mut g[k]; q.ry += q.u2 * 2; q.rx += q.u2 >> 1; q.rz += q.u2 >> 1; if q.hit_ground != 0 { q.u2 >>= 1; if q.s98 == 1 { let (qx, qy, qz, sc) = (q.x, q.y, q.z, q.sc); let n = match sc { 0x140 => 0xe2a4, 0x100 => 0xe2a5, 0xc0 => 0xe2a6, _ => 0 }; if n != 0 { g.snd(n, k); } if sc > 0x80 { puff(g, qx - 0x800000, qy, qz); } wreck(g, 2, 0x4002, |_| { let z = rnd(0x200000) + qz; [qx, rnd(0x200000) + qy, z] }, |_, _, _| {}, &DX, &DZ); g[k].s98 = 0; } }
            if g.bounce2(k) { g[k].u2 = 0; } if in_box(g, k, d) { hit(g, e, 0x34); } // where it was before this step
        }
    } gone(g, e);
}
