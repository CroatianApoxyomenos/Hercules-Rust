//! HD graphics: beside the picture of 320 x 240 dots a second one with four times as many each way, in full colour. The same calls draw both, so the game itself does not know about it.
//! Its pictures come from the folder `data-hd`, which has the same names as `data`; what is not there is made from the small picture by smooth enlarging.
use crate::data::{Bytes, Palette, Pic, Tile};
use crate::folder::load_png;
use crate::render::{H, W};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// HD dots in one dot, each way
pub const K: usize = 4;
/// HD dots of one page of 256 x 256 dots
pub const PAGE: usize = 65536 * K * K;
/// HD dots of characters that are kept (256 MB); beyond that all are read again when they are needed
const MOST: usize = 64 << 20;
const WK: usize = W as usize * K;
const HK: usize = H as usize * K;
const KI: i32 = K as i32;

/// A picture; w and h in HD dots, colours 0xffRRGGBB, 0 = clear
pub struct Img { pub w: usize, pub h: usize, pub px: Vec<u32> }
pub fn colour(rgb: &Bytes, c: u8) -> u32 { let o = c as usize * 3; 0xff000000 | (rgb.or0(o) as u32) << 16 | (rgb.or0(o + 1) as u32) << 8 | rgb.or0(o + 2) as u32 }
/// How a dot goes onto the picture. mix: 0 to 3 as in the original (mean, sum, difference, a quarter), below 0 solid; light: of 128, only for see-through dots
#[derive(Clone, Copy)]
pub struct Op { pub mix: i32, pub light: i32 }
pub const SOLID: Op = Op { mix: -1, light: 128 };
#[inline] fn ink(o: Op, s: u32, d: u32) -> u32 {
    if o.mix < 0 { return s; } let (a, b) = (s.to_le_bytes().map(|c| ((c as i32 * o.light) >> 7).min(255) as u8), d.to_le_bytes()); 0xff000000 | u32::from_le_bytes(std::array::from_fn(|k| match o.mix { 0 => ((a[k] as u16 + b[k] as u16) >> 1) as u8, 1 => b[k].saturating_add(a[k]), 2 => b[k].saturating_sub(a[k]), _ => b[k].saturating_add(a[k] >> 2) }))
}

/// The dots of a row that are not clear
fn put(to: &mut [u32], from: &[u32]) { for (q, c) in to.iter_mut().zip(from) { *q = if *c != 0 { *c } else { *q }; } }

