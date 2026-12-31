//! The folder `data`: all pictures, sounds, tables and maps of the game as ordinary files. `unpack` writes it, `Archive` and `Tables` read it. Files come back as the bytes the original had, so the rest of the program does not see a difference.
use crate::data::*;
use crate::menu::{Files, TITLE};
use crate::plan::{Plan, TEXT};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// What a file of the original has become; the text is its place in the folder, without the ending
#[derive(Debug, PartialEq)]
enum Place { Sprites(String), Map(String), Colours(String), Picture(String), Panel(String), Tones(String), Music(String), Sound(i32), Raw(String) }
use Place::*;
fn place(p: &str) -> Option<Place> {
    let p = normalize(p); let l: Vec<&str> = p.split('\\').skip(1).collect(); let (name, dir) = l.split_last()?; let (stem, ext) = name.split_once('.')?; let tail = |n: usize| dir[n..].join("/");
    Some(match (dir, ext) {
        (["GRAFIX", "CHOP", "SRC1", ..], "BIN") if stem == "ANIMPSX" => Sprites(format!("sprites/side/{}", tail(3))), (["GRAFIX", "CHOP", "SRC3", ..], "BIN") if stem == "ANIMPSX" => Sprites(format!("sprites/run/{}", tail(3))), (["LANGUAGE", "GRAFIX", "CHOP", "TITLE", ..], "BIN") if stem == "ANIMPSX" => Sprites(format!("sprites/title/{}", tail(4))),
        (["GRAFIX", "MAPS", ..], "BIN") => Map(format!("maps/{}", tail(2))), (["GRAFIX", "MAPS", ..], "CIF") => Colours(format!("maps/{}/colours.cif", tail(2))),
        (["GRAFIX", "MOVIE", "SCREENS", ..], "TGA") => Picture(["pictures"].iter().chain(&dir[3..]).chain([&stem]).copied().collect::<Vec<_>>().join("/")), (["LANGUAGE", "GRAFIX", "MOVIE", "SCREENS"], "TGA") => Picture(format!("pictures/credits/{stem}")),
        (["LANGUAGE", "SONIX"], "ESF") => Sound(stem.strip_prefix("PC_")?.parse().ok()?), (["LANGUAGE", "SONIX", d], "SFX") => Tones(format!("sounds/banks/{d}.txt")), (["LANGUAGE", "SONIX", d], "MUS") => Music(format!("sounds/banks/{d}-music.txt")),
        (["LANGUAGE", "SRCLANG"], "DAT") if stem.starts_with("STPANEL") => Panel(format!("panel/{stem}")), (["DEMO"], _) => Raw(format!("demo/{name}")), _ => return None,
    })
}
/// Place of a picture or a map in the folder, without the ending
pub fn name(p: &str) -> Option<String> { match place(p)? { Sprites(d) | Map(d) | Picture(d) | Panel(d) => Some(d), _ => None } }
/// The palette whose colours a picture is painted with, and the numbers in it that mean the same in every level where it is seen
fn paint(of: &str) -> (&'static str, fn(u8) -> bool) {
    match of.split_once('/') { Some(("sprites", r)) if r.starts_with("side") => ("FOREST", |c| c >= 144), Some(("sprites", r)) if r.starts_with("run") => ("GAUNTLET", |c| c >= 144),
        Some(("sprites", r)) => (match r.trim_start_matches("title/") { "PSWD" => "TITLE/PSWD", "CHEATS" => "TITLE/CHEAT", "TALLYUP" => "TITLE/TALLY", s if s.starts_with("SEQ") => "TITLE/LOADLEV", _ => "TITLE/MAINMENU" }, |c| c >= 128),
        _ => (if of.ends_with('2') { "GAUNTLET" } else { "FOREST" }, |c| c >= 144 || (1..=32).contains(&c)) }
}

