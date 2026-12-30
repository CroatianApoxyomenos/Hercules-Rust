//! Things all three running levels have: pickups, shadows, checkpoints, stones and dust, the camera actors (ENG3.DLL 10014190-100168f0, 1001aac0).
use super::*;
pub(super) const SPRITE: i64 = -2147483648; pub(super) const MODEL: i64 = 0x10000040;
pub(super) fn x(v: i64) -> i64 { v * F }
/// Table 100407b4, read a quarter turn back
pub(super) fn t(i: i64) -> i64 { si(i) }
pub(super) fn near(v: i64, a: i64) -> bool { v > -a && v < a }
pub(super) fn within(v: i64, a: i64, b: i64) -> bool { v > -a && v < b }
pub(super) fn kind(g: &Run, e: Id) -> i64 { g[e].src.map_or(0, |(p, i)| g.recs[p][i].f & 255) }
/// The common "he touched me" of every handler
pub(super) fn hit(g: &mut Run, e: Id, code: i64) { let p = g.p; g[p].hit = code; g[p].foe = Some(e); g.hit_now(); }
pub(super) fn shade(g: &mut Run, e: Id) { let d = g.floor(e).down; if d == NONE { return; } if d < 0x101 { g[e].gy = d; g[e].df |= 8; } else { g[e].df &= !8; } } // 10015340
pub(super) fn puff(g: &mut Run, x: i64, y: i64, z: i64) -> Option<Id> { g.add(0x2016, x, y, z, 0) }
pub(super) fn gone_at(g: &mut Run, e: Id, m: i64) -> bool { if g.far(e, m) { g.free(e); return true; } false }
pub(super) fn gone(g: &mut Run, e: Id) -> bool { gone_at(g, e, 0x100) }
pub(super) fn same(g: &Run, e: Id) -> bool { g[e].path == g[g.p].path }
pub(super) fn in_box(g: &mut Run, e: Id, d: [i64; 3]) -> bool { g.box_of(e, 1).is_some_and(|b| near(d[2], b[3] - b[0] >> 1) && near(d[0], b[5] - b[2] >> 1) && near(d[1], b[4] - b[1])) } // with 10024870
pub(super) const DX: [i64; 4] = [255, 0, 255, 0]; pub(super) const DZ: [i64; 4] = [0, 0, 255, 255];
/// Makes n pieces: where each begins, what is changed in it, and the sides they fly to in turn
pub(super) fn wreck(g: &mut Run, n: usize, ty: i64, mut at: impl FnMut(&mut Run) -> [i64; 3], mut set: impl FnMut(&mut Run, Id, usize), dx: &[i64], dz: &[i64]) { for i in 0..n { let [x, y, z] = at(g); if let Some(k) = g.add(ty, x, y, z, 0) { set(g, k, i); g[k].dx = dx[i % dx.len()]; g[k].dz = dz[i % dz.len()]; } } }
/// Turns by up to n about all axes
pub(super) fn whirl(g: &mut Run, e: Id, n: i64) { g[e].rx += rnd(n); g[e].ry += rnd(n); g[e].rz += rnd(n); }
pub(super) fn still(g: &mut Run, e: Id) { put!(g[e], rx: 0, ry: 0, rz: 0); }

