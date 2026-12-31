//! File formats: HERCULES.FS, palettes, sprite banks, sounds, and the tables inside the DLLs.
use crate::folder::{Folder, Sheet, Things};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub type Res<T> = Result<T, String>;
/// What was wrong with files of the folder `data` since the last look
pub type Said = Rc<RefCell<Vec<String>>>;

/// A part of a file, shared and never changed.
#[derive(Clone)]
pub struct Bytes { d: Rc<Vec<u8>>, at: usize, n: usize }
impl Bytes {
    pub fn new(v: Vec<u8>) -> Self { let n = v.len(); Bytes { d: Rc::new(v), at: 0, n } }
    pub fn sub(&self, a: usize, b: usize) -> Bytes { let b = b.min(self.n); let a = a.min(b); Bytes { d: self.d.clone(), at: self.at + a, n: b - a } }
    /// The same part of the same file
    pub fn same(&self, o: &Bytes) -> bool { Rc::ptr_eq(&self.d, &o.d) && self.at == o.at && self.n == o.n }
    /// o is a part of this
    pub fn holds(&self, o: &Bytes) -> bool { Rc::ptr_eq(&self.d, &o.d) && self.at <= o.at && o.at + o.n <= self.at + self.n }
    pub fn shared(&self) -> bool { Rc::strong_count(&self.d) > 1 }
    pub fn len(&self) -> usize { self.n }
    pub fn is_empty(&self) -> bool { self.n == 0 }
    pub fn all(&self) -> &[u8] { &self.d[self.at..self.at + self.n] }
    #[inline] pub fn u8(&self, o: usize) -> i32 { self.all()[o] as i32 }
    #[inline] pub fn s8(&self, o: usize) -> i32 { self.all()[o] as i8 as i32 }
    #[inline] pub fn u16(&self, o: usize) -> i32 { let b = self.all(); u16::from_le_bytes([b[o], b[o + 1]]) as i32 }
    #[inline] pub fn s16(&self, o: usize) -> i32 { self.u16(o) as i16 as i32 }
    #[inline] pub fn u32(&self, o: usize) -> u32 { let b = self.all(); u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
    #[inline] pub fn s32(&self, o: usize) -> i32 { self.u32(o) as i32 }
    /// Zero outside the data.
    #[inline] pub fn or0(&self, o: usize) -> u8 { self.all().get(o).copied().unwrap_or(0) }
}
impl std::ops::Index<usize> for Bytes { type Output = u8; fn index(&self, i: usize) -> &u8 { &self.all()[i] } }

/// Name of the folder of a side-view level.
pub fn level_dir(l: i32) -> &'static str { match l { 1 => "TRAINING", 3 => "FOREST", 5 => "THEBES", 6 => "HYDRA", 7 => "MEDUSA", 9 => "TITANS", 11 => "VORTEX", _ => "" } }

fn hash(p: &str) -> u32 {
    let mut h: i32 = 0;
    for (i, c) in p.bytes().enumerate() { h = h.wrapping_add((c as i32).wrapping_shl(8 * (i as u32 % 4))); }
    h.wrapping_add(p.len() as i32) as u32
}
pub(crate) fn normalize(p: &str) -> String {
    let mut s = String::new();
    for c in p.to_uppercase().chars() { let c = if c == '/' { '\\' } else { c }; if c == '\\' && s.ends_with('\\') { continue; } s.push(c); }
    let to = match s.get(..2) { Some("O:") => "M:\\GRAFIX\\MAPS\\", Some("P:") => "M:\\GRAFIX\\CHOP\\", Some("Q:") | Some("R:") => "M:\\LANGUAGE\\SONIX\\", _ => return s };
    format!("{to}{}", s.get(3..).unwrap_or(""))
}