// ---- pictures ----
pub struct Img { pub w: usize, pub h: usize, pub px: Vec<u8> }
fn write_png(file: &Path, m: &Img, rgb: &[u8], clear: bool) -> Res<()> {
    let bad = |e: String| format!("{}: {e}", file.display()); let out = std::fs::File::create(file).map_err(|e| bad(e.to_string()))?; let mut e = png::Encoder::new(std::io::BufWriter::new(out), m.w as u32, m.h as u32);
    e.set_color(png::ColorType::Indexed); e.set_depth(png::BitDepth::Eight); e.set_palette(rgb.to_vec()); if clear { e.set_trns(vec![0]); } e.write_header().and_then(|mut w| w.write_image_data(&m.px)).map_err(|e| bad(e.to_string()))
}
/// The dots of any PNG as RGBA, and as numbers with their palette when it has one
pub fn load_png(file: &Path) -> Res<(Img, Option<(Vec<u8>, Vec<u8>)>)> {
    let bad = |e: String| format!("{}: {e}", file.display()); let open = |t| { let f = std::fs::File::open(file).map_err(|e| bad(e.to_string()))?; let mut d = png::Decoder::new(std::io::BufReader::new(f)); d.set_transformations(t); let mut r = d.read_info().map_err(|e| bad(e.to_string()))?; let mut b = vec![0; r.output_buffer_size().ok_or_else(|| bad("too large".into()))?]; let i = r.next_frame(&mut b).map_err(|e| bad(e.to_string()))?; b.truncate(i.buffer_size()); let p = r.info().palette.as_ref().map(|p| p.to_vec()); Ok::<_, String>((i, b, p)) };
    let (i, b, pal) = open(png::Transformations::IDENTITY)?; if i.color_type == png::ColorType::Rgba && i.bit_depth == png::BitDepth::Eight { return Ok((Img { w: i.width as usize, h: i.height as usize, px: b }, None)); } let numbers = if i.color_type == png::ColorType::Indexed && i.bit_depth == png::BitDepth::Eight { pal.map(|p| (b, p)) } else { None };
    let (i, b, _) = open(png::Transformations::EXPAND | png::Transformations::STRIP_16)?; let px = match i.color_type { png::ColorType::Rgba => b, png::ColorType::Rgb => b.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(), png::ColorType::Grayscale => b.iter().flat_map(|&c| [c, c, c, 255]).collect(), png::ColorType::GrayscaleAlpha => b.chunks_exact(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(), _ => return Err(bad("unknown kind of picture".into())) };
    Ok((Img { w: i.width as usize, h: i.height as usize, px }, numbers))
}
/// A picture in the colours of a palette. One that still has this palette is taken as it is; in others every dot gets the nearest colour, and clear dots become 0
fn read_png(file: &Path, rgb: &[u8], may: impl Fn(u8) -> bool) -> Res<Img> {
    let (m, numbers) = load_png(file)?; if let Some((px, pal)) = numbers { if rgb.starts_with(&pal) { return Ok(Img { px, ..m }); } } let mut known = HashMap::new();
    let px = m.px.chunks_exact(4).map(|c| if c[3] < 128 { 0 } else { *known.entry([c[0], c[1], c[2]]).or_insert_with(|| (1..=255u8).filter(|&i| may(i)).min_by_key(|&i| (0..3).map(|k| (rgb[i as usize * 3 + k] as i32 - c[k] as i32).pow(2)).sum::<i32>()).unwrap_or(0)) }).collect(); Ok(Img { px, ..m })
}
/// A full-screen picture brings its own colours, 1 to 127; more of them are melted together (median cut)
fn melt(m: &Img) -> (Vec<u8>, Vec<u8>) {
    let mut seen: BTreeMap<[u8; 3], usize> = BTreeMap::new(); for c in m.px.chunks_exact(4) { *seen.entry([c[0], c[1], c[2]]).or_default() += 1; } let mut boxes: Vec<Vec<([u8; 3], usize)>> = vec![seen.into_iter().collect()];
    let widest = |b: &Vec<([u8; 3], usize)>| (0..3).map(|k| { let (lo, hi) = b.iter().fold((255, 0), |(l, h), c| (c.0[k].min(l), c.0[k].max(h))); (hi as i32 - lo as i32, k) }).max().unwrap_or((0, 0));
    while boxes.len() < 127 { let Some(i) = (0..boxes.len()).filter(|&i| boxes[i].len() > 1).max_by_key(|&i| widest(&boxes[i]).0) else { break }; let k = widest(&boxes[i]).1; let mut b = boxes.swap_remove(i); b.sort_by_key(|c| c.0[k]); let half = b.iter().map(|c| c.1).sum::<usize>() / 2; let mut n = 0; let cut = b.iter().position(|c| { n += c.1; n > half }).unwrap_or(0).clamp(1, b.len() - 1); let rest = b.split_off(cut); boxes.push(b); boxes.push(rest); }
    let mut rgb = vec![0; 768]; let mut to = HashMap::new(); for (i, b) in boxes.iter().enumerate() { let n: usize = b.iter().map(|c| c.1).sum::<usize>().max(1); for k in 0..3 { rgb[(i + 1) * 3 + k] = (b.iter().map(|c| c.0[k] as usize * c.1).sum::<usize>() / n) as u8; } for c in b { to.insert(c.0, i as u8 + 1); } }
    (m.px.chunks_exact(4).map(|c| to[&[c[0], c[1], c[2]]]).collect(), rgb)
}
const HEAD: usize = 0x312; // 18 bytes and 256 colours, blue first

// ---- sprites ----
/// One line of frames.txt and of tiles.txt. at: place of the upper left corner of the PNG; tiles: x, y, w, h, u, v and the size of a new piece of texture, 0 0 = the one before
struct Row { at: [i32; 2], ox: i32, oy: i32, edge: [i32; 4], boxes: Vec<[i32; 6]>, tiles: Vec<[i32; 8]> }
/// A folder with a PNG for every picture of a character
pub struct Sheet { dirs: Vec<PathBuf>, rgb: Vec<u8>, may: fn(u8) -> bool, rows: HashMap<i32, Row>, said: Said }
fn ints(s: &str, sep: char) -> Option<Vec<i32>> { s.split(sep).filter(|w| !w.is_empty()).map(|w| w.trim().parse().ok()).collect() }
impl Sheet {
    fn open(dirs: Vec<PathBuf>, rgb: Vec<u8>, may: fn(u8) -> bool, said: Said) -> Res<Sheet> {
        let file = pick(&dirs, "frames.txt"); let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?; let mut rows = HashMap::new();
        for (n, line) in text.lines().enumerate() { let line = line.trim(); if line.is_empty() || line.starts_with('#') { continue; } let (k, r) = Self::row(line).ok_or_else(|| format!("{}, line {}: cannot be read", file.display(), n + 1))?; rows.insert(k, r); }
        for line in std::fs::read_to_string(pick(&dirs, "tiles.txt")).unwrap_or_default().lines() { let mut w = line.split_whitespace(); if let Some(r) = w.next().and_then(|n| n.parse().ok()).and_then(|n: i32| rows.get_mut(&n)) { r.tiles = w.filter_map(|t| ints(t, ',')?.try_into().ok()).collect(); } }
        Ok(Sheet { dirs, rgb, may, rows, said })
    }
    fn row(line: &str) -> Option<(i32, Row)> {
        let mut r = Row { at: [0; 2], ox: 0, oy: 0, edge: [0; 4], boxes: vec![], tiles: vec![] }; let mut p = line.split('|'); let n = p.next()?.trim().parse().ok()?;
        for p in p { let (k, v) = p.trim().split_once(' ')?; let v = ints(v, ' ')?; match k { "at" => r.at = v.try_into().ok()?, "middle" => { let [x, y]: [i32; 2] = v.try_into().ok()?; r.ox = x; r.oy = y; } "edge" => r.edge = v.try_into().ok()?, "box" => r.boxes.push(v.try_into().ok()?), _ => return None } } Some((n, r))
    }
    pub fn count(&self) -> i32 { self.rows.keys().copied().max().unwrap_or(0) }
    pub fn frame(&self, n: i32) -> Option<Frame> {
        let r = self.rows.get(&n)?; let file = pick(&self.dirs, &format!("{n:04}.png")); let mut tiles = vec![];
        if file.exists() || !r.tiles.is_empty() { let m = read_png(&file, &self.rgb, self.may).map_err(|e| self.said.borrow_mut().push(e)).ok()?; tiles = Self::cut(&m, r); }
        Some(Frame { tiles, boxes: r.boxes.clone(), ox: r.ox, oy: r.oy, edge: r.edge })
    }
    /// The PNG in the pieces the original had, so that it is drawn dot for dot the same; one piece when they no longer cover it
    fn cut(m: &Img, r: &Row) -> Vec<Tile> {
        let (w, h) = (m.w as i32, m.h as i32); let mut out: Vec<Tile> = vec![]; let mut l: Vec<Pic> = vec![]; let mut which = vec![];
        for t in &r.tiles { let [x, y, tw, th, u, v, pw, ph] = *t; if pw > 0 && ph > 0 { l.push(Pic::new(pw, ph, vec![0; (pw * ph) as usize])); } let Some(p) = l.last_mut() else { continue }; if u < 0 || v < 0 || u + tw > p.w || v + th > p.h { return Self::whole(m, r); } for j in 0..th { for i in 0..tw { let (a, b) = (x - r.at[0] + i, y - r.at[1] + j); if a >= 0 && b >= 0 && a < w && b < h { p.px[((v + j) * p.w + u + i) as usize] = m.px[(b * w + a) as usize]; } } } which.push((l.len() - 1, *t)); }
        let l: Vec<Rc<Pic>> = l.into_iter().map(Rc::new).collect(); let mut back = vec![0; m.px.len()];
        for (k, [x, y, tw, th, u, v, ..]) in which { let p = &l[k]; for j in 0..th { for i in 0..tw { let c = p.px[((v + j) * p.w + u + i) as usize]; let (a, b) = (x - r.at[0] + i, y - r.at[1] + j); if c != 0 && a >= 0 && b >= 0 && a < w && b < h { back[(b * w + a) as usize] = c; } } } out.push(Tile { x, y, w: tw, h: th, u, v, tex: Some(p.clone()) }); }
        if back == m.px { out } else { Self::whole(m, r) }
    }
    fn whole(m: &Img, r: &Row) -> Vec<Tile> { let (w, h) = (m.w as i32, m.h as i32); vec![Tile { x: r.at[0], y: r.at[1], w, h, u: 0, v: 0, tex: Some(Rc::new(Pic::new(w, h, m.px.clone()))) }] }
}
fn unpack_sprites(bank: &Bank, dir: &Path, rgb: &[u8]) -> Res<()> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?; let mut rows = String::from("# One line for each picture: number | at: left and top edge of the PNG, seen from the feet (x to the right, y down)\n# | middle: the point it is turned and scaled around | edge: left, right, top, bottom for shadows and the like\n# | box: x y z x y z, two corners of a place that hits or can be hit. Pictures without a PNG are empty\n"); let mut tiles = String::new();
    for n in 1..=bank.count { let Some(f) = bank.frame(n) else { continue }; let shown = || f.tiles.iter().filter(|t| t.tex.is_some()); let (x0, y0) = (shown().map(|t| t.x).min().unwrap_or(0), shown().map(|t| t.y).min().unwrap_or(0)); let (w, h) = (shown().map(|t| t.x + t.w).max().unwrap_or(0) - x0, shown().map(|t| t.y + t.h).max().unwrap_or(0) - y0);
        write!(rows, "{n} | at {x0} {y0} | middle {} {} | edge {} {} {} {}", f.ox, f.oy, f.edge[0], f.edge[1], f.edge[2], f.edge[3]).unwrap(); for b in &f.boxes { write!(rows, " | box {}", b.map(|v| v.to_string()).join(" ")).unwrap(); } rows.push('\n'); if w <= 0 || h <= 0 { continue; }
        let mut px = vec![0; (w * h) as usize]; write!(tiles, "{n}").unwrap(); let mut last: Option<&Rc<Pic>> = None;
        for t in shown() { let p = t.tex.as_ref().unwrap(); let new = !last.is_some_and(|l| Rc::ptr_eq(l, p)); last = Some(p); write!(tiles, " {},{},{},{},{},{},{},{}", t.x, t.y, t.w, t.h, t.u, t.v, if new { p.w } else { 0 }, if new { p.h } else { 0 }).unwrap(); for j in 0..t.h { for i in 0..t.w { let c = p.px.get(((t.v + j) * p.w + t.u + i) as usize).copied().unwrap_or(0); if c != 0 { px[((t.y - y0 + j) * w + t.x - x0 + i) as usize] = c; } } } }
        tiles.push('\n'); write_png(&dir.join(format!("{n:04}.png")), &Img { w: w as usize, h: h as usize, px }, rgb, true)?;
    }
    put(&dir.join("frames.txt"), rows)?; put(&dir.join("tiles.txt"), tiles)
}

