//! MAP_PSX.BIN: blocks, free-standing models and texture memory (`Core`, shared by both kinds of level) and the side-view levels (`GameMap`).
use crate::data::*;
use crate::hd;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub type V3 = [i32; 3];
#[derive(Clone, Debug)]
pub struct Face { pub i: [usize; 4], pub semi: bool, pub flat: bool, pub bias: i32, pub uv: usize, pub color: i32, pub both: bool, pub inner: bool, pub two: bool }
pub struct Block { pub v: Vec<V3>, pub f: Vec<Face>, pub col: usize, pub big: bool }
#[derive(Clone)]
pub struct Part { pub v: Vec<V3>, pub f: Vec<Face>, pub off: V3, pub ex: Vec<usize> }
/// boxes: x, y, z, width, height, depth. ex of a part = vertices handed to the next model of a chain
#[derive(Clone)]
pub struct Model { pub boxes: Vec<[i32; 6]>, pub parts: Vec<Part>, pub reach: i32, pub off: V3 }

/// What both kinds of map have in common
pub struct Core { pub b: Bytes, pub vram: RefCell<Vec<u8>>, /** the same in HD, made when it is first used */ big: RefCell<Vec<u32>>, rgb: std::cell::OnceCell<Bytes>, pub uv: usize, pub faces: usize, pub blocks: usize, pub n_blocks: usize, pub n_models: usize, blk: RefCell<HashMap<i32, Rc<Block>>>, mods: RefCell<HashMap<i32, Option<Rc<Model>>>> }
pub fn page(x: usize, y: usize) -> usize { ((x >> 8) + if y > 255 { 8 } else { 0 }) * 65536 + (y & 255) * 256 + (x & 255) }
impl Core {
    pub fn new(b: Bytes, uv: usize, faces: usize, blocks: usize, n_blocks: usize, n_models: usize, pic: usize, sprites: usize) -> Core {
        let c = Core { b, vram: RefCell::new(vec![0; 0x110000]), big: Default::default(), rgb: Default::default(), uv, faces, blocks, n_blocks, n_models, blk: Default::default(), mods: Default::default() };
        c.upload(0, 0, 1536, 512, pic); c.upload(1536, 256, 512, 256, sprites); c // 16 pages of 256x256, then the sprite page
    }
    fn upload(&self, x: usize, y: usize, w: usize, h: usize, src: usize) { let mut m = self.vram.borrow_mut(); for j in 0..h { for i in (0..w).step_by(256) { let (s, d) = (src + j * w + i, page(x + i, y + j)); let q = self.b.sub(s, s + 256); m[d..d + q.len()].copy_from_slice(q.all()); } } }
    /// Where the pictures on a part of the texture memory end, for hd::enlarge_parts: between dots that no face shows together
    pub fn cuts(&self, x: usize, y: usize, w: usize, h: usize) -> Vec<u8> {
        let mut seen = vec![0u8; 0x110000]; // 1, 2: shown together with the dot to the right, below; 4: shown at all
        let mut face = |f: &Face| { let (b, o) = (&self.b, f.uv); if f.flat || o + 12 > b.len() { return; } let p = ((b.u16(o + 6) & 0x1f) >> 1) as usize * 65536; let l = [0, 4, 8, 10].map(|k| (b.u8(o + k) as usize, b.u8(o + k + 1) as usize)); let (u0, u1, v0, v1) = (l.iter().map(|q| q.0).min().unwrap(), l.iter().map(|q| q.0).max().unwrap(), l.iter().map(|q| q.1).min().unwrap(), l.iter().map(|q| q.1).max().unwrap()); for v in v0..=v1 { for u in u0..=u1 { seen[p + v * 256 + u] |= 4 | (u < u1) as u8 | ((v < v1) as u8) << 1; } } };
        for i in 1..=self.n_blocks { self.block(i as i32).f.iter().for_each(&mut face); } for i in 1..=self.n_models { if let Some(m) = self.model(i as i32) { m.parts.iter().flat_map(|p| &p.f).for_each(&mut face); } }
        (0..w * h).map(|k| { let (i, j) = (k % w, k / w); let s = seen[page(x + i, y + j)]; let other = |dx: usize, dy: usize| i + dx < w && j + dy < h && (s | seen[page(x + i + dx, y + j + dy)]) & 4 != 0; (s & 1 == 0 && other(1, 0)) as u8 | ((s & 2 == 0 && other(0, 1)) as u8) << 1 }).collect()
    }
    /// Texture memory in HD: pages of 256 x 256 dots, each hd::K times as large both ways
    pub fn hd<R>(&self, rgb: &Bytes, f: impl FnOnce(&[u32]) -> R) -> R {
        const K: usize = hd::K; if self.big.borrow().is_empty() { let _ = self.rgb.set(rgb.clone()); let name = hd::name_of(&self.b); let mut big = vec![0; 17 * hd::PAGE]; let m = self.vram.borrow(); for (n, x, y, w, h) in [("textures", 0, 0, 1536, 512), ("textures2", 1536, 256, 512, 256)] { let mut px = vec![0; w * h]; for j in 0..h { for i in (0..w).step_by(256) { let p = page(x + i, y + j); px[j * w + i..j * w + i + 256].copy_from_slice(&m[p..p + 256]); } }
            let s = hd::sheet(w, h, &px, rgb, name.as_ref().map(|d| format!("{d}/{n}")).as_deref(), &self.cuts(x, y, w, h)); for j in 0..h * K { for i in (0..w).step_by(256) { let p = page(x + i, y + j / K) * K * K + j % K * 256 * K; big[p..p + 256 * K].copy_from_slice(&s.px[j * w * K + i * K..][..256 * K]); } } } *self.big.borrow_mut() = big; } f(&self.big.borrow())
    }
    /// After a part of the texture memory has changed. from: the place in it that was copied to dot i, j; None: the dots are new and get enlarged
    fn follow(&self, x: usize, y: usize, w: usize, h: usize, from: Option<&dyn Fn(usize, usize) -> usize>) {
        const K: usize = hd::K; let mut big = self.big.borrow_mut(); if big.is_empty() { return; } if !hd::on() { *big = vec![]; return; } let at = |p: usize, j: usize| (p & !0xffff) * K * K + ((p >> 8 & 255) * K + j) * 256 * K + (p & 255) * K;
        let new: Vec<u32> = if let Some(f) = from { (0..h * K).flat_map(|j| { let big = &big; (0..w).flat_map(move |i| { let s = at(f(i, j / K), j % K); big[s..s + K].to_vec() }) }).collect() } else { let Some(rgb) = self.rgb.get() else { return }; let m = self.vram.borrow(); hd::enlarge(w, h, |i, j| match m[page(x + i, y + j)] { 0 => 0, c => hd::colour(rgb, c) }).px };
        for j in 0..h * K { for i in 0..w { let d = at(page(x + i, y + j / K), j % K); big[d..d + K].copy_from_slice(&new[(j * w + i) * K..][..K]); } }
    }
    pub fn blit(&self, x: usize, y: usize, w: usize, h: usize, get: impl Fn(&[u8], usize, usize) -> u8) { let mut m = self.vram.borrow_mut(); for j in 0..h { for i in 0..w { let c = get(&m, i, j); m[page(x + i, y + j)] = c; } } drop(m); self.follow(x, y, w, h, None); }
    /// Copies within the texture memory
    pub fn shift(&self, x: usize, y: usize, w: usize, h: usize, from: impl Fn(usize, usize) -> usize) { let mut m = self.vram.borrow_mut(); for j in 0..h { for i in 0..w { let c = m[from(i, j)]; m[page(x + i, y + j)] = c; } } drop(m); self.follow(x, y, w, h, Some(&from)); }
    pub fn block(&self, i: i32) -> Rc<Block> {
        if let Some(b) = self.blk.borrow().get(&i) { return b.clone(); }
        let b = &self.b; let e = (self.blocks as i64 - 4 + i as i64 * 4) as usize; let g = (e as i64 + b.s16(e) as i64 * 4) as usize; let (col, nv, nf) = (b.s16(e + 2), b.u8(g + 2) as usize, b.u8(g + 3) as usize);
        let v = (0..nv).map(|k| { let w = b.s32(g + 4 + k * 4); [w << 24 >> 24, w << 8 >> 16, w >> 24] }).collect();
        let f = (0..nf).map(|k| { let q = g + nv * 4 + 8 + k * 8; let (w, t) = (b.u32(q), b.u32(q + 4)); let n = |s: u32| (w >> s & 63) as usize;
            Face { i: [n(0), n(6), n(12), n(18)], semi: w >> 24 & 0x20 != 0, flat: w >> 31 != 0, bias: (t >> 24) as i32, uv: self.uv + (t & 0xffff) as usize, color: (t & 255) as i32, both: false, inner: false, two: false } }).collect();
        let r = Rc::new(Block { v, f, col: if col != 0 { (e as i64 + 2 + col as i64) as usize } else { 0 }, big: b.s16(g) == 1 }); self.blk.borrow_mut().insert(i, r.clone()); r
    }
    /// Free-standing model n, counted from 1; used by things without a sprite bank
    pub fn model(&self, n: i32) -> Option<Rc<Model>> {
        if n < 1 || n as usize > self.n_models { return None; }
        if let Some(m) = self.mods.borrow().get(&n) { return m.clone(); }
        let m = Some(Rc::new(self.read_model(n as usize))); self.mods.borrow_mut().insert(n, m.clone()); m
    }
    pub fn read_model(&self, n: usize) -> Model {
        let b = &self.b; let e = self.blocks + (self.n_blocks + n - 1) * 4; let o = (e as i64 + b.s32(e) as i64) as usize; let off = [b.s8(o + 4), b.s16(o + 5), b.s8(o + 7)]; let nb = b.u8(o + 2) as usize;
        let boxes = (0..nb).map(|i| { let q = o + 8 + i * 8; [b.s16(q + 1) + off[0], b.s8(q + 3) + off[1], b.s8(q) + off[2], b.u16(q + 5), b.u8(q + 7), b.u8(q + 4)] }).collect();
        let (mut q, mut f) = (o + 10 + nb * 8, self.faces + b.u16(o) as usize * 4); let mut parts: Vec<Part> = vec![]; let mut more = 1;
        while more != 0 && parts.len() < 20 { // 10031540: vertices and faces of all parts follow each other
            let (nv, nf) = (b.u16(q) as usize, b.u16(f) as usize); more = b.u8(f + 2); let nx = b.u8(f + 3) as usize; q += 2; f += 4; if nv > 64 { break; }
            let mut v = vec![]; for _ in 0..nv { v.push([b.s16(q + 1) + off[0], b.s8(q + 3) + off[1], b.s8(q) + off[2]]); q += 4; } // free models store depth, width, height (10031ec0)
            let mut fs = vec![]; for _ in 0..nf { let (w, t) = (b.u32(f), b.u32(f + 4)); f += 8; let n = |s: u32| (w >> s & 63) as usize; let h = w >> 24;
                fs.push(Face { i: [n(0), n(6), n(18), n(12)], semi: h & 0x20 != 0, both: h & 9 == 9, inner: h & 13 == 12, two: w & 0x40000000 != 0, flat: t >> 24 != 0, bias: 64, uv: self.uv + (t & 0xffffff) as usize, color: (t & 255) as i32 }); }
            parts.push(Part { v, f: fs, off, ex: (0..nx).map(|k| b.u8(f + k) as usize).collect() }); f = (f + nx + 3) & !3; q += 2;
        }
        Model { boxes, parts, reach: b.u8(o + 3), off }
    }
}