/// HERCULES.FS, or the folder `data` in its place
pub struct Archive { map: HashMap<u32, Bytes>, pub files: Vec<Bytes>, folder: Option<Folder> }
impl Archive {
    pub fn new(b: Bytes) -> Res<Archive> {
        let (mut map, mut files) = (HashMap::new(), vec![]);
        if b.len() < 0x3000 { return Err("Not a HERCULES.FS file".into()); }
        for i in (0..0x3000).step_by(12) {
            let (h, o, n) = (b.u32(i), b.u32(i + 4) as usize, b.u32(i + 8) as usize);
            if h == 0 && o == 0 { break; }
            if o + n > b.len() { return Err("HERCULES.FS is damaged or incomplete".into()); }
            let f = b.sub(o, o + n); map.insert(h, f.clone()); files.push(f);
        }
        if map.is_empty() { return Err("Not a HERCULES.FS file".into()); }
        Ok(Archive { map, files, folder: None })
    }
    /// The folder the files come from
    pub fn source(&self) -> Option<&Folder> { self.folder.as_ref() }
    pub fn folder(f: Folder) -> Archive { Archive { map: HashMap::new(), files: vec![], folder: Some(f) } }
    /// A sound; numbers from 1000 on are speech
    pub fn sound(&self, n: i32) -> Res<Wave> { match &self.folder { Some(f) => f.sound(n), None => decode_sound(&self.get(&format!("Q:\\PC_{n}.ESF"))?) } }
    /// The pictures of a character
    pub fn bank(&self, p: &str) -> Res<Bank> { let mut b = match &self.folder { Some(f) => f.sheet(p).map(Bank::folder), None => self.get(p).and_then(Bank::new) }?; b.dir = crate::folder::name(p); Ok(b) }
    /// Where the things of a map stand, when a file says so
    pub fn things(&self, dir: &str) -> Res<Option<Things>> { self.folder.as_ref().map(|f| f.things(dir)).transpose() }
    pub fn trouble(&self) -> Option<String> { self.folder.as_ref().and_then(|f| f.said.borrow_mut().pop()) }
    pub fn has(&self, p: &str) -> bool { if let Some(f) = &self.folder { return f.has(p); } self.map.contains_key(&hash(&normalize(p))) }
    pub fn get(&self, p: &str) -> Res<Bytes> {
        let b = if let Some(f) = &self.folder { f.get(p).map(Bytes::new)? } else { self.map.get(&hash(&normalize(p))).cloned().ok_or_else(|| format!("Not in HERCULES.FS: {p}"))? }; if let Some(n) = crate::folder::name(p) { crate::hd::name(&b, n); } Ok(b)
    }
}

/// MAP_PSX.CIF: 256 RGB, 4 blend tables [mode][src][dst], 256 light rows, 31 fog rows
pub struct Palette { pub rgb: Bytes, pub blend: Bytes, pub light: Bytes, pub fog: Bytes }
impl Palette {
    pub fn new(b: &Bytes) -> Palette { Palette { rgb: b.sub(0, 768), blend: b.sub(768, 768 + 0x40000), light: b.sub(0x40300, 0x50300), fog: b.sub(0x50300, 0x52200) } }
    /// The entry closest to a colour.
    pub fn nearest(&self, c: [i32; 3]) -> u8 {
        let (mut best, mut d) = (0, 1_000_000_000);
        for i in 0..256 { let e: i32 = (0..3).map(|k| (self.rgb.u8(i * 3 + k) - c[k]).pow(2)).sum(); if e < d { d = e; best = i; } }
        best as u8
    }
}

/// id: no two pictures share it; cut: its place in the HD picture
pub struct Pic { pub w: i32, pub h: i32, pub px: Vec<u8>, pub id: u64, pub cut: std::cell::OnceCell<Box<crate::hd::Cut>> }
impl Pic { pub fn new(w: i32, h: i32, px: Vec<u8>) -> Pic { static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); Pic { w, h, px, id: N.fetch_add(1, std::sync::atomic::Ordering::Relaxed), cut: Default::default() } } }
#[derive(Clone)]
pub struct Tile { pub x: i32, pub y: i32, pub w: i32, pub h: i32, pub u: i32, pub v: i32, pub tex: Option<Rc<Pic>> }
pub struct Frame { pub tiles: Vec<Tile>, pub boxes: Vec<[i32; 6]>, pub ox: i32, pub oy: i32, pub edge: [i32; 4] }

