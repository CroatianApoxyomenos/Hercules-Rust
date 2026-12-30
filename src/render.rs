//! The picture: 320 x 240 dots of 8 bits. `Raster` fills four-cornered shapes; `Renderer` draws the side-view levels.
//! The fixed point arithmetic is that of HERCULES.EXE: a place is seen in half units, screen points are whole dots.
use crate::data::{Frame, Palette, Pic};
use crate::hd;
use crate::js::{i, round};
use crate::map::*;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

pub const W: i32 = 320;
pub const H: i32 = 240;
/// A point on the screen: x, y and its depth in whole units
pub type P3 = [f64; 3];
pub type Mat = [i32; 9];

// tables HERCULES.EXE 0x437480 (its quarters are one step out of line), ENG1 0x1005a848
static COS: LazyLock<Vec<i32>> = LazyLock::new(|| { let q = |v: usize| round(4096.0 * libm::sin(v as f64 * std::f64::consts::PI / 2048.0)) as i32; let mut t = vec![0; 4096]; for k in 0..1024 { t[k] = q(1023 - k); t[k + 1024] = -q(k); t[k + 2048] = -q(1023 - k); t[k + 3072] = q(k); } t });
static SIN10: LazyLock<Vec<i32>> = LazyLock::new(|| (0..1024).map(|k| ((32768.0 * libm::sin(k as f64 * std::f64::consts::PI / 512.0)).trunc() as i32).clamp(-32767, 32767)).collect());
#[inline] fn recip(n: i64) -> f64 { (0x40000000 / n) as f64 }
/// 4096 = full circle, 4096 = one
#[inline] pub fn cos12(a: i32) -> i32 { COS[(a & 4095) as usize] }
#[inline] pub fn sin12(a: i32) -> i32 { COS[(a.wrapping_sub(1024) & 4095) as usize] }
#[inline] fn mul(a: i32, b: i32) -> i32 { a.wrapping_mul(b) }

/// RotMatrix_B, ScaleMatrix 0040bc30; 4096 = full circle, 0x2000 = natural size
pub fn turned(ax: i32, ay: i32, az: i32, sx: i32, sy: i32, sz: i32) -> Mat {
    let (a, aa, b, bb, c, cc) = (sin12(ax), cos12(ax), sin12(ay), cos12(ay), sin12(az), cos12(az)); let (m, n) = (b * a >> 12, a * bb >> 12);
    [mul(sx, (c * m + cc * bb) >> 12) >> 12, mul(sy, (cc * m - c * bb) >> 12) >> 12, mul(sz, b * aa >> 12) >> 12, mul(sx, c * aa >> 12) >> 12, mul(sy, cc * aa >> 12) >> 12, mul(sz, -a) >> 12, mul(sx, (c * n - b * cc) >> 12) >> 12, mul(sy, (cc * n + c * b) >> 12) >> 12, mul(sz, bb * aa >> 12) >> 12]
}
/// RotMatrix_A 0040b9e0: the turn about its own axis comes before the tilt; for things with flag 0x4000
pub fn wheeled(ax: i32, ay: i32, az: i32, s: i32) -> Mat {
    let (a, aa, b, bb, c, cc) = (sin12(ax), cos12(ax), sin12(ay), cos12(ay), sin12(az), cos12(az)); let (m, n) = (b * a >> 12, -(b * aa) >> 12);
    [cc * bb >> 12, -(c * bb) >> 12, b, (cc * m + c * aa) >> 12, (cc * aa - c * m) >> 12, -(a * bb) >> 12, (cc * n + c * a) >> 12, (a * cc - c * n) >> 12, bb * aa >> 12].map(|v| mul(s, v) >> 12)
}
pub fn apply(m: &Mat, o: V3, x: i32, y: i32, z: i32) -> V3 { std::array::from_fn(|r| (mul(m[r * 3], x).wrapping_add(mul(m[r * 3 + 1], y)).wrapping_add(mul(m[r * 3 + 2], z)) >> 12).wrapping_add(o[r])) }
/// Twice the area of a triangle, with its sign
pub fn cross(a: &P3, b: &P3, c: &P3) -> f64 { (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) }

/// Where a shape takes its dots from
#[derive(Clone)]
pub enum Tex { Color(i32), Vram(usize), Pic(Rc<Pic>) }

