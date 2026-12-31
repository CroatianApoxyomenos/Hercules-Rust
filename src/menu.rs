//! Title module of Hercules (TITLE.DLL): main menu, password and cheat screens, story cards, end-of-level tally, credits, pause menu, demos, and the order in which they run.
use crate::data::*;
use crate::ent::Id;
use crate::hd;
use crate::js::{self, rand, round};
use crate::level::*;
use crate::plan::{Plan, Stage};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

const W: i32 = 320;
const HT: i32 = 240;
const ADD: i32 = 1;
const SUB: i32 = 2;
const SHOTS: &str = "M:\\GRAFIX\\MOVIE\\SCREENS\\";
const SHOTS2: &str = "M:\\LANGUAGE\\GRAFIX\\MOVIE\\SCREENS\\";
pub const TITLE: (u32, i32) = (0x10025a30, 56);
/// 16-bit list ended by -1
fn list(t: &Tables, mut a: u32) -> Vec<i32> { let mut r = vec![]; while r.len() < 500 { let v = t.s16(a); if v == -1 { break; } r.push(v); a += 2; } r }
/// A step of such a list; outside of it a number that no picture has
fn at(l: &[i32], i: i32) -> i32 { l.get(i as usize).copied().unwrap_or(-100000) }
const PASS: u32 = 0x10025a30;
/// 42 rows: four symbols, level, difficulty
/// The four vases in the bank TALLYUP: picture = one of these + symbol; symbol 4 is a vase without one
pub const POTS: [i32; 4] = [0x18a, 200, 0x129, 0x67];
pub fn password(t: &Tables, i: i32) -> [i32; 4] { std::array::from_fn(|k| t.s32(PASS + i as u32 * 24 + k as u32 * 4)) }
// How long the game holds a speech after its sound has ended, in ticks: length in HERCULES.EXE 004352b8 less that of the wave, lines 0 to 21; the few on the tally differ by less
const HOLD: [i32; 22] = [17, 12, 44, 9, 10, 4, 16, 9, 3, 10, 6, 0, 8, 0, 16, 12, 0, 16, 14, 11, 12, 13];
const DRIFT: [f64; 16] = [0., 0., 2., 0., 1., 0., 0., 0., 0., 0., -2., 0., -1., 0., 0., 0.]; // sideways step of a falling sparkle by its height (10019870, 1000d290)
fn drift(y: f64) -> f64 { DRIFT[(y.floor() as i32 & 15) as usize] }

// ---- settings: the block HERCULES.EXE keeps in the registry (Config_Load, near 00404d00). It is the only thing the PC game saves. ----
pub const KEYS: [(&str, &str); 9] = [("up", "ArrowUp"), ("down", "ArrowDown"), ("left", "ArrowLeft"), ("right", "ArrowRight"), ("sword", "KeyX"), ("jump", "KeyZ"), ("punch", "KeyC"), ("charge", "KeyD"), ("weapon", "KeyS")];
/// The actions a pad button can have
pub const PADS: [&str; 6] = ["sword", "jump", "punch", "charge", "weapon", "start"];
/// keys: in the order of KEYS; pad: buttons as bits, in the order of PADS
#[derive(Clone, Debug, PartialEq)]
pub struct Settings { pub unlocked: [i32; 3], pub difficulty: i32, pub lives: i32, pub music: bool, pub sfx: bool, pub volume: i32, pub keys_on: bool, pub keys: [String; 9], pub pad: Option<[u32; 6]>, pub joy: i32, pub hd: bool, /** every level can be chosen in the F3 list */ pub all_levels: bool, /** folder in `mods` that is on; empty: none */ pub extra: String }
impl Default for Settings { fn default() -> Self { Settings { unlocked: [1; 3], difficulty: 1, lives: 3, music: true, sfx: true, volume: 0x3fff, keys_on: true, keys: KEYS.map(|k| k.1.into()), pad: None, joy: 0, hd: true, all_levels: false, extra: String::new() } } }

enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(HashMap<String, Json>) }
struct Reader<'a> { s: &'a [u8], i: usize }
impl Reader<'_> {
    fn next(&mut self) -> u8 { while matches!(self.s.get(self.i), Some(b' ' | b'\t' | b'\r' | b'\n')) { self.i += 1; } self.s.get(self.i).copied().unwrap_or(0) }
    fn eat(&mut self, c: u8) -> Option<()> { if self.next() == c { self.i += 1; Some(()) } else { None } }
    fn string(&mut self) -> Option<String> {
        self.eat(b'"')?; let mut v = vec![];
        loop {
            let c = *self.s.get(self.i)?; self.i += 1;
            match c {
                b'"' => return String::from_utf8(v).ok(), 0..=31 => return None,
                b'\\' => { let c = *self.s.get(self.i)?; self.i += 1; let c = match c {
                    b'"' | b'\\' | b'/' => c as char, b'b' => '\u{8}', b'f' => '\u{c}', b'n' => '\n', b'r' => '\r', b't' => '\t',
                    b'u' => { let h = self.s.get(self.i..self.i + 4)?; if !h.iter().all(u8::is_ascii_hexdigit) { return None; } self.i += 4; char::from_u32(u32::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()?).unwrap_or('\u{fffd}') }
                    _ => return None }; v.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()); }
                _ => v.push(c),
            }
        }
    }
    fn number(&mut self) -> Option<f64> {
        let from = self.i; let digits = |r: &mut Self| { let a = r.i; while r.s.get(r.i).is_some_and(u8::is_ascii_digit) { r.i += 1; } r.i - a }; let is = |r: &Self, c: &[u8]| r.s.get(r.i).is_some_and(|x| c.contains(x));
        if is(self, b"-") { self.i += 1; } let zero = is(self, b"0"); let n = digits(self); if n == 0 || zero && n > 1 { return None; }
        if is(self, b".") { self.i += 1; if digits(self) == 0 { return None; } } if is(self, b"eE") { self.i += 1; if is(self, b"+-") { self.i += 1; } if digits(self) == 0 { return None; } }
        std::str::from_utf8(&self.s[from..self.i]).ok()?.parse().ok()
    }
    fn value(&mut self, deep: i32) -> Option<Json> {
        if deep > 50 { return None; } // no settings file is nested like that
        match self.next() {
            b'{' => { self.i += 1; let mut m = HashMap::new(); if self.eat(b'}').is_some() { return Some(Json::Obj(m)); } loop { self.next(); let k = self.string()?; self.eat(b':')?; m.insert(k, self.value(deep + 1)?); if self.eat(b',').is_none() { self.eat(b'}')?; return Some(Json::Obj(m)); } } }
            b'[' => { self.i += 1; let mut l = vec![]; if self.eat(b']').is_some() { return Some(Json::Arr(l)); } loop { l.push(self.value(deep + 1)?); if self.eat(b',').is_none() { self.eat(b']')?; return Some(Json::Arr(l)); } } }
            b'"' => self.string().map(Json::Str),
            b'-' | b'0'..=b'9' => self.number().map(Json::Num),
            _ => { for (w, v) in [("true", Json::Bool(true)), ("false", Json::Bool(false)), ("null", Json::Null)] { if self.s[self.i..].starts_with(w.as_bytes()) { self.i += w.len(); return Some(v); } } None }
        }
    }
}
impl Json {
    fn get(&self, k: &str) -> Option<&Json> { if let Json::Obj(m) = self { m.get(k) } else { None } }
    fn whole(&self, a: f64, b: f64) -> Option<f64> { if let Json::Num(v) = self { if v.fract() == 0.0 && *v >= a && *v <= b { return Some(*v); } } None }
    fn flag(&self) -> Option<bool> { if let Json::Bool(v) = self { Some(*v) } else { None } }
}
impl Settings {
    /// Like the original: one bad value and all of it goes back to the defaults
    pub fn read(text: &str) -> Settings { Self::parse(text).unwrap_or_default() }
    fn parse(text: &str) -> Option<Settings> {
        let mut r = Reader { s: text.as_bytes(), i: 0 }; let c = r.value(0)?; if r.next() != 0 || r.i < r.s.len() { return None; }
        let whole = |n: &str, a: i32, b: i32| c.get(n)?.whole(a as f64, b as f64).map(|v| v as i32); let flag = |n: &str| c.get(n)?.flag(); let Json::Arr(u) = c.get("unlocked")? else { return None }; if u.len() != 3 { return None; }
        let mut d = Settings::default(); for (o, v) in d.unlocked.iter_mut().zip(u) { *o = v.whole(1.0, 11.0)? as i32; }
        for (n, o) in KEYS.iter().zip(&mut d.keys) { let Json::Str(s) = c.get("keys")?.get(n.0)? else { return None }; if s.len() > 24 || !s.bytes().all(|b| b.is_ascii_alphanumeric()) { return None; } *o = s.clone(); }
        d.pad = match c.get("pad")? { Json::Null => None, p => { let mut m = [0; 6]; for (n, o) in PADS.iter().zip(&mut m) { *o = p.get(n)?.whole(0.0, 0xffffffffu32 as f64)? as u32; } Some(m) } };
        d.hd = c.get("hd").and_then(Json::flag).unwrap_or(true); d.all_levels = c.get("allLevels").and_then(Json::flag).unwrap_or(false); if let Some(Json::Str(s)) = c.get("mod") { if mod_name(s) { d.extra = s.clone(); } }
        d.joy = match c.get("joy") { None | Some(Json::Null | Json::Bool(false)) => 0, Some(Json::Str(s)) if s.is_empty() => 0, Some(v) => v.whole(0.0, 15.0)? as i32 };
        Some(Settings { difficulty: whole("difficulty", 0, 2)?, lives: whole("lives", 2, 4)?, volume: whole("volume", 0, 0x3fff)?, music: flag("music")?, sfx: flag("sfx")?, keys_on: flag("keysOn")?, ..d })
    }
    pub fn text(&self) -> String {
        let row = |l: Vec<String>| l.join(","); let u = row(self.unlocked.iter().map(|v| v.to_string()).collect()); let k = row(KEYS.iter().zip(&self.keys).map(|(n, v)| format!("\"{}\":\"{v}\"", n.0)).collect());
        let p = self.pad.map_or("null".into(), |p| format!("{{{}}}", row(PADS.iter().zip(p).map(|(n, v)| format!("\"{n}\":{v}")).collect())));
        format!("{{\"unlocked\":[{u}],\"difficulty\":{},\"lives\":{},\"music\":{},\"sfx\":{},\"volume\":{},\"keysOn\":{},\"keys\":{{{k}}},\"pad\":{p},\"joy\":{}{}{}{}}}", self.difficulty, self.lives, self.music, self.sfx, self.volume, self.keys_on, self.joy, if self.hd { "" } else { ",\"hd\":false" }, if self.all_levels { ",\"allLevels\":true" } else { "" }, if self.extra.is_empty() { String::new() } else { format!(",\"mod\":\"{}\"", self.extra) })
    }
}
/// A name that can be a folder in `mods`: not a way to another place, and safe to write into the settings
pub fn mod_name(s: &str) -> bool { !s.is_empty() && s != "." && s != ".." && !s.chars().any(|c| c.is_control() || "\"\\/:".contains(c)) }
/// 00407aa0 and 00407e90: combinations of three buttons first, and each button serves only one action
pub fn pad_actions(mut held: u32, map: &[u32; 6]) -> [bool; 6] { let mut k = [false; 6]; for n in (1..4).rev() { for a in 0..6 { let m = map[a]; if m.count_ones() == n && held & m == m { k[a] = true; held &= !m; } } } k }

// ---- the screens ----
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Menu, Password, Cheat, Story, Credits, Continue, Tally }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Done { Start, Passwords, Cheats, Idle, Restart, Exit, Menu, Level(i32), On, Over, Next }
/// The files every screen and level is made from
#[derive(Clone)]
pub struct Files { pub arc: Rc<Archive>, pub eng1: Rc<Tables>, pub title: Rc<Tables>, pub eng3: Option<Rc<Tables>>, pub plan: Rc<Plan> }
#[derive(Clone, Copy)]
struct Talk { at: i32, heard: i32, end: i32 }
#[derive(Clone)]
pub struct Spark { n: i32, x: f64, y: f64, z: i32, b: i32, turn: i32, ring: bool }
/// How a sprite is put. b: brightness when see-through; z only pulls the place to the centre, the size stays (100195f0, 10003d10); turn/1024 of a circle
struct Put { b: i32, z: i32, flip: bool, mix: i32, turn: i32 }
impl Default for Put { fn default() -> Self { Put { b: 128, z: 0, flip: false, mix: -1, turn: 0 } } }

