//! MAP_PSX.BIN "i1.a" of the running levels (Map_Load 1001a930, 1001aa30): ways made of rows, their layers, side ways, things and camera tracks.
use super::{Num, co, div, si};
use crate::data::*;
use crate::map::{page, Core, Model};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy)]
pub struct Area { pub cols: i64, pub rows: i64, cells: usize }
#[derive(Clone, Copy)]
pub struct Layer { pub area: Area, pub y: i64 }
#[derive(Clone, Copy)]
pub struct Place { pub x: i64, pub y: i64, pub z: i64, pub kind: i64 }
#[derive(Clone, Copy)]
pub struct Node { pub x: i64, pub z: i64, pub a: i64, pub base: i64, pub ty: i64, pub a0: i64 }
pub struct Path { pub parent: i64, pub row: i64, pub back: i64, pub ahead: i64, turn: i64, pub layers: Vec<Layer>, pub kids: Vec<i64>, pub place: Vec<Place>, codes: usize, pub rows: i64, pub nodes: Vec<Node> }
pub struct Point { pub x: i64, z: i64, hw: i64, low: i64, far: i64 }
/// Limits and settings of a camera track: z0, z1, low (raises the picture), far (more rows)
#[derive(Clone, Copy)]
pub struct Along { pub z0: i64, pub z1: i64, pub low: i64, pub far: i64 }
#[derive(Clone, Copy)]
pub struct Ground { pub up: i64, pub down: i64 }
pub const NONE: i64 = 0x7fff;
const MUL: [i64; 5] = [4, 8, 16, 32, 64]; const MASK: [i64; 5] = [63, 31, 15, 7, 3]; const CNT: [i64; 5] = [1, 2, 4, 8, 16];
fn of(t: &[i64; 5], k: i64) -> i64 { t.get(k as usize).copied().unwrap_or(0) }