/// rows: only these HD rows are drawn on
pub struct Canvas { pub px: Vec<u32>, rows: [usize; 2] }
impl Canvas {
    /// A solid row of HD dots, from dot x on
    pub fn row(&mut self, x: i32, y: usize, from: &[u32]) { if y < self.rows[0] || y >= self.rows[1] || x >= W { return; } let skip = (-x).max(0) as usize * K; let Some(from) = from.get(skip..) else { return }; let a = x.max(0) as usize * K; put(&mut self.px[y * WK + a..(y + 1) * WK], from); }
    /// A part of a picture, x y u v w h in dots; flip: left and right change places
    pub fn part(&mut self, m: &Img, [x, y, u, v, w, h]: [i32; 6], flip: bool, o: Op) {
        let (a, b) = (x.max(0), (x + w).min(W)); if a >= b || u < 0 || v < 0 || (u + w) * KI > m.w as i32 { return; } let n = (b - a) as usize * K; let from = (u + if flip { x + w - b } else { a - x }) as usize * K;
        for j in 0..h.max(0) as usize * K { let to = y * KI + j as i32; if to < self.rows[0] as i32 || to >= self.rows[1] as i32 { continue; } let at = (v as usize * K + j) * m.w + from; let Some(src) = m.px.get(at..at + n) else { break }; let line = &mut self.px[to as usize * WK + a as usize * K..][..n];
            if flip { for (q, c) in line.iter_mut().zip(src.iter().rev()) { if *c != 0 { *q = ink(o, *c, *q); } } } else if o.mix < 0 { put(line, src); } else { for (q, c) in line.iter_mut().zip(src) { if *c != 0 { *q = ink(o, *c, *q); } } } }
    }
    /// Turned about its middle, which is put at x, y
    pub fn turned(&mut self, m: &Img, x: i32, y: i32, sin: f64, cos: f64, o: Op) {
        let (cx, cy, r) = (x * KI, y * KI, m.w as i32 / 2); let (x0, x1) = ((-r).max(-cx), r.min(WK as i32 - cx)); if x0 >= x1 { return; } let whole = |v: f64| (v * 65536.0) as i64; let (du, dv) = (whole(cos), whole(-sin));
        for j in (-r).max(-cy)..r.min(HK as i32 - cy) { let (a, b) = (x0 as f64 + 0.5, j as f64 + 0.5); let (mut u, mut v) = (whole(cos * a + sin * b + r as f64), whole(cos * b - sin * a + r as f64)); let at = (cy + j) as usize * WK; for q in &mut self.px[at + (cx + x0) as usize..at + (cx + x1) as usize] {
            let (i, j) = ((u >> 16) as usize, (v >> 16) as usize); u += du; v += dv; if i < m.w && j < m.h { let c = m.px[j * m.w + i]; if c != 0 { *q = ink(o, c, *q); } } } }
    }
    /// Shape with corners as `Raster::poly` gets them. s: its dots, wide HD dots in a row; tint: fog
    #[allow(clippy::too_many_arguments)]
    pub fn poly(&mut self, p: &[[f64; 2]], uv: &[[i32; 2]], s: &[u32], wide: usize, o: Op, top: i32, end: i32, tint: Option<&Fog>) {
        let n = p.len(); let order = |k: usize| if n == 4 && k > 1 { 5 - k } else { k }; let x: [f64; 4] = std::array::from_fn(|k| if k < n { p[order(k)][0].floor() } else { 0.0 }); let y: [f64; 4] = std::array::from_fn(|k| if k < n { p[order(k)][1].floor() } else { 0.0 });
        let far = |v: &[f64]| { let (a, b) = v.iter().fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(*c), b.max(*c))); [a, b] }; let ([x0, x1], [y0, y1]) = (far(&x[..n]), far(&y[..n])); if x1 - x0 >= 2048.0 || y1 - y0 >= 2048.0 || x1 < 0.0 || x0 >= W as f64 { return; }
        let square = n == 4 && x[0] == x[3] && x[1] == x[2] && y[0] == y[1] && y[2] == y[3];
        // the small numbers name the last dot, the edge lies one further; pictures of natural size already name the edge, or one before it when mirrored
        let mut t = [[0.0; 4]; 2]; for a in 0..2 { let l: [i32; 4] = std::array::from_fn(|k| if k < n { uv[order(k)][a] } else { 0 }); let (lo, hi) = (*l[..n].iter().min().unwrap(), *l[..n].iter().max().unwrap()); let size = if a == 0 { x1 - x0 } else { y1 - y0 }; let natural = square && (hi - lo) as f64 == size; let back = if a == 0 { (l[1] - l[0]) as f64 * (x[1] - x[0]) < 0.0 || x[1] < x[0] } else { false }; for k in 0..n { t[a][k] = (l[k] + if natural { back as i32 } else { (l[k] == hi && hi > lo) as i32 }) as f64 * K as f64; } }
        let ends: [[i64; 2]; 2] = std::array::from_fn(|a| { let [lo, hi] = far(&t[a][..n]); [(lo * 65536.0) as i64, ((hi * 65536.0) as i64 - 1).max((lo * 65536.0) as i64)] }); let k = K as f64; let (from, to) = (((y0 * k) as i64).max(top as i64 * K as i64).max(self.rows[0] as i64), ((y1 * k) as i64).min(end as i64 * K as i64).min(self.rows[1] as i64));
        for row in from..to {
            let c = row as f64 + 0.5; let mut hit = [[0.0f64; 3]; 4]; let mut m = 0; for a in 0..n { let b = if a + 1 == n { 0 } else { a + 1 }; let (ya, yb) = (y[a] * k, y[b] * k); if (ya <= c) == (yb <= c) { continue; } let f = (c - ya) / (yb - ya); hit[m] = [(x[a] + (x[b] - x[a]) * f) * k, t[0][a] + (t[0][b] - t[0][a]) * f, t[1][a] + (t[1][b] - t[1][a]) * f]; m += 1; }
            if m > 2 { hit[..m].sort_by(|a, b| a[0].total_cmp(&b[0])); } for h in hit[..m].chunks_exact(2) {
                let (a, b) = if h[0][0] <= h[1][0] { (h[0], h[1]) } else { (h[1], h[0]) }; let (xa, xb) = ((a[0] - 0.5).ceil().max(0.0) as usize, (b[0] - 0.5).ceil().min(WK as f64)); if xb <= xa as f64 { continue; } let xb = xb as usize; let w = b[0] - a[0]; const F: f64 = 65536.0; let (du, dv) = ((b[1] - a[1]) / w, (b[2] - a[2]) / w); let d = xa as f64 + 0.5 - a[0]; let (mut u, mut v) = (((a[1] + d * du) * F) as i64, ((a[2] + d * dv) * F) as i64); let (du, dv) = ((du * F) as i64, (dv * F) as i64);
                let line = &mut self.px[row as usize * WK + xa..row as usize * WK + xb]; let last = (line.len() - 1) as i64; let within = |v: i64, a: usize| v >= ends[a][0] && v <= ends[a][1];
                if dv == 0 && wide > 0 && du != 0 && within(u, 0) && within(u + du * last, 0) && ends[0][1] >> 16 < wide as i64 { // a level row: most of a side-view level
                    let j = (v.clamp(ends[1][0], ends[1][1]) >> 16) as usize & 1023; let Some(from) = s.get(j * wide..(j + 1) * wide) else { continue };
                    if o.mix < 0 && tint.is_none() { if du == 65536 { put(line, &from[(u >> 16) as usize..]); } else { for q in line { let c = from[(u >> 16) as usize]; u += du; if c != 0 { *q = c; } } } } else { for q in line { let i = (u >> 16) as usize; u += du; let c = from[i]; if c != 0 { *q = ink(o, match tint { Some(f) => f.on(c, i / K, j / K), None => c }, *q); } } } continue;
                }
                for q in line { let (i, j) = ((u.clamp(ends[0][0], ends[0][1]) >> 16) as usize & 1023, (v.clamp(ends[1][0], ends[1][1]) >> 16) as usize & 1023); u += du; v += dv; let c = if wide == 0 { s[0] } else if i < wide { s.get(j * wide + i).copied().unwrap_or(0) } else { 0 }; if c == 0 { continue; } let c = match tint { Some(f) => f.on(c, i / K, j / K), None => c }; *q = ink(o, c, *q); }
            }
        }
    }
}