#[derive(Clone, Copy, Default)]
struct Edge { x: i64, u: i64, v: i64, dx: i64, du: i64, dv: i64, end: i64, at: usize }
pub struct Raster { pub px: Vec<u8>, pub pal: Rc<Palette>, e: [Edge; 2] }
impl Raster {
    pub fn new(pal: Rc<Palette>) -> Raster { Raster { px: vec![0; (W * H) as usize], pal, e: Default::default() } }
    pub fn fill(&mut self, c: u8) { self.px.fill(c); hd::fill(hd::colour(&self.pal.rgb, c)); }
    /// The same shape on the HD picture
    fn twin(&self, p: &[[f64; 2]], uv: &[[i32; 2]], tex: &Tex, core: Option<&Core>, mix: i32, fog: i32, light: i32, top: i32, end: i32) {
        let (pal, o) = (&self.pal, hd::Op { mix, light }); match tex {
            Tex::Color(c) => { let c = *c as u8; if c == 0 { return; } let c = if mix < 0 && fog > 0 { pal.fog.or0((fog as usize - 1) * 256 + c as usize) } else { c }; let s = [hd::colour(&pal.rgb, c)]; hd::draw(|h| h.poly(p, uv, &s, 0, o, top, end, None)); }
            Tex::Pic(t) => { let m = hd::pic(t, &pal.rgb); hd::draw(|h| h.poly(p, uv, &m.px, m.w, o, top, end, None)); }
            Tex::Vram(at) => { let Some(core) = core else { return }; core.hd(&pal.rgb, |v| { let small = core.vram.borrow(); let tint = if mix < 0 { hd::Fog::new(pal, fog, &small[*at..]) } else { None }; hd::draw(|h| h.poly(p, uv, &v[at * hd::K * hd::K..], 256 * hd::K, o, top, end, tint.as_ref())); }); }
        }
    }
    /// 0040d420 (solid), 0040cc50 (fog), 0040e680 and 0040dd70 (see-through, which has light but no fog): follows the left and the right edge from the highest corner down, dot by dot between them. Left and upper dots belong to the shape, right and lower ones do not.
    /// p: 3 or 4 corners, of 4 the last two in reading order; mix: blend table 0..3 or below 0 = solid
    pub fn poly(&mut self, p: &[[f64; 2]], uv: &[[i32; 2]], tex: &Tex, vram: &[u8], mix: i32, fog: i32, light: i32, top: i32, end: i32) { if hd::on() { self.twin(p, uv, tex, None, mix, fog, light, top, end); } self.fill_in(p, uv, tex, vram, mix, fog, light, top, end); }
    fn fill_in(&mut self, p: &[[f64; 2]], uv: &[[i32; 2]], tex: &Tex, vram: &[u8], mix: i32, fog: i32, light: i32, mut top: i32, end: i32) {
        let n = p.len(); let (mut x, mut y, mut u, mut v) = ([0i64; 4], [0i64; 4], [0i64; 4], [0i64; 4]); let (mut t, mut y1, mut x0, mut x1) = (0, i64::MIN, i64::MAX, i64::MIN);
        for k in 0..n { let j = if n == 4 && k > 1 { 5 - k } else { k }; x[k] = p[j][0].floor() as i64; y[k] = p[j][1].floor() as i64; u[k] = uv[j][0] as i64; v[k] = uv[j][1] as i64; if y[k] < y[t] { t = k; } y1 = y1.max(y[k]); x0 = x0.min(x[k]); x1 = x1.max(x[k]); }
        let exact = (mix < 0 || light == 128) && n == 4 && x[0] == x[3] && x[1] == x[2] && y[0] == y[1] && y[2] == y[3] && x[0] <= x[1] && u[0] == u[3] && u[1] == u[2] && v[0] == v[1] && v[2] == v[3] && u[1] - u[0] == x[1] - x[0] && v[2] - v[0] == y[2] - y[0]; if exact { top = 0; } // copied dot for dot, 0040cab0 and 0040c8f0, which know no upper limit
        let (top, end) = (top as i64, end as i64); let mut row = y[t]; if y1 - row >= 0x800 || x1 - x0 >= 0x800 || x1 < 0 || x0 >= W as i64 || row >= end || y1 < top { return; } row = row.max(top); y1 = y1.min(end);
        let pal = self.pal.clone(); let (blend, lit, fogs) = (pal.blend.all(), pal.light.all(), pal.fog.all());
        let (src, wide, off): (&[u8], usize, usize) = match tex { Tex::Color(_) => (&[], 0, 0), Tex::Vram(o) => (vram, 256, *o), Tex::Pic(p) => (&p.px, p.w as usize, 0) }; let color = if let Tex::Color(c) = tex { *c as u8 } else { 0 };
        let (bl, dark) = (mix.max(0) as usize * 65536, light.max(0) as usize * 256); for s in &mut self.e { s.end = i64::MIN; s.at = t; }
        while row < y1 {
            for s in 0..2 { let e = &mut self.e[s]; while e.end <= row {
                let a = e.at; let b = if s == 1 { if a + 1 == n { 0 } else { a + 1 } } else if a > 0 { a - 1 } else { n - 1 }; let (h, d) = (y[b] - y[a], row - y[a]);
                if h > 0 { let c = recip(h) / 16384.0; let f = |q: i64| (q as f64 * c).floor() as i64; e.dv = if exact { 65536 } else { f(v[b] - v[a]) }; e.dx = f(x[b] - x[a]); e.du = f(u[b] - u[a]); e.x = x[a] * 65536 + d * e.dx; e.u = u[a] * 65536 + d * e.du; e.v = v[a] * 65536 + d * e.dv; }
                e.end = y[b]; e.at = b;
            } }
            let (l, r) = (self.e[0], self.e[1]); let (a, b) = if r.x > l.x { (l, r) } else { (r, l) }; let (mut xa, mut xb) = ((a.x >> 16) as i32 as i64, (b.x >> 16) as i32 as i64); let w = xb - xa;
            if w > 0 && xb >= 0 && xa < W as i64 {
                let c = recip(w) / 1073741824.0; let du = if exact { 65536 } else { ((b.u - a.u) as f64 * c).floor() as i64 }; let dv = ((b.v - a.v) as f64 * c).floor() as i64; let (mut u, mut v) = (a.u, a.v); if xa < 0 { u -= xa * du; v -= xa * dv; xa = 0; } xb = xb.min(W as i64);
                let line = &mut self.px[(row * W as i64 + xa) as usize..(row * W as i64 + xb) as usize];
                for q in line { let c = if wide == 0 { color } else { src.get(off + ((v >> 16) & 255) as usize * wide + ((u >> 16) & 255) as usize).copied().unwrap_or(0) }; u += du; v += dv; if c == 0 { continue; }
                    *q = if mix < 0 { if fog != 0 { fogs.get((fog as usize - 1) * 256 + c as usize).copied().unwrap_or(0) } else { c } } else { let c = if light == 128 { c } else { lit.get(dark + c as usize).copied().unwrap_or(0) }; blend[bl + c as usize * 256 + *q as usize] }; }
            }
            for e in &mut self.e { e.x += e.dx; e.u += e.du; e.v += e.dv; } row += 1;
        }
    }
    /// A face of a map block or a model
    pub fn quad(&mut self, core: &Core, q: &[P3; 4], f: &Face, semi: bool, fog: i32, light: i32) {
        let p = q.map(|c| [c[0], c[1]]); let vram = core.vram.borrow(); let semi = semi || f.semi;
        if f.flat { return self.poly(&p, &[[0, 0]; 4], &Tex::Color(f.color), &vram, if semi { 0 } else { -1 }, fog, light, 0, H); }
        let (b, o) = (&core.b, f.uv); if o + 12 > b.len() { return; } let tp = b.u16(o + 6); let u = |k: usize| [b.u8(o + k), b.u8(o + k + 1)];
        let (uv, tex, mix) = ([u(0), u(4), u(8), u(10)], Tex::Vram(((tp & 0x1f) >> 1) as usize * 65536), if semi { tp >> 5 & 3 } else { -1 }); if hd::on() { self.twin(&p, &uv, &tex, Some(core), mix, fog, light, 0, H); } self.fill_in(&p, &uv, &tex, &vram, mix, fog, light, 0, H);
    }
}