pub struct RunMap { pub c: Core, pub mats: usize, pub lights: usize, anims: Vec<usize>, scrolls: RefCell<Vec<(usize, i64, i64)>>, pub tracks: Vec<Vec<Point>>, surf: usize, pub paths: Vec<Path>, mods: RefCell<HashMap<i64, Rc<Model>>> }
impl RunMap {
    pub fn new(b: Bytes) -> Res<RunMap> {
        if b.len() < 0x40 || b.u32(0) != 0x612e3169 { return Err("Unsupported map version".into()); }
        let rel = |o: usize| (o as u32).wrapping_add(b.u32(o) & !3) as usize; let u16 = |o: usize| b.u16(o) as i64; let (na, np) = (b.u16(10) as usize, b.u16(12) as usize); let (nb, nm) = (b.u16(8) as usize, b.u16(14) as usize); let mut areas = vec![]; let mut p = 0x38;
        for _ in 0..na { let o = p + (b.u32(p) & !1) as usize; areas.push(Area { cols: u16(o), rows: u16(o + 2), cells: o + 4 }); p += 4; }
        let (mats, lights, blocks) = (rel(p + 4), rel(p + 8), p + 16); p = blocks + (nb + nm) * 4; let far = |p: usize| (p as u32).wrapping_add(b.u32(p)) as usize;
        let anims = (0..b.u16(16) as usize).map(|i| far(p + i * 4)).collect(); p += b.u16(16) as usize * 4; let scrolls = (0..b.u16(18) as usize).map(|i| (far(p + i * 4), 0, 0)).collect(); p += b.u16(18) as usize * 4;
        let tracks = (0..b.u16(20) as usize).map(|i| { let o = rel(p + i * 4); (0..(b.u16(o) as usize).max(1)).map(|k| { let q = o + 4 + k * 16; Point { x: u16(q), z: u16(q + 2), hw: u16(q + 6), low: b.s8(q + 10) as i64, far: b.s8(q + 12) as i64 } }).collect() }).collect(); p += b.u16(20) as usize * 4;
        let mut paths = vec![]; let o0 = rel(0x30);
        for i in 0..np {
            let o = o0 + i * 16; let at = |k: usize| ((o + k) as i64 + b.s16(o + k) as i64) as usize; let l = at(6); let layers: Vec<Layer> = (0..b.u8(l) as usize).map(|k| Layer { area: areas[b.u8(l + 1 + k * 2) as usize], y: b.s8(l + 2 + k * 2) as i64 * 32 }).collect();
            let kids = b.all()[at(8)..].iter().take_while(|&&c| c != 255).map(|&c| c as i64).collect(); let place = (0..b.u16(o + 12) as usize).map(|k| { let q = at(14) + k * 8; Place { x: u16(q), y: u16(q + 2), z: u16(q + 4), kind: u16(q + 6) } }).collect(); let g = |k: usize| b.u8(o + k) as i64;
            if layers.is_empty() { return Err("A way without rows".into()); } paths.push(Path { parent: g(0), row: g(1), back: g(2), ahead: g(3), turn: u16(o + 4), rows: layers[0].area.rows, layers, kids, place, codes: at(10), nodes: vec![] });
        }
        let mut m = RunMap { c: Core::new(b.clone(), rel(0x2c), rel(0x28), blocks, nb, nm, rel(0x18), rel(0x1c)), mats, lights, anims, scrolls: RefCell::new(scrolls), tracks, surf: p - 4, paths, mods: Default::default() };
        for i in 0..np { let n = m.lay(&m.paths[i]); m.paths[i].nodes = n; } Ok(m)
    }
    /// Limits and settings of track t at x
    pub fn along(&self, t: i64, x: i64) -> Option<Along> {
        let p = self.tracks.get(usize::try_from(t).ok()?)?; let mut i = 1; let x = x.max(0); while i < p.len() && x >= p[i].x { i += 1; } let a = &p[i - 1]; let b = p.get(i).unwrap_or(a); let k = if b.x == a.x { 0 } else { (x - a.x) * 65536 / (b.x - a.x) }; let m = |p: i64, q: i64| p + ((q - p) * k).sh(16);
        Some(Along { z0: m(a.z - a.hw, b.z - b.hw) - 0x300, z1: m(a.z + a.hw, b.z + b.hw) - 0x300, low: m(a.low, b.low), far: m(a.far, b.far) })
    }
    /// 10022790: where every row of the path lies in the world, on whole units; code 1 and -1 are bends of 128 units on a radius of 1304
    fn lay(&self, p: &Path) -> Vec<Node> {
        let mut l: Vec<Node> = vec![]; let put = |l: &mut Vec<Node>, x: i64, z: i64, a, base, ty, a0| l.push(Node { x: x.i() & -4096, z: z.i() & -4096, a, base, ty, a0 }); let (mut x, mut z, mut a) = (0i64, 0i64, 0i64);
        if p.parent != 0x7f { let q = self.paths[p.parent as usize].nodes[p.row as usize]; let d = if q.ty != 0 { 0 } else { (p.row - q.base) * 128 }; x = q.x + si(q.a) * d; z = q.z + co(q.a) * d; a = q.a + p.turn; }
        put(&mut l, x, z, a, 0, 0, a); let (mut base, mut d, mut n, mut step, mut from) = (0, 0, 0, 0x20, 1i64); let code = |i: i64| self.c.b.s8(p.codes + i as usize) as i64;
        for i in 1..p.rows {
            let c = code(i); if c == 0 { put(&mut l, x, z, a, base, 0, a); x = x.i() & -4096; z = z.i() & -4096; from = i + 1; step = 0x20; let was = n; n += 1; if was > 0x20 { x += si(a) * (d + 0x7e); z += co(a) * (d + 0x7e); d = 0; n = 0; base = i; } else { d += 0x80; } }
            else if c == code(i + 1) { let b = a + step * c; step = 0x40; x += si(a) * (d + 0x7c); z += co(a) * (d + 0x7c); a = b; let a0 = l[from as usize - 1].a; put(&mut l, x, z, a, from, c, a0); d = 4; }
            else { let b = a + c * 0x18; step = 0x18; x += si(a) * (d + 0x70); z += co(a) * (d + 0x70); a = b; let a0 = l[i as usize - 1].a; put(&mut l, x, z, a, i, 0, a0); d = 0; base = i; }
        }
        l
    }
    pub fn cell(&self, a: &Area, row: i64, col: i64) -> i64 { if row < 0 || col < 0 || row >= a.rows || col >= a.cols { 1 } else { self.c.b.u32(a.cells + (row * a.cols + col) as usize * 4) as i64 } }
    /// The cell of a whole number counted from the first; 0 outside
    pub fn cell_no(&self, a: &Area, i: i64) -> i64 { if i < 0 || i >= a.rows * a.cols { 0 } else { self.c.b.u32(a.cells + i as usize * 4) as i64 } }
    /// 1001b2e0: distance up and down to the ground
    pub fn ground(&self, x: i64, y: i64, z: i64, p: i64) -> Ground {
        let x = if x < 0 { 0x80 } else { x }; let zz = (z + 0x300) & 0xffff; let (col, sub) = (zz >> 7, (zz >> 1) & 63); let (mut down, mut up) = (NONE, NONE); let Some(p) = self.paths.get(p as usize) else { return Ground { up, down } };
        for l in &p.layers {
            let w = self.cell(&l.area, x >> 7, col); if w & 1 != 0 { continue; } let e = self.c.blocks - 2 + (w >> 1 & 0x3ff) as usize * 4; let o = self.c.b.s16(e); if o == 0 { continue; }
            let h = self.height((e as i64 + o as i64) as usize, if w & 0x1000000 != 0 { 63 - sub } else { sub }, (x >> 1) & 63); if h < 0 { continue; } let d = l.y - 2 * h + (w.sh(24) & !1) * -2 - y + 0x40; if d < 0 { up = -d; } else { down = down.min(d); }
        }
        Ground { up, down }
    }
    fn height(&self, o: usize, a: i64, b: i64) -> i64 { // 1001b100
        let u = |k: i64| self.c.b.or0(k as usize) as i64; let c = u(o as i64); let q = o as i64 + 1; let val = |k: i64| (u(k) & 0x3f) * 2; let (n, s) = (c & 15, c >> 4); let f = (a & of(&MASK, n)) * of(&MUL, n);
        let mut k = q + (of(&MUL, n) * a >> 8); if s != 0 { k += (of(&MUL, s - 1) * b >> 8) * (of(&CNT, n) + 1); } if u(k) & 0x80 != 0 { return -1; } if u(k) & 0x40 != 0 { return val(k); } let h = val(k) + ((val(k + 1) - val(k)) * f >> 8); if s == 0 { return h; }
        let r = k + of(&CNT, n) + 1; if u(r) & 0x80 != 0 { return -1; } let g0 = u(r) * 2; let g = g0 + ((val(r + 1) - g0) * f >> 8); h + ((g - h) * (b & of(&MASK, s - 1)) * of(&MUL, s - 1) >> 8)
    }
    /// 1001b4a0: number of the surface at a point
    pub fn surface(&self, x: i64, y: i64, z: i64, p: i64) -> i64 {
        let (x, z) = ((x - 64) & 0xffff, (z + 0x300) & 0xffff); let b = &self.c.b; let Some(p) = self.paths.get(p as usize) else { return 0 };
        for l in &p.layers {
            if z >> 7 >= l.area.cols || x >> 7 >= l.area.rows { continue; } let w = self.cell(&l.area, x >> 7, z >> 7); let k = b.u16(self.mats + (w >> 11 & 0x1fff) as usize * 4) as usize; if k == 0 { continue; }
            let o = (self.surf + k * 4) as i64 + b.s32(self.surf + k * 4) as i64; let h = b.u16(o as usize) as i64; let (a, bb, c) = (h >> 4 & 15, h >> 8, h & 15); let mut q = 0;
            if a != 0 { q += ((0x7f - (x & 0x7f)) >> 1) * of(&MUL, a) >> 8; } if bb != 0 { q += (of(&MUL, bb) * (l.y + (w.sh(24) & !1) * -2 - y + 0x40 >> 1) >> 8) * of(&CNT, a); } if c != 0 { q += (of(&MUL, c) * (z >> 1 & 63) >> 8) * of(&CNT, bb) * of(&CNT, a); } return b.s8((o + 2 + q) as usize) as i64 & 0xffff;
        }
        0
    }
    /// Free-standing model; its points without the shift, which is applied after turning (100246e0)
    pub fn model(&self, n: i64) -> Option<Rc<Model>> {
        if n < 1 || n as usize > self.c.n_models { return None; } if let Some(m) = self.mods.borrow().get(&n) { return Some(m.clone()); }
        let mut m = self.c.read_model(n as usize); let off = m.off; for p in &mut m.parts { for q in &mut p.v { for i in 0..3 { q[i] -= off[i]; } } } let m = Rc::new(m); self.mods.borrow_mut().insert(n, m.clone()); Some(m)
    }
    /// Bg_AnimateTextures 10008050: pictures of water and fire
    pub fn animate(&self, tick: i64) {
        let b = &self.c.b; for &o in &self.anims { let g = |k: usize| b.u16(o + k) as usize; let (n, t, x, y, w, h) = (g(0), g(2) as i64, g(4), g(6), g(8), g(10)); if t != 0 && tick % t == 0 { let s = o + 12 + div(tick, t) as usize % n.max(1) * w * h * 2; self.c.blit(x * 2, y, w * 2, h, |_, i, j| b.or0(s + j * w * 2 + i)); } }
    }
    /// 10008120: copies a picture to its place, shifted a little further each time
    pub fn scroll(&self, i: usize, dx: i64, dy: i64) {
        let mut l = self.scrolls.borrow_mut(); let Some(s) = l.get_mut(i) else { return }; let g = |k: usize| self.c.b.u16(s.0 + k) as usize; let (x, y, w, h, sx, sy) = (g(6), g(8), g(10), g(12), g(14), g(16)); s.1 = (s.1 + dx + w as i64) % w as i64; s.2 = (s.2 + dy + h as i64) % h as i64; let (ox, oy) = (s.1 as usize, s.2 as usize);
        self.c.shift(x * 2, y, w * 2, h, |i, j| page((sx + (i / 2 + ox) % w) * 2 + (i & 1), sy + (j + oy) % h));
    }
}