// ---- sounds ----
fn write_wav(file: &Path, w: &Wave) -> Res<()> { let n = w.pcm.len() as u32 * 2; let mut b = b"RIFF".to_vec(); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0"); b.extend((w.rate as u32).to_le_bytes()); b.extend((w.rate as u32 * 2).to_le_bytes()); b.extend(b"\x02\0\x10\0data"); b.extend(n.to_le_bytes()); b.extend(w.pcm.iter().flat_map(|v| v.to_le_bytes())); put(file, b) }
/// PCM with 8 or 16 bits; several channels become one
fn read_wav(file: &Path) -> Res<Wave> {
    let bad = |e: &str| format!("{}: {e}", file.display()); let b = std::fs::read(file).map_err(|e| bad(&e.to_string()))?; if b.len() < 12 || &b[..4] != b"RIFF" || &b[8..12] != b"WAVE" { return Err(bad("not a WAV file")); } let looped = file.file_stem().is_some_and(|s| s.to_string_lossy().to_lowercase().ends_with("loop")); let (mut o, mut kind) = (12, None);
    while o + 8 <= b.len() { let n = u32::from_le_bytes(b[o + 4..o + 8].try_into().unwrap()) as usize; let d = &b[o + 8..(o + 8).saturating_add(n).min(b.len())]; let w = |i: usize| u16::from_le_bytes([d[i], d[i + 1]]) as usize;
        if &b[o..o + 4] == b"fmt " && d.len() >= 16 { kind = Some((w(0), w(2), u32::from_le_bytes(d[4..8].try_into().unwrap()), w(14))); }
        if &b[o..o + 4] == b"data" { let Some((1 | 0xfffe, ch @ 1..=8, rate @ 1..=400_000, bits @ (8 | 16))) = kind else { return Err(bad("only PCM with 8 or 16 bits can be played")) }; let s: Vec<i32> = if bits == 8 { d.iter().map(|&v| (v as i32 - 128) << 8).collect() } else { d.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as i32).collect() }; return Ok(Wave { rate: rate as i32, looped, pcm: s.chunks_exact(ch).map(|c| (c.iter().sum::<i32>() / ch as i32) as i16).collect() }); }
        o = o.saturating_add(8 + n + (n & 1)); } Err(bad("holds no sound"))
}
const SOUND_HELP: &str = "# Sounds this part of the game knows: number of the file in the folder sounds, and volume from 0 to 127\n";
const MUSIC_HELP: &str = "# Five pieces of the CD track (TRACK2.WAV): number of the track (0 = silence), first and last second\n";
/// The lines of a text without remarks, as numbers
fn table(file: &Path) -> Res<Vec<Vec<i32>>> { let t = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?; t.lines().enumerate().filter_map(|(n, l)| { let l = l.split('#').next().unwrap_or("").trim(); if l.is_empty() { return None; } Some(ints(l, ' ').ok_or_else(|| format!("{}, line {}: only numbers are allowed", file.display(), n + 1))) }).collect() }