#[derive(Clone, Copy)]
pub struct Place { pub x: i32, pub y: i32, pub z: i32, pub kind: i32 }
pub struct Sec { pub sector: i32, pub count: i32, pub start: i32, pub span: i32, pub from: i32, pub to: i32 }
pub struct Area { pub rows: i32, pub row_z: Vec<i32>, pub w: i32, pub h: i32, pub sec: Vec<Sec>, pub place: Vec<Place> }
/// Rows of cells of one streamed piece of the map: width and offset
pub struct Section { pub start: i32, pub rows: Vec<(i32, usize)> }
/// LIST 0 = animated pictures (10002cb0), LIST 1 = sliding ones (10002d80). Places and widths are in words of two dots
struct Moving { q: usize, w: [i32; 6], x: i32, y: i32 }
pub struct GameMap { pub c: Core, pub areas: Vec<Area>, pub nodes: usize, pub cells: usize, pub lights: usize, pub sky: usize, sections: RefCell<HashMap<usize, Rc<Section>>>, moving: Vec<Moving>, sliding: RefCell<Vec<Moving>> }

impl GameMap {
    pub fn new(b: Bytes) -> Res<GameMap> {
        if b.len() < 0x40 || b.u32(0) != 0x352e3269 { return Err("Unsupported map version".into()); }
        let rel = |o: usize| (o as u32).wrapping_add(b.u32(o) & !3) as usize; let n = b.u16(8) as usize; let mut p = 0x30; let mut areas = vec![];
        for _ in 0..n { areas.push(Self::area(&b, rel(p))); p += 4; }
        let (nodes, cells, lights, sky, blocks) = (rel(p), rel(p + 4), rel(p + 8), rel(p + 12), p + 16); let (nb, nm) = (b.u16(12) as usize, b.u16(14) as usize);
        let list = |n: usize| -> Vec<Moving> { let o = blocks + (nb + nm + if n > 0 { b.u16(16) as usize } else { 0 }) * 4; (0..b.u16(if n > 0 { 18 } else { 16 }) as usize).map(|i| { let p = o + i * 4; let q = (p as i64 + b.s32(p) as i64) as usize + if n > 0 { 6 } else { 0 }; Moving { q: q + 12, w: std::array::from_fn(|k| b.u16(q + k * 2)), x: 0, y: 0 } }).collect() };
        Ok(GameMap { areas, nodes, cells, lights, sky, sections: Default::default(), moving: list(0), sliding: RefCell::new(list(1)), c: Core::new(b.clone(), rel(0x28), rel(0x24), blocks, nb, nm, rel(0x14), rel(0x18)) })
    }
    fn area(b: &Bytes, o: usize) -> Area {
        let (rows, ns) = (b.s8(o), b.s8(o + 2)); let mut z = 0; let row_z = (0..rows as usize).map(|i| { z += b.s32(o + 12 + 4 * i); z }).collect();
        let sec = (0..ns as usize).map(|i| { let s = o + 12 + rows as usize * 4 + i * 12; let g = |k| b.s16(s + k); Sec { sector: g(0), count: g(2), start: g(4), span: g(6), from: g(8), to: g(10) } }).collect();
        let (n, pl) = (b.u16(o + 8) as usize, (o as i64 + 10 + b.s16(o + 10) as i64) as usize);
        Area { rows, row_z, w: b.s16(o + 4), h: b.s16(o + 6), sec, place: (0..n).map(|i| { let q = pl + i * 8; Place { x: b.u16(q), y: b.u16(q + 2), z: b.u16(q + 4), kind: b.u16(q + 6) } }).collect() }
    }
    pub fn section(&self, i: usize) -> Rc<Section> { // grid of rows -> columns -> cells, streamed by sector
        if let Some(s) = self.sections.borrow().get(&i) { return s.clone(); }
        let a = &self.areas[0]; let b = &self.c.b; let o = a.sec[i].sector as usize * 2048; let mut q = o + 2 * ((a.rows as usize + 2) & !1);
        let rows = (0..a.rows as usize).map(|r| { let w = b.s16(o + 2 + 2 * r); let at = q; q += (w * a.h * 4) as usize; (w, at) }).collect();
        let s = Rc::new(Section { start: b.s16(o), rows }); self.sections.borrow_mut().insert(i, s.clone()); s
    }
    pub fn section_at(&self, cx: i32) -> Rc<Section> { let mut r = 0; for (i, s) in self.areas[0].sec.iter().enumerate() { if s.start + s.from <= cx { r = i; } } self.section(r) }
    #[inline]
    pub fn cell(&self, s: &Section, row: i32, cx: i32, cy: i32) -> u32 { let h = self.areas[0].h; let Some(r) = usize::try_from(row).ok().and_then(|r| s.rows.get(r)) else { return 0 }; let i = cx - s.start; if i < 0 || i >= r.0 || cy < 0 || cy >= h { 0 } else { self.c.b.u32(r.1 + ((i * h + cy) * 4) as usize) } }
    pub fn animate(&self, tick: i32) {
        for m in &self.moving { let [n, every, x, y, w, h] = m.w; if every != 0 && tick % every == 0 { let s = m.q + ((tick / every % n) * w * h * 2) as usize; let b = &self.c.b; self.c.blit(x as usize * 2, y as usize, w as usize * 2, h as usize, |_, i, j| b[s + j * w as usize * 2 + i]); } }
    }
    pub fn slide(&self, n: usize, dx: i32, dy: i32) {
        let mut l = self.sliding.borrow_mut(); let Some(s) = l.get_mut(n) else { return }; let [x, y, w, h, sx, sy] = s.w.map(|v| v as usize); s.x = (s.x + dx).rem_euclid(w as i32); s.y = (s.y + dy).rem_euclid(h as i32); let (ox, oy) = (s.x as usize, s.y as usize);
        self.c.shift(x * 2, y, w * 2, h, |i, j| page(sx * 2 + (i + ox * 2) % (w * 2), sy + (j + oy) % h));
    }
}