struct Hd { c: Canvas, made: Vec<(Bytes, Bytes, Rc<Img>)>, pics: Option<HashMap<u64, Rc<Img>>>, kept: usize, fits: Option<HashMap<String, HashMap<i32, u32>>>, names: Vec<(Bytes, String)>, last: Option<(PathBuf, Option<Rc<Img>>)> }
thread_local! { static ON: Cell<bool> = const { Cell::new(false) }; static HD: RefCell<Hd> = const { RefCell::new(Hd { c: Canvas { px: vec![], rows: [0, HK] }, made: vec![], pics: None, kept: 0, fits: None, names: vec![], last: None }) }; static ROOTS: RefCell<[Option<PathBuf>; 2]> = const { RefCell::new([None, None]) }; static EXTRA: RefCell<Option<PathBuf>> = const { RefCell::new(None) }; }
pub fn on() -> bool { ON.get() }
pub fn turn(on: bool) { ON.set(on); HD.with_borrow_mut(|h| { h.c.px = if on { vec![0xff000000; WK * HK] } else { vec![] }; h.made.clear(); h.last = None; h.pics = None; h.kept = 0; }); }
/// hd: the folder `data-hd`; plain: the folder `data`, when the game reads it
pub fn folders(hd: Option<PathBuf>, plain: Option<PathBuf>) { ROOTS.set([hd, plain]); HD.with_borrow_mut(|h| { h.fits = None; h.last = None; }); }
/// The mod that is on. Its own folder `data-hd` goes before the other one
pub fn extra(p: Option<PathBuf>) { EXTRA.set(p); HD.with_borrow_mut(|h| { h.fits = None; h.last = None; }); }
pub fn folder() -> bool { ROOTS.with_borrow(|r| r[0].is_some()) || EXTRA.with_borrow(|e| e.as_ref().is_some_and(|e| e.join("data-hd").is_dir())) }
/// Draws on the HD picture, when there is one
pub fn draw(f: impl FnOnce(&mut Canvas)) { if on() { HD.with_borrow_mut(|h| f(&mut h.c)); } }
pub fn fill(c: u32) { draw(|h| h.px.fill(c)); }
/// Until the next call only these rows (of 240) are drawn on
pub fn rows(a: i64, b: i64) { draw(|h| h.rows = [a, b].map(|v| v.clamp(0, H as i64) as usize * K)); }
/// The light of the whole picture, of 128
pub fn dim(v: i32) { if v < 128 { draw(|h| { let v = v.max(0) as u32; for c in &mut h.px { *c = 0xff000000 | ((*c & 0xff00ff) * v >> 7 & 0xff00ff) | ((*c & 0xff00) * v >> 7 & 0xff00); } }); } }
/// A picture of 320 x 240 dots in real colours, or the HD picture that was drawn beside it
pub fn real(px: &[u8], rgb: &Bytes, to: &mut Vec<u32>) { if on() { copy(to); } else { let c: Vec<u32> = (0..=255).map(|i| colour(rgb, i) & 0xffffff).collect(); *to = px.iter().map(|p| c[*p as usize]).collect(); } }
pub fn copy(to: &mut Vec<u32>) { HD.with_borrow(|h| { to.clear(); to.extend(h.c.px.iter().map(|c| c & 0xffffff)); }); }