/// ANIMPSX.BIN, or a folder with PNG files: numbered pictures made of tiles
pub struct Bank { b: Bytes, sheet: Option<Sheet>, dir: Option<String>, pub count: i32, cache: RefCell<HashMap<i32, Option<Rc<Frame>>>> }
impl Bank {
    pub fn new(b: Bytes) -> Res<Bank> { if b.len() < 8 || b.u16(0) != 0x3169 { return Err("Not an animation bank".into()); } Ok(Bank { count: b.u16(4), b, sheet: None, dir: None, cache: Default::default() }) }
    pub fn folder(s: Sheet) -> Bank { Bank { count: s.count(), b: Bytes::new(vec![]), sheet: Some(s), dir: None, cache: Default::default() } }
    pub fn frame(&self, n: i32) -> Option<Rc<Frame>> {
        if let Some(f) = self.cache.borrow().get(&n) { return f.clone(); }
        let f = self.read(n).map(Rc::new); if let (Some(f), Some(d)) = (&f, &self.dir) { crate::hd::tell(&f.tiles, d, n); } self.cache.borrow_mut().insert(n, f.clone()); f
    }
    fn read(&self, n: i32) -> Option<Frame> {
        if let Some(s) = &self.sheet { return s.frame(n); } let e = if n >= 1 && n <= self.count { self.b.s32((4 + 4 * n) as usize) } else { 0 };
        if e == 0 { return None; }
        let b = &self.b; let mut o = (4 + (e >> 8)) as usize; let (tiles, nb) = (b.u8(o) as usize, b.u8(o + 1) as usize);
        let boxes = (0..nb).map(|i| std::array::from_fn(|k| b.s8(o + 2 + i * 6 + k))).collect();
        o += 2 + nb * 6; let (ox, oy) = (b.s8(o + 4), b.s8(o + 5)); let edge = std::array::from_fn(|k| b.s8(o + k));
        let mut d = o + 6 + tiles * 4; let mut last: Option<Rc<Pic>> = None; let mut out = vec![];
        for i in 0..tiles {
            let q = o + 6 + i * 4; let (fl, wh) = (b.u8(q), b.u8(q + 1)); let (w, h) = ((wh & 15) * 8, (wh >> 1) & 0x78); let (mut u, mut v) = (0, 0);
            if fl & 0x80 != 0 { u = (fl & 15) * 8; v = (fl >> 1) & 0x38; } else { // run-length data: 2 ends the tile; 1 or 3..127 repeats the next byte; anything else is a dot
                let (tw, th) = ((fl & 3) * 8 + 8, (fl & 12) * 2 + 8); let mut px = vec![0u8; (tw * th) as usize]; let mut k = 0;
                loop {
                    let Some(&c) = b.all().get(d) else { break }; d += 1; if c == 2 { break; }
                    if c == 0 || c > 127 { if k < px.len() { px[k] = c; } k += 1; } else { let v = b.or0(d); d += 1; let end = (k + c as usize).min(px.len()); if k < end { px[k..end].fill(v); } k += c as usize; }
                }
                last = Some(Rc::new(Pic::new(tw, th, px)));
            }
            out.push(Tile { x: b.s8(q + 2) * 2 + ox, y: b.s8(q + 3) * 2 + oy, w, h, u, v, tex: last.clone() });
        }
        Some(Frame { tiles: out, boxes, ox, oy, edge })
    }
}

pub struct Wave { pub rate: i32, pub looped: bool, pub pcm: Vec<i16> }
/// ESF sound: rate at 8, loop at 12, "play with 8 bits" at 13, then IMA steps
pub fn decode_sound(b: &Bytes) -> Res<Wave> {
    if b.len() < 16 || b.u32(0) != 0x03465345 { return Err("Not an ESF sound".into()); }
    const IDX: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];
    const STEP: [i32; 89] = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767];
    let (mut p, mut i) = (0i32, 0i32); let mut pcm = Vec::with_capacity((b.len() - 16) * 2);
    for &x in &b.all()[16..] { for c in [(x >> 4) as i32, (x & 15) as i32] {
        let s = STEP[i as usize]; let mut d = s >> 3; if c & 4 != 0 { d += s; } if c & 2 != 0 { d += s >> 1; } if c & 1 != 0 { d += s >> 2; }
        p = (if c & 8 != 0 { p - d } else { p + d }).clamp(-32768, 32767); i = (i + IDX[(c & 7) as usize]).clamp(0, 88); pcm.push(p as i16);
    } }
    if b[13] != 0 { for v in &mut pcm { *v = (!(*v as i32 >> 8) << 8) as i16; } } // Wave_Load 0040f3d0 cuts all effects, but not speech, to 8 bits and turns them over
    Ok(Wave { rate: b.u16(8), looped: b[12] != 0, pcm })
}