// ---- stones and dust ----
fn stone(g: &mut Run, e: Id) { let path = g[g.p].path; let v = rnd(0x200000) + 0x200000; put!(g[e], u0: 0, s98: 0, path: path, fl: 2, my: v, vy: v, ay: rnd(0x10000) + 0x10000, by: rnd(0x80) + 0x100, mx: v >> 1, vx: v >> 1, bx: 0x100 - rnd(0x20), ax: 0x100 - rnd(0x20), mz: v >> 3, vz: v >> 3, az: rnd(0x100), bz: rnd(0x100), dy: 0, t: 1, sc: 600 - rnd(400)); }
fn shrink(g: &mut Run, e: Id) { let e = &mut g[e]; if e.hit_ground != 0 && e.sc > 0x60 { e.sc >>= 1; } }
/// Freed when he is more than d ahead
pub(super) fn behind(g: &mut Run, e: Id, d: i64) { if g[e].x < g[g.p].x - d { g.free(e); } }
const E51: [i64; 2] = [0x10037b24, 0x10037b28]; const E11: [i64; 2] = [0x10037ba8, 0x10037c00];
/// Number of the pedestal or checkpoint, from its type
fn spot(g: &Run, e: Id) -> i64 { g[e].ty + 5 & 15 }
fn post(g: &Run, e: Id) -> i64 { g[e].ty + 6 & 15 }
fn blob(level: i64, frame: i64) -> Option<(i64, i64, i64, bool)> { Some(match (level, frame) { (2, 2) => (0xcd, 0x300, 0x80000, false), (2, 3) => (0xcf, 200, 0, false), (2, 6) => (0xcf, 0x200, 0, false), (2, 9) => (0xcd, 0x200, 0x100000, true), (2, 11) => (0xce, 0x200, -0x400000, false), (2, 13) => (0xcf, 0x200, -0x80000, true), (2, 18) => (0xcd, 0x200, -0x400000, false), (8, 1 | 2 | 11) => (0xcd, 0x200, 0x200000, false), (8, 3) => (0xcd, 0x200, 0x400000, false), (8, 33) => (0xcd, 0x200, -0x200000, false), _ => return None }) }
fn cloud(level: i64) -> (i64, i64, i64) { match level { 2 => (3, 0x25c, 0x268), 8 => (0, 0xd1, 0xdd), _ => (4, 0xb4, 0xc0) } }
fn ground(g: &Run) -> i64 { if g.level == 10 { -0x100000 } else { 0x1a00000 } }
fn copy(g: &mut Run, e: Id, q: Id, keep: i64) { put!(g[e], df: g[q].df & 0x10 | g[e].df & keep | SPRITE, bank: g[q].bank, frame: g[q].frame); }
const TAKE: [i64; 8] = [0x603e, 0x603b, 0x603f, 0x602c, 0x603f, 0x603e, 0x603d, 0x603d];
fn piece(g: &mut Run) { // which quarter of the vase of the level: 10015680
    let n = g[g.p].path as usize; g.found += 1; let l: &[i32] = match g.level { 2 => &[1, 2, 2, 4, 4, 4, 4, 8, 8, 8, 8], 8 => &[0, 1, 2, 4, 8], _ => &[1, 4, 4, 8, 8] }; g.stat.vases |= l.get(if g.level == 8 { g.found as usize } else { n }).copied().unwrap_or(0);
}
fn heal(g: &mut Run) { g.stat.health = g.stat.max.min(g.stat.health + 0x20); }
fn taken(g: &mut Run, k: i64) { let p = g.p; match k { 0 => { g.gain = 1; g[p].inv = 200; } 1 => heal(g), 2 => g.stat.coins += 1, 3 => { g[p].hp = 0x56; g.power = true; g.face = 1; } 4 => g.bags += 1, 5 => piece(g), 6 => { g.stat.lives += 1; g.life_got = true; } 7 => g.stat.max = (g.stat.max + 0x20).min(255), _ => { g.letter_n = k - 8; g.letter_show = 1; g.stat.letters |= 1 << (k - 8); } } }
const A6: [i64; 16] = [0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 11, 16];
fn glow(level: i64) -> i64 { match level { 2 => 0x20, 8 => 0x40, _ => 0x80 } }
const LIT: i64 = 0x84000005; const DRIFT: [i64; 16] = [0, 0, 2, 0, 1, 0, 0, 0, 0, 0, -2, 0, -1, 0, 0, 0];