/// Parts x y u v w h of the picture with the status panel
pub fn parts(panel: &Bytes, rgb: &Bytes, l: &[[i32; 6]], o: Op) { if on() { let m = image(panel, 256, rgb); draw(|c| for p in l { let [x, y, u, v, w, h] = *p; c.part(&m, [x, y, u, v, w, h], false, o); }); } }

/// Which file of the folder these bytes are
pub fn name(b: &Bytes, n: String) { if folder() { HD.with_borrow_mut(|h| { h.names.retain(|x| x.0.shared() && !(x.1 == n && x.0.same(b))); h.names.push((b.clone(), n)); }); } }
pub fn name_of(b: &Bytes) -> Option<String> { HD.with_borrow(|h| h.names.iter().rev().find(|x| x.0.holds(b)).map(|x| x.1.clone())) }
fn age(p: &Path) -> Option<std::time::SystemTime> { p.metadata().ok()?.modified().ok() }
/// An HD picture, the small one it stands for, and whether the small one is from a mod that has no HD picture of it
pub struct Twin { file: PathBuf, plain: Option<PathBuf>, alone: bool }
impl Twin {
    /// n: a PNG by its place in the folder. The dates of files in a mod say nothing, they may come from another computer
    fn of(n: &str) -> Option<Twin> {
        let extra = EXTRA.with_borrow(|e| e.clone()); if let Some(file) = extra.as_ref().map(|e| e.join("data-hd").join(n)).filter(|f| f.exists()) { return Some(Twin { file, plain: None, alone: false }); }
        ROOTS.with_borrow(|r| r[0].as_ref().map(|h| Twin { file: h.join(n), plain: r[1].as_ref().map(|p| p.join(n)), alone: extra.is_some_and(|e| e.join(n).exists()) }))
    }
    /// Of a picture and its HD twin the one that was changed last counts
    fn older(&self) -> bool { self.alone || self.plain.as_deref().and_then(age).zip(age(&self.file)).is_some_and(|(p, h)| p > h) }
}
/// An HD picture for one of w x h dots
fn read(file: &Path, w: usize, h: usize) -> Option<Img> {
    if !file.exists() { return None; } let m = match load_png(file) { Ok((m, _)) => m, Err(e) => { eprintln!("{e}"); return None; } }; if (m.w, m.h) != (w * K, h * K) { eprintln!("{}: must have {} x {} dots", file.display(), w * K, h * K); return None; }
    Some(Img { w: m.w, h: m.h, px: m.px.chunks_exact(4).map(|c| if c[3] < 128 { 0 } else { 0xff000000 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32 }).collect() })
}