/// What all screens have. keys: what Esc and Space stand for here (00407f10)
pub struct Base { pub kind: Kind, arc: Rc<Archive>, t: Rc<Tables>, pal: Rc<Palette>, rgb: Bytes, pub keys: [&'static str; 2], bank: Option<Bank>, px: Vec<u8>, n: i32, fade: i32, sparks: Vec<Spark>, pub done: Option<Done>, talk: Option<Talk>, lip: i32, /** light while it is left */ pub out: Option<i32> }
impl Base {
    fn load(f: &Files, pal: &str, bank: &str) -> Res<(Rc<Palette>, Option<Bank>)> {
        let a = &f.arc; let pal = Rc::new(Palette::new(&a.get(&format!("M:\\GRAFIX\\MAPS\\TITLE\\{pal}\\MAP_PSX.CIF"))?)); let bank = if bank.is_empty() { None } else { Some(a.bank(&format!("M:\\LANGUAGE\\GRAFIX\\CHOP\\TITLE\\{bank}\\ANIMPSX.BIN"))?) };
        Ok((pal, bank))
    }
    fn new(f: &Flow, kind: Kind, pal: &str, bank: &str) -> Res<Base> {
        let (pal, bank) = Base::load(&f.files, pal, bank)?;
        Ok(Base { kind, arc: f.files.arc.clone(), t: f.files.title.clone(), rgb: pal.rgb.clone(), pal, keys: ["", ""], bank, px: vec![], n: 0, fade: 0, sparks: vec![], done: None, talk: None, lip: 0, out: None })
    }
    fn shot_of(&self, name: &str, dir: &str) -> Res<Bytes> { let b = self.arc.get(&format!("{dir}{name}.TGA"))?; Ok(b.sub(0x312, b.len())) }
    fn shot(&self, name: &str) -> Res<Bytes> { self.shot_of(name, SHOTS) }
    /// A TGA replaces the first 128 colours
    fn colours(&mut self, name: &str) -> Res<()> { let t = self.arc.get(&format!("{SHOTS}{name}.TGA"))?; let mut c = self.rgb.all().to_vec(); for i in 0..128 { for j in 0..3 { c[i * 3 + j] = t.or0(0x12 + i * 3 + 2 - j); } } self.rgb = Bytes::new(c); Ok(()) }
    fn say(&mut self, f: &mut Flow, id: i32) { // Speech_Play does nothing while another clip runs
        if self.talk.is_some() { return; } let Ok(s) = self.arc.sound(id + 1000) else { return };
        let heard = (s.pcm.len() as f64 / s.rate as f64 / 0.033).ceil() as i32; self.talk = Some(Talk { at: 0, heard, end: heard + HOLD.get(id as usize).unwrap_or(&0) }); f.speech = id + 1000;
    }
    fn hush(&mut self, f: &mut Flow) { if self.talk.is_some() { f.speech = -1; } self.talk = None; }
    fn mouth(&mut self) -> i32 { self.lip += (if self.talk.is_some_and(|t| t.at < t.heard) { rand(32) } else { 0 } - self.lip) >> 1; let s = self.lip; if s > 30 { 5 } else if s > 24 { 4 } else if s > 18 { 2 } else if s > 6 { 3 } else { 1 } } // 1000cc90 with 00401ee0: the level is a random number, not the loudness
    // The PC version (DrawOTag 0040ac60) knows no brightness for what is not see-through (0040cab0, 0040d420) and leaves out plain rectangles: pictures and solid sprites never fade there, and the white flashes of 100028c0 are not seen
    fn picture(&mut self, p: &Bytes, ox: i32, oy: i32) { if hd::on() { let m = hd::image(p, W as usize, &self.rgb); hd::draw(|c| c.part(&m, [ox, oy, 0, 0, W, 256], false, hd::SOLID)); } for y in 0.max(oy)..HT.min(oy + 256) { for x in 0.max(ox)..W.min(ox + W) { let c = p.or0(((y - oy) * W + x - ox) as usize); if c != 0 { self.px[(y * W + x) as usize] = c; } } } }
    /// Sprite n at x, y from the screen centre
    fn put(&mut self, n: i32, x: f64, y: f64, o: Put) {
        let Some(f) = self.bank.as_ref().and_then(|b| b.frame(n)) else { return }; let l = (o.b.min(255) * 256) as usize; let (pal, px) = (&self.pal, &mut self.px); let x0 = 160 + (x.floor() as i32 * (1024 - o.z) >> 10); let y0 = 120 + (y.floor() as i32 * (1024 - o.z) >> 10);
        let mut dot = |x: i32, y: i32, c: u8| { if c == 0 || x < 0 || y < 0 || x >= W || y >= HT { return; } let q = (y * W + x) as usize; px[q] = if o.mix < 0 { c } else { pal.blend.or0(o.mix as usize * 65536 + if o.b == 128 { c } else { pal.light.or0(l + c as usize) } as usize * 256 + px[q] as usize) }; };
        let op = hd::Op { mix: o.mix, light: o.b.min(255) }; if o.turn != 0 {
            let a = o.turn as f64 * std::f64::consts::PI / 512.0; let (s, c) = (js::sin(a), js::cos(a)); let r = f.tiles.iter().map(|t| js::hypot((-t.x).max(t.x + t.w) as f64, (-t.y).max(t.y + t.h) as f64)).fold(0.0, f64::max).ceil() as i32;
            let m = r + 2; if hd::on() { const K: usize = hd::K; let n = 2 * m as usize * K; let mut all = hd::Img { w: n, h: n, px: vec![0; n * n] }; for t in f.tiles.iter().rev() { if let Some(tex) = &t.tex { let p = hd::pic(tex, &self.rgb); for v in 0..t.h as usize * K { for u in 0..t.w as usize * K { let c = p.px.get((t.v as usize * K + v) * p.w + t.u as usize * K + u).copied().unwrap_or(0); if c != 0 { all.px[((t.y + m) as usize * K + v) * n + (t.x + m) as usize * K + u] = c; } } } } } hd::draw(|h| h.turned(&all, x0, y0, s, c, op)); } let mut flat = vec![0; (4 * m * m) as usize]; // the picture in one piece; the first of its parts with a dot counts
            for t in f.tiles.iter().rev() { if let Some(tex) = &t.tex { for v in 0..t.h { for u in 0..t.w { let p = tex.px.get(((t.v + v) * tex.w + t.u + u) as usize).copied().unwrap_or(0); if p != 0 { flat[((t.y + v + m) * 2 * m + t.x + u + m) as usize] = p; } } } } }
            for j in -r..r { for i in -r..r { let u = round(c * i as f64 + s * j as f64) as i32 + m; let v = round(c * j as f64 - s * i as f64) as i32 + m; if u >= 0 && u < 2 * m && v >= 0 && v < 2 * m { dot(x0 + i, y0 + j, flat[(v * 2 * m + u) as usize]); } } }
            return;
        }
        if hd::on() { for t in f.tiles.iter().rev() { if let Some(tex) = &t.tex { let m = hd::pic(tex, &self.rgb); hd::draw(|h| h.part(&m, [x0 + if o.flip { -t.x - t.w } else { t.x }, y0 + t.y, t.u, t.v, t.w, t.h], o.flip, op)); } } }
        for t in f.tiles.iter().rev() { if let Some(tex) = &t.tex { for v in 0..t.h { for u in 0..t.w { dot(x0 + if o.flip { -t.x - 1 - u } else { t.x + u }, y0 + t.y + v, tex.px.get(((t.v + v) * tex.w + t.u + u) as usize).copied().unwrap_or(0)); } } } }
    }
    /// Lettering with its shadow
    fn text(&mut self, n: i32, x: f64, y: f64, b: i32, z: i32, d: f64, dark: i32) { self.put(n, x + d, y + d, Put { b: b * dark, z, mix: SUB, ..Default::default() }); self.put(n, x, y, Put { b, z, mix: ADD, ..Default::default() }); }
    fn spark(&mut self, n: i32, x: f64, y: f64, z: i32, b: i32) { let turn = rand(1024); if self.sparks.len() < 48 { self.sparks.push(Spark { n, x, y, z, b, turn, ring: false }); } } // 10019a40
    fn shine(&mut self) { for s in self.sparks.clone() { self.put(s.n, s.x, s.y, Put { b: s.b, z: s.z, mix: ADD, turn: s.turn & 1023, ..Default::default() }); } }
}

pub trait Screen {
    fn base(&self) -> &Base;
    fn b(&mut self) -> &mut Base;
    fn update(&mut self, f: &mut Flow, k: &Keys) -> Res<()>;
    fn paint(&mut self, f: &Flow);
    fn glow(&mut self, s: &mut Spark) { s.b -= 4; if s.n > 0x23f { s.n -= 1; } s.x += drift(s.y); s.y += 1.0; s.turn += rand(7); } // 10019870
    /// Column where a sprite of a title screen is heard
    fn hear(&self, who: Who) -> i32 { 160 + if let Who::Spot(x, ..) = who { x as i32 } else { 0 } }
    fn step(&mut self, f: &mut Flow, k: &Keys) -> Res<()> {
        let b = self.b(); b.n += 1; if let Some(t) = &mut b.talk { t.at += 1; if t.at > t.end { b.talk = None; } }
        let mut l = std::mem::take(&mut b.sparks); for s in &mut l { self.glow(s); } l.retain(|s| s.b > 0); self.b().sparks = l; self.update(f, k)
    }
    fn frame(&mut self, f: &Flow) -> Vec<u8> { let b = self.b(); b.px = vec![0; (W * HT) as usize]; hd::fill(hd::colour(&b.rgb, 0)); self.paint(f); std::mem::take(&mut self.b().px) }
    /// The choice in the main menu
    fn choose(&mut self, _: i32) {}
    /// Of the tally: an extra life was won, all letters were found
    fn won(&self) -> (bool, bool) { (false, false) }
}
macro_rules! based { () => { fn base(&self) -> &Base { &self.b } fn b(&mut self) -> &mut Base { &mut self.b } } }

const MUSES: [(u32, i32, i32, i32, i32); 5] = [(0x100238b0, 0x7c, -125, 85, 0x80), (0x10023af8, 0x3c, -80, 105, 0x70), (0x10023f88, 0xce, 80, 105, -0x80), (0x10023668, 0x5b, 110, 95, -0x70), (0x10023d40, 0xaf, 135, 75, -0x60)];
/// Any of the keys of the game is down
fn held(k: &Keys) -> bool { k.left || k.right || k.up || k.down || k.jump || k.punch || k.sword || k.charge || k.weapon || k.start }
/// 10007510: Hercules carries the menu in the first time
pub struct Menu { b: Base, cards: Vec<Bytes>, logo: Bytes, muses: Vec<Vec<i32>>, lists: Vec<Vec<i32>>, pick: i32, wait: i32, card: usize, after: usize, back: bool, idle: i32, hx: i32, hy: i32, hero: i32, ox: i32, oy: i32, st: i32, quick: bool, live: bool, idx: i32, i: i32, opened: bool, thud: bool, bare: bool, go: Done }
impl Menu {
    pub fn new(f: &mut Flow, quick: bool) -> Res<Menu> {
        let mut b = Base::new(f, Kind::Menu, "MAINMENU", "MENU1")?; b.keys = ["", "jump"]; let cards = ["T015", "T013", "T003", "T001", "T012", "T010"].iter().map(|n| b.shot(n)).collect::<Res<_>>()?; let logo = b.shot("MENUB")?; let t = b.t.clone(); let after = f.load_card();
        f.menu_at = (f.menu_at + 60) % 60; if f.menu_at > 38 { f.menu_at -= 60; } // the count goes on, but a change that was cut off does not; 10008140 lets a change pass when the next picture has not been read yet (22 ticks)
        Ok(Menu { b, cards, logo, muses: MUSES.iter().map(|m| list(&t, m.0)).collect(), lists: [0x10024230, 0x10024278, 0x100242b8, 0x100232b0].iter().map(|a| list(&t, *a)).collect(), pick: 0, wait: 0, card: 0, after, back: false, idle: 0, hx: -350, hy: 80, hero: 0x16, ox: if quick { 0 } else { -516 }, oy: 0, st: if quick { 4 } else { -1 }, quick, live: quick, idx: 0, i: 0, opened: false, thud: false, bare: false, go: Done::Menu })
    }
    fn open(&mut self, f: &mut Flow) { self.st = 4; self.opened = true; f.sfx(0x303); } // the panel is moved after everything has been placed, so it is seen there in the next tick
    fn hercules(&mut self, f: &mut Flow) { // 10008320
        let t = self.b.t.clone(); let l = &self.lists[self.st as usize]; let (n, len) = (self.i, l.len() as i32); let ln = at(l, n);
        if self.st == 0 { self.hero = ln + 0x16; self.i = if n + 1 < len { n + 1 } else { 4 }; self.hx += 3; self.ox = self.hx; self.oy = t.s16((0x100241a4 + self.hero * 2) as u32) - 0xa9 + self.hy; if self.hx >= -48 { self.hero = 7; self.st = 1; self.i = 0; } return; }
        if self.st == 1 {
            self.hero = ln + 7; self.i = n + 1; if self.i >= len { self.st = 2; self.i = 0; self.hero = 0x26; self.oy += 20; return; }
            self.ox = t.s16((0x100241e2 + self.hero * 2) as u32) + self.hx; self.oy = t.s16((0x10024202 + self.hero * 2) as u32) - 0xa9 + self.hy; return;
        }
        self.hero = ln + 0x26; if self.st == 2 { self.i += 1; if self.i >= len { self.st = 3; self.i = 0; } } else { self.i = (n + 1) % len; self.hy += 6; if self.hy > 400 { self.st = 4; } }
        self.ox = 0; if self.oy < 0 { self.oy += 20; return; } if !self.thud { self.thud = true; f.sfx(0x326); } if self.hero < 0x2e { self.oy = -rand(16); } else { self.oy = 0; self.live = true; } // from here on the menu can be used, while he still drops out of view
    }
    fn leave(&mut self, go: Done) { self.go = go; self.b.out = Some(136); } // states 4 to 7: 17 ticks of fading, then black until the next process has been made: two ticks for a screen of the menu's own, six by way of 100164b0 (0xfffe, 0x28, 0x29, 100), and state 0x14 for Restart Level
    fn pose(&self, i: usize) -> i32 { let l = &self.muses[i]; let (n, m) = (0.max(self.idx - 1), l.len() as i32); at(l, if n < m { n } else { 0x17 + (n - 0x17) % (m - 0x17) }) + MUSES[i].1 }
}
impl Screen for Menu {
    based!();
    fn choose(&mut self, n: i32) { self.pick = n; }
    fn glow(&mut self, s: &mut Spark) { s.b -= 8; if s.n > 0xf8 { s.n -= 1; } s.turn += rand(47); } // 100199b0
    fn update(&mut self, f: &mut Flow, k: &Keys) -> Res<()> {
        if self.quick && self.b.n < 2 { return Ok(()); } /* state 1 makes the figures */ self.bare = false; if self.opened { self.opened = false; self.live = true; self.ox = 0; self.oy = 0; }
        if self.b.out.is_none() && self.st >= 0 && f.restart != 0 { self.leave(Done::Restart); self.bare = true; return Ok(()); } // level chosen in the Restart Level window: state 2 looks first and leaves everything as it stands
        if self.st >= 0 && !self.b.out.is_some_and(|o| o <= 0) { self.idx += 1; f.menu_at += 1; if f.menu_at == 69 { self.card = self.after; self.after = f.load_card(); self.back = !self.back; } if f.menu_at == 120 { f.menu_at = 60; } } // 100071e0, 10008140: a new picture every 60 ticks, also while the screen is left; the first one is loaded twice and so stays twice as long
        if let Some(o) = &mut self.b.out { self.b.sparks.clear(); *o -= 8; if *o <= -8 * match self.go { Done::Start | Done::Idle => 6, Done::Restart => 7, _ => 2 } { self.b.done = Some(self.go); } return Ok(()); }
        if self.st < 0 { if self.b.n == 55 { self.st = 0; } return Ok(()); } // state 10: MENU1 is read at five sectors a tick (00403f00), and picture 0xf8, which ends at byte 538832, has to be in: 53 ticks
        let ok = k.jump_pressed || k.start_pressed; if self.st < 4 { self.hercules(f); }
        if rand(100) < 7 { let i = rand(24) as u32; let t = self.b.t.clone(); let n = 0xf8 + rand(3); self.b.spark(n, (t.s32(0x100242e8 + i * 8) - 0x98 + self.ox) as f64, (t.s32(0x100242ec + i * 8) - 0x84 + self.oy) as f64, 0, 128); }
        if !self.live { if ok { self.open(f); } return Ok(()); }
        self.idle += 1; if self.idle == 900 { self.leave(Done::Idle); return Ok(()); } if held(k) { self.idle = 0; } else { self.wait = 0; }
        if self.wait != 0 { self.wait -= 1; }
        else if k.up && self.pick != 0 { self.pick -= 1; self.wait = 15; f.sfx(0x301); } else if k.down && self.pick < if f.flags & 0x80000000 != 0 { 3 } else { 2 } { self.pick += 1; self.wait = 15; f.sfx(0x300); }
        if ok { f.sfx(0x302); if self.pick == 2 { self.b.done = Some(Done::Exit); } else { self.leave([Done::Start, Done::Passwords, Done::Exit, Done::Cheats][self.pick as usize]); } }
        Ok(())
    }
    fn paint(&mut self, f: &Flow) {
        let out = self.b.out; if out.is_some_and(|o| o < 0) || self.b.n < if self.quick { 1 } else { 2 } { return; } if !self.live { let p = self.logo.clone(); self.b.picture(&p, 0, 0); } if self.st < 0 { return; } let b = out.map_or(128, |o| o.min(128)); let at = f.menu_at; let (ox, oy) = (self.ox, self.oy); let bare = self.quick && self.b.n < 2;
        if !bare && !self.bare { let p = self.cards[if at > 59 && at < 69 && !self.back { self.after } else { self.card }].clone(); self.b.picture(&p, ox, oy); } // the 9 ticks of the change: both pictures are drawn, without brightness, and the one in the second place covers the other
        for (i, m) in MUSES.iter().enumerate() { let n = self.pose(i); self.b.put(n, (ox + m.2) as f64, (oy + m.3 - 12) as f64, Put { b: 0, mix: 0, turn: m.4, ..Default::default() }); } // their shadows
        if self.st < 4 { self.b.put(self.hero, self.hx as f64, self.hy as f64, Put::default()); } for i in [0, 1, 4, 3, 2] { let n = self.pose(i); self.b.put(n, (ox + MUSES[i].2) as f64, (oy + MUSES[i].3) as f64, Put::default()); }
        let l = [1, self.pick + 2]; let l = &l[..if bare { 1 } else { 2 }]; for n in l { self.b.put(*n, (ox + 2) as f64, (oy + 2) as f64, Put { b: if out.is_none_or(|o| o > 128) { 128 } else { b * 2 }, mix: SUB, ..Default::default() }); } for n in l { self.b.put(*n, ox as f64, oy as f64, Put { b, mix: ADD, ..Default::default() }); } self.b.shine(); // the shadows get twice the light only while the screen fades (10007510, state 5)
    }
}

const VASES: [(i32, i32); 4] = [(-85, 0x1e3), (-18, 0x121), (45, 0x182), (109, 0xc0)];
fn hint_of(l: i32) -> Option<i32> { Some(match l { 1 => 9, 2 => 10, 3 => 12, 5 => 18, 6 => 14, 7 => 8, 8 => 15, 9 => 16, 10 => 9, 11 => 9, 12 => 17, _ => return None }) }
const REFUSALS: [i32; 5] = [7, 20, 6, 21, 19];
#[derive(Clone, Copy, PartialEq, Debug)]
enum Meg { In, Hands, Hello, Wait, Idle, More, Rest, Hint, Chat, Shrug, Spin, Turn, Step, Face, Lose, Win }
struct Moves { point: Vec<i32>, up: Vec<i32>, down: Vec<i32>, turn: Vec<i32>, idle: Vec<i32>, more: Vec<i32>, rest: Vec<i32>, shrug: Vec<i32>, to_left: Vec<i32>, to_right: Vec<i32> }
/// 1000f460 the screen, 1000d910 Meg, who turns four vases
pub struct Password { b: Base, back: Bytes, l: Rc<Moves>, x: f64, n: i32, flip: bool, col: i32, v: [i32; 4], dy: [f64; 4], s: Meg, i: i32, c: i32, lag: i32, half: [bool; 3], bump: i32, made: i32, stops: [HashSet<i32>; 4], heard: Keys, left: bool, view: Option<Bytes>, result: Option<i32>, quit: bool, way_left: bool, dir: i32, hit: bool, keep: bool, level: i32, part: i32 }
impl Password {
    pub fn new(f: &mut Flow) -> Res<Password> {
        let mut b = Base::new(f, Kind::Password, "PSWD", "PSWD")?; b.keys = ["charge", "jump"]; let back = b.shot("PSWD")?; let t = b.t.clone(); let l = |a| list(&t, a);
        let l = Rc::new(Moves { point: l(0x10025890), up: l(0x100258b0), down: l(0x10025900), turn: l(0x10025950), idle: l(0x10025968), more: l(0x100259b8), rest: l(0x100259d0), shrug: l(0x100259e8), to_left: l(0x10025860), to_right: l(0x10025878) });
        let stops = std::array::from_fn(|c| std::iter::once(89).chain((0..42).map(|i| password(&t, i)[c])).collect()); // the symbols that occur in passwords
        Ok(Password { b, back, l, x: -188.0, n: 2, flip: false, col: 1, v: f.last_code.unwrap_or([24; 4]), dy: [0.0; 4], s: Meg::In, i: 0, c: 0, lag: 15, half: [false; 3], bump: 0, made: 0, stops, heard: Keys::default(), left: false, view: None, result: None, quit: false, way_left: false, dir: 0, hit: false, keep: false, level: 0, part: 0 })
    }
    fn go(&mut self, s: Meg) { self.s = s; self.i = 0; self.c = 0; }
    fn walk(&self, n: i32) -> f64 { self.b.t.u32((0x100257e8 + n * 4) as u32) as f64 / 65536.0 }
    fn ready_at(&mut self, i: i32) { self.go(Meg::Wait); self.i = i; }
    fn ready(&mut self) { self.ready_at(self.l.point.len() as i32 - 1); }
    fn tape(&mut self, f: &mut Flow, l: &[i32]) -> bool { self.n = at(l, self.i) + 0x20; self.i += 1; while at(l, self.i) == 999 { f.sfx(at(l, self.i + 1)); self.i += 2; } self.i < l.len() as i32 } // 999 = a sound
    fn stride(&mut self, way: f64) -> i32 { self.n += 1; self.x += way * self.walk(self.n); self.n }
    fn acts(&mut self, f: &mut Flow, k: &Keys) -> Res<()> {
        let l = self.l.clone(); let t = if self.left { 10 } else { 60 }; let len = |v: &Vec<i32>| v.len() as i32;
        match self.s {
            Meg::In => { self.x += self.walk(self.n); self.n += 1; if self.n == 0x16 && self.i == 0 { self.n = 9; self.i = 1; } else if self.n == 0x1d { self.n = 0xa7; self.go(Meg::Hands); } return Ok(()); }
            Meg::Hands => { self.n += 1; if self.n == 0xab { self.b.say(f, 0); self.go(Meg::Hello); } return Ok(()); }
            Meg::Hello => { self.n = self.b.mouth() + 0x2d; if self.b.talk.is_none() { self.ready(); } return Ok(()); }
            Meg::Wait => { let c = self.col as usize; self.x = if self.left { [-30.0, 35.0, 99.0].get(c).copied().unwrap_or(self.x) } else { [self.x, -77.0, -12.0, 53.0][c] }; self.flip = self.left; if self.i < len(&l.point) { self.n = at(&l.point, self.i) + 0xa6; self.i += 1; self.c = 0; } self.c += 1; if self.c >= t { self.n = 0x21; self.go(Meg::Idle); } }
            Meg::Idle => if !self.tape(f, &l.idle) { self.go(Meg::More); },
            Meg::More => { if !self.tape(f, &l.more) { self.i = 1; } self.c += 1; if self.c > 59 { if self.left { self.hint(f); } self.go(Meg::Rest); } }
            Meg::Rest => { if self.left { if let Some(t) = &mut self.b.talk { t.end += 1; } } /* her count of the line only starts afterwards */ if !self.tape(f, &l.rest) { self.go(if self.left { Meg::Chat } else { Meg::Hint }); } }
            Meg::Hint => { self.hint(f); self.go(Meg::Chat); }
            Meg::Chat => { self.n = self.b.mouth() + 0x2d; if self.b.talk.is_none() { self.go(Meg::Idle); } }
            Meg::Shrug => { let s = at(&l.shrug, self.i); self.n = s + 0x20; if s != 9 || !if self.way_left { k.left } else { k.right } { self.i += 1; } if self.i >= len(&l.shrug) { self.ready(); } return Ok(()); }
            Meg::Spin => { // states 8 (down) and 9 (up): one symbol every second tick, up to the next symbol that passwords use
                let s = if self.dir > 0 { &l.up } else { &l.down }; if self.i >= len(s) || self.hit { if k.punch || k.sword { self.spin(f, if k.punch { 1 } else { -1 }, true); } else { self.ready(); } return Ok(()); }
                self.n = at(s, self.i) + 0xa6; self.i += 1; if self.i & 1 == 0 { let c = self.col as usize; let d = if self.left { -self.dir } else { self.dir }; let mut v = self.v[c] + d; if d > 0 && v > 91 { v = 4; } if d < 0 && v < 5 { v = 92; } self.v[c] = v; self.hit = self.stops[c].contains(&v); } return Ok(());
            }
            Meg::Turn => { if self.i < len(&l.turn) { self.n = at(&l.turn, self.i) + 0xa6; self.i += 1; } else { self.go(Meg::Step); self.n = if self.keep { 2 } else { 12 }; } return Ok(()); }
            Meg::Step => { let way = if self.left { -1 } else { 1 }; let n = self.stride(way as f64); if self.keep && n == 0x1a { self.col += way; } if n == 0x1d { if self.keep { self.ready_at(0); } else { self.go(Meg::Face); } } return Ok(()); }
            Meg::Face => { let s = if self.left { &l.to_right } else { &l.to_left }; if self.left { self.flip = false; } if self.i < len(s) { self.n = at(s, self.i) + 0x1c; self.i += 1; } else { self.col += if self.left { 1 } else { -1 }; self.left = !self.left; self.ready_at(0); } return Ok(()); }
            Meg::Lose => { self.c += 1; if self.c == 1 { f.last_code = None; let busy = self.b.talk.is_some(); let n = REFUSALS[rand(5) as usize]; self.b.say(f, n); if busy { self.b.talk = None; } /* Speech_Play refuses while she speaks: nothing to wait for */ } if self.c < 3 { return Ok(()); } self.n = self.b.mouth() + 0x2d; if self.b.talk.is_none() && self.b.out.is_none() { self.b.out = Some(128); } return Ok(()); }
            Meg::Win => return self.win(f),
        }
        self.input(f, k); Ok(())
    }
    fn hint(&mut self, f: &mut Flow) { let n = 1 + f.line % 5; f.line += 1; self.b.say(f, n); }
    fn spin(&mut self, f: &mut Flow, dir: i32, again: bool) { self.dir = if again && self.left { -dir } else { dir }; self.hit = false; f.sfx_at(0x4311, Who::Spot(VASES[self.col as usize].0 as f64, 0.0, 0.0)); self.go(Meg::Spin); } // punch turns up and sword down, the other way round when she faces left
    fn input(&mut self, f: &mut Flow, k: &Keys) { // 1000d720 facing right, 1000d4b0 facing left: later keys win
        let l = self.left; if k.jump_pressed || k.start_pressed { let n = self.lookup(f); if n == -1 { self.go(Meg::Lose); } else if n < 100 { self.go(Meg::Win); self.level = n; } else { f.sfx(0x302); } }
        if k.left_pressed && (l || self.col != 0) { self.b.hush(f); f.sfx(0x301); self.keep = l; if l && self.col == 0 { self.way_left = true; self.go(Meg::Shrug); } else { self.go(Meg::Turn); } }
        if k.right_pressed { self.b.hush(f); f.sfx(0x300); self.keep = !l; if self.col > 2 { self.way_left = false; self.go(Meg::Shrug); } else { self.go(Meg::Turn); } }
        if k.up_pressed || k.down_pressed { self.b.hush(f); self.spin(f, if k.up_pressed && !(k.down_pressed && !l) { 1 } else { -1 }, false); }
    }
    fn lookup(&mut self, f: &mut Flow) -> i32 { // 1000cd30: rows 36 to 41 are cheat codes, which work in pairs
        let t = self.b.t.clone(); let Some(i) = (0..42).find(|n| password(&t, *n) == self.v) else { return -1 }; let l = t.s32(PASS + i as u32 * 24 + 16); let h = &mut self.half;
        if l == 100 || l == 102 || l == 104 { h[(l - 100) as usize / 2] = true; return l; }
        if l == 101 && h[0] { f.flags |= 0x80000000; f.cheat_mode = 0; return l; } if l == 103 && h[1] { f.flags |= 0x80000000; f.cheat_mode = 1; return l; } if l == 105 && h[2] { f.flags |= 0x80000008; f.mode = 3; return 1; }
        f.difficulty = t.s32(PASS + i as u32 * 24 + 20); f.last_code = Some(password(&t, i)); l
    }
    fn start(&mut self, f: &mut Flow, l: i32) { self.result = Some(l); self.n = 0x33; if self.b.talk.is_some() { self.b.hush(f); } else if let Some(h) = hint_of(l) { self.b.say(f, h); } if let Some(t) = &mut self.b.talk { t.end -= 2; } self.part = 0; }
    fn add(&mut self, mut s: Spark) { if self.made > 63 { return; } self.made += 1; self.glow(&mut s); if s.b > 0 { self.b.sparks.push(s); } } // the list 1002a288 has 64 places and 1000d290 never gives one back; Meg makes them in front of their turn, so they move at once
    fn ring(&mut self, f: &mut Flow, i: usize) { let x = VASES[i].0 as f64; self.add(Spark { n: 0xb6, x, y: self.dy[i] - 18.0, z: 0, b: 255, turn: 0, ring: true }); f.sfx_at(0x4316, Who::Spot(x, 0.0, 0.0)); self.part = i as i32 + 1; self.c = 0; }
    fn win(&mut self, f: &mut Flow) -> Res<()> { // states 24 and 25: the vases rise one by one, then a picture of the level
        if self.result.is_none() { self.start(f, self.level); } let t = self.c; if self.b.talk.is_some() { self.n = self.b.mouth() + 0x3c; } if self.part == 0 { self.ring(f, 0); return Ok(()); }
        let up = self.part.min(4) as usize; for i in (0..up).rev() { // 1000d380: every fifth turn of a vase makes a sparkle
            if self.bump + 1 < 8 { self.bump += 2; } else { self.bump = 0; let n = 0xb6 + rand(3); let x = (VASES[i].0 + rand(24) - 12) as f64; let y = self.dy[i] - 2.0 - rand(12) as f64; let b = rand(128); let turn = rand(1024); self.add(Spark { n, x, y, z: 0, b, turn, ring: false }); } self.v[i] += 1; if self.v[i] > 91 { self.v[i] = 4; }
        }
        if self.part < 7 { for i in 0..up { self.dy[i] -= if i as i32 == self.part - 1 && t < 16 { t as f64 / 16.0 } else { js::sin(((t + [0, 4, -8, -4][i]) & 15) as f64 / 8.0 * std::f64::consts::PI) / 2.0 }; } }
        self.c += 1; if self.part < 4 { if self.c > 32 { self.ring(f, self.part as usize); } } else if self.part == 4 { if self.b.talk.is_none() && self.c > 47 { self.part = 5; self.c = 0; } }
        else if self.part == 5 { self.part = 6; }
        else if self.part == 6 { if self.c < 22 { return Ok(()); } /* 41 sectors, five a tick, and 12 ticks until the file counts as closed (00403f00) */ let n = format!("PSWD\\LEV{}", self.result.unwrap_or(0)); self.b.colours(&n)?; self.view = Some(self.b.shot(&n)?); self.part = 7; self.c = 0; }
        else if self.b.out.is_none() && self.c > 60 { self.b.out = Some(128); }
        Ok(())
    }
}
impl Screen for Password {
    based!();
    fn glow(&mut self, s: &mut Spark) { let odd = self.b.n & 1 != 0; if s.ring { s.b -= 4; if odd { s.n += 1; if s.n == 0xc0 { s.n = 0xb6; } } return; } if odd && s.n > 0xb6 { s.n -= 1; } s.b -= 2; s.x += drift(s.y); s.y += 1.0; s.turn += 1; } // 1000d440, 1000d290
    fn update(&mut self, f: &mut Flow, k: &Keys) -> Res<()> { // Meg is a thing and moves before the screen itself reads the pad, so she hears the keys of the tick before
        if !self.b.out.is_some_and(|o| o < 0) { let h = self.heard; self.acts(f, &h)?; } self.heard = *k;
        if let Some(o) = &mut self.b.out { *o -= if self.view.is_some() { 4 } else { 8 }; if *o < 0 { if *o <= if self.result.is_none() { -24 } else if self.view.is_none() { -64 } else if self.quit { -36 } else { -32 } { self.b.done = Some(self.result.map_or(Done::Menu, Done::Level)); } return Ok(()); } } else { self.b.fade = 128.min(self.b.fade + 16); } // states 10 and 0xfffe follow, without a picture; to a level it goes through the menu (1, 0xfffe) and 100164b0 (0x28, 0x29, 100)
        if !held(k) { self.lag = 0; } if self.lag != 0 { self.lag -= 1; } else if k.charge && !self.quit && (self.view.is_some() || self.b.out.is_none()) { self.quit = true; f.sfx(0x303); self.b.hush(f); self.b.out = Some(if self.view.is_some() { -4 } else { self.b.fade }); }
        Ok(())
    }
    fn paint(&mut self, _: &Flow) {
        let out = self.b.out; if out.is_some_and(|o| o < -8) { return; } if let Some(v) = &self.view { if out.is_none() || self.quit { self.b.picture(v, 0, 0); } return; } // the picture of the level covers everything, then black. The rippling net over it (100025c0) goes through call 90 of HERCULES.EXE, which draws nothing (0040ac40)
        if self.b.n != 0 { self.b.picture(&self.back, 0, 0); } /* not yet in the tick that makes the figures */ for (i, (x, base)) in VASES.iter().enumerate() { self.b.put(self.v[i] + base, *x as f64, -2.0 + self.dy[i], Put::default()); } self.b.shine(); self.b.put(self.n, js::i(self.x) as f64, 93.0, Put { flip: self.flip, ..Default::default() }); let b = out.map_or(self.b.fade, |o| o.max(0)); self.b.text(1, 16.0, 108.0, b, 0, 1.0, 1);
    }
}

/// 100016f0: Left, Up and Down switch the three cheats, Right chooses the level; the smaller screen only has the level (Up and Down)
pub struct Cheat { b: Base, back: Bytes, small: bool, row: i32, ready: bool, leave: bool }
impl Cheat {
    pub fn new(f: &mut Flow) -> Res<Cheat> { let mut b = Base::new(f, Kind::Cheat, "CHEAT", "CHEATS")?; b.keys = ["", "start"]; Ok(Cheat { back: b.shot("CHEAT")?, b, small: f.cheat_mode != 0, row: 0, ready: false, leave: false }) }
    fn at(&self, o: i32) -> i32 { self.b.t.s32((if self.small { 0x10022080 } else { 0x10022030 } + self.row * 8 + o) as u32) }
}
impl Screen for Cheat {
    based!();
    fn update(&mut self, f: &mut Flow, k: &Keys) -> Res<()> {
        if self.leave { if self.b.fade <= -80 { self.b.done = Some(Done::Level(self.at(4))); } self.b.fade -= 16; return Ok(()); } /* black: 0xfffe here and in the menu, then 0x28, 0x29 and 100 of 100164b0 */ if self.b.fade < 128 { self.b.fade += 16; return Ok(()); }
        if !self.ready { self.ready = true; return Ok(()); } // state 0 ends in a tick of its own
        if k.start_pressed { self.leave = true; }
        if self.small { if k.down_pressed { self.row += 1; f.sfx(0x301); } if k.up_pressed { self.row -= 1; f.sfx(0x300); } }
        else { for (on, b) in [(k.up_pressed, 8), (k.left_pressed, 0x10), (k.down_pressed, 0x800000)] { if on { f.flags ^= b; f.sfx(0x302); } } if k.right_pressed { self.row += 1; f.sfx(0x301); } }
        self.row = (self.row + 10) % 10; Ok(())
    }
    fn paint(&mut self, f: &Flow) { // 10001300
        if self.b.n == 0 || self.b.fade < -16 { return; } let b = self.b.fade.max(0); let g = f.flags; self.b.picture(&self.back, 0, 0); let l = if self.small { vec![0x13, 0x1d, self.at(0)] } else { vec![0x11, self.at(0), if g & 8 != 0 { 1 } else { 4 }, if g & 0x10 != 0 { 2 } else { 5 }, if g & 0x800000 != 0 { 3 } else { 6 }] };
        for n in &l { self.b.put(*n, 1.0, 1.0, Put { b: b * 2, mix: SUB, ..Default::default() }); } for n in &l { self.b.put(*n, 0.0, 0.0, Put { b, ..Default::default() }); }
    }
}

/// Story_Seq*: a picture, a muse and the level's title; no button skips it
pub struct Story { b: Base, c: Stage, level: i32, back: Bytes, l: Vec<i32>, first: i32, muse: i32, ink: i32, end: Option<i32> }
impl Story { pub fn new(f: &mut Flow, level: i32) -> Res<Story> { let c = f.files.plan.stage(level).cloned().ok_or("This level is not in story.txt")?; let mut b = Base::new(f, Kind::Story, "LOADLEV", &c.pic)?; b.n = -1; let mut l = list(&b.t, 0x10025f50); l.extend([11, 12, 13, 14, 15]); let first = if c.title_pic == 16 { 0 } else { 1 }; Ok(Story { back: b.shot(&c.pic)?, b, c, level, l, first, muse: 1 + first, ink: 0, end: None }) } }
impl Screen for Story {
    based!();
    fn update(&mut self, _: &mut Flow, _: &Keys) -> Res<()> { // 10012810: a step every other tick, from the second on; three of the cards look for the end after the step, not before
        let n = self.b.n; if let Some(e) = self.end { if n - e == 5 { self.b.done = Some(Done::Level(self.level)); } return Ok(()); } let (i, l) = (n >> 1, self.l.len() as i32); if i != 0 && i <= l { self.muse = at(&self.l, i - 1) + self.first; } if n > 18 { self.ink = 128.min(self.ink + 8); } if n > 2 * l + if [5, 6, 11].contains(&self.level) { 1 } else { 2 } { self.end = Some(n); } Ok(())
    }
    fn paint(&mut self, _: &Flow) {
        let c = &self.c; if let Some(e) = self.end { if self.b.n == e { self.b.picture(&self.back, 0, 0); } return; } /* the figures go first, then 0xfffe, 0xfffd and 100164b0 take five black ticks */ if self.b.n > 0 { self.b.picture(&self.back, 0, 0); } // states 0xffff and 1 leave it out
        self.b.put(self.muse, c.at[0], c.at[1], Put { flip: c.flip, ..Default::default() }); self.b.text(c.title_pic, c.title[0], c.title[1], self.ink, 0, 1.0, if self.level == 9 { 1 } else { 2 });
    }
}

/// 10001a70: C1 to C31, two seconds each; the easy game first shows ENDEASY for ten
pub struct Credits { b: Base, back: Bytes, i: i32, c: i32, leave: bool }
impl Credits {
    pub fn new(f: &mut Flow) -> Res<Credits> { let mut b = Base::new(f, Kind::Credits, "CREDITS", "")?; b.keys = ["start", "start"]; let easy = f.difficulty == 0; let mut c = Credits { b, back: Bytes::new(vec![]), i: if easy { 0 } else { 1 }, c: if easy { -240 } else { 0 }, leave: false }; c.next()?; Ok(c) }
    fn next(&mut self) -> Res<()> { let n = if self.i != 0 { format!("C{}", self.i) } else { "ENDEASY".into() }; self.back = self.b.shot_of(&n, SHOTS2)?; Ok(()) }
}
impl Screen for Credits {
    based!();
    fn update(&mut self, f: &mut Flow, k: &Keys) -> Res<()> {
        if self.leave { if self.b.fade < -32 { self.b.done = Some(Done::Menu); } self.b.fade -= 16; return Ok(()); } /* 0xfffe, then 0xce and 0xf0 of 100164b0 */ if k.start_pressed && (self.c != -1 || self.i == 0) { f.sfx(0x303); self.leave = true; return Ok(()); }
        if self.i < 2 { self.b.fade = 128.min(self.b.fade + 16); } self.c += 1; if self.c == 0 && self.i != 0 { self.next()?; } if self.c <= 60 { return Ok(()); } self.i += 1; if self.i == 29 { self.i = 30; } if self.i < 32 { self.c = -22; } else { self.leave = true; } // the old picture stays for the 21 ticks in which the next one is read, five sectors a tick (00403f00), and one more
        Ok(())
    }
    fn paint(&mut self, _: &Flow) { if self.b.fade >= -16 { self.b.picture(&self.back, 0, 0); } }
}

/// Lettering of the levels (10002450): a line of capitals from the panel picture; '\' is the question mark
pub fn write(px: &mut [u8], pal: &Palette, panel: &Bytes, t: &Tables, s: &str, mut x: i32, y: i32, faint: bool) {
    for ch in s.bytes() {
        let n = (ch as u32).wrapping_sub(1) & 31; if n == 31 { x += 16; continue; } let a = 0x1004d760 + n * 3; let (u, v, w) = (t.byte(a), t.byte(a + 1), t.byte(a + 2)); hd::parts(panel, &pal.rgb, &[[x, y, u, v, w, 18]], if faint { hd::Op { mix: 0, light: 128 } } else { hd::SOLID });
        for j in 0..18 { for i in 0..w { let c = panel.or0(((v + j) * 256 + u + i) as usize); if c != 0 && x + i < W { if let Some(q) = px.get_mut(((y + j) * W + x + i) as usize) { *q = if faint { pal.blend.or0(c as usize * 256 + *q as usize) } else { c }; } } } } x += w;
    }
}
/// Width of such a line
pub fn width(t: &Tables, s: &str) -> i32 { s.bytes().map(|c| match (c as u32).wrapping_sub(1) & 31 { 31 => 16, n => t.byte(0x1004d760 + n * 3 + 2) }).sum() }
/// Stands in for film 22, during which jump means "go on" (state 200 of 100164b0), when there are no films
pub struct Continue { b: Base }
impl Continue { fn new(f: &Flow, pal: Rc<Palette>) -> Continue { Continue { b: Base { kind: Kind::Continue, arc: f.files.arc.clone(), t: f.files.title.clone(), rgb: pal.rgb.clone(), pal, keys: ["start", "jump"], bank: None, px: vec![], n: 0, fade: 0, sparks: vec![], done: None, talk: None, lip: 0, out: None } } } }
impl Screen for Continue {
    based!();
    fn step(&mut self, f: &mut Flow, k: &Keys) -> Res<()> { self.update(f, k) }
    fn update(&mut self, _: &mut Flow, k: &Keys) -> Res<()> { if k.jump_pressed { self.b.done = Some(Done::On); } else if k.charge_pressed { self.b.done = Some(Done::Over); } /* 00401f60: both end the film, only jump goes on; Esc does nothing (10009980) */ else { self.b.n += 1; if self.b.n > 540 { self.b.done = Some(Done::Over); } } Ok(()) }
    fn paint(&mut self, f: &Flow) { write(&mut self.b.px, &self.b.pal, &f.panel, &f.files.eng1, "CONTINUE \\", 85, 100, self.b.n & 16 != 0); }
}

#[derive(Clone, Copy)]
struct Letter { st: i32, f: i32, x: f64, y: f64, z: i32, vx: f64, vy: f64, tx: f64, ty: f64, c: i32, seen: bool }
struct Pot { f: i32, lo: i32, hi: i32, goal: i32, plain: bool, x: i32, z: i32, st: i32, c: i32 }
struct Horse { st: i32, f: i32, y: i32 }
struct God { st: i32, f: i32, x: i32, y: i32, i: i32, near: bool }
struct Hero { st: i32, f: i32, x: i32, flip: bool, i: i32, d: i32, c: i32 }
struct Life { st: i32, x: f64, y: f64, vx: f64, vy: f64, f: i32, b: i32, new: bool, thin: bool }
/// 1001c500: first page letters, coins and rating; second page the next password when all four vases were found
pub struct Tally { b: Base, back: Bytes, s: Stat, first: [i32; 8], per: [i32; 8], page: i32, st: i32, all: bool, coins: i32, rating: i32, extra: bool, l: [Letter; 8], lz: i32, tz: i32, cz: i32, coin_z: i32, gone: i32, after: i32, bonus: i32, bb: i32, horse: Horse, goat: i32, asleep: bool, cs: i32, shown: i32, god: God, hero: Hero, stand: i32, col: i32, rt: i32, coin: i32, life: Option<Life>, gap: i32, end: i32, rest4: i32, count: i32, pots: Vec<Pot> }
impl Tally {
    pub fn new(f: &mut Flow, mut s: Stat) -> Res<Tally> {
        let mut b = Base::new(f, Kind::Tally, "TALLY", "TALLYUP")?; b.keys = ["jump", "jump"]; let back = b.shot("T007")?; let t = b.t.clone(); let words = |a: u32| -> [i32; 8] { std::array::from_fn(|i| t.s32(a + i as u32 * 4)) }; let first = words(0x100265d8); let per = words(0x100265f8);
        if f.flags & 0x800000 != 0 { s.vases = 15; } let (coins, rating) = (Self::coins(&s), Self::rating(&s)); let extra = rating > [40, 60, 80][f.difficulty as usize] && s.lives < 9;
        let none = [6, 7, 11].contains(&f.level); let l = std::array::from_fn(|i| { let x = (rand(320) - 160) as f64; let y = (rand(256) - 128) as f64; Letter { st: if none { 12 } else { 0 }, f: first[i], x, y, z: 1000, vx: 0.0, vy: 0.0, tx: (i as i32 * 32 - 112) as f64, ty: -42.0, c: 0, seen: false } }); // the three levels without letters go straight to the coins
        Ok(Tally { b, back, first, per, page: 1, st: 0, all: s.letters == 0xff, s, coins, rating, extra, l, lz: 1000, tz: 1000, cz: 1000, coin_z: 0, gone: 0, after: 0, bonus: 99, bb: 0, horse: Horse { st: 2, f: 0x21c, y: -350 }, goat: 0x1eb, asleep: true, cs: 2, shown: 0, god: God { st: 1, f: 0x335, x: -200, y: -32, i: 0, near: false }, hero: Hero { st: 1, f: 0x229, x: -85, flip: false, i: 0, d: 0, c: 0 }, stand: 0x17, col: 0, rt: -9, coin: 0, life: None, gap: 0, end: 0, rest4: 0, count: 0, pots: vec![] })
    }
    fn share(s: &Stat) -> i32 { if s.total != 0 { (s.coins as f64 * 100.0 / s.total as f64).floor() as i32 } else { 0 } }
    pub fn coins(s: &Stat) -> i32 { Self::share(s).min(100) }
    pub fn rating(s: &Stat) -> i32 { (50 + (Self::share(s) >> 1) - 25 * s.deaths).clamp(0, 100) }
    fn second(&mut self, f: &mut Flow) {
        self.gap = 1; self.page = 2; self.st = 0; self.b.fade = 0; self.b.sparks.clear(); self.b.keys = ["jump", "start"]; self.count = 0; let c = f.next_code;
        self.pots = (0..4).map(|i| { let lo = [0x18e, 0xcc, 0x12d, 0x6b][i]; let mut n = c[i] + [0x14a, 0x88, 0xe9, 0x27][i]; if n < lo { n += 0x5c; } Pot { f: n, lo, hi: [0x1e5, 0x123, 0x184, 0xc2][i], goal: c[i] + POTS[i], plain: c[i] == 4, x: i as i32 * 60 - 90, z: 1000, st: 0, c: 0 } }).collect();
    }
    fn spark(&mut self, n: i32, x: f64, y: f64, z: i32) { if self.st != 4 { let b = self.b.fade; self.b.spark(n, x, y, z, b); } }
    fn vases(&mut self, f: &mut Flow) { // 1001bcf0, 1001ac90
        self.count += 1; for i in 0..4 {
            let who = Who::Thing(Id(i as u32)); let before = if i > 0 { self.pots[i - 1].st > 4 } else { true }; let p = &mut self.pots[i]; let x = i as i32 * 60 - 90;
            if p.st == 0 && self.count > if i > 0 { i as i32 * 10 } else { 1 } { p.st = 2; f.sfx(0x318); } if p.st == 2 || p.st == 4 { p.f += 1; if p.f > p.hi { p.f = p.lo; } }
            if p.st == 2 { if p.z <= 0 { p.z = 0; p.st = 4; f.sfx_at(0x4319, who); } else { p.z -= 100; } }
            else if p.st == 4 { if before && p.f == p.goal { p.st = 5; p.c = 32; let plain = p.plain; f.sfx_at(-0x319, who); f.sfx(0x31a); if i == 3 { f.sfx(0x31e); } if !plain { for _ in 0..5 { let n = 0x23f + rand(3); let x = x + rand(32) - 16; let y = rand(32) - 40; self.spark(n, x as f64, y as f64, 0); } } } } // 1001ac10: none for symbol 4
            else if p.st == 5 { let c = p.c; p.c -= 1; if c == 0 { p.st = 6; } if rand(20) == 0 { let n = 0x23f + rand(3); let x = x + rand(32) - 16; let y = rand(4); self.spark(n, x as f64, y as f64, 0); } }
        }
    }
    fn word(&mut self) { if self.bonus == 1 { if self.bb < 128 { self.bb += 16; } else { self.bonus = 2; } } else if self.bonus == 2 && self.gone == 8 { self.bonus = 3; } else if self.bonus == 3 { self.bonus = 4; } } // 1001b710: seen once more, 4 higher, before it goes
    fn pegasus(&mut self, f: &mut Flow) { let u = &mut self.horse; if u.st == 2 { if u.y < 106 { u.y += 8; } else { u.y = 106; u.st = 3; f.sfx_at(0x431f, Who::Spot(-125.0, 0.0, 0.0)); } } else if self.b.n & 1 != 0 { u.f += 1; if if u.st == 3 { u.f == 0x229 } else { u.f == 0x21c } { u.f = 0x20b; u.st = 4; } } } // 1001a630
    fn money(&mut self, f: &mut Flow) { // 1001a3a0
        if self.cs == 3 { if self.extra { f.sfx(0x31d); let vx = (rand(8) - 5) as f64; self.life = Some(Life { st: 1, x: 80.0, y: 60.0, vx, vy: -10.0, f: 0x24d + rand(8), b: 128, new: true, thin: false }); } self.cs = 4; } if self.cs == 4 { if self.extra && self.hero.st == 1 { self.hero.st = 5; } return; }
        if self.cs != 1 || self.cz > 0 { return; } if self.shown < self.coins { if self.shown % 10 == 0 { f.sfx(0x31b); } self.shown += 1; }
        if self.shown == self.coins && self.cz == 0 { let r = self.rating; self.hero.f = 3; self.hero.st = 2; self.cs = 3; self.b.say(f, if r < 10 { 22 } else if r < 20 { 26 } else if r < 40 { 28 } else if r < 60 { 34 } else if r < 80 { 33 } else if r < 100 { 27 } else { 31 }); }
    }
    fn hermes(&mut self) { // 1001beb0: flies in when all letters are there, turns round once and flies on
        let t = self.b.t.clone(); let p = &mut self.god; if p.st == 1 || p.st == 4 && p.x >= 200 { return; } let fly = p.st != 3; if fly { p.f = t.s32((0x10026618 + p.i * 4) as u32); p.i = (p.i + 1) % 4; }
        let (ox, oy) = self.b.bank.as_ref().and_then(|b| b.frame(p.f)).map_or((0, 0), |f| (f.ox, f.oy)); let (px, py) = (p.x, p.y); let x = px + ox + rand(16) - 8; let y = py + oy + rand(16) - 8; self.spark(0x23f, x as f64, y as f64, 0); let p = &mut self.god; p.x += 3; p.near = fly;
        if !fly { p.f = t.s32((0x10026630 + p.i * 8) as u32); p.near = t.u32((0x10026634 + p.i * 8) as u32) < 50; let e = t.s16((0x10026638 + p.i * 8) as u32); p.i += 1; if e == -1 { p.i = 0; } }
        if p.st == 2 && p.x > -128 { p.st = 3; p.i = 0; } else if p.st == 3 && p.x > 64 && p.f == 0x335 { p.st = 4; p.i = 0; }
    }
    fn goats(&mut self, f: &mut Flow) { if self.asleep { if rand(100) < 11 { self.asleep = false; } } else { self.goat += 1; if self.goat == 0x1f7 { self.goat = 0x1eb; self.asleep = true; if rand(100) < 25 { f.sfx_at(0x4320, Who::Spot(110.0, 0.0, 0.0)); } } } } // 1001a180
    fn act(&mut self, base: i32, a: i32, again: i32, dx: i32) { let t = &self.b.t; let h = &mut self.hero; let s8 = |n: i32| t.byte((a + n) as u32) as i8 as i32; if h.d < 1 { h.f = base + s8(h.i); h.d = s8(h.i + 1); h.i += 2; if s8(h.i) == -1 { h.i = again; } } else { h.d -= 1; } h.x += if h.flip { -dx } else { dx }; } // 10005cc0
    fn turn_to(&mut self, st: i32, f: i32) { let h = &mut self.hero; h.st = st; h.i = 0; h.d = 0; h.f = f; }
    fn hercules(&mut self, f: &mut Flow) { // 1001a7c0
        let odd = self.b.n & 1 != 0; let st = self.hero.st;
        if st == 1 || st == 9 { self.act(0x229, 0x10023270, 0, 0); }
        else if st == 2 { self.hero.st = 3; } else if st == 3 { if odd { self.stand += 1; let h = &mut self.hero; h.f += 1; if h.f == 8 { f.sfx_at(0x4321, Who::Hero); } if h.f == 0xf { f.sfx_at(0x430f, Who::Hero); } if h.f == 0x16 { h.st = 1; h.f = 0x229; self.stand = 0x17; self.col = 1; } } }
        else if st == 5 { self.turn_to(6, 0x229); self.hero.c = 0; } else if st == 6 { self.act(0x229, 0x10023270, 0, 0); self.hero.c += 1; if self.hero.c > 5 { self.turn_to(7, 0x231); } }
        else { self.act(0x231, 0x10023290, 4, 6); let h = &mut self.hero; if h.st == 7 && h.x > 200 { h.flip = true; h.st = 8; } else if h.st == 8 && h.x < 0 { self.turn_to(9, 0x229); f.sfx_at(0x4323, Who::Spot(-85.0, 0.0, 0.0)); } }
        if self.col == 1 { self.stand = 0x302; self.col = 2; } else if self.col == 2 { if odd { self.stand += 1; if self.stand == 0x30d { self.col = 3; } } } else if self.col == 3 && odd && rand(100) < 50 { self.stand += 1; if self.stand == 0x31c { self.stand = 0x30d; } }
    }
    fn prize(&mut self, f: &mut Flow) { // 10019c90: the extra life hops towards Hercules
        let Some(mut l) = self.life.take() else { return }; if l.st == 0 { return; } if l.new { l.new = false; self.life = Some(l); return; } l.x += l.vx; l.vx -= l.vx / 16.0; l.f += 1; if l.f == 0x255 { l.f = 0x24d; }
        if l.st == 1 { l.y += l.vy; if rand(100) < 50 { let n = 0x23f + rand(3); let x = l.x + rand(16) as f64 - 8.0; let y = l.y + rand(16) as f64 - 8.0; self.spark(n, x, y, 0); } if l.y < 70.0 { self.hero.c = 0; } if l.y > 70.0 { l.y = 70.0; l.vy /= -4.0; } if l.x < self.hero.x as f64 { f.sfx_at(0x4322, Who::Hero); l.st = 2; l.b = self.b.fade; let x = l.x + rand(16) as f64 - 8.0; let y = l.y + rand(16) as f64 - 8.0; self.spark(0x248, x, y, 0); } l.vy += 0.5; } else { l.thin = true; l.b -= 4; l.y -= 3.0; if l.b <= 0 { l.st = 0; } }
        self.life = Some(l);
    }
    fn letters(&mut self, f: &mut Flow) { // 1001b150
        self.gone = 0; for i in 0..8 {
            let (first, end) = (self.first[i], self.first[i] + self.per[i]); let turn = |l: &mut Letter| { l.f += 1; if l.f == end { l.f = first; } }; let mut l = self.l[i]; let mut all_go = false;
            if l.st == 0 { l.st = 4; } else if l.st == 4 { l.st = 1; l.seen = true; }
            else if l.st == 1 { turn(&mut l); self.lz = if self.lz < 1 { 0 } else { self.lz - 75 }; l.z = self.lz; if self.lz == 0 { l.st = 2; } }
            else if l.st == 2 { if self.st != 4 && l.c != -1 { l.c += 1; if l.f == first && l.c >= i as i32 * 25 + 30 { l.c = -1; if self.all && self.god.st == 1 { self.god.st = 2; } if i == 7 { if self.all { f.sfx(0x325); let n = [95, 90, 85][rand(2) as usize]; self.b.say(f, n); } self.l[0].st = 9; } } else { turn(&mut l); } } } // the third line can never come: the original asks for 0 or 1
            else if l.st == 9 { if self.all && self.bonus == 99 { self.bonus = 1; } if !self.all || self.god.st == 4 && self.bonus == 2 { l.st = 13; } }
            else if l.st == 13 { all_go = true; }
            else if l.st == 10 { l.c += 1; if l.c > 59 { l.vy = 0.0; l.st = 11; } } else if l.st == 11 { l.y += l.vy; l.vy -= 1.0; if l.y < -160.0 { l.st = 12; } } else { self.gone += 1; }
            self.l[i] = l; if all_go { for (j, q) in self.l.iter_mut().enumerate() { q.st = 10; q.c = 60 - j as i32 * 4; } l = self.l[i]; }
            if l.st == 12 { continue; } if self.s.letters >> i & 1 != 0 && rand(100) < 3 { let n = 0x23f + rand(3); let x = l.x + rand(16) as f64 - 8.0; let y = l.y - rand(24) as f64; self.spark(n, x, y, l.z); }
            if l.st == 1 || l.st == 2 { let l = &mut self.l[i]; l.x += l.vx; l.y += l.vy; l.vx = (l.tx - l.x) / 8.0; l.vy = (l.ty - l.y) / 8.0; }
        }
    }
}
impl Screen for Tally {
    based!();
    fn won(&self) -> (bool, bool) { (self.extra, self.all) }
    fn hear(&self, who: Who) -> i32 { 160 + match who { Who::Hero => self.hero.x, Who::Thing(i) => self.pots.get(i.0 as usize).map_or(0, |p| p.x), Who::Spot(x, ..) => x as i32 } }
    fn update(&mut self, f: &mut Flow, k: &Keys) -> Res<()> {
        if self.end != 0 { self.end += 1; if self.end > self.rest4 + self.page { self.b.done = Some(Done::Next); } return Ok(()); } // black: 0xfffe (a tick later on page 2), then 0xd3, 0xb6 to 0xbe and 0x29 or 0xcd of 100164b0
        if self.gap == 1 { self.gap = 2; return Ok(()); } self.gap = 0; if self.st == 0 { if self.b.fade < 128 { self.b.fade += 8; } else { self.st = 1; } } else if self.st == 4 { if self.b.fade <= 0 { if self.page == 1 && self.s.vases == 15 { self.second(f); } else { self.b.hush(f); self.end = 1; self.rest4 = if f.level == 11 || f.level == 9 && f.difficulty == 0 { 3 } else { 4 }; } return Ok(()); } self.b.fade -= 8; }
        let n = self.b.n; if self.page == 2 { self.vases(f); } else { if self.gone == 8 { self.after += 1; } if self.after != 0 && self.cs == 2 { self.cs = 1; } if self.after == 121 { self.rt = -8; } self.word(); if n > 1 { self.pegasus(f); } /* the first tick only makes the figures */ self.money(f); self.tz = if self.tz < 1 { 0 } else { self.tz - 75 }; self.hermes(); if n & 1 == 0 && n > 2 { self.goats(f); } if n > 1 { self.hercules(f); } self.prize(f); if self.cs != 2 { self.coin_z = self.cz; self.cz = if self.cz < 1 { 0 } else { self.cz - 75 }; self.coin += n & 1; } /* 10019fa0 */ self.letters(f); if self.rt > -9 { self.rt = 144.min(self.rt + 8); } }
        if self.st == 1 && k.jump_pressed || self.st == 1 && self.page == 2 && k.start_pressed { if self.page == 2 { for p in &mut self.pots { p.st = 6; } } self.st = 4; f.sfx(0x302); }
        Ok(())
    }
    fn paint(&mut self, _: &Flow) {
        if self.end != 0 { if self.end == 1 { self.b.picture(&self.back, 0, 0); } return; } if self.gap == 2 { return; } /* a tick without a picture between the pages */ let b = self.b.fade; self.b.picture(&self.back, 0, 0); let z = |z| Put { z, ..Default::default() };
        if self.page == 2 { for p in &self.pots { if p.st != 0 { self.b.put(p.f, p.x as f64, 8.0, z(p.z)); } } self.b.text(0x57, 0.0, 0.0, b, 0, 2.0, 2); self.b.text(0x59, 0.0, 0.0, b, 0, 2.0, 2); self.b.shine(); return; }
        let p = &self.god; if p.st == 3 && !p.near { self.b.put(p.f, p.x as f64, p.y as f64, z(0)); } // at the same depth the thing made first lies on top
        if self.b.n > 1 { self.b.put(self.goat, 110.0, 66.0, Put { flip: true, ..Default::default() }); } self.b.put(self.stand, -85.0, 33.0, z(0)); self.b.put(self.hero.f, self.hero.x as f64, 33.0, Put { flip: self.hero.flip, ..Default::default() }); self.b.put(self.horse.f, -125.0, self.horse.y as f64, z(0));
        for i in (0..8).rev() { let l = &self.l[i]; if l.seen && l.st != 12 { self.b.put(l.f, l.x, l.y, if self.s.letters >> i & 1 != 0 { z(l.z) } else { Put { z: l.z, b: b >> 1, mix: ADD, ..Default::default() } }); } }
        if self.cs != 2 { let (n, c, cz) = (self.shown, self.coin % 22, self.coin_z); let mut o = |f: i32, x: f64| self.b.put(f, x, -52.0, z(cz)); o(0x2b + c, -64.0); o(0x41 + c, 0.0); o(100, -32.0); o(0x65, 32.0); if n > 99 { o(0x5b, 52.0); } if n > 9 { o(0x5a + n / 10 % 10, 64.0); } o(0x5a + n % 10, 76.0); o(0x66, 92.0); }
        if self.bonus < 4 && self.bb != 0 { let y = if self.bonus == 3 { -4.0 } else { 0.0 }; self.b.put(0x31c, 2.0, y + 2.0, Put { b: self.bb * 2, mix: SUB, ..Default::default() }); self.b.put(0x31c, 0.0, y, z(0)); } self.b.text(2, 0.0, 0.0, b, 0, 2.0, 2); if let Some(l) = &self.life { if l.st != 0 { self.b.put(l.f, l.x, l.y, if l.thin { Put { b: l.b, mix: ADD, ..Default::default() } } else { z(0) }); } }
        if self.rt >= 0 { let r = self.rating; self.b.text(if r > 80 { 0x301 } else if r > 60 { 0x300 } else if r > 40 { 0x2ff } else if r > 20 { 0x2fe } else { 0x2fd }, 0.0, -112.0, if self.rt < 144 { self.rt.min(128) } else { b }, 0, 2.0, 2); } /* 1001b900: comes up on its own, also while the page fades */ self.b.text(1, 0.0, 0.0, b, self.tz, 2.0, 2); self.b.shine(); let p = &self.god; if p.near { self.b.put(p.f, p.x as f64, p.y as f64, z(0)); }
    }
}

/// StartMusic(0, n) in each screen; -1: silence, as before the story cards and after a level
pub fn music(k: Kind) -> i32 { match k { Kind::Menu | Kind::Tally | Kind::Credits => 4, Kind::Password => 1, Kind::Cheat => 2, Kind::Story | Kind::Continue => -1 } }
/// The original's order; 4 does not exist. 2, 8 and 10 are the running levels, which need ENG3.DLL
pub const ORDER: [i32; 10] = [1, 2, 3, 5, 6, 7, 8, 9, 10, 11];
/// Stands in for a running level when there is no ENG3.DLL
struct Without { n: i32, s: Stat, t: Rc<Tables>, pal: Rc<Palette> }
impl Level for Without {
    fn update(&mut self, _: &Keys) {}
    fn draw(&mut self) -> Vec<u8> { vec![0; (W * HT) as usize] }
    fn stat(&mut self) -> &mut Stat { &mut self.s }
    fn number(&self) -> i32 { self.n }
    fn tables(&self) -> Rc<Tables> { self.t.clone() }
    fn pal(&self) -> Rc<Palette> { self.pal.clone() }
    fn take_sounds(&mut self) -> Vec<Sfx> { vec![] }
    fn take_speech(&mut self) -> i32 { 0 }
    fn take_fade(&mut self) -> i32 { 0 }
    fn set_dusk(&mut self, _: i32) {}
    fn set_paused(&mut self, _: bool) {}
    fn paused(&self) -> bool { false }
    fn set_difficulty(&mut self, _: i32) {}
    fn busy(&self) -> bool { false }
    fn start_at(&mut self, _: i32) {}
    fn place(&mut self, _: Who) -> Option<(i32, i32)> { None }
    fn gone(&self, _: Who) -> bool { false }
    fn skip(&self) -> bool { true }
}
const DEMO_END: i32 = 0x374;
/// The keys of one pad word of a demo; `was`: the word before
fn pad_keys(now: i32, was: i32) -> Keys { let mut k = Keys::default(); for (n, b) in [("up", 0x10), ("right", 0x20), ("down", 0x40), ("left", 0x80), ("start", 8), ("weapon", 0x800), ("charge", 0x1000), ("punch", 0x2000), ("jump", 0x4000), ("sword", 0x8000)] { k.set(n, now & b != 0, now & !was & b != 0); } k }

/// Which keys end a film (00401f60). Usual: Escape and jump; Any: every key; Never: none; Ask: jump goes on, power punch gives up. The original forgets Escape in Ask although its picture names it
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ends { Usual, Any, Never, Ask }
/// A film that is to be shown before the game goes on. chain: Escape also drops the films of the chain behind it
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Reel { pub n: i32, pub ends: Ends, pub chain: bool }

/// Makes a level: files, number, difficulty
pub type Levels = Box<dyn Fn(&Files, i32, i32) -> Res<Box<dyn Level>>>;
/// Title_FlowController (100164b0) and the shell around the levels: pause, demos, lives, continues, difficulty.
/// mode: 1 a demo has run, 3 the levels follow each other without a tally (cheat 104 and 105). have: the levels that can be made; others are passed over. scene: another number for every new screen or level
pub struct Flow { pub files: Files, pub levels: Levels, pub have: Vec<i32>, pub config: Settings, pub save: Box<dyn Fn(&Settings)>, pub sounds: Vec<Sfx>, pub speech: i32, pub play: Option<Box<dyn Level>>, pub screen: Option<Box<dyn Screen>>, /** EXIT was chosen */ pub quit: bool, pub scene: u32, pub note: String, pub panel: Bytes, pub flags: u32, pub cheat_mode: i32, pub mode: i32, next_card: usize, menu_at: i32, demo_next: u32, pub restart: i32, pub continues: i32, line: i32, pub pause: i32, was: Keys, pub difficulty: i32, pub lives: i32, full: i32, pub level: i32, last_code: Option<[i32; 4]>, next_code: [i32; 4], age: i32, tape: Option<Bytes>, at: i32, ended: bool, pub dark: i32, dim: i32, pub quick: bool, clock: i32, visited: bool, /** the films there are */ pub films: Vec<i32>, /** what is shown before the next tick */ pub reels: std::collections::VecDeque<Reel>, /** pictures and colours of the vases, for the windows */ pub vases: Option<(Bank, Bytes)>, /** vases taken in this level, as bits; set when it is paused */ pub found: i32, /** the folders in `mods` */ pub mods: Vec<String> }
impl Flow {
    pub fn new(files: Files, levels: Levels, config: Settings, save: Box<dyn Fn(&Settings)>) -> Res<Flow> {
        let panel = files.arc.get("M:\\LANGUAGE\\SRCLANG\\STPANEL1.DAT")?;
        let vases = Base::load(&files, "TALLY", "TALLYUP").ok().and_then(|(p, b)| Some((b?, p.rgb.clone())));
        let mut f = Flow { levels, have: files.plan.stages.iter().map(|s| s.level).collect(), files, config, save, sounds: vec![], speech: 0, play: None, screen: None, quit: false, scene: 0, note: String::new(), panel, flags: 0, cheat_mode: 0, mode: 0, next_card: 0, menu_at: 0, demo_next: 0, restart: 0, continues: 0, line: 0, pause: 0, was: Keys::default(), difficulty: 0, lives: 0, full: 0, level: 0, last_code: None, next_code: [0; 4], age: 0, tape: None, at: 0, ended: false, dark: 0, dim: 0, quick: false, clock: 0, visited: false, films: vec![], reels: Default::default(), vases, found: 0, mods: vec![] };
        f.settle(); let s = Menu::new(&mut f, false)?; f.show(s); Ok(f)
    }
    fn sfx(&mut self, id: i32) { self.sounds.push(Sfx { id, at: None, from: None }); }
    fn sfx_at(&mut self, id: i32, who: Who) { self.sounds.push(Sfx { id, at: Some(who), from: None }); }
    fn show(&mut self, s: impl Screen + 'static) { self.screen = Some(Box::new(s)); self.scene += 1; }
    fn load_card(&mut self) -> usize { let c = self.next_card; self.next_card = (c + 1) % 6; c } // goes on from visit to visit until a level is loaded
    pub fn settle(&mut self) { self.difficulty = self.config.difficulty; self.full = self.config.lives; self.lives = self.full; } // Config_RestartLevel(-2), read when the main menu closes
    pub fn kind(&self) -> Option<Kind> { self.screen.as_ref().map(|s| s.base().kind) }
    /// The colours of the picture last drawn: 256 RGB
    pub fn rgb(&self) -> Bytes { match (&self.play, &self.screen) { (Some(g), _) => g.pal().rgb.clone(), (_, Some(s)) => s.base().rgb.clone(), _ => Bytes::new(vec![0; 768]) } }
    /// The only place where the settings of the game and Restart Level can be used
    /// The password that leads to a level at the difficulty that is set
    pub fn password_of(&self, level: i32) -> Option<[i32; 4]> { let t = &self.files.title; (0..36).find(|i| t.s32(PASS + i * 24 + 16) == level && t.s32(PASS + i * 24 + 20) == self.config.difficulty).map(|i| password(t, i as i32)) }
    /// The password that the four vases of this level make: row = level just finished
    pub fn code_after(&self) -> [i32; 4] { password(&self.files.title, 41.min(self.difficulty * 12 + self.level)) }
    pub fn at_menu(&self) -> bool { self.screen.as_ref().is_some_and(|s| s.base().kind == Kind::Menu && s.base().out.is_none()) }
    pub(crate) fn fades(&self) -> bool { self.dim < 0 || self.dim == 0 && self.dark == 0 } // counts only while a level runs
    pub fn demo(&self) -> bool { self.play.is_some() && self.tape.is_some() }
    /// A level can be chosen once it has been reached at the difficulty that is set, or when the settings open all that this difficulty has
    pub fn open(&self, l: i32) -> bool { let (c, p) = (&self.config, &self.files.plan); self.has(l) && (c.unlocked[c.difficulty as usize] >= l || c.all_levels && p.pos(l).is_some_and(|i| i < p.len(c.difficulty))) }
    fn has(&self, l: i32) -> bool { self.have.contains(&l) }
    fn unlock(&mut self, level: i32) { let was = self.config.unlocked; let u = &mut self.config.unlocked; for d in 0..=self.difficulty as usize { u[d] = u[d].max(level); } u[0] = u[0].min(9); if *u != was { (self.save)(&self.config); } } // Config_UnlockLevel
    // ---- films: numbers and order of 100164b0 ----
    fn film(&mut self, n: i32, ends: Ends, chain: bool) { if self.mode != 3 && self.films.contains(&n) { self.reels.push_back(Reel { n, ends, chain }); } }
    /// The films before the first menu
    pub fn boot(&mut self) { let l = self.files.plan.start.clone(); if let Some((last, l)) = l.split_last() { for n in l { self.film(*n, Ends::Usual, true); } self.film(*last, Ends::Never, false); } }
    /// The keys while a film runs; true: it is over
    pub fn film_keys(&mut self, k: &Keys) -> Res<bool> {
        let Some(r) = self.reels.front().copied() else { return Ok(true) }; let (quit, on) = (k.esc_pressed || k.start_pressed, k.space_pressed || k.jump_pressed);
        match r.ends { Ends::Never => return Ok(false), Ends::Any => if !(quit || on || held(k)) { return Ok(false); }, Ends::Usual => if quit { if r.chain { while self.reels.get(1).is_some_and(|n| n.chain) { self.reels.remove(1); } } } else if !on { return Ok(false); }, Ends::Ask => { if on { self.reels.pop_front(); self.go_on()?; return Ok(true); } if !(quit || k.charge_pressed) { return Ok(false); } } }
        self.film_over()?; Ok(true)
    }
    /// A film has run to its end; no answer to film 22 is a no
    pub fn film_over(&mut self) -> Res<()> { if self.reels.pop_front().is_some_and(|r| r.ends == Ends::Ask) { self.give_up()?; } Ok(()) }
    fn go_on(&mut self) -> Res<()> { self.continues -= 1; self.lives = self.full; self.film(self.files.plan.on, Ends::Usual, false); self.card(self.level) }
    fn give_up(&mut self) -> Res<()> { for n in self.files.plan.over.clone() { self.film(n, Ends::Usual, true); } self.menu() }
    fn story(&mut self, level: i32) -> Res<()> { let n = self.files.plan.stage(level).map_or(0, |s| s.before); self.film(n, Ends::Usual, false); self.card(level) }
    fn card(&mut self, level: i32) -> Res<()> { self.play = None; self.level = level; let s = Story::new(self, level)?; self.show(s); Ok(()) }
    pub fn begin(&mut self, level: i32, demo: &str) -> Res<()> {
        self.screen = None; self.level = level; self.pause = 0; self.age = 0; self.tape = None; self.ended = false; self.dark = 0; self.dim = 8; self.clock = 5400; self.visited = false; self.next_card = 0; self.menu_at = 0; self.line = 0; let t = if demo.is_empty() { None } else { Some(self.files.arc.get(&format!("M:\\DEMO\\{demo}.DAT"))?) };
        if let Some(t) = &t { self.difficulty = t.or0(4) as i32; self.lives = 3; }
        let made = if [2, 8, 10].contains(&level) && self.files.eng3.is_none() { Ok(Box::new(Without { n: level, s: Stat::default(), t: self.files.eng1.clone(), pal: Rc::new(Palette::new(&self.files.arc.get("O:\\GAUNTLET\\MAP_PSX.CIF")?)) }) as Box<dyn Level>) } else { (self.levels)(&self.files, level, self.difficulty) };
        let mut g = match made { Ok(g) => g, Err(e) => { self.note = e; return self.menu(); } }; g.set_difficulty(self.difficulty); let s = g.stat(); s.lives = self.lives; s.endless = self.flags & 8 != 0;
        if let Some(t) = t { self.at = 3; let n = t.or0(0) as i32; self.tape = Some(t); if n != 0 { g.stat().lives += 1; g.start_at(n); g.stat().deaths = 0; g.take_fade(); } } // 10005ea0: start point, cheat bits, difficulty, then one pad word per tick
        self.play = Some(g); self.scene += 1; Ok(())
    }
    pub fn menu(&mut self) -> Res<()> { self.play = None; self.tape = None; self.pause = 0; let s = Menu::new(self, self.visited)?; self.show(s); Ok(()) }
    fn credits(&mut self) -> Res<()> { let s = Credits::new(self)?; self.show(s); Ok(()) }
    fn next(&mut self, from: i32) -> Res<()> { // state 0x29
        let plan = self.files.plan.clone(); let end = plan.len(self.difficulty); let mut i = if from == 0 { 0 } else { plan.pos(from).map_or(end, |i| i + 1) }; let mut gap = false; while i < end && !self.has(plan.stages[i].level) { gap = true; i += 1; } if gap { self.note = "Some levels are not rebuilt yet and were left out.".into(); } self.play = None;
        if i >= end { self.credits() } else { self.story(plan.stages[i].level) }
    }
    pub fn update(&mut self, keys: &Keys) -> Res<()> {
        let m = if self.play.is_some() { ["start", "start"] } else { self.screen.as_ref().map_or(["", ""], |s| s.base().keys) }; let mut k = *keys;
        for (on, new, m) in [(k.esc, k.esc_pressed, m[0]), (k.space, k.space_pressed, m[1])] { let (d, p) = match m { "jump" => (&mut k.jump, &mut k.jump_pressed), "start" => (&mut k.start, &mut k.start_pressed), "charge" => (&mut k.charge, &mut k.charge_pressed), _ => continue }; if on { *d = true; } if new { *d = true; *p = true; } }
        if k.up { k.down = false; } if k.left { k.right = false; } let w = self.was; k.up_pressed = k.up && !w.up; k.down_pressed = k.down && !w.down; k.left_pressed = k.left && !w.left; k.right_pressed = k.right && !w.right; self.was = k; if self.play.is_some() { return self.run(k); }
        let Some(mut c) = self.screen.take() else { return Ok(()) }; let r = c.step(self, &k); let (kind, done) = (c.base().kind, c.base().done); self.screen = Some(c); r?; let Some(d) = done else { return Ok(()) }; self.note.clear();
        match kind {
            Kind::Menu => {
                if d == Done::Exit { self.quit = true; self.note = "You can close this page now.".into(); self.menu()?; let s = Menu::new(self, true)?; self.show(s); return Ok(()); } self.settle();
                match d {
                    Done::Start => { if self.mode != 3 { self.mode = 0; } self.continues = 0; self.next(0)?; }
                    Done::Restart => { let l = self.restart; self.restart = 0; self.go(l)?; }
                    Done::Cheats => { let s = Cheat::new(self)?; self.show(s); }
                    Done::Passwords => { self.visited = true; let s = Password::new(self)?; self.show(s); }
                    _ => if self.mode != 0 { self.film(self.files.plan.idle, Ends::Any, false); self.mode = 0; self.menu()?; }
                    else { self.mode = 1; let a = 0x10026068 + self.demo_next % 7 * 8; self.demo_next += 1; let (l, n) = (self.files.title.byte(a), self.files.title.byte(a + 4)); if self.has(l) { self.begin(l, ["DEMO", "DEMO1_1", "DEMO1_2", "DEMO1_3", "DEMO2_1", "DEMO3_1", "DEMO5_1", "DEMO5_2"].get(n as usize).copied().unwrap_or(""))?; } else { self.menu()?; } }
                }
            }
            Kind::Password => if let Done::Level(l) = d { self.continues = 0; self.lives = self.full; self.go(l)?; } else { self.menu()?; if let Some(s) = &mut self.screen { s.choose(1); } }, // the choice stays where it was
            Kind::Cheat => if let Done::Level(l) = d { self.lives = self.full; self.go(l)?; },
            Kind::Story => if let Done::Level(l) = d { self.begin(l, "")?; },
            Kind::Tally => { let n = self.files.plan.stage(self.level).map_or(0, |s| s.won[self.difficulty.clamp(0, 2) as usize]); self.film(n, Ends::Usual, false); self.next(self.level)?; }
            Kind::Continue => if d == Done::On { self.go_on()?; } else { self.give_up()?; },
            Kind::Credits => { self.film(self.files.plan.credits, Ends::Usual, false); self.menu()?; }
        }
        if let Some(mut s) = self.screen.take() { let to = s.base().kind; let r = if to == Kind::Password || to == Kind::Cheat || kind == Kind::Password && to == Kind::Menu { Ok(()) } else { s.step(self, &k) }; self.screen = Some(s); r?; } // what 100164b0 makes does its first tick at once: its list comes before that of the screens (10005e40)
        Ok(())
    }
    fn go(&mut self, level: i32) -> Res<()> { // a level chosen by password, cheat screen or Restart Level (state 0x28): only a new game and a password clear the continues
        if level > 11 { if self.difficulty != 0 { for n in [18, 12, 13, 14, 11, 17, 19, 25, 16, if self.difficulty == 2 { 15 } else { 27 }] { self.film(n, Ends::Usual, true); } if self.films.is_empty() { self.note = "This password shows the films, but there is no folder with films.".into(); } self.menu() } else { self.credits() } } else if self.files.plan.pos(level).is_some_and(|i| i >= self.files.plan.len(self.difficulty)) { self.credits() }
        else if self.has(level) { if self.mode != 3 { self.mode = 0; } self.story(level) } else { self.note = "This level is not rebuilt yet.".into(); self.mode = 0; self.menu() }
    }
    fn run(&mut self, mut k: Keys) -> Res<()> { // one tick of a level
        let Some(mut g) = self.play.take() else { return Ok(()) }; let lost = g.stat().deaths; if self.pause == 0 { self.age += 1; } if self.dim != 0 { self.dark += self.dim; if self.dark <= 0 || self.dark > 128 { self.dark = if self.dark > 0 { 128 } else { 0 }; self.dim = 0; } }
        if self.pause == 0 { if let Some(t) = &self.tape { if self.ended { return self.menu(); } self.ended = held(&k) || self.at >= DEMO_END; /* the level still does this tick */ let word = |i: i32| t.or0(i as usize * 2) as i32 | (t.or0(i as usize * 2 + 1) as i32) << 8; let was = word(self.at); self.at += 1; k = pad_keys(word(self.at), was); } } // 10006005
        if self.pause != 0 { if self.paused(&k) { return self.menu(); } g.set_paused(self.pause != 0); if self.pause != 0 { self.play = Some(g); return Ok(()); } k.stale(); } // the level goes on in the same tick
        if k.start_pressed && self.tape.is_none() && self.mode != 3 && self.dim == 0 && self.dark == 128 && !g.busy() && g.stat().over == Over::No { self.pause = 0x40; self.found = g.stat().vases; g.set_paused(true); self.speech = -1; self.play = Some(g); return Ok(()); }
        if g.skip() { if self.tape.is_some() { return self.menu(); } self.next(self.level)?; self.note = "Gauntlet, Cyclops and Torment need ENG3.DLL and were left out.".into(); return Ok(()); }
        g.update(&k); if g.take_born() { self.dark = 0; self.dim = 8; } let f = g.take_fade(); if f != 0 { self.quick = f > 1; self.dim = -8; } let s = g.stat().clone(); if s.deaths != lost && s.over == Over::No { self.dark = 0; self.dim = 8; } // Fade_Update 10005d50: 8 of 128 a tick, in at the start of every life, out when a script asks for it
        self.sounds.extend(g.take_sounds()); let t = g.take_speech(); if t != 0 { self.speech = t; } let over = s.over != Over::No; let pal = g.pal(); self.play = Some(g);
        if self.tape.is_some() { if over { return self.menu(); } } else if self.mode == 3 { self.clock -= 1; if self.clock < 0 || over { self.lives = if s.lives != 0 { s.lives } else { self.full }; return self.next(if over && self.files.plan.stages.last().is_some_and(|s| s.level != self.level) { self.level } else { 0 }); /* when the time is up 100062c3 forgets the level: back to Training */ } } else if over { return self.after(s, pal); }
        Ok(())
    }
    /// 10002180, 10002290: 2 CONTINUE, 3 QUIT, 4 NO, 5 YES. True: back to the main menu
    fn paused(&mut self, k: &Keys) -> bool {
        let p = self.pause; let ok = k.jump_pressed || k.start_pressed; if p == 0x40 { self.sfx(0x339); self.pause = 2; return false; }
        if k.up_pressed || k.down_pressed { let q = if k.up_pressed { p & 6 } else { p | 1 }; if q != p { self.sfx(0x337); } self.pause = q; return false; } if !ok { return false; } self.sfx(0x338); if p == 5 { return true; } self.pause = [0, 0, 0, 4, 2][p as usize]; false
    }
    fn after(&mut self, s: Stat, pal: Rc<Palette>) -> Res<()> { // the end of a level or of the last life
        self.play = None; if s.over == Over::Complete { self.unlock(if self.level == 3 { 5 } else { 11.min(self.level + 1) }); /* the original keeps the progress only of those who found all four vases */ self.next_code = self.code_after(); let lives = s.lives; let mut c = Tally::new(self, s)?; let (extra, all) = c.won(); self.lives = lives + extra as i32; if all { self.continues += 1; } let r = c.step(self, &Keys::default()); self.show(c); return r; } // row = level just finished
        if self.flags & 0x10 != 0 { self.continues = 1; } let n = self.files.plan.stage(self.level).map_or(0, |s| s.lost); self.film(n, Ends::Usual, false);
        if self.continues != 0 { let c = Continue::new(self, pal); self.show(c); self.film(self.files.plan.ask, Ends::Ask, false); Ok(()) } else { self.give_up() }
    }
    pub fn draw(&mut self) -> Vec<u8> {
        let Some(mut g) = self.play.take() else { let Some(mut s) = self.screen.take() else { hd::fill(0xff000000); return vec![0; (W * HT) as usize] }; let px = s.frame(self); self.screen = Some(s); return px; };
        g.set_dusk(self.dark); let mut px = g.draw(); let panel = g.panel().unwrap_or_else(|| self.panel.clone()); let pal = g.pal(); self.play = Some(g); let (e, words) = (&self.files.eng1, &self.files.plan.words); let mut say = |n: usize, was: &str, x: i32, y: i32, faint: bool| write(&mut px, &pal, &panel, e, &words[n], x + (width(e, was) - width(e, &words[n])) / 2, y, faint); /* another word stands in the middle of the old one */ let p = self.pause; // 10001f40
        if self.tape.is_some() && self.age & 16 != 0 { say(0, "DEMO MODE", 0x55, 0x70, false); }
        if p == 4 || p == 5 { say(4, "ARE YOU SURE \\", 0x3f, 0x50, false); say(5, "NO", 0x8d, 0x78, p == 5); say(6, "YES", 0x8b, 0x8c, p == 4); } else if p != 0 { say(1, "PAUSED", 0x72, 0x50, false); say(2, "CONTINUE", 0x62, 0x78, p != 2); say(3, "QUIT", 0x83, 0x8c, p == 2); }
        if self.mode == 3 { let n = (self.clock + 30) / 60; for (d, x) in [(n / 10, 0x18), (n % 10, 0x25)] { digit(&mut px, &pal, &panel, d, x, 0xd0); } }
        hd::dim(self.dark); if self.dark < 128 { let row = self.dark as usize * 256; for c in &mut px { *c = pal.light.or0(row + *c as usize); } } px // 004070c0
    }
}
/// A large digit of the panel picture
pub fn digit(px: &mut [u8], pal: &Palette, panel: &Bytes, d: i32, x: i32, y: i32) { hd::parts(panel, &pal.rgb, &[[x, y, 240, d * 16 + 40, 16, 16]], hd::SOLID); for j in 0..16 { for i in 0..16 { let c = panel.or0(((d * 16 + 40 + j) * 256 + 240 + i) as usize); if c != 0 && x + i < W { px[((y + j) * W + x + i) as usize] = c; } } } }