/// How a sprite is drawn besides its place, size and blend table. sy: height scale, ang: turn (1024 = full circle), flat: turns about x and y, cut/above: hides what is above (below) y - cut, glow: brightness (128 = the level's own), lit: brightness set directly, off: shift along the axes of the map in half units, deep: later in the depth order, dip: shifts a flat one down
#[derive(Clone, Debug, Default)]
pub struct Look { pub lit: Option<f64>, pub sy: Option<f64>, pub ang: f64, pub off: Option<P3>, pub glow: Option<f64>, pub deep: f64, pub flat: Option<[f64; 2]>, pub cut: Option<f64>, pub above: bool, pub dip: f64 }
/// Place and turns (1024 = full circle, applied z, x, y) of a model
#[derive(Clone, Debug)]
pub struct Pose { pub x: f64, pub y: f64, pub z: f64, pub ax: f64, pub ay: f64, pub az: f64, pub size: f64, pub mirror: bool, pub glow: Option<f64>, pub wheel: bool, pub mean: bool, pub off: Option<P3> }
impl Default for Pose { fn default() -> Self { Pose { x: 0.0, y: 0.0, z: 0.0, ax: 0.0, ay: 0.0, az: 0.0, size: 1.0, mirror: false, glow: None, wheel: false, mean: false, off: None } } }
/// The camera: place, screen height of its axis, height and depth of Hercules
#[derive(Clone, Copy, Debug, Default)]
pub struct View { pub x: f64, pub y: f64, pub z: f64, pub cy: f64, pub py: f64, pub pz: f64 }
#[derive(Clone)]
pub struct Sprite { pub sp: Rc<Frame>, pub p: P3, pub at: V3, pub mirror: bool, pub size: f64, pub mix: Option<i32>, pub look: Look, pub light: i32 }
pub enum Item { Sprite(Sprite), Quad { q: [P3; 4], f: Face, semi: bool, fog: i32, light: i32 }, Draw(Box<dyn FnOnce(&mut Renderer)>) }
#[derive(Clone, Copy)]
struct Node { x: i32, z: i32, w: u32, a: i32, link: usize, base: i32, kind: i32, id: i32 }