/// Enlarges a picture: soft colours (Catmull-Rom), and an outline that follows slanted edges (Scale2x, twice)
pub fn enlarge(w: usize, h: usize, at: impl Fn(usize, usize) -> u32) -> Img { enlarge_parts(w, h, at, &[]) }
/// The same for a sheet. cuts, for each dot: 1 = another picture begins to the right of it, 2 = below it; the two are not mixed
pub fn enlarge_parts(w: usize, h: usize, at: impl Fn(usize, usize) -> u32, cuts: &[u8]) -> Img {
    let src: Vec<u32> = (0..w * h).map(|i| at(i % w, i / w)).collect(); let mut mask: Vec<bool> = src.iter().map(|c| *c != 0).collect(); let (mut mw, mut mh) = (w, h);
    if mask.contains(&false) { for _ in 0..2 { let g = |x: i64, y: i64| mask[y.clamp(0, mh as i64 - 1) as usize * mw + x.clamp(0, mw as i64 - 1) as usize]; let mut o = vec![false; mw * mh * 4]; for y in 0..mh { for x in 0..mw { let (i, j) = (x as i64, y as i64); let (e, b, d, f, k) = (g(i, j), g(i, j - 1), g(i - 1, j), g(i + 1, j), g(i, j + 1)); let q = if b != k && d != f { [if d == b { d } else { e }, if b == f { f } else { e }, if d == k { d } else { e }, if k == f { f } else { e }] } else { [e; 4] }; for (n, v) in q.into_iter().enumerate() { o[(y * 2 + n / 2) * mw * 2 + x * 2 + n % 2] = v; } } } mask = o; mw *= 2; mh *= 2; } } else { mask = vec![]; }
    const T: [[f32; 4]; K] = { let mut t = [[0.0; 4]; K]; let mut i = 0; while i < K { let x = (i as f32 + 0.5) / K as f32 + if i < K / 2 { 0.5 } else { -0.5 }; let (a, b) = (x * x, x * x * x); t[i] = [(-x + 2.0 * a - b) / 2.0, (2.0 - 5.0 * a + 3.0 * b) / 2.0, (x + 4.0 * a - 3.0 * b) / 2.0, (b - a) / 2.0]; i += 1; } t };
    let split = |c: u32| if c == 0 { [0.0; 4] } else { [(c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32, 1.0] }; let cut = |x: usize, y: usize, b: u8| cuts.get(y * w + x).is_some_and(|c| c & b != 0);
    // the four dots a value is mixed from, no further than the edge of the picture that dot i / K belongs to
    let taps = |i: usize, n: usize, cut: &dyn Fn(usize) -> bool| -> [usize; 4] { let own = i / K; let left = |c: usize| if c > 0 && !cut(c - 1) { c - 1 } else { c }; let right = |c: usize| if c + 1 < n && !cut(c) { c + 1 } else { c }; let (l, r) = (left(own), right(own)); if i % K < K / 2 { [if l < own { left(l) } else { l }, l, own, r] } else { [l, own, r, if r > own { right(r) } else { r }] } }; let wide = w * K;
    let mut mid = vec![[0f32; 4]; wide * h]; for y in 0..h { let line = &src[y * w..(y + 1) * w]; for x in 0..wide { let (t, a) = (T[x % K], taps(x, w, &|c| cut(c, y, 1))); let mut s = [0f32; 4]; for n in 0..4 { let c = split(line[a[n]]); for k in 0..4 { s[k] += c[k] * t[n]; } } mid[y * wide + x] = s; } }
    let mut px = vec![0; wide * h * K]; for y in 0..h * K { let t = T[y % K]; let mut l = [0; 4]; for x in 0..wide { if x % K == 0 { l = taps(y, h, &|c| cut(x / K, c, 2)).map(|r| r * wide); }
        if !mask.is_empty() && !mask[y * wide + x] { continue; } let mut s = [0f32; 4]; for n in 0..4 { let c = &mid[l[n] + x]; for k in 0..4 { s[k] += c[k] * t[n]; } } let own = src[y / K * w + x / K]; px[y * wide + x] = if s[3] < 0.3 { if own != 0 { own } else { 0xff000000 } } else { let c = |k: usize| (s[k] / s[3]).clamp(0.0, 255.0) as u32; 0xff000000 | c(0) << 16 | c(1) << 8 | c(2) }; } }
    Img { w: wide, h: h * K, px }
}
/// A sheet of many small pictures. Beside the HD file lies the small one it was made for (.1x.png); where the sheet of the game looks different now, the one that was changed last counts
pub fn sheet(w: usize, h: usize, px: &[u8], rgb: &Bytes, name: Option<&str>, cuts: &[u8]) -> Img {
    let own = || enlarge_parts(w, h, |x, y| match px.get(y * w + x) { Some(&c) if c != 0 => colour(rgb, c), _ => 0 }, cuts); let Some(t) = name.and_then(|n| Twin::of(&format!("{n}.png"))) else { return own() }; let Some(m) = read(&t.file, w, h) else { return own() };
    let was = load_png(&t.file.with_extension("1x.png")).ok().and_then(|x| x.1).map(|x| x.0).filter(|x| x.len() == w * h); let newer = !t.older(); if newer || was.as_deref() == Some(px) { return m; } let mut out = own();
    for y in (0..h).step_by(8) { for x in (0..w).step_by(8) { let same = was.as_ref().is_some_and(|o| (y..y + 8).all(|j| o.get(j * w + x..j * w + x + 8) == px.get(j * w + x..j * w + x + 8))); if same { for j in y * K..(y + 8) * K { let a = j * w * K + x * K; out.px[a..a + 8 * K].copy_from_slice(&m.px[a..a + 8 * K]); } } } }
    out
}
/// The HD picture for a file of w dots a row, such as a full-screen picture or the panel
pub fn image(b: &Bytes, w: usize, rgb: &Bytes) -> Rc<Img> {
    if let Some(m) = HD.with_borrow(|h| h.made.iter().find(|m| m.0.same(b) && m.1.same(rgb)).map(|m| m.2.clone())) { return m; }
    let h = b.len() / w; let n = name_of(b); let m = Rc::new(if n.as_ref().is_some_and(|n| n.starts_with("panel")) { sheet(w, h / 8 * 8, b.all(), rgb, n.as_deref(), &[]) } else {
        n.and_then(|n| Twin::of(&format!("{n}.png"))).and_then(|t| if t.older() { None } else { read(&t.file, w, h) }).unwrap_or_else(|| enlarge(w, h, |x, y| match b.or0(y * w + x) { 0 => 0, c => colour(rgb, c) })) });
    HD.with_borrow_mut(|h| { if h.made.len() > 11 { h.made.clear(); } h.made.push((b.clone(), rgb.clone(), m.clone())); }); m
}
/// Where a piece of a character is found in the HD twin of its picture: file, the small file, size of the picture, and x y w h u v of each part that is seen
pub struct Cut { pub twin: Twin, /** the HD picture was made from this very picture */ pub fits: bool, pub size: [i32; 2], pub parts: Vec<[i32; 6]> }
/// A number for the dots of a picture; the file made-for.txt beside the HD pictures holds that of the picture each was made from, so that dates do not matter for pictures that were not changed
pub fn print(tiles: &[Tile]) -> u32 { let mut h = 0x811c9dc5u32; for t in tiles { if let Some(p) = &t.tex { for j in 0..t.h { for i in 0..t.w { h = (h ^ p.px.get(((t.v + j) * p.w + t.u + i) as usize).copied().unwrap_or(0) as u32).wrapping_mul(0x01000193); } } } } h }
/// Tells the pieces of picture n where to look
pub fn tell(tiles: &[Tile], dir: &str, n: i32) {
    let Some(first) = Twin::of(&format!("{dir}/{n:04}.png")) else { return }; let hd = first.file.parent().unwrap_or(Path::new("")).to_path_buf(); let mut first = Some(first); let l: Vec<&Tile> = tiles.iter().filter(|t| t.tex.is_some()).collect(); let (Some(x0), Some(y0), Some(x1), Some(y1)) = (l.iter().map(|t| t.x).min(), l.iter().map(|t| t.y).min(), l.iter().map(|t| t.x + t.w).max(), l.iter().map(|t| t.y + t.h).max()) else { return };
    let fits = HD.with_borrow_mut(|h| h.fits.get_or_insert_default().entry(hd.to_string_lossy().into()).or_insert_with(|| std::fs::read_to_string(hd.join("made-for.txt")).unwrap_or_default().lines().filter_map(|l| { let (n, v) = l.split_once(' ')?; Some((n.parse().ok()?, u32::from_str_radix(v, 16).ok()?)) }).collect()).get(&n).copied()) == Some(print(tiles));
    for t in &l { let p = t.tex.as_ref().unwrap(); let _ = p.cut.get_or_init(|| { Box::new(Cut { fits, twin: first.take().or_else(|| Twin::of(&format!("{dir}/{n:04}.png"))).unwrap(), size: [x1 - x0, y1 - y0], parts: l.iter().filter(|q| Rc::ptr_eq(q.tex.as_ref().unwrap(), p)).map(|q| [q.x - x0, q.y - y0, q.w, q.h, q.u, q.v]).collect() }) }); }
}
/// The HD twin of a piece of a character
pub fn pic(p: &Pic, rgb: &Bytes) -> Rc<Img> {
    if let Some(m) = HD.with_borrow(|h| h.pics.as_ref().and_then(|l| l.get(&p.id).cloned())) { return m; }
    let m = (|| {
        let whole = p.cut.get().and_then(|c| { let known = HD.with_borrow(|h| h.last.as_ref().filter(|l| l.0 == c.twin.file).map(|l| l.1.clone())); let m = known.unwrap_or_else(|| { let m = if !c.fits && c.twin.older() { None } else { read(&c.twin.file, c.size[0] as usize, c.size[1] as usize).map(Rc::new) }; HD.with_borrow_mut(|h| h.last = Some((c.twin.file.clone(), m.clone()))); m }); m.map(|m| (m, c)) });
        let (w, h) = (p.w as usize, p.h as usize); let Some((m, c)) = whole else { return Rc::new(enlarge(w, h, |x, y| match p.px.get(y * w + x) { Some(&c) if c != 0 => colour(rgb, c), _ => 0 })) };
        let mut o = Img { w: w * K, h: h * K, px: vec![0; w * h * K * K] }; for q in &c.parts { let [x, y, tw, th, u, v] = q.map(|v| v as usize * K); for j in 0..th.min(o.h.saturating_sub(v)) { let n = tw.min(o.w.saturating_sub(u)); let (a, b) = ((y + j) * m.w + x, (v + j) * o.w + u); o.px[b..b + n].copy_from_slice(&m.px[a..a + n]); } } Rc::new(o)
    })();
    HD.with_borrow_mut(|h| { let l = h.pics.get_or_insert_default(); if h.kept > MOST { l.clear(); h.kept = 0; } h.kept += m.px.len(); l.insert(p.id, m.clone()); }); m
}
/// Colours for `Canvas::poly` when a fog table of the game changes them: each is moved as far as the small dot at the same place moves. by: what is added and taken away for each number of the palette; small: page of texture memory
pub struct Fog<'a> { by: Vec<[[u8; 4]; 2]>, small: &'a [u8] }
impl Fog<'_> {
    pub fn new<'a>(pal: &Palette, row: i32, small: &'a [u8]) -> Option<Fog<'a>> {
        if row <= 0 { return None; } let t = pal.fog.sub((row as usize - 1) * 256, row as usize * 256); if t.all().iter().enumerate().all(|(i, c)| *c as usize == i) { return None; }
        Some(Fog { small, by: (0..=255u8).map(|n| { let (a, b) = (colour(&pal.rgb, n).to_le_bytes(), colour(&pal.rgb, if n == 0 { 0 } else { t.or0(n as usize) }).to_le_bytes()); [std::array::from_fn(|k| b[k].saturating_sub(a[k])), std::array::from_fn(|k| a[k].saturating_sub(b[k]))] }).collect() })
    }
    #[inline] fn on(&self, c: u32, u: usize, v: usize) -> u32 { let [p, m] = &self.by[self.small.get((v & 255) * 256 + (u & 255)).copied().unwrap_or(0) as usize]; let c = c.to_le_bytes(); u32::from_le_bytes(std::array::from_fn(|k| c[k].saturating_add(p[k]).saturating_sub(m[k]))) }
}