// ---- maps ----
/// Places of the two sheets with the pictures of a map
fn sheets(b: &[u8]) -> Option<[(usize, usize, usize); 2]> { let k = match b.get(..4)? { b"i2.5" => [0x14, 0x18], b"i1.a" => [0x18, 0x1c], _ => return None }; let rel = |o: usize| (o as u32).wrapping_add(u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) & !3) as usize; Some([(rel(k[0]), 1536, 512), (rel(k[1]), 512, 256)]) }
const SHEETS: [&str; 2] = ["textures.png", "textures2.png"];
/// Things of a map by way (side-view levels have one): x, y, z, kind
pub type Things = Vec<Vec<[i32; 4]>>;

fn put(file: &Path, b: impl AsRef<[u8]>) -> Res<()> { if let Some(d) = file.parent() { std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?; } std::fs::write(file, b).map_err(|e| format!("{}: {e}", file.display())) }

/// The first of these folders that has the file; the last one when none has it
fn pick(l: &[PathBuf], p: &str) -> PathBuf { l.iter().map(|r| r.join(p)).find(|f| f.exists()).unwrap_or_else(|| l.last().map(|r| r.join(p)).unwrap_or_default()) }
/// The folder as the place where the files come from. roots: the mod, when one is on, and `data`; draft: things of a level as the editor has them, not saved yet
pub struct Folder { roots: RefCell<Vec<PathBuf>>, sounds: HashMap<i32, PathBuf>, pub said: Said, draft: RefCell<HashMap<String, Things>> }
impl Folder {
    pub fn new(root: &Path, extra: Option<&Path>) -> Folder { let sounds = [Some(root), extra].into_iter().flatten().flat_map(|r| std::fs::read_dir(r.join("sounds")).into_iter().flatten().flatten()).filter_map(|e| { let p = e.path(); if !p.extension()?.eq_ignore_ascii_case("wav") { return None; } let s = p.file_stem()?.to_str()?; Some((s[..s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len())].parse().ok()?, p)) }).collect(); Folder { roots: RefCell::new(extra.into_iter().chain([root]).map(Path::to_path_buf).collect()), sounds, said: Default::default(), draft: Default::default() } }
    fn at(&self, p: &str) -> PathBuf { pick(&self.roots.borrow(), p) }
    /// The mod that is on
    pub fn extra(&self) -> Option<PathBuf> { let r = self.roots.borrow(); if r.len() > 1 { r.first().cloned() } else { None } }
    fn read(&self, p: &str) -> Res<Vec<u8>> { let f = self.at(p); std::fs::read(&f).map_err(|e| format!("{}: {e}", f.display())) }
    fn colours(&self, map: &str) -> Res<Vec<u8>> { let mut b = self.read(&format!("maps/{map}/colours.cif"))?; b.resize(b.len().max(768), 0); b.truncate(768); Ok(b) }
    pub fn has(&self, p: &str) -> bool { match place(p) { Some(Sprites(d)) => self.at(&(d + "/frames.txt")).exists(), Some(Map(d)) => self.at(&(d + "/map.bin")).exists(), Some(Picture(d) | Panel(d)) => self.at(&(d + ".png")).exists(), Some(Colours(f) | Tones(f) | Music(f) | Raw(f)) => self.at(&f).exists(), Some(Sound(n)) => self.sounds.contains_key(&n), None => false } }
    pub fn sound(&self, n: i32) -> Res<Wave> { let r = self.sounds.get(&n).ok_or_else(|| format!("There is no sound {n}")).and_then(|f| read_wav(f)); if let (Err(e), true) = (&r, self.sounds.contains_key(&n)) { self.said.borrow_mut().push(e.clone()); } r }
    pub fn sheet(&self, p: &str) -> Res<Sheet> { let Some(Sprites(d)) = place(p) else { return Err(format!("Not in the folder data: {p}")) }; let (map, may) = paint(&d); let r = self.colours(map).and_then(|c| Sheet::open(self.roots.borrow().iter().map(|r| r.join(&d)).collect(), c, may, self.said.clone())); if let (Err(e), true) = (&r, self.has(p)) { self.said.borrow_mut().push(e.clone()); } r }
    pub fn things(&self, dir: &str) -> Res<Things> { let Some(Map(d)) = place(&format!("{dir}MAP_PSX.BIN")) else { return Err(dir.into()) }; if let Some(l) = self.draft.borrow().get(&d) { return Ok(l.clone()); } self.saved(dir) }
    fn load(f: &Path) -> Res<Things> { let mut l: Things = vec![]; for r in table(f)? { match r[..] { [_] => l.push(vec![]), [x, y, z, k] if !l.is_empty() => l.last_mut().unwrap().push([x, y, z, k]), _ => return Err(format!("{}: a line needs x, y, z and kind", f.display())) } } Ok(l) }
    /// The things of a map as they are in the file
    pub fn saved(&self, dir: &str) -> Res<Things> { let Some(Map(d)) = place(&format!("{dir}MAP_PSX.BIN")) else { return Err(dir.into()) }; Self::load(&self.at(&(d + "/things.txt"))) }
    /// Things of a map that count from now on instead of those in the file; None: those in the file
    pub fn sketch(&self, dir: &str, l: Option<Things>) { let Some(Map(d)) = place(&format!("{dir}MAP_PSX.BIN")) else { return }; match l { Some(l) => self.draft.borrow_mut().insert(d, l), None => self.draft.borrow_mut().remove(&d) }; }
    /// Writes the things of a map into the mod that is on, or into a new one beside `data`; `data` itself stays as it is. The file that was there is kept as things.bak. Returns the mod
    pub fn keep(&self, dir: &str, text: &str) -> Res<PathBuf> {
        let Some(Map(d)) = place(&format!("{dir}MAP_PSX.BIN")) else { return Err(dir.into()) }; let old = self.extra(); let to = match &old { Some(m) => m.clone(), None => { let all = self.roots.borrow()[0].with_file_name("mods"); (1..).map(|n| all.join(if n == 1 { "my-mod".into() } else { format!("my-mod-{n}") })).find(|p| !p.exists()).unwrap() } };
        let f = to.join(d).join("things.txt"); let new = f.with_extension("new"); let bad = |e: std::io::Error| format!("{}: {e}", f.display()); put(&new, text)?; if f.exists() { std::fs::rename(&f, f.with_extension("bak")).map_err(bad)?; } std::fs::rename(&new, &f).map_err(bad)?; if old.is_none() { self.roots.borrow_mut().insert(0, to.clone()); } Ok(to)
    }
    /// A file as the original had it
    pub fn get(&self, p: &str) -> Res<Vec<u8>> {
        match place(p) {
            Some(Colours(f) | Raw(f)) => self.read(&f),
            Some(Panel(d)) => { let (map, may) = paint(&d); let f = self.at(&(d + ".png")); let m = read_png(&f, &self.colours(map)?, may)?; if (m.w, m.h) != (256, 512) { return Err(format!("{} must have 256 x 512 dots", f.display())); } Ok(m.px) }
            Some(Picture(d)) => { let f = self.at(&(d + ".png")); let (m, n) = load_png(&f)?; if m.w != 320 { return Err(format!("{} must be 320 dots wide", f.display())); } let (px, mut rgb) = match n { Some((px, pal)) if pal.len() == 768 || px.iter().all(|&c| c < 128) => (px, pal), _ => melt(&m) }; rgb.resize(768, 0); let mut b = vec![0, 1, 1, 0, 0, 0, 1, 24, 0, 0, 0, 0, 64, 1, m.h as u8, (m.h >> 8) as u8, 8, 0]; b.extend(rgb.chunks_exact(3).flat_map(|c| [c[2], c[1], c[0]])); b.extend(px); Ok(b) }
            Some(Tones(f)) => { let mut b = vec![0; 452]; for (i, r) in table(&self.at(&f))?.iter().enumerate() { let [n, v] = r[..] else { return Err(format!("{f}: a line needs number and volume")) }; if i > 127 { return Err(format!("{f}: only 128 sounds are possible")); } b[0x44 + i * 2..0x46 + i * 2].copy_from_slice(&(n as u16).to_le_bytes()); b[0x144 + i] = v.clamp(0, 127) as u8; } Ok(b) }
            Some(Music(f)) => { let mut b = vec![0; 68]; for (i, r) in table(&self.at(&f))?.iter().take(5).enumerate() { let [t, from, to] = r[..] else { return Err(format!("{f}: a line needs track, first and last second")) }; let o = 28 + i * 8; b[8 + i * 4] = o as u8; b[o..o + 8].copy_from_slice(&[0, (from % 60) as u8, (from / 60) as u8, t as u8, 0, (to % 60) as u8, (to / 60) as u8, t as u8]); } Ok(b) }
            Some(Map(d)) => { let mut b = self.read(&format!("{d}/map.bin"))?; if let Some(s) = sheets(&b) { let rgb = self.colours(d.trim_start_matches("maps/"))?; for ((o, w, h), n) in s.into_iter().zip(SHEETS) { let f = self.at(&format!("{d}/{n}")); let m = read_png(&f, &rgb, |_| true)?; if (m.w, m.h) != (w, h) { return Err(format!("{} must have {w} x {h} dots", f.display())); } let e = (o + w * h).min(b.len()); if o < e { b[o..e].copy_from_slice(&m.px[..e - o]); } } } Ok(b) }
            _ => Err(format!("Not in the folder data: {p}")),
        }
    }
}