pub struct Renderer {
    pub m: Rc<GameMap>, pub ras: Raster, pub list: Vec<(f64, Item)>, cells: Vec<(f64, Item)>, pub dusk: i32, pub even: i32, pub bg: u8, pub ring: bool, pub hall: bool, pub torn: bool,
    fog: [i32; 2], nodes: Vec<Node>, pub cam: View, pub sec: Rc<Section>, x: i32, z: i32, y: i32, a: i32, c: i32, s: i32, pub far: i32, pub yaw: i32, /** the camera has been set */ pub ready: bool, from: HashMap<i32, V3>, wide: bool, high: bool, side: bool,
}
fn low16(v: f64) -> i32 { i(v) & 0xffff }
impl Renderer {
    pub fn new(m: Rc<GameMap>, pal: Rc<Palette>, level: i32) -> Renderer {
        let b = &m.c.b; let nodes = (0..(m.cells - m.nodes) >> 4).map(|k| { let o = m.nodes + k * 16; let (t, w) = (b.u16(o + 14), b.u32(o + 8)); Node { id: k as i32, x: b.s32(o), z: b.s32(o + 4), w, a: (w & 0xfff) as i32, link: b.u16(o + 12) as usize, base: t & 0x3fff, kind: t >> 14 } }).collect();
        Renderer { ras: Raster::new(pal), list: vec![], cells: vec![], dusk: 128, even: b.u8(0x2c), bg: 0, ring: level == 6 || level == 7, hall: level == 7, torn: false, fog: match level { 3 => [30, 3], 6 | 7 => [0, 0], _ => [30, 5] }, nodes, cam: View::default(), sec: m.section(0), x: 0, z: 0, y: 0, a: 0, c: 0, s: 0, far: 0, yaw: 0, ready: false, from: HashMap::new(), wide: false, high: false, side: false, m }
    }
    /// The common light; a screen fade (dusk, of 128) also lowers the light of see-through things, 10005a60
    pub fn tint(&self) -> i32 { self.even * self.dusk >> 7 }
    /// World_SelectVisible 1002f840
    pub fn aim(&mut self, cam: View) {
        let m = self.m.clone(); let (x, w) = (i(cam.x), m.areas[0].w); let cx = x >> 6; self.cam = cam; self.sec = if self.ring { m.section(0) } else { m.section_at(cx.clamp(0, w - 1)) };
        let n = self.node_of(x, i(cam.py), i(cam.pz)); let f = x & 63; let prev = (n.w >> 24) as i32 * 16; let a = ((n.a - prev) << 20 >> 20) * f >> 6; let a = (a + if self.ring { 32 } else { 0 } + prev) & 0xfff; let (c, s) = (cos12(a), sin12(a)); let (mut nx, mut nz) = (n.x, n.z);
        if n.kind == 0 { let d = (cx.min(self.sec.start + self.sec.rows[0].0 - 1).max(self.sec.start) - n.base) * 64; nx = nx.wrapping_add(cos12(n.a) * d); nz = nz.wrapping_add(sin12(n.a) * d); }
        self.x = nx.wrapping_add(c * f); self.z = nz.wrapping_add(s * f); self.y = cam.y.floor() as i32; self.a = -(if a == 1 { 0 } else { a }); self.c = cos12(self.a); self.s = sin12(self.a); self.far = cam.z.floor() as i32; self.from.clear(); self.ready = true;
    }
    pub fn begin(&mut self, cam: View) { self.list.clear(); self.cells.clear(); let bg = self.bg; self.ras.fill(bg); self.aim(cam); }
    fn node_of(&self, x: i32, y: i32, z: i32) -> Node {
        let m = &self.m; let a = &m.areas[0]; let r = ((z.wrapping_add(64)) >> 7).min(a.rows - 1).max(0); let w = self.sec.rows[r as usize].0;
        let c = m.cell(&self.sec, r, self.sec.start + ((x >> 6) - self.sec.start).min(w - 1).max(0), (y >> 6).min(a.h - 1).max(0)); self.nodes[m.c.b.u16(m.cells + (c >> 11 & 0x1fff) as usize * 4) as usize]
    }
    /// The kind of path at a cell; None in the arenas
    pub fn node_at(&self, cx: i32, r: i32, cy: i32) -> Option<(i32, i32)> { if self.ring { None } else { let n = self.node_of(cx << 6, cy << 6, r << 7); Some((n.kind, n.id)) } }
    /// Where the points of a piece of the path are counted from, seen from the camera: straight pieces from their first column, bends from the middle of the bend
    fn origin(&mut self, l: &Node, bend: bool, th: i32) -> V3 {
        let key = l.id * 8192 + if bend { (th & 4095) + 1 } else { 0 }; if let Some(o) = self.from.get(&key) { return *o; }
        let (x, z, c, s) = (l.x.wrapping_sub(self.x) >> 6, l.z.wrapping_sub(self.z) >> 6, self.c, self.s); let (e, g) = (mul(x, c).wrapping_sub(mul(z, s)), mul(x, s).wrapping_add(mul(z, c)));
        let o = if bend { [((e >> 6).wrapping_add(cos12(th.wrapping_add(1024)) * 652) >> 11) & !1, 0, ((g >> 6).wrapping_add(cos12(th) * 652) >> 12) * 2 - self.far * 2] } else { [(e >> 17) & !1, 0, ((g >> 18) - self.far) * 2] }; self.from.insert(key, o); o
    }
    /// 10032300, 10032130: place -> half units from the eye; `yaw` is left behind for models
    pub fn spot(&mut self, x: f64, y: f64, z: f64) -> V3 {
        let mut x = i(x.floor()); if self.ring { x = (x.wrapping_sub(64) & 4095) + 64; } let y0 = i(y.floor()); let (y, z) = (y0.wrapping_sub(self.y), i(z.floor())); let n = self.node_of(x, y0, z); let l = self.nodes[n.link]; let s = x - n.base * 64;
        if n.kind == 0 { let a = -(l.a + self.a); let o = self.origin(&l, false, 0); self.yaw = a; return if a & 0xfff != 0 { apply(&turned(0, a, 0, 0x2000, 0x2000, 0x2000), o, s, y, z) } else { [o[0].wrapping_add(s * 2), y.wrapping_mul(2), o[2].wrapping_add(z.wrapping_mul(2))] }; }
        let th = (l.w >> 24) as i32 + self.a; let o = self.origin(&l, true, th); let r = z.wrapping_sub(652); self.yaw = -s - th; [o[0].wrapping_add((mul(cos12(s + th + 1024), r) >> 12) * 2), y.wrapping_mul(2), o[2].wrapping_add((mul(sin12(s + th + 1024), r) >> 12) * 2)]
    }
    /// api_gte_rtps: screen x, y and the depth in whole units
    pub fn see(&self, p: V3) -> P3 { let z = p[2].max(1) as i64; let q = 0x1400000 / z; [((q * p[0] as i64) >> 16) as f64 + 160.0, ((q * p[1] as i64) >> 16) as f64 + self.cam.cy, z as f64 / 2.0] }
    /// Place -> screen
    pub fn project(&mut self, x: f64, y: f64, z: f64) -> P3 { let s = self.spot(x, y, z); self.see(s) }
    /// World_Draw 1002da90: rows from far to near, columns from the middle outwards, cells up and then down as far as the map says something can be seen
    pub fn world(&mut self) {
        let m = self.m.clone(); let sec = self.sec.clone(); let (rows, h) = (m.areas[0].rows, m.areas[0].h); let (ring, hall) = (self.ring, self.hall); let up = if ring { 16 } else { 10 }; let shift = if ring { if hall { 2 } else { -2 } } else { 0 }; let (ccx, ccy) = (i(self.cam.x - 32.0) >> 6, (self.y - 32 >> 6) + 2); let mut lim = if ring { [32, 32] } else { [24, 24] };
        let mut r = if ring { 2 } else { 6.max((self.far + 0x180) / 128 + 5) };
        for _ in 0..if ring { 2 } else { 6 } {
            r -= 1; if r >= rows { continue; } if r < 0 { break; } let w = sec.rows[r as usize].0;
            for left in [0, 1] {
                let mut k = left + if ring && !hall { if left == 1 { 17 - 2 * r } else { 16 - 2 * r } } else { 0 }; let end = left + lim[left as usize]; self.wide = false; self.side = left == 1;
                while k < end {
                    let last = self.wide; let col = (if left == 1 { -k } else { k }) + ccx; let col = if ring { (col & 63) + 2 } else { col }; if !ring && (col < sec.start || col >= sec.start + w) { break; }
                    self.high = false; let mut n = 0; while n < up { let y = ccy - n; if y + shift < 0 || y + shift >= h { break; } let w = m.cell(&sec, r, col, y); if w & 0x7fe == 0 { if w & 0x80000000 != 0 { break; } } else { n += self.piece(w, r, col, y); if self.high && n > 2 { break; } } n += 1; }
                    self.high = false; let mut n = 1; while n < up { let y = ccy + n; if y + shift < 0 || y + shift >= h { break; } let w = m.cell(&sec, r, col, y); if w & 0x7fe == 0 { if w & 1 != 0 { break; } } else { n += self.piece(w, r, col, y); if self.high && n > 1 { break; } } n += 1; }
                    if last && !ring { break; } k += 1;
                }
                lim[left as usize] = k + 2;
            }
        }
    }
    /// One cell of the map, 1002df20; 1 when it was a piece of double size
    fn piece(&mut self, w: u32, r: i32, col: i32, cy: i32) -> i32 {
        let m = self.m.clone(); let b = m.c.block((w >> 1 & 0x3ff) as i32); if b.v.is_empty() { return 0; }
        let at = m.cells + (w >> 11 & 0x1fff) as usize * 4; let n = self.nodes[m.c.b.u16(at) as usize]; let lamp = m.c.b.u16(at + 2); let flip = w & 1 == 0; let (rz, y) = (m.areas[0].row_z[r as usize], cy * 64 - self.y); let fx = |v: i32| if flip { 64 - v } else { v }; let z4; let p: Vec<P3>;
        if n.kind == 0 { // 1002e3b0
            let a = -(n.a + self.a); let o = self.origin(&n, false, 0); let x = (col - n.base) * 64;
            if a == 0 {
                let q = [o[0] + x * 2, y * 2, o[2] + rz * 2]; let s = self.see(q); if low16(s[1]) > 0xf0 { self.high = true; } if low16(s[0]) > 0x140 { self.wide = true; } if q[2] < 0xc0 { return 0; } z4 = q[2] >> 2;
                p = b.v.iter().map(|v| self.see([q[0] + fx(v[0]) * 2, q[1] + v[1] * 2, q[2] + v[2] * 2])).collect(); // 1002e600
            } else {
                let mt = turned(0, a - 1, 0, 0x2000, 0x2000, 0x2000); let q = apply(&mt, o, x + 32, y, rz); let s = self.see(q); if if self.side { s[0] < 0.0 } else { s[0] > 320.0 } { self.wide = true; } if q[2] < 0x100 { return 0; } z4 = q[2] >> 2;
                p = b.v.iter().map(|v| self.see(apply(&mt, o, x + fx(v[0]), y + v[1], rz + v[2]))).collect(); // 1002e6c0
            }
        } else { // 1002e7a0, double size 1002ef60
            let th = (n.w >> 12 & 0xfff) as i32 + self.a; let l = self.nodes[n.link]; let o = self.origin(&l, true, th); let s = (col - n.base + 16) * 64 + th; let bent = |u: i32, v: i32, d: i32| { let d = d + rz - 652; [o[0] + (mul(cos12(s + u), d) >> 12) * 2, (y + v) * 2, o[2] + (mul(sin12(s + u), d) >> 12) * 2] };
            let q = bent(64, if b.big { 32 } else { -y }, 0); z4 = q[2] >> 2; if !b.big { if low16(self.see([q[0], y * 2, q[2]])[1]) > 0xf0 { self.high = true; } if z4 < 0x40 { return 0; } }
            p = b.v.iter().map(|v| self.see(if b.big { bent((64 - v[0]) * 2, v[1] * 2 + 32, v[2]) } else { bent(fx(v[0]), v[1], v[2]) })).collect(); // 1002ea50, 1002f340, 1002f120
        }
        let fog = (z4 - 64 >> self.fog[1]).min(self.fog[0]).max(0);
        for f in &b.f {
            let q = f.i.map(|k| p[k]); let cr = cross(&q[0], &q[1], &q[2]); if if flip { cr < 0.0 } else { cr > 0.0 } { continue; }
            let v = b.v[f.i[0]]; let light = if f.semi { if lamp & 8 != 0 || n.kind == 0 { self.light(w, flip, v[0], v[1]) } else { self.tint() } } else { 128 }; self.cells.push(((z4 + f.bias - 64) as f64, Item::Quad { q, f: f.clone(), semi: false, fog, light }));
        }
        (b.big && n.kind != 0) as i32
    }
    /// 10005a60: eight rows of 64 steps, red in every other one. The PC version looks at the red part only, and only for see-through faces and sprites
    pub fn shade(&self, k: i32) -> i32 { if k < 512 && k & 64 != 0 { (k & 63) * 4 * self.dusk >> 7 } else { self.tint() } }
    fn light(&self, cell: u32, flip: bool, x: i32, y: i32) -> i32 { // 1002ed10; x, y as stored in the block
        let m = &self.m; let c = &m.c.b; let w = c.u16(m.cells + (cell >> 11 & 0x1fff) as usize * 4 + 2); let k = (w & 7) * 64; if w & 8 != 0 { return self.shade(k + ((w & 0x3fc0) >> 6)); }
        let o = m.lights + (w >> 4) as usize * 4; let b: [i32; 4] = std::array::from_fn(|k| c.or0(o + k) as i32); if flip { let t = x * (b[1] - b[0]) / 64 + b[0]; return self.shade(k + (((x * (b[3] - b[2]) / 64 - t + b[2]) * (32 - y) / 64 + t) >> 2)); }
        let t = (x * (b[0] - b[1]) >> 6) + b[1]; self.shade(k + ((((x * (b[2] - b[3]) >> 6) - t + b[3]) * (32 - y) >> 6) + t >> 2))
    }
    /// Sprite with its feet at path position x, height y, depth z
    pub fn sprite(&mut self, frame: Option<Rc<Frame>>, x: f64, y: f64, z: f64, mirror: bool, size: f64, mix: Option<i32>, look: Look) {
        let Some(sp) = frame else { return }; if z.floor() - (self.far as f64) < 32.0 { return; } let mut at = self.spot(x, y, z); if let Some(o) = look.off { self.shift(&mut at, o); } let z4 = at[2] / 4; if !(1..=0x480).contains(&z4) { return; }
        let light = if mix.is_none() { 128 } else if let Some(l) = look.lit { i(l) } else { i(self.tint() as f64 * look.glow.unwrap_or(128.0)) >> 7 & 255 }; // & 255: strong light rolls over, 100312f3. Flags 0x600 ask for the light of the place (100311a0), but 10032300 keeps the upper half of a 13 bit number for it, always 0, and so all sprites have the mean light
        self.list.push((z4 as f64 + look.deep, Item::Sprite(Sprite { sp, p: self.see(at), at, mirror, size, mix, look, light })));
    }
    /// Sprite turned in the frame of the camera (10030a20)
    pub fn card(&mut self, frame: Option<Rc<Frame>>, e: &Pose, mix: Option<i32>) { self.sprite(frame, e.x, e.y, e.z, e.mirror, e.size, mix, Look { flat: Some([e.ax, e.ay]), ang: e.az, off: e.off, ..Default::default() }); }
    /// Entity flag 0x1000: +0x14..0x18, half units along the axes of the map
    fn shift(&self, p: &mut V3, o: P3) { let (c, s) = (self.c as f64, self.s as f64); p[0] = p[0].wrapping_add(i(o[0] * c - o[2] * s) >> 12); p[1] = p[1].wrapping_add(i(o[1].floor())); p[2] = p[2].wrapping_add(i(o[0] * s + o[2] * c) >> 12); }
    /// A free model stands stiff in the frame of its place (10032810). `turn` in radians is added to e.az; other: shape to blend with and how much of it, 0..1
    pub fn model(&mut self, m: Option<&Model>, e: &Pose, turn: f64, other: Option<(&Model, f64)>) {
        let Some(m) = m else { return }; if e.z.floor() - (self.far as f64) < 32.0 { return; } let deep = self.spot(e.x, e.y, e.z)[2] / 4; if deep <= 0 || deep > 0x440 { return; } // 100313e0
        let e = Pose { az: turn * 512.0 / std::f64::consts::PI + e.az, off: None, ..e.clone() }; self.solid(m, &e, other.filter(|o| o.1 != 0.0), None, None);
    }
    /// Model_DrawParts 10031540; the first face lies on top. mean: flag 0x40, the depth of all four corners instead of two
    pub fn faces(&mut self, part: &Part, p: &[Option<P3>], mirror: bool, key: f64, semi: bool, light: i32, mean: bool) {
        for f in part.f.iter().rev() {
            if f.inner && !self.torn { continue; } let [Some(a), Some(b), Some(c), Some(d)] = f.i.map(|k| p.get(k).copied().flatten()) else { continue }; let away = |a: &P3, b: &P3, c: &P3| { let cr = cross(a, b, c); if mirror { cr > 0.0 } else { cr < 0.0 } };
            if !f.both && !semi && away(&a, &b, &c) && !(f.two && !away(&b, &d, &c)) { continue; } // a bent face also counts when only its second half looks this way
            let key = if key != 0.0 { key } else { (i(if mean { (a[2] + b[2] + c[2] + d[2]) / 8.0 } else { (a[2] + d[2]) / 4.0 }) as f64).min(1215.0) }; self.list.push((key, Item::Quad { q: [a, b, c, d], f: f.clone(), semi, fog: 0, light }));
        }
    }
    /// Points of a part of a model on the screen; other: part of another shape to blend with and how much of it, 0..1
    /// Points with fractions, such as rain drops: they are rounded only after the turn
    pub fn drops(&mut self, v: &[[f64; 3]], e: &Pose) -> Vec<Option<P3>> {
        let (m, t) = self.place(e, [0; 3]); v.iter().map(|v| Some(self.see(std::array::from_fn(|r| (crate::js::i(m[r * 3] as f64 * v[0] + m[r * 3 + 1] as f64 * v[1] + m[r * 3 + 2] as f64 * v[2]) >> 12) + t[r])))).collect()
    }
    fn place(&mut self, e: &Pose, o: V3) -> (Mat, V3) {
        let mut t = self.spot(e.x, e.y, e.z); let s = round(e.size * 256.0) as i32; let (ax, ay, az) = (round(e.ax * 4.0) as i32, self.yaw + round(e.ay * 4.0) as i32, round(e.az * 4.0) as i32); let k = s << 5; let m = if e.wheel { wheeled(ax, ay, az, k) } else { turned(ax, ay, az, k, k, k) };
        if let Some(q) = e.off { self.shift(&mut t, q); } for n in 0..3 { t[n] = t[n].wrapping_add(o[n] * s >> 7); } (m, t) // 10031d30
    }
    pub fn points(&mut self, part: &Part, e: &Pose, other: Option<(&Part, f64)>) -> Vec<Option<P3>> {
        let o = part.off; let (m, t) = self.place(e, o);
        part.v.iter().enumerate().map(|(n, v)| { let v = match other.and_then(|(w, k)| w.v.get(n).map(|w| (w, round(k * 256.0) as i32))) { Some((w, d)) => std::array::from_fn(|j| ((w[j] - v[j]) * d >> 8) + v[j]), None => *v }; Some(self.see(apply(&m, t, if e.mirror { o[0] - v[0] } else { v[0] - o[0] }, v[1] - o[1], v[2] - o[2]))) }).collect() // 100318d0, 10031a70
    }
    /// Draws a whole model. links = [vertex, exported point] pairs taken from out, which also collects this model's own exported points. Returns the last part's points
    pub fn solid(&mut self, m: &Model, e: &Pose, other: Option<(&Model, f64)>, links: Option<&[[usize; 2]]>, mut out: Option<&mut Vec<Option<P3>>>) -> Vec<Option<P3>> { self.solid_at(m, e, other, links, out.take(), 0.0) }
    /// The same with a depth given for all its faces (0 = their own)
    pub fn solid_at(&mut self, m: &Model, e: &Pose, other: Option<(&Model, f64)>, links: Option<&[[usize; 2]]>, mut out: Option<&mut Vec<Option<P3>>>, key: f64) -> Vec<Option<P3>> {
        let mut p = vec![]; let light = match e.glow { None => self.tint(), Some(g) => i(self.tint() as f64 * g) >> 7 & 255 };
        for (n, part) in m.parts.iter().enumerate() {
            p = self.points(part, e, other.and_then(|(o, k)| o.parts.get(n).map(|q| (q, k)))); if let (0, Some(l), Some(o)) = (n, links, &out) { for [a, b] in l { if p.len() <= *a { p.resize(a + 1, None); } p[*a] = o.get(*b).copied().flatten(); } }
            if let Some(o) = &mut out { for k in &part.ex { o.push(p.get(*k).copied().flatten()); } } self.faces(part, &p, e.mirror, key, false, light, e.mean);
        }
        p
    }
    /// DrawOTag 0x0040ac60: far to near; of equal depth the map lies underneath and what was made first on top
    pub fn end(&mut self) {
        let mut all = std::mem::take(&mut self.cells); all.reverse(); all.append(&mut self.list); all.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal)); let m = self.m.clone();
        for (_, e) in all { match e { Item::Draw(f) => f(self), Item::Sprite(s) => self.draw_sprite(&s), Item::Quad { q, f, semi, fog, light } => self.ras.quad(&m.c, &q, &f, semi, fog, light) } }
    }
    pub fn draw_sprite(&mut self, d: &Sprite) {
        let (sp, o) = (&d.sp, &d.look); let z4 = (i(d.p[2]) >> 1).max(1); let one = |v: f64| (round(v * 256.0) * 160.0 / z4 as f64).floor() as i32; let k = one(d.size); let kh = o.sy.map_or(k, one); let mix = d.mix.unwrap_or(-1); let s = if d.mirror { -1 } else { 1 }; let ang = round(o.ang) as i32; let (mut top, mut end) = (0, H); // 10003f60
        if let Some(cut) = o.cut { let c = (self.see([d.at[0], d.at[1].wrapping_sub(i(cut.floor()).wrapping_mul(2)), d.at[2]])[1]).max(0.0).min(239.0) as i32; if o.above { end = c; } else { top = c; } } // 100058e0
        let m = o.flat.map(|f| turned(round(f[0] * 4.0) as i32, round(f[1] * 4.0) as i32, ang * 4, (round(d.size * 256.0) as i32) << 5, (round(o.sy.unwrap_or(d.size) * 256.0) as i32) << 5, (round(d.size * 256.0) as i32) << 5));
        let (c, sn) = (SIN10[(ang + 256 & 1023) as usize] * 2, SIN10[(ang & 1023) as usize] * 2); let (bx, by) = (d.p[0] + ((sp.ox * k >> 8) * s) as f64, d.p[1] + (sp.oy * kh >> 8) as f64); let same = if m.is_none() && ang == 0 && k == 256 && kh == 256 { 0 } else { 1 }; // the origin of a turned picture does not turn, 100048b0
        for t in sp.tiles.iter().rev() {
            let Some(tex) = &t.tex else { continue }; let l = (t.x - sp.ox) * s; let r = l + t.w * s; let u = t.y - sp.oy; let b = u + t.h; let q = [[l, u], [r, u], [l, b], [r, b]];
            let p: [[f64; 2]; 4] = if let Some(m) = &m { let y = sp.oy as f64 + o.dip; q.map(|[x, v]| { let a = self.see(apply(m, d.at, sp.ox * s + x, i(y + v as f64), 0)); [a[0], a[1]] }) } // 10030a20
                else if ang != 0 { q.map(|[x, y]| { let (x, y) = (x * k >> 8, y * kh >> 8); [(mul(c, x).wrapping_sub(mul(sn, y)) >> 16) as f64 + bx, (mul(sn, x).wrapping_add(mul(c, y)) >> 16) as f64 + by] }) }
                else { q.map(|[x, y]| [(x * k >> 8) as f64 + bx, (y * kh >> 8) as f64 + by]) }; // 10004010, 10004650
            let a = t.u - if d.mirror && same == 0 { 1 } else { 0 }; let e = t.u + t.w - if d.mirror || same == 1 { 1 } else { 0 }; let (v0, v1) = (t.v, t.v + t.h - same);
            self.ras.poly(&p, &[[a, v0], [e, v0], [a, v1], [e, v1]], &Tex::Pic(tex.clone()), &[], mix, 0, d.light, top, end);
        }
    }
    /// Backdrop made of a grid of 16 x 16 tiles
    pub fn sky(&mut self, sx: i32, sy: i32, x0: i32, x1: i32, y1: i32) {
        let m = self.m.clone(); let (b, o) = (&m.c.b, m.sky); let (w, h) = (b.s16(o), b.s16(o + 2)); let vram = m.c.vram.borrow();
        for y in 0..y1 { let ty = y + sy >> 4; if ty < 0 || ty >= h { continue; } for x in x0.max(0)..x1.min(W) { let tx = (x + sx >> 4).rem_euclid(w); let t = b.u16(o + 4 + (ty * w + tx) as usize * 2); let (mut u, mut q) = (x + sx & 15, y + sy & 15); if t & 1 != 0 { u >>= 1; } if t & 2 != 0 { q >>= 1; }
            let c = vram[(if t >> 8 & 1 != 0 { 15 } else { 14 }) * 65536 + ((t >> 8 & 0xf8) + q) as usize * 256 + ((t & 0xf8) + u) as usize]; if c != 0 { self.ras.px[(y * W + x) as usize] = c; } } }
        if !hd::on() { return; } let rgb = &self.ras.pal.rgb; m.c.hd(rgb, |v| hd::draw(|c| for y in 0..y1.min(H) { let ty = y + sy >> 4; if ty < 0 || ty >= h { continue; } let mut x = x0.max(0); while x < x1.min(W) { let tx = (x + sx >> 4).rem_euclid(w); let n = (16 - (x + sx & 15)).min(x1.min(W) - x); let t = b.u16(o + 4 + (ty * w + tx) as usize * 2) as usize; let (u, q) = ((x + sx & 15) as usize * hd::K, (y + sy & 15) as usize * hd::K); let at = (if t >> 8 & 1 != 0 { 15 } else { 14 }) * hd::PAGE;
            for j in 0..hd::K { let from = at + ((t >> 8 & 0xf8) * hd::K + (q + j >> (t >> 1 & 1))) * 256 * hd::K + (t & 0xf8) * hd::K; let to = y as usize * hd::K + j; let n = n as usize * hd::K; if t & 1 == 0 { c.row(x, to, &v[from + u..from + u + n]); } else { let mut l = [0; 16 * hd::K]; for (i, q) in l[..n].iter_mut().enumerate() { *q = v[from + (u + i >> 1)]; } c.row(x, to, &l[..n]); } } x += n; } }));
    }
}
