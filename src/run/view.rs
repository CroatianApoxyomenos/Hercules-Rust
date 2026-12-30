//! The picture of the running levels: an ordering table filled from back to front, later entries of one depth lie underneath.
use super::map::{Layer, RunMap};
use super::{co, div, si, wave, Ent, Num};
use crate::data::{Frame, Palette, Pic};
use crate::hd;
use crate::js::{cos, sin};
use crate::map::{Face, Model};
use crate::render::{cross, Raster, Tex, H, P3, W};
use std::f64::consts::PI;
use std::rc::Rc;

/// The camera: way, place, distance, screen offset, shake and rows added by the track
#[derive(Clone, Copy, Default, Debug)]
pub struct Cam { pub path: i64, pub x: i64, pub y: i64, pub z: i64, pub dist: i64, pub high: i64, pub shake: i64, pub far: i64 }
/// Rows of a way that are drawn
#[derive(Clone, Copy)]
pub struct Span { pub path: i64, pub from: i64, pub to: i64 }
enum Item { Quad { q: [P3; 4], f: Face, fog: i32, light: i32 }, Pic { p: [[f64; 2]; 4], tex: Rc<Pic>, uv: [i32; 4], mix: i32, light: i32, clip: [i32; 2], same: i32 } }

pub struct RunView { pub m: Rc<RunMap>, pub ras: Raster, ot: Vec<Vec<Item>>, pub clear: u8, pub dusk: i64, pub c: Cam, /** there was a picture before */ pub begun: bool, pub a: i64, s: i64, k: i64, x: i64, z: i64, pub y: i64, cy: f64 }
fn sx12(a: i64) -> i64 { ((a as i32) << 20 >> 20) as i64 }
/// gte_rtps 0040b920 (near) and gte_rtpt 0040b320: twice the size, 32-bit products that wrap close to the camera
fn proj(x: f64, y: f64, d: f64, cy: f64, near: bool) -> P3 {
    let mut z = (d * 2.0).floor(); if z < 1.0 && (near || z == 0.0) { z = 1.0; } let q = (0x1400000 as f64 / z).i() as i32; let m = |v: f64| (q.wrapping_mul((v * 2.0).floor().i() as i32) >> 16) as f64; [160.0 + m(x), cy + m(y), z / 2.0]
}
fn two(p: P3) -> [f64; 2] { [p[0], p[1]] }
struct Turn { sx: f64, cx: f64, sy: f64, cy: f64, sz: f64, cz: f64 }
fn turn(a: f64, b: f64, c: f64) -> Turn { Turn { sx: sin(a), cx: cos(a), sy: sin(b), cy: cos(b), sz: sin(c), cz: cos(c) } }
const A: f64 = PI / 512.0; const ALL: [i32; 2] = [0, H];
fn mix(e: &Ent) -> i32 { if e.df & 4 != 0 { (e.df & 3) as i32 } else { -1 } }