// ---- animations ----
/// Finds the scripts of a DLL: address -> name, pairs of picture and ticks or not, those of Hercules
fn scripts(t: &Tables, run: bool) -> BTreeMap<u32, (String, bool, bool)> {
    let mut l = BTreeMap::new(); let mut add = |a: u32, n: String, pairs: bool, hero: bool| if t.inside(a) && a & 1 == 0 { l.entry(a).or_insert((n, pairs, hero)); }; if !run { for (n, a) in crate::play::hero::HERO_SCRIPTS { add(*a, format!("hercules {n}"), true, true); } }
    let sprites = |b: i32| { let p = t.str(t.u32((if run { 0x10039548u32 } else { 0x1005cee0 }).wrapping_add((b * 20) as u32))); p.splitn(3, '\\').nth(2).unwrap_or("").to_string() }; let levels: &[(i32, &str)] = if run { &[(2, "gauntlet"), (8, "cyclops"), (10, "torment")] } else { &[(1, "training"), (3, "forest"), (5, "thebes"), (6, "hydra"), (7, "medusa"), (9, "titans"), (11, "vortex")] };
    for (n, name) in levels { let Some(d) = level_record(t, run, *n) else { continue }; let all: Vec<u32> = (0..0x48).step_by(4).map(|k| t.u32(d + k)).filter(|a| t.inside(*a)).collect();
        for (k, size, what) in [(0x18, 16, "actor"), (0x20, 8, "object"), (0x28, 8, "effect")] { let a = t.u32(d + k); if !t.inside(a) { continue; } let end = all.iter().copied().filter(|e| *e > a).min().unwrap_or(a + 128 * size).min(a + 128 * size);
            for id in 0..(end - a) / size { let r = a + id * size; let bank = if size == 16 { t.byte(r + 12) } else { t.byte(r + 6) }; let who = format!("{name} {what} {id} ({})", sprites(bank)); if size == 16 && t.inside(t.u32(r + 4)) { let list = t.u32(r + 4); for i in 0..64 { let s = t.u32(list + i * 4); if !t.inside(s) { break; } add(s, format!("{who} {i}"), true, false); } } else { add(t.u32(r), who, false, false); } } } }
    l
}
fn level_record(t: &Tables, run: bool, l: i32) -> Option<u32> { if !run { return t.level(l).ok(); } let mut a = crate::run::CHECK.0 - 0x90; while t.u16(a) != 999 && a < 0x1003c000 { if t.u16(a) == l { return Some(a); } a += 0x48; } None }
/// The words of a script up to its end or to the next one
fn words(t: &Tables, a: u32, next: u32, pairs: bool, hero: bool) -> Vec<i32> {
    let mut l = vec![]; let w = |n: usize| t.s16(a + n as u32 * 2); let room = ((next - a) / 2).min(400) as usize; if !pairs && room > 0 { l.push(w(0)); }
    while l.len() + pairs as usize <= room.saturating_sub(1) { let c = w(l.len()); l.push(c); if pairs { l.push(w(l.len())); if if hero { matches!(c, -1 | -3 | -7 | -8 | -9 | -11 | -34) } else { matches!(c, -1 | -4 | -6 | -7 | -12) } { break; } } else if matches!(c, -1 | -6 | -7 | -8) { break; } else if [-0x29, -0x28, -0x27, -0x1f, -0x12, -0x11, -0x10, -9].contains(&c) && l.len() < room { l.push(w(l.len())); } } l
}
const ANIM_HELP: &str = "# Animations. 12x4 = show picture 12 of the sprite folder in brackets for 4 more ticks (a tick is 33 ms); -1:0 and the like are commands:
#   Hercules:  -1 start again, -2 go on behind here, -3 -9 -11 the end, -4 turn round, -13 other sprite folder, -29 sound, -42 his blow counts, -43 no longer, -45 trail of the sword
#   others:    -1 start again, -4 next animation, -6 -7 vanish, -12 go to an animation, -2 -3 turn round, -10 -11 decide what to do, -18 other sprite folder, -26 -27 -28 move, -40 -39 sound
# \"every 4: 12 13 14 -1\" = pictures 12, 13 and 14, 4 ticks each; numbers below 0 are the same commands, some followed by a value.
# A line may become shorter but not longer: the game keeps the scripts one behind the other. Do not change the numbers behind @.
";
fn animations(t: &Tables, run: bool) -> String {
    let l = scripts(t, run); let mut s = ANIM_HELP.to_string(); let keys: Vec<u32> = l.keys().copied().collect(); let mut rows: Vec<(String, String)> = vec![];
    for (i, a) in keys.iter().enumerate() { let (name, pairs, hero) = &l[a]; let w = words(t, *a, keys.get(i + 1).copied().unwrap_or(u32::MAX), *pairs, *hero); let mut r = format!("{name} @{a:x}"); if *pairs { r += ":"; for c in w.chunks_exact(2) { write!(r, " {}{}{}", c[0], if c[0] < 0 { ':' } else { 'x' }, c[1]).unwrap(); } } else { write!(r, " every {}:", w.first().unwrap_or(&0)).unwrap(); for c in w.iter().skip(1) { write!(r, " {c}").unwrap(); } } let k = name.split_whitespace().map(|w| w.parse::<u32>().map_or(w.into(), |n| format!("{n:04}"))).collect::<Vec<_>>().join(" "); rows.push((k, r)); }
    rows.sort(); for r in rows { s += &r.1; s.push('\n'); } s
}
fn animate(t: &mut Tables, run: bool, text: &str) -> Res<()> {
    let l = scripts(t, run); let keys: Vec<u32> = l.keys().copied().collect(); let mut todo = vec![];
    for (n, line) in text.lines().enumerate() { let line = line.trim(); if line.is_empty() || line.starts_with('#') { continue; } let bad = |why: &str| format!("animations, line {}: {why}: {}", n + 1, line.chars().take(60).collect::<String>());
        let (_, r) = line.split_once('@').ok_or_else(|| bad("@ is missing"))?; let (head, body) = r.split_once(':').ok_or_else(|| bad(": is missing"))?; let mut h = head.split_whitespace(); let a = h.next().and_then(|a| u32::from_str_radix(a, 16).ok()).ok_or_else(|| bad("bad address"))?; let (_, pairs, hero) = l.get(&a).ok_or_else(|| bad("there is no animation at this address"))?;
        let mut w: Vec<i32> = vec![]; if !pairs { w.push(h.nth(1).and_then(|v| v.parse().ok()).ok_or_else(|| bad("\"every\" and a number are needed"))?); } for c in body.split_whitespace() { let v: Option<Vec<i32>> = c.split(['x', ':']).map(|v| v.parse().ok()).collect(); let v = v.filter(|v| v.len() == 1 + *pairs as usize && v.iter().all(|v| (-32768..=65535).contains(v))).ok_or_else(|| bad("a step cannot be read"))?; w.extend(v); }
        let next = keys.iter().copied().find(|k| *k > a).unwrap_or(u32::MAX); let old = words(t, a, next, *pairs, *hero); if w.len() > old.len() { return Err(bad("this animation is longer than it was")); } if w != old[..w.len()] { todo.push((a, w)); } }
    for (a, w) in todo { for (i, v) in w.iter().enumerate() { t.set16(a + i as u32 * 2, *v); } } Ok(())
}