pub(super) fn start(g: &mut Run, kd: i64, n: i64, e: Id) {
    let l = g.level; let p = g.p; match (kd, n) {
        // ---- actors ----
        (0, 2 | 3) => { put!(g[e], frame: 0, df: 0, fl: 2, link: Some(p), f0: if n == 2 { 0x100381d8 } else { 0x10038210 }, f4: -1); g.target = e; } // 1001aac0
        (0, 4) => { let q = &g[e]; let at = [q.x, q.y, q.z, q.path]; put!(g[e], frame: 0, df: 0, fl: 2, st: 4, trail: vec![at; 5]); g.target = e; } // 100146d0: camera that follows his way of five ticks ago
        (0, 6) => { // 10015440
            put!(g[e], fl: 2, u1: kind(g, e), df: SPRITE, st: 8, my: rnd(0x100000) + 0xf00000 >> 5, mx: 0, mz: 0, vy: 0, ay: 0x14000, by: 0x14000); g.snap(e); shade(g, e); let y = g[e].y; if let Some((q, i)) = g[e].src { g.recs[q][i].y = y; } g[e].y0 = y; if g.stat.lives > 8 && g[e].u1 == 6 { g[e].u1 = 1; } let k = g[e].u1; let q = &mut g[e]; if k == 0 { q.y -= 0x100000; } if k == 2 || k == 4 { q.bank = 2; } if k == 4 { q.sc = 0xc0; } if k > 7 { q.bank = 8; } if k < 16 { g.anim(e, A6[k as usize]); }
        }
        (0, 7) => { put!(g[e], u1: kind(g, e), fl: 2, path: g[p].path, df: SPRITE); g.state = State::Drag; g.set_script(0x10037ca0); put!(g[e], mx: g[p].mx, vx: g[p].vx, ax: 0, bx: 0, vz: 0, mz: 0, az: 0, bz: 0, s98: 1); g.walk = true; } // 10016240: end of the level, the camera slows down and he runs on
        (0, 8) => { put!(g[e], u1: 0, fl: 2, df: SPRITE, st: 8); g.fx_on(e, 0x2017); let v = (rnd(4) + 0x10) * F; put!(g[e], my: v, vy: v, ax: 0, mz: 0, vz: 0, az: 0, bz: 0, by: 0x10000, mx: 0x1e0000, vx: 0x1e0000, bx: 0x80, dy: 255); } // 10015e90: a thing that jumps out of something broken; the script says what it is
        // ---- objects ----
        (1, 1) => { let v = rnd(0x200000) + 0x200000; put!(g[e], u0: 0, fl: 2, my: v, vy: v, ay: rnd(0x10000) + 0x10000, by: rnd(0x80) + 0x100, mx: v >> 1, vx: v >> 1, bx: 0x100 - rnd(0x20), ax: 0x100 - rnd(0x20), mz: v >> 3, vz: v >> 3, az: rnd(0x100), bz: rnd(0x100), dy: 0, t: rnd(0x20)); g.fx_on(e, 0x2017); } // 10014c30
        (1, 2) => { if l == 8 { put!(g[e], bank: 6, df: SPRITE, a: 0x10037658); } else { g[e].df |= MODEL; } stone(g, e); if l != 8 { g[e].frame = 4; } } // 10014d90
        (1, 3) => { put!(g[e], bank: 6, df: SPRITE, a: 0x10037658); stone(g, e); } // 10014fd0
        (1, 4) => { g[e].df = 0x90000040; stone(g, e); put!(g[e], mz: g[e].mx, vz: g[e].mx >> 1, dy: 255, u1: rnd(0x20) + 0x10, frame: 0x25); } // 10015170
        // ---- effects ----
        (2, 2 | 41) => { g[e].fl = 0x10000; if l == 2 { g[e].br = 0x50; } if l == 8 { g[e].br = 0; } put!(g[e], sc: 300, bank: 1); } // 10014270
        (2, 11..=20) => { let a = E11[(post(g, e) != g.reached) as usize]; put!(g[e], fl: 2, a: a, st: 1); g.rewind(e); g.single(e); g[e].y = ground(g); shade(g, e); }
        (2, 21 | 61) => { put!(g[e], df: 0x80000005, frame: 0xc, fl: 0x202, path: g[p].path, sc: 0x80, br: 0x80); g.fx_on(e, 0x2017); } // 10014a80
        (2, 22 | 62) => { let q = cloud(l); if q.0 != 0 { g[e].bank = q.0; } put!(g[e], frame: q.1, df: 0x80000007, fl: 2, sc: 0x180, t: 1, br: 200, path: g[p].path); } // 10014b30: a cloud of smoke
        (2, 23 | 63) => { put!(g[e], fl: 0x10000, mode: 5, br: 0, frame: 0, bank: 0); g[e].df |= 0x84; }
        (2, 24) => { put!(g[e], fl: 0x10000, mode: 5, br: 0); g[e].df |= 0x684; }
        (2, 27) => { g[e].df |= 5; g[e].rz += rnd(0x400); put!(g[e], br: 0x80, bank: 1, a: 0x10037c30, i: 0); }
        (2, 51..=60) => { if l == 8 { g[e].bank = 6; } let a = E51[(spot(g, e) != g.reached) as usize]; put!(g[e], fl: 0x802, a: a); g.rewind(e); g.single(e); g.snap(e); } // 10014190
        _ => {}
    }
}