impl RunView {
    pub fn new(m: Rc<RunMap>, pal: Rc<Palette>, clear: u8) -> RunView { RunView { m, ras: Raster::new(pal), ot: vec![], clear, dusk: 128, c: Cam::default(), begun: false, a: 0, s: 0, k: 0, x: 0, z: 0, y: 0, cy: 0.0 } }
    /// 1000aaa0: the common light of the level, 0x59 in Torment; a screen fade (dusk, of 128) lowers it
    pub fn tint(&self) -> i64 { self.m.c.b.u8(0x34) as i64 * self.dusk >> 7 }
    pub fn begin(&mut self, c: Cam) { // 10022070
        self.c = c; let p = &self.m.paths[c.path as usize]; let (l, u) = (c.x.sh(7), c.x & 127); let at = |i: i64| p.nodes[(p.rows - 1).min(i) as usize]; let (n, o) = (at(l.max(0) + 1), at(l.max(0))); let a = o.a + (sx12(n.a - o.a) * u >> 7); let (mut x, mut z) = (n.x, n.z);
        if n.ty == 0 { let d = (l - n.base + 1) * 128; x += si(n.a) * d; z += co(n.a) * d; }
        self.a = a; self.s = si(a); self.k = co(a); self.x = x + self.s * u + self.k * c.z; self.z = z + self.k * u - self.s * c.z; self.y = c.shake + c.y - 0x74; self.cy = (c.high - 0x8a) as f64; let bg = self.clear; self.ras.fill(bg); self.ot.iter_mut().for_each(|l| l.clear()); self.begun = true;
    }
    fn put(&mut self, i: i64, q: Item) { let Ok(i) = usize::try_from(i) else { return }; if i >= self.ot.len() { self.ot.resize_with(i + 1, Vec::new); } self.ot[i].push(q); } // in front of the first list nothing is drawn
    /// 10024bb0 for a thing, 10020b60 and 10021200 for a piece of road: the origin of the piece from the camera, cut to whole units, then the turned place in it, all twice the size
    pub fn at(&self, path: i64, x: i64, y: i64, z: i64, row: i64, thing: bool) -> [f64; 5] {
        let l = &self.m.paths[path as usize].nodes; let n = l[(l.len() as i64 - 1).min(row).max(0) as usize]; let b = l[n.base as usize]; let w = if thing || n.ty != 0 { 6 } else { 12 }; let f = if n.ty != 0 { b } else { n }; let (dx, dz) = ((f.x - self.x).sh(w) as i32, (f.z - self.z).sh(w) as i32); let (c, s) = (self.k as i32, self.s as i32);
        let p = dx.wrapping_mul(c).wrapping_sub(dz.wrapping_mul(s)) as i64; let q = dx.wrapping_mul(s).wrapping_add(dz.wrapping_mul(c)) as i64; let s = x - n.base * 128; let dist = self.c.dist; let (xx, zz);
        if n.ty == 0 { let t = n.a - self.a; xx = ((p >> (23 - w)) & -2) + ((co(t) * z + si(t) * s) * 2).sh(12); zz = ((q >> (24 - w)) + dist) * 2 + ((co(t) * s - si(t) * z) * 2).sh(12); }
        else { let k = n.ty; let u = n.a0 - self.a; let t = u + k * (s / 2); let r = 1304 - k * z; xx = (((p >> 6) + k * co(u) * 1304).sh(11) & -2) + (-k * co(t) * r).sh(12) * 2; zz = (((q >> 6) - k * si(u) * 1304).sh(11) & -2) + dist * 2 + (k * si(t) * r).sh(12) * 2; }
        let (xx, zz) = (xx as f64 / 2.0, zz as f64 / 2.0); let o = proj(xx, (y - self.y) as f64, zz, self.cy, true); [o[0], o[1], o[2], xx, zz]
    }
    pub fn map(&mut self, spans: &[Span], fog: [i64; 2]) { let m = self.m.clone(); for s in spans { for r in s.from..s.to { for l in &m.paths[s.path as usize].layers { if r >= 0 && r < l.area.rows { self.row(s.path, r, l, fog); } } } } }
    fn row(&mut self, pi: i64, r: i64, l: &Layer, fog: [i64; 2]) { // 100204c0, 100206f0
        let m = self.m.clone(); let p = &m.paths[pi as usize]; let mid = (self.c.z + 0x40).sh(7) + 6; let bend = p.nodes[r as usize].ty != 0;
        for left in [0, 1] { let (mut i, mut end) = (left, 8 + left); while i < end { // from the middle to the right, then to the left, up to the first piece that starts beside the picture
            let col = if left == 1 { mid - i } else { mid + i }; if col < 0 || col >= l.area.cols { break; } let w = m.cell(&l.area, r, col); if w & 1 != 0 { i += (w >> if left == 1 { 6 } else { 1 } & 31) + 1; continue; } i += 1; let bi = (w >> 1 & 0x3ff) as i32; if bi == 0 { continue; } let b = m.c.block(bi); if b.v.is_empty() { continue; }
            let mir = w & 0x1000000 != 0; let y0 = l.y + (w.sh(24) & !1) * -2; let z0 = col * 128 - 0x2c0; let o = self.at(pi, r * 128, y0, z0, r, false); let mt = m.c.b.u16(m.mats + 2 + (w >> 11 & 0x1fff) as usize * 4) as i64;
            if bend { if mt & 8 == 0 && o[2] < 16.0 { continue; } /* 10021a10; the kind of one light only (10021390) is always drawn */ } else if if left == 1 { o[0] < 0.0 || o[0] > 352.0 } else { o[0] > 320.0 || o[0] < -32.0 } { end = i; }
            let pt: Vec<[f64; 5]> = b.v.iter().map(|v| { let [x, y, z] = v.map(|v| v as i64); self.at(pi, r * 128 + z * 2, y0 + y * 2, z0 + if mir { x } else { -x } * 2, r, false) }).collect(); let oz = (o[2] / 2.0).i(); let key = 0x22 + (0x7ff - oz).min(0x7fe).max(0x80); let f = (oz - 64 >> fog[1]).min(fog[0]).max(1);
            for g in &b.f { let [Some(q0), Some(q1), Some(q2), Some(q3)] = g.i.map(|k| pt.get(k).map(|p| [p[0], p[1], p[2]])) else { continue }; let c = cross(&q0, &q1, &q2); if if mir { c > 0.0 } else { c < 0.0 } { continue; }
                let light = if g.semi { self.shade(mt, b.v[g.i[0]].map(|v| v as i64), mir) } else { 0x80 }; self.put(key - g.bias as i64, Item::Quad { q: [q0, q1, q2, q3], f: g.clone(), fog: f as i32, light: light as i32 }); }
        } }
    }
    /// Red part of the vertex colour, the only part the PC rasteriser looks at (0040dd70), table 1000aaa0; corners 10020ed0, 10021a10
    fn shade(&self, mt: i64, v: [i64; 3], mir: bool) -> i64 {
        let mut i = mt >> 6 & 255; if mt & 8 == 0 { let [mut a, mut b, mut c, mut d] = self.lamp(mt >> 4); let (x, z) = (v[0] * 2 + 64, v[2]); if mir { (a, b, c, d) = (b, a, d, c); } let (p, q) = (a + (b - a) * x / 128, c + (d - c) * x / 128); i = p + (q - p) * z / 64 >> 2; } self.step(i + (mt & 7) * 64)
    }
    fn lamp(&self, n: i64) -> [i64; 4] { let o = self.m.lights + n as usize * 4; std::array::from_fn(|k| self.m.c.b.or0(o + k) as i64) }
    fn step(&self, i: i64) -> i64 { if i & 64 != 0 { (i & 63) * self.dusk >> 5 } else { self.tint() } } // rows of 64 steps, red in every other one
    /// 10023b00: the light of the ground, half of the way to the common light. The original counts the rows from the end of the path, so it is the light of another place
    pub fn tile_light(&self, pi: i64, x: i64, z: i64) -> i64 {
        let a = &self.m.paths[pi as usize].layers[0].area; let (x, z) = (x - 64, z + 0x300); let w = self.m.cell_no(a, (a.rows - (x >> 7) - 1) * a.cols + (z >> 7)); let b = &self.m.c.b; let mt = b.u16(self.m.mats + 2 + (w >> 11 & 0x1fff) as usize * 4) as i64; let m = ((b.u8(0x34) + b.u8(0x35) + b.u8(0x36)) as f64 / 3.0 * self.dusk as f64).i() >> 7; let mut v = mt >> 4;
        if mt & 8 == 0 { let o = self.lamp(v); let p = ((o[0] - o[1]) * (z & 127) >> 7) + o[1]; let q = ((o[2] - o[3]) * (z & 127) >> 7) + o[3]; v = ((q - p) * (x & 127) >> 7) + p; } self.step((mt & 7) * 64 + (((v - m) * 128 >> 8) + m >> 2).min(63).max(0))
    }
    fn pics(&mut self, f: &Frame, key: i64, m: i32, light: i64, clip: [i32; 2], same: i32, place: impl Fn(&crate::data::Tile) -> [[f64; 2]; 4]) { for q in &f.tiles { if let Some(t) = &q.tex { self.put(key, Item::Pic { p: place(q), tex: t.clone(), uv: [q.u, q.v, q.w, q.h], mix: m, light: light as i32, clip, same }); } } }
    fn clip(&self, e: &Ent) -> [i32; 2] { if e.df & 0x10000 == 0 { return ALL; } let y = proj(0.0, (e.y.sh(16) - e.lim - self.y) as f64, e.vz0, self.cy, true)[1].min(239.0).max(0.0) as i32; if e.df & 0x20000 != 0 { [0, y] } else { [y, H] } } // 1000a760
    /// 10009030, 10009740, 100099b0; the thing is already placed on the screen
    pub fn sprite(&mut self, e: &Ent, f: Option<Rc<Frame>>, light: i64) {
        let Some(f) = f else { return }; let kx = if e.df & 0x40000000 != 0 || e.mode == 6 { e.sc } else { div(160 * e.sc, e.otz) }; let ky = if e.df & 0x80 != 0 { if e.mode == 6 { e.ys } else { div(160 * e.ys, e.otz) } } else { kx }; let (c, s) = (wave(e.rz + 256) * 2, wave(e.rz) * 2); let m = if e.df & 0x10 != 0 { -1 } else { 1 }; let clip = self.clip(e);
        let (fx, fy) = (f.ox as i64, f.oy as i64); let (ox, oy) = (e.sx + (fx * kx).sh(8) * m, e.sy + (fy * ky).sh(8)); let same = kx == 256 && ky == 256 && e.rz == 0; let turned = e.rz != 0; // the origin of a turned picture does not turn
        self.pics(&f, 0x820 - (e.otz & !3), mix(e), light, clip, if same { m as i32 } else { 0 }, |q| { let (l, t) = ((q.x as i64 - fx) * m, q.y as i64 - fy); let (x0, x1, y0, y1) = ((l * kx).sh(8), ((l + q.w as i64 * m) * kx).sh(8), (t * ky).sh(8), ((t + q.h as i64) * ky).sh(8)); [[x0, y0], [x1, y0], [x0, y1], [x1, y1]].map(|[x, y]| if turned { [(ox + (c * x - s * y).sh(16)) as f64, (oy + (s * x + c * y).sh(16)) as f64] } else { [(ox + x) as f64, (oy + y) as f64] }) });
    }
    /// 100231a0: the same picture laid flat on the ground e.gy below
    pub fn shadow(&mut self, e: &Ent, f: Option<Rc<Frame>>) {
        let Some(f) = f else { return }; let fl = e.df & 0x10 != 0; let d = (e.otz * 2) as f64; let x = (e.sx - 160) as f64 * d / 320.0; let y = (e.sy as f64 - self.cy) * d / 320.0 + e.gy as f64; let cy = self.cy; let pt = |a: i32, b: i32, near| two(proj(x + a as f64, y, d - b as f64, cy, near));
        self.pics(&f, 0x820 - (e.otz & !3), 0, 0, ALL, 0, |q| { let (x0, x1) = if fl { (-q.x, -q.x - q.w) } else { (q.x, q.x + q.w) }; [pt(x0, q.y, false), pt(x1, q.y, false), pt(x0, q.y + q.h, false), pt(x1, q.y + q.h, true)] });
    }
    /// 10023440: the picture as a stiff card turned in space (shadows and mirror images of Hercules and others)
    pub fn card(&mut self, e: &Ent, f: Option<Rc<Frame>>, light: i64) {
        let Some(f) = f else { return }; let t = turn(e.rx as f64 * A, e.ry as f64 * A, e.rz as f64 * A); let k = e.sc as f64 / 256.0; let ky = if e.df & 0x80 != 0 { e.ys as f64 / 256.0 } else { k }; let fl = e.df & 0x10 != 0; let s = if e.df & 0x40000 != 0 { e.lim } else { 0 }; let clip = self.clip(e); let cy = self.cy;
        let pt = |x: i32, y: i32, near| { let x = x as f64 * k; let y = (y as i64 + s) as f64 * ky; let (xx, y1) = (x * t.cz - y * t.sz, x * t.sz + y * t.cz); let (y, z) = (y1 * t.cx, y1 * t.sx); two(proj(e.vx0 + xx * t.cy + z * t.sy, e.vy0 as f64 + y, e.vz0 - xx * t.sy + z * t.cy, cy, near)) };
        self.pics(&f, 0x820 - (e.otz & !3), mix(e), light, clip, 0, |q| { let (x0, x1) = if fl { (-q.x, -q.x - q.w) } else { (q.x, q.x + q.w) }; [pt(x0, q.y, false), pt(x1, q.y, false), pt(x0, q.y + q.h, false), pt(x1, q.y + q.h, true)] });
    }
    /// 10023d90, Model_DrawParts 10023ef0; other and e.lerp: blend with another shape
    pub fn model(&mut self, e: &Ent, m: Option<Rc<Model>>, light: i64, other: Option<Rc<Model>>) {
        let Some(m) = m else { return }; if e.sx < 0 || e.sx > 0x140 || e.sy < 0 || e.sy > 0xf0 { let f = |v: i64| (div(v * 160, e.otz) * m.reach as i64).sh(8); let x = f(e.sc); let y = if e.df & 0x80 != 0 { f(e.ys) } else { x }; if e.sx < -x || e.sx > x + 0x140 || e.sy < -y || e.sy > y + 0xf0 { return; } } // 10024a00
        let t = turn(e.rx as f64 * A, e.ry as f64 * A + e.yaw as f64 * PI / 2048.0, e.rz as f64 * A); let own = e.df & 0x80 != 0; let k = e.sc as f64 / 256.0; let ky = if own { e.ys as f64 / 256.0 } else { k }; let kz = if own { e.zs as f64 / 256.0 } else { k }; let at = [e.vx0 + m.off[0] as f64 * k, e.vy0 as f64 + m.off[1] as f64 * ky, e.vz0 + m.off[2] as f64 * kz];
        let fog = (e.otz >> 5).min(0x1d).max(1) as i32; let (semi, four) = (e.df & 4 != 0, e.df & 0x40 != 0); let cy = self.cy; let blend = e.lerp as f64 / 256.0;
        for (n, part) in m.parts.iter().enumerate() {
            let o = other.as_ref().and_then(|o| o.parts.get(n)); let p: Vec<P3> = part.v.iter().enumerate().map(|(i, v)| { let w = o.and_then(|o| o.v.get(i)); let g = |j: usize| match w { Some(w) => v[j] as f64 + (w[j] - v[j]) as f64 * blend, None => v[j] as f64 }; let (x, y, z) = (g(0) * k, g(1) * ky, g(2) * kz);
                let (xx, y1) = (x * t.cz - y * t.sz, x * t.sz + y * t.cz); let (yy, zz) = (y1 * t.cx - z * t.sx, y1 * t.sx + z * t.cx); proj(at[0] + xx * t.cy + zz * t.sy, at[1] + yy, at[2] - xx * t.sy + zz * t.cy, cy, true) }).collect();
            for g in &part.f { let [Some(a), Some(b), Some(c), Some(d)] = g.i.map(|i| p.get(i).copied()) else { continue }; if !g.both && cross(&a, &b, &c) > 0.0 && !(g.two && cross(&b, &d, &c) <= 0.0) { continue; } let z = if four { (a[2] + b[2] + c[2] + d[2]) / 8.0 } else { (a[2] + d[2]) / 4.0 }; self.put(0x820 - z.i().min(0x7fe), Item::Quad { q: [a, b, c, d], f: Face { semi, ..g.clone() }, fog, light: light as i32 }); }
        }
    }
    pub fn end(&mut self) {
        let m = self.m.clone(); for l in &mut self.ot { for o in l.drain(..).rev() { match o {
            Item::Quad { q, f, fog, light } => self.ras.quad(&m.c, &q, &f, false, if f.semi { 0 } else { fog }, light & 255),
            Item::Pic { p, tex, uv: [u, v, w, h], mix, light, clip, same } => { let (a, b, d) = (u - (same < 0) as i32, u + w - (same <= 0) as i32, v + h - (same == 0) as i32); self.ras.poly(&p, &[[a, v], [b, v], [a, d], [b, d]], &Tex::Pic(tex), &[], mix, 0, light & 255, clip[0], clip[1]); } // same: a picture of natural size, copied dot for dot (100090e0)
        } } }
    }
    pub fn boxed(&mut self, x: i64, y: i64, w: i64, h: i64, u0: i64, v0: i64, base: usize) {
        let vram = self.m.c.vram.borrow(); for j in (-y).max(0)..h.min(H as i64 - y) { for i in (-x).max(0)..w.min(W as i64 - x) { let c = vram[base + ((v0 + j) & 255) as usize * 256 + ((u0 + i) & 255) as usize]; if c != 0 { self.ras.px[((y + j) * W as i64 + x + i) as usize] = c; } } }
        if hd::on() { const K: usize = hd::K; self.m.c.hd(&self.ras.pal.rgb, |v| hd::draw(|c| for j in (-y).max(0)..h.min(H as i64 - y) { let mut i = (-x).max(0); let to = w.min(W as i64 - x); while i < to { let u = (u0 + i) & 255; let n = (256 - u).min(to - i); for k in 0..K { let at = base * K * K + (((v0 + j) & 255) as usize * K + k) * 256 * K + u as usize * K; c.row((x + i) as i32, (y + j) as usize * K + k, &v[at..at + n as usize * K]); } i += n; } })); }
    }
}