// ---- all of it ----
const TABLES: [(&str, (u32, i32)); 3] = [("ENG1", ENG1), ("TITLE", TITLE), ("ENG3", ENG3)];
impl Files {
    /// For the test programs: from payload/, or from the folder that the variable DATA names
    pub fn test() -> Res<Files> { if let Some(d) = std::env::var_os("DATA") { return Files::data(Path::new(&d)); } let read = |n: &str| std::fs::read(format!("payload/{n}")).map(Bytes::new).map_err(|e| format!("payload/{n}: {e}")); Ok(Files { arc: Rc::new(Archive::new(read("HERCULES.FS")?)?), eng1: Rc::new(Tables::new(read("ENG1.DLL")?, ENG1)?), title: Rc::new(Tables::new(read("TITLE.DLL")?, TITLE)?), eng3: Some(Rc::new(Tables::new(read("ENG3.DLL")?, ENG3)?)), plan: Rc::new(Plan::usual()) }) }
    /// From the folder `data`
    pub fn data(root: &Path) -> Res<Files> { Files::modded(root, None) }
    /// The same with a mod: a folder with the names of `data`, whose files go before those there
    pub fn modded(root: &Path, extra: Option<&Path>) -> Res<Files> {
        let folder = Folder::new(root, extra); let text = |n: &str| { let f = folder.at(n); std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display())) }; let load = |i: usize| -> Res<Tables> { let f = folder.at(&format!("tables/{}.bin", TABLES[i].0)); let b = std::fs::read(&f).map_err(|e| format!("{}: {e}", f.display()))?; Tables::new(Bytes::new(b), TABLES[i].1).map_err(|e| format!("{}: {e}", f.display())) };
        let (mut a, t, mut c) = (load(0)?, load(1)?, load(2)?); animate(&mut a, false, &text("animations/side.txt")?)?; animate(&mut c, true, &text("animations/run.txt")?)?;
        let plan = Rc::new(Plan::read(&text("story.txt")?)?); Ok(Files { arc: Rc::new(Archive::folder(folder)), eng1: Rc::new(a), title: Rc::new(t), eng3: Some(Rc::new(c)), plan })
    }
}
/// Writes the folder. `root` must not exist: nothing is ever written over
pub fn unpack(f: &Files, root: &Path) -> Res<()> {
    if root.exists() { return Err(format!("{} is already there. Rename or delete it to unpack the game again.", root.display())); } let e3 = f.eng3.as_ref().ok_or("ENG3.DLL is needed to unpack the game")?; let part = root.with_extension("part"); if part.exists() { return Err(format!("{} is left over from an attempt that was cut off. Delete it first.", part.display())); }
    let names: BTreeMap<String, String> = include_str!("../js/names.json").split('"').skip(1).step_by(2).filter(|s| s.contains(":\\\\")).map(|s| { let s = s.replace("\\\\", "\\"); (normalize(&s), s) }).collect(); let colours = |m: &str| f.arc.get(&format!("M:\\GRAFIX\\MAPS\\{}\\MAP_PSX.CIF", m.replace('/', "\\"))).map(|b| b.sub(0, 768).all().to_vec());
    for p in names.keys() { let Ok(b) = f.arc.get(p) else { continue }; let Some(w) = place(p) else { continue }; if b.len() <= 8 { continue; }
        match w {
            Sprites(d) => unpack_sprites(&f.arc.bank(p)?, &part.join(&d), &colours(paint(&d).0)?)?,
            Sound(n) => write_wav(&part.join(format!("sounds/{n:04}{}{}.wav", match n { 1000..=1021 => "-meg", 1022.. => "-voice", _ => "" }, if f.arc.sound(n)?.looped { "-loop" } else { "" })), &f.arc.sound(n)?)?,
            Tones(d) => { let mut s = SOUND_HELP.to_string(); for i in 0..128 { let n = b.u16(0x44 + i * 2); if n != 0 { writeln!(s, "{n} {}", b.u8(0x144 + i)).unwrap(); } } put(&part.join(d), s)?; }
            Music(d) => { let mut s = MUSIC_HELP.to_string(); for i in 0..5 { let o = b.u32(8 + i * 4) as usize; let sec = |o: usize| if o + 4 > b.len() { (0, 0) } else { (b.u8(o + 3), b.u8(o + 2) * 60 + b.u8(o + 1)) }; let (a, z) = (sec(o), sec(o + 4)); writeln!(s, "{} {} {}", a.0, a.1, z.1).unwrap(); } put(&part.join(d), s)?; }
            Panel(d) => { let c = colours(paint(&d).0)?; let to = part.join(d + ".png"); put(&to, "")?; write_png(&to, &Img { w: 256, h: 512, px: b.all().to_vec() }, &c, true)?; }
            Picture(d) => { let c: Vec<u8> = b.all()[18..HEAD].chunks_exact(3).flat_map(|c| [c[2], c[1], c[0]]).collect(); let px = b.all()[HEAD..].to_vec(); let to = part.join(d + ".png"); put(&to, "")?; write_png(&to, &Img { w: 320, h: px.len() / 320, px }, &c, false)?; }
            Colours(d) | Raw(d) => put(&part.join(d), b.all())?,
            Map(d) => { let dir = part.join(&d); put(&dir.join("map.bin"), b.all())?; if let Some(s) = sheets(b.all()) { let c = colours(d.trim_start_matches("maps/"))?; for ((o, w, h), n) in s.into_iter().zip(SHEETS) { let mut px = b.sub(o, o + w * h).all().to_vec(); px.resize(w * h, 0); write_png(&dir.join(n), &Img { w, h, px }, &c, true)?; } put(&dir.join("things.txt"), things(f, e3, d.trim_start_matches("maps/"), &b)?)?; } }
        } }
    for (n, t) in [("ENG1", &f.eng1), ("TITLE", &f.title), ("ENG3", e3)] { put(&part.join(format!("tables/{n}.bin")), t.pack())?; }
    put(&part.join("animations/side.txt"), animations(&f.eng1, false))?; put(&part.join("animations/run.txt"), animations(e3, true))?; put(&part.join("story.txt"), TEXT)?; std::fs::rename(&part, root).map_err(|e| format!("{}: {e}", root.display()))
}
/// The things of a level as its map has them
pub fn placed(b: &Bytes) -> Res<Things> { Ok(if b.all().starts_with(b"i1.a") { crate::run::map::RunMap::new(b.clone())?.paths.iter().map(|p| p.place.iter().map(|q| [q.x, q.y, q.z, q.kind].map(|v| v as i32)).collect()).collect() } else { vec![crate::map::GameMap::new(b.clone())?.areas[0].place.iter().map(|q| [q.x, q.y, q.z, q.kind]).collect()] }) }
/// The kinds of things a level has: what they are, and how far from its place each stands
pub struct Kinds { t: Rc<Tables>, run: bool, d: u32 }
impl Kinds {
    pub fn new(eng1: &Rc<Tables>, eng3: Option<&Rc<Tables>>, l: i32) -> Option<Kinds> { let run = [2, 8, 10].contains(&l); let t = if run { eng3? } else { eng1 }; Some(Kinds { d: level_record(t, run, l)?, t: t.clone(), run }) }
    fn at(&self, k: i32) -> u32 { self.t.u32(self.d + 0x40).wrapping_add(k as u32 * 10) }
    pub fn off(&self, k: i32) -> [i32; 3] { [0, 2, 4].map(|n| self.t.s16(self.at(k) + n)) }
    pub fn name(&self, k: i32) -> String { let t = &self.t; let ty = t.u16(self.at(k) + 8); let id = (ty & 0xfff) as u32; let (n, a, size, at) = match ty & 0x7000 { 0 => ("actor", 0x18, 16, 12), 0x4000 => ("object", 0x20, 8, 6), 0x2000 => ("effect", 0x28, 8, 6), _ => return "?".to_string() }; let bank = t.byte(t.u32(self.d + a) + id * size + at); let p = t.str(t.u32((if self.run { 0x10039548u32 } else { 0x1005cee0 }).wrapping_add((bank * 20) as u32))); format!("{n} {id} {}", p.splitn(3, '\\').nth(2).unwrap_or("")) }
    /// things.txt: where everything stands, and what the kinds of this level are
    pub fn text(&self, all: &Things) -> String {
        let mut s = String::from("# Things of this level: x (to the right), y (down), z (depth), kind. Copy a line to place another one, take one out to remove it.\n# A line with one number begins the next way of the level. The names behind # are the numbers in animations/ and the sprite folder.\n");
        for (i, w) in all.iter().enumerate() { writeln!(s, "\n{i}").unwrap(); for q in w { writeln!(s, "{} {} {} {} # {}", q[0], q[1], q[2], q[3], self.name(q[3])).unwrap(); } } s
    }
}
fn things(f: &Files, e3: &Rc<Tables>, name: &str, b: &Bytes) -> Res<String> {
    let l = match name { "TRAINING" => 1, "GAUNTLET" => 2, "FOREST" => 3, "THEBES" => 5, "HYDRA" => 6, "MEDUSA" => 7, "CYCLOPS" => 8, "TITANS" => 9, "TORMENT" => 10, _ => 11 }; Ok(Kinds::new(&f.eng1, Some(e3), l).ok_or("no tables")?.text(&placed(b)?))
}