pub(super) fn tick(g: &mut Run, kd: i64, n: i64, e: Id) {
    let l = g.level; let p = g.p; match (kd, n) {
        (0, 2 | 3) => { g.scene(e); if g[e].gone { if g.target == e { g.target = p; } return; } let (a, b) = (s16(g[e].t8e), g[e].t90); g.quake.push(a); g.yaw_to.push(b); } // 1001ab20
        (0, 4) => { let q = &g[p]; let at = [q.x, q.y, q.z, q.path]; let e = &mut g[e]; e.trail.push(at); [e.x, e.y, e.z, e.path] = e.trail.remove(0); }
        (0, 6) => { // 10015680
            let k = g[e].u1; if g[e].st & 8 != 0 && k < 16 && g.touch(e, p) { g.snd(TAKE.get(k as usize).copied().unwrap_or(0x603c), p); taken(g, k); g[e].st = 2; if k == 3 { g[e].df = LIT; } }
            if g[e].st & 4 != 0 { put!(g[e], df: LIT, br: glow(l)); if k != 3 && k != 0 && k != 1 { g.take(e); } if g.pairs(e) { g.free(e); return; } }
            if g[e].st & 2 != 0 { g[e].y -= 0x80000; if g[e].y < g[e].y0 { put!(g[e], sc: 0x100, bank: 1); g.anim(e, 7); g[e].st = 4; } g.pairs(e); } if g[e].st & 8 != 0 { g.pairs(e); } if !g[e].gone { gone(g, e); }
        }
        (0, 7) => { // 10016320
            let d = g.diff(e, p)[0]; g[e].frame = 0; g.target = e; g.want = 0x140; let mid = if l == 8 { -0x400000 } else { 0 }; if l == 8 && g[e].y > 0x17f0000 { g[e].y -= 0x10000; } if [0x10037c38, 0x10037ca0, 0x10037cd8].contains(&g[p].a) { let q = &mut g[e]; if q.z > mid { q.z -= 0x20000; } if q.z < mid { q.z += 0x20000; } g[p].z = g[e].z; }
            g[e].mz = 0; g.move_xy(e); g[e].mx -= if l == 10 { 0x4000 } else { 0x2000 }; let m = g[e].mx; if if l == 8 { m <= 0 } else { m < 1 || if l == 2 { d > -3 } else { d >= 5 } } { g[e].mx = 0; } if g[p].x > match l { 2 => 0x3bffffff, 8 => 0x777fffff, _ => 0x73ffffff } { g.finish(); }
        }
        (0, 8) => { // 10015f30
            if g[e].st & 8 != 0 { if g.bounce(e) && g.touch(e, p) {
                if g[e].a == 0x100375f0 { g[e].st = 2; g.snd(0x603c, p); if l == 10 { g.found += 1; if g[p].path == 0 { g.stat.vases |= 2; } } else { piece(g); } } if g[e].a == 0x10037618 { g.stat.lives += 1; g.life_got = true; g.snd(0x603d, p); g[e].st = 2; } if g[e].a == 0x10037678 && g[e].st & 8 != 0 { heal(g); g.snd(0x603b, p); g[e].st = 2; } } g.pairs(e); }
            if g[e].st & 4 != 0 { put!(g[e], df: LIT, br: glow(l)); if g.pairs(e) { return g.vanish(e); } } if g[e].st & 2 != 0 { g[e].y -= 0x80000; put!(g[e], sc: 0x100, bank: 1); g.anim(e, 7); g[e].st = 4; g.pairs(e); } if !g[e].gone { gone(g, e); }
        }
        (1, 1) => { g[e].rz += g[e].t; if g.bounce(e) { g[e].t >>= 1; g[e].u0 = 0; } behind(g, e, 0x200000); }
        (1, 2) => { // 10014f00
            if l == 8 { if !g.bounce(e) { g.pairs(e); } else { g[e].u0 = 0; } } else if !g.bounce2(e) { whirl(g, e, 0x40); } else { still(g, e); }
            if g[e].gone { return; } if g[e].hit_ground != 0 { if g[e].u2 != 0 { return g.free(e); } shrink(g, e); } behind(g, e, 0x800000);
        }
        (1, 3) => { if !g.bounce(e) { g.pairs(e); } else { g[e].u0 = 0; } shrink(g, e); behind(g, e, 0x200000); }
        (1, 4) => { let r = g.bounce2(e); let q = &mut g[e]; if !r { q.ry += q.u1; q.rz += q.u1; q.rx += q.u1; } else { q.ry >>= 1; q.rz >>= 1; q.rx >>= 1; q.u0 = 0; } shrink(g, e); behind(g, e, 0x200000); }
        (2, 2 | 41) => { // 100142b0: round shadow under a model
            let Some(q) = g[e].link else { return }; put!(g[e], z: g[q].z, y: g[q].y - 0x80000, x: g[q].x + 0x40000, df: 0x80000004, path: g[q].path); let d = s16(g.floor(e).down); if d > 0x200 { g[e].df &= 0x7fffffff; if g[e].sc < 0 { g[e].sc = 0; } return; } g[e].y += d * F; if g[q].df & 0x10000000 == 0 { return; }
            g[e].sc = 0x300 - d; if let Some(b) = blob(l, g[q].frame) { put!(g[e], bank: 1, frame: b.0, sc: b.1 - d); if b.2 != 0 { g[e].x = g[q].x + b.2; } if b.3 { g.snap(e); } } if g[e].sc < 0 { g[e].sc = 0; }
        }
        (2, 11..=20) => { // 100165f0: the checkpoints
            let d = g.diff(e, p)[0]; let n = post(g, e); if g[e].a == E11[1] { if d > 699 || !same(g, e) { g[e].st += 4; shade(g, e); } else { if g[e].st != 0 { g.snd(0x6028, e); g[e].st = 0; } g[e].a = E11[0]; g.reached = n; g.rewind(e); } } else if g.reached != n { g[e].a = E11[1]; g.rewind(e); }
            if g.reached == n && g.tick & 1 != 0 { let q = g[e].clone(); let (dx, dy) = g.frame(q.bank, q.frame).map_or((0, 0), |f| (if q.df & 16 != 0 { -f.ox } else { f.ox } as i64, f.oy as i64)); /* 10023a20 */ for i in 0..3 { let y = x(rnd(3) + dy) + q.y; let z = x(rnd(3) + dx) + q.z; g.add_with(0x201b, q.x, y, z, q.path, |g, k| g[k].st = i); } } g.single(e); gone(g, e);
        }
        (2, 21 | 61) => { if g[e].frame > 0xb || g[e].z.abs() > 0x1800000 || g[e].x < g[p].x - 0xc00000 { return g.free(e); } g[e].frame += 1; }
        (2, 22 | 62) => { if g[e].frame > cloud(l).2 { return g.free(e); } g[e].frame += 1; }
        (2, 23 | 63) => { // 100145a0: shadow of a picture, laid on the ground
            let Some(q) = g[e].link else { return }; put!(g[e], x: g[q].x, y: g[q].y - 0x20000, z: g[q].z); copy(g, e, q, 0xf3ffffef); g[e].frame2 = g[q].frame2; g[e].df |= g[q].df & 0x8000000 | 0x4000000; put!(g[e], path: g[q].path, br: 0); let d = s16(g.floor(e).down); if d > 0x100 { g[e].df &= 0x7fffffff; return; } g[e].y += d * F; let s = g[q].sc - (d >> 1); put!(g[e], ys: s, sc: s, ry: 0x40, rx: g[q].rx - 0xff);
        }
        (2, 24) => { // 10014820: shadow of Hercules, or his mirror image in the water
            let Some(q) = g[e].link else { return }; let w = g.deep; g[e].path = g[p].path; if g[q].fl & 8 == 0 { put!(g[e], x: g[q].x, y: g[q].y); } g[e].y -= 0x20000; g[e].z = g[q].z; copy(g, e, q, 0xffffffef); g[e].br = g[q].br; g[q].df &= 0xfff8ffff; g[e].df &= 0xfff8fffe; let d = s16(g.floor(e).down);
            let lay = |g: &mut Run, n: i64| { g[e].y += n; let s = g[q].sc - (n >> 17); put!(g[e], ys: s, sc: s, ry: 0x40, rx: g[q].rx - 0xff); }; if d <= 0x100 { lay(g, d * F); } else { g[e].df &= 0x7fffffff; let n = ((w + 0x20) * F - g[e].y).max(0); if n < 0x100 * F { lay(g, n); g[e].df |= SPRITE; } }
            if g[e].y > w * F { let (a, b) = (g.wob, g.wob2); put!(g[e], rx: g[q].rx + 255, ry: a); g[e].df |= 1; g[e].ys += b + 0x20; g[e].z = g[q].z - 0x40000; let n = g[q].y.sh(16) - w; if n < 1 { g[e].y = w * F; return; } g[q].lim = n; g[e].df |= 0x50000; g[q].df |= 0x30000; put!(g[e], lim: n - 1, y: (w + n - 1) * F); return; } put!(g[e], br: 0, lim: 0, rx: g[q].rx - 255); g[q].lim = 0;
        }
        (2, 25 | 26) => { g.snap(e); let x = g[e].x.sh(16); if g.win(g[e].path).is_some_and(|w| x < w[0]) { return g.free(e); } if g.edges.is_some() && g.view.begun && g.project(e) { let y = g[e].sy; if let Some(q) = &mut g.edges { q[2] = 1; if n == 25 { q[1] = q[1].max(y); } else { q[0] = q[0].min(y); } } } } // 1001b890, 1001b8c0: near and far edge of the water, used by the sky
        (2, 27) => { let q = &mut g[e]; q.y += q.st * F; q.st += 1; q.rz += 4; q.z += DRIFT[(q.st & 15) as usize] * 0x20000; q.br = if q.br < 0x11 { 0 } else { q.br - 0x10 }; g.single(e); if g[e].br < 1 { g.free(e); } } // 100168b0 (the script frees it in the original as well)
        (2, 51..=60) => { let n = spot(g, e); if g[e].a == E51[1] { if g.touch(e, p) { g[e].a = E51[0]; g.reached = n; g.rewind(e); } } else if g.reached != n { g[e].a = E51[1]; g.rewind(e); } g.single(e); }
        _ => {}
    }
}
/// 100071a0 and 10016c40; the lower copy is the mirror image between the two edges of the water. Gives back its upper edge
pub(super) fn sky(g: &mut Run, part: i64, up: i64, high: i64) -> i64 { let y = -69 - g.cam.y / part - up + g.cam.high; sky_at(g, y, high, false); y }
pub(super) fn sky_at(g: &mut Run, y: i64, h: i64, two: bool) { let u = (g.view.a.sh(1) + g.cam.z.sh(4)) & 511; let x = if u < 255 { 256 - u } else { 512 - u }; let base = 14 * 65536; g.view.boxed(0, y, x, h, u & 255, 0, base); g.view.boxed(x, y, 256, h, 0, 0, base); if x < 64 && !two { g.view.boxed(x + 256, y, 64 - x, h, 0, 0, base); } }