/// The data tables inside one of the game's DLLs, read by their address in memory; 0 outside of it
pub struct Tables { b: Vec<u8>, base: i64, sec: Vec<(i64, i64, i64)> }
pub const ENG1: (u32, i32) = (0x10068af0 + 7 * 0x48, 11);
/// The running levels
pub const ENG3: (u32, i32) = (0x1003b900 + 0x90, 10);
impl Tables {
    /// check: an address and its known value; they tell whether this is the version that was analysed
    pub fn new(b: Bytes, check: (u32, i32)) -> Res<Tables> {
        if b.all().starts_with(b"HTAB") && b.len() > 12 { // written by `pack`
            let n = b.u32(4) as usize; if n > 16 || b.len() < 12 + n * 12 { return Err("Not a file with tables".into()); } let t = Tables { base: b.u32(8) as i64, sec: (0..n).map(|i| { let q = 12 + i * 12; (b.u32(q) as i64, b.u32(q + 4) as i64, b.u32(q + 8) as i64) }).collect(), b: b.all().to_vec() }; return if t.u16(check.0) == check.1 { Ok(t) } else { Err("These tables are damaged".into()) };
        }
        if b.len() < 0x400 || b.u16(0) != 0x5a4d { return Err("Not a DLL file".into()); }
        let pe = b.u32(60) as usize; if pe + 0x100 > b.len() || b.u32(pe) != 0x4550 { return Err("Not a DLL file".into()); }
        let (n, s) = (b.u16(pe + 6) as usize, pe + 24 + b.u16(pe + 20) as usize); if s + n * 40 > b.len() { return Err("Not a DLL file".into()); }
        let sec = (0..n).map(|i| { let q = s + i * 40; (b.u32(q + 12) as i64, b.u32(q + 16) as i64, b.u32(q + 20) as i64) }).collect();
        let t = Tables { base: b.u32(pe + 52) as i64, sec, b: b.all().to_vec() };
        if t.u16(check.0) != check.1 { return Err("This DLL is a different version from the one analysed".into()); }
        Ok(t)
    }
    /// The parts of the DLL that hold data, without its program
    pub fn pack(&self) -> Vec<u8> {
        let w = |o: usize| u32::from_le_bytes(self.b[o..o + 4].try_into().unwrap()) as usize; if self.b.starts_with(b"HTAB") { return self.b.clone(); } let pe = w(60); let s = pe + 24 + (w(pe + 20) & 0xffff); let keep: Vec<_> = self.sec.iter().enumerate().filter(|(i, _)| w(s + i * 40 + 36) & 0x20 == 0).map(|(_, s)| s).collect(); // 0x20: holds code
        let mut out = b"HTAB".to_vec(); let mut at = 12 + keep.len() * 12; for v in [keep.len(), self.base as usize] { out.extend((v as u32).to_le_bytes()); } for s in &keep { for v in [s.0 as usize, s.1 as usize, at] { out.extend((v as u32).to_le_bytes()); } at += s.1 as usize; } for s in &keep { let mut d = self.b[(s.2 as usize).min(self.b.len())..((s.2 + s.1) as usize).min(self.b.len())].to_vec(); d.resize(s.1 as usize, 0); out.extend(d); } out
    }
    pub fn inside(&self, a: u32) -> bool { self.part(a, 2).is_some() }
    pub(crate) fn set16(&mut self, a: u32, v: i32) { let r = a as i64 - self.base; if let Some(s) = self.sec.iter().find(|s| r >= s.0 && r + 1 < s.0 + s.1) { let o = (r - s.0 + s.2) as usize; if let Some(d) = self.b.get_mut(o..o + 2) { d.copy_from_slice(&(v as u16).to_le_bytes()); } } }
    fn part(&self, a: u32, n: usize) -> Option<&[u8]> { let r = a as i64 - self.base; let (va, _, p) = *self.sec.iter().find(|s| r >= s.0 && r < s.0 + s.1)?; let o = (r - va + p) as usize; self.b.get(o..o + n) }
    pub fn u32(&self, a: u32) -> u32 { self.part(a, 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])) }
    pub fn s32(&self, a: u32) -> i32 { self.u32(a) as i32 }
    pub fn u16(&self, a: u32) -> i32 { self.part(a, 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as i32) }
    pub fn s16(&self, a: u32) -> i32 { self.u16(a) as i16 as i32 }
    pub fn byte(&self, a: u32) -> i32 { self.part(a, 1).map_or(0, |b| b[0] as i32) }
    pub fn str(&self, a: u32) -> String { (0..80).map(|k| self.byte(a + k) as u8).take_while(|&c| c != 0).map(|c| c as char).collect() }
    pub fn bank_path(&self, i: i32) -> String { self.str(self.u32(0x1005cee0u32.wrapping_add((i * 20) as u32))) }
    pub fn start(&self, l: i32) -> (i32, i32, i32) { let a = self.u32(0x1005a690 + l as u32 * 0x18 + 12); (self.u16(a), self.u16(a + 2), self.byte(a + 4) * 128) }
    /// Address of the record of a level; its fields are read with `u32(record + k)`
    pub fn level(&self, l: i32) -> Res<u32> { let mut a = 0x10068af0; while self.u16(a) != 999 && a < 0x10069000 { if self.u16(a) == l { return Ok(a); } a += 0x48; } Err(format!("No tables for level {l}")) }
}
