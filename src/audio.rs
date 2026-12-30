//! Sound for the whole game: 24 voices, sound banks, speech and the CD music calls. Rules are those of Sfx_Play and Sfx_Update (ENG1.DLL) and of the sound layer of HERCULES.EXE.
//! Upper bits of the number of a sound: 0x800 follow the place every tick, 0x1000 fade twice as fast with depth, 0x2000 half as fast, 0x4000 placed at the start, 0x8000 goes on when the thing that made it is gone. 0x10000 (only here): the flags are really none, do not look them up.
//! The music is not in the game files: MUSIC.MUS only names stretches of audio track 2 of the game CD. They play when the user supplies that track.
use crate::data::*;
use crate::ent::Id;
use crate::js::{i, round};
use crate::level::*;
use crate::menu::{music, Flow, Kind, Screen};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::{Arc, LazyLock, Mutex};

const TICK: f64 = 0.033;
pub const VOICES: usize = 24;
/// Per level: bytes [-1, music volume, effect volume,] [-2, reverb,] music bank, effect banks, -1 (LoadLevelSonix)
fn sonix(l: i32) -> u32 { if [2, 8, 10].contains(&l) { 0x1003853c + l as u32 * 24 } else { 0x1005a6a4 + l as u32 * 24 } }
const DIRS: u32 = 0x100516a0;
const OPTIONS: i32 = 12; // bank numbers used by TITLE.DLL and by Sfx_SwapBank (1000e670)
const TALLY: i32 = 38;
const NESSUS: i32 = 37;
/// How the original calls place each sound, for callers that give only its number. All others: 0x6000
pub fn flags(id: i32) -> i32 {
    match id {
        0x24 | 0x25 | 0x110 | 0x2a2 | 0x334..=0x336 => 0,
        0x8a..=0x8c | 0x92 | 0x93 | 0x9a | 0x9b | 0xa2 | 0xa5 | 0xa6 | 0x216 | 0x284 | 0x2a3 => 0x2800,
        0x12 | 0x1e..=0x20 | 0x29 | 0x40 | 0x44 | 0x49..=0x4c | 0x55 | 0x56 | 0x5b | 0x5c | 0x6f | 0x276 => 0x4000,
        0x52..=0x54 | 0x63 | 0x64 | 0x2cb => 0x4800,
        0x140 | 0x148 | 0x14e | 0x196..=0x199 | 0x1a0 | 0x1a1 | 0x1c9 | 0x1ce | 0x1d5 | 0x1d9 => 0x5000,
        0x67 | 0xc5..=0xc9 | 0x141 | 0x142 | 0x149 | 0x14a | 0x14f | 0x184..=0x187 | 0x18c..=0x18f | 0x193..=0x195 | 0x1ca | 0x1cb => 0x5800,
        0xe1..=0xe3 | 0x243..=0x245 | 0x249..=0x24e => 0x6800,
        0xca | 0xce | 0xcf => 0x800,
        0x3b..=0x3f | 0x5a | 0x150 | 0x2ca => 0xc000,
        0x70 | 0x71 | 0xcd | 0xd0 | 0x151 | 0x152 | 0x1c0 | 0x1dd..=0x1e4 | 0x1e7..=0x1e9 => 0xd000,
        0xdd | 0xde | 0xe0 | 0xe6 | 0xe7 | 0x242 | 0x25b..=0x25e | 0x264 | 0x265 | 0x9e | 0xa4 | 0xa7 | 0xa9 | 0x205..=0x207 | 0x215 | 0x21b..=0x21e | 0x281 | 0x285..=0x288 | 0x28e | 0x291 | 0x2a4..=0x2a6 | 0x2a8 => 0xe000,
        _ => 0x6000,
    }
}
static DB: LazyLock<Vec<f64>> = LazyLock::new(|| (0..16384).map(|i| if i > 0 { ((1650.0 * libm::log10(i as f64 / 16384.0)).clamp(-10000.0, 0.0) - 200.0).trunc() } else { -10000.0 }).collect()); // DSound_Init: hundredths of a decibel
/// Voice_CalcVolume: the louder side sets the volume, the squared difference the balance
pub fn gains(l: i32, r: i32) -> [f64; 2] {
    let (l, r) = (l & 0x3fff, r & 0x3fff); let m = l.max(r); let q = if l != 0 && r != 0 { 10000f64.min((r - l) as f64 * (r - l) as f64 * 10000.0 / (m as f64 * m as f64)) } else { 10000.0 }; let pan = (if l > r { -q } else { q }).trunc(); let g = |v: f64| libm::pow(10.0, v / 2000.0);
    [g(DB[m as usize] - pan.max(0.0)), g(DB[m as usize] + pan.min(0.0))]
}
/// 10006da0: left and right 0..127 from screen column and depth (160 = the lane of play)
pub fn pan(sx: i32, sz: i32, f: i32) -> [i32; 2] {
    let d = sx - 160; let (l, r) = if d < -19 { (140 - sx, 2 * (140 - sx)) } else if d > 19 { (2 * d - 40, sx - 180) } else { (0, 0) };
    let mut z = sz * 2 - 320; if f & 0x1000 != 0 { z *= 2; } if f & 0x2000 != 0 { z >>= 1; } z = (2048 - z).clamp(0, 2048); [l, r].map(|v| (127 - v.clamp(-640, 640) / 5).clamp(0, 127) * z >> 11)
}

/// Where the sounds go
pub trait Out {
    /// Returns a handle for `set` and `stop`
    fn start(&mut self, id: i32, w: &Arc<Wave>, looped: bool, l: f64, r: f64) -> u64;
    fn set(&mut self, h: u64, l: f64, r: f64);
    fn stop(&mut self, h: u64);
    /// Plays the CD track from .. to, in seconds; None: silence
    fn music(&mut self, part: Option<(f64, f64)>);
}
/// No sound device
pub struct Silent;
impl Out for Silent { fn start(&mut self, _: i32, _: &Arc<Wave>, _: bool, _: f64, _: f64) -> u64 { 0 } fn set(&mut self, _: u64, _: f64, _: f64) {} fn stop(&mut self, _: u64) {} fn music(&mut self, _: Option<(f64, f64)>) {} }

/// Who can be heard: the things of a level or of a title screen
pub enum Ear<'a> { Level(&'a mut dyn Level), Title(&'a dyn Screen) }
impl Ear<'_> {
    fn place(&mut self, w: Who) -> Option<(i32, i32)> { match self { Ear::Level(g) => g.place(w), Ear::Title(s) => Some((s.hear(w), 160)) } }
    fn gone(&self, w: Who) -> bool { match self { Ear::Level(g) => g.gone(w), Ear::Title(_) => false } }
}
/// The record of a voice (0x40 bytes at 100721e0). It outlives the sound: speech, which has none of its own, is led by what sounded there before it. left: ticks, i64::MAX for a loop
#[derive(Clone, Default)]
pub struct Voice { pub on: bool, pub id: i32, pub copy: i32, pub l: i32, pub r: i32, pub gain: [f64; 2], w: Option<Arc<Wave>>, h: Option<u64>, left: i64, e: Option<Who>, f: i32, age: i32, tone: i32, p: [i32; 2], keep: [i32; 2], speech: bool, heard: bool }
#[derive(Clone, Copy)]
struct Tone { vol: i32, bank: i32 }
#[derive(Clone, Copy)]
struct Song { track: u32, from: f64, to: f64, end: f64 }
#[derive(Clone, Copy, PartialEq)]
enum Fight { No, Begun, On }
fn ticks_of(w: &Wave) -> i64 { (w.pcm.len() as f64 / w.rate as f64 / TICK).ceil() as i64 }
fn loud(x: i32, vol: i32) -> i32 { let v = x as f64 * vol as f64; (i(v * v) >> 14) * 129 >> 7 }

pub struct Sound { arc: Rc<Archive>, eng: Rc<Tables>, pub out: Box<dyn Out>, waves: HashMap<i32, Option<Arc<Wave>>>, pub master: i32, /** volume, up to 16383 */ pub loud: i32, pub stereo: bool, pub option: [i32; 2], pub ticks: f64, pub on: bool, music_on: bool, pub v: Vec<Voice>, last: usize, tones: HashMap<i32, Tone>, next: HashMap<i32, i32>, song: Option<Song>, talk: Option<(i32, i64)>, seen: HashSet<Id>, was: bool, held: bool, cut: bool, vol: [i32; 2], list: Vec<Song>, now: Option<u32>, deaths: i32, nessus: Fight }
impl Sound {
    pub fn new(arc: Rc<Archive>, eng: Rc<Tables>, out: Box<dyn Out>) -> Sound { Sound { arc, eng, out, waves: HashMap::new(), master: 0x69, loud: 0x3fff, stereo: true, option: [0x100; 2], ticks: 0.0, on: true, music_on: true, v: vec![Voice::default(); VOICES], last: 0, tones: HashMap::new(), next: HashMap::new(), song: None, talk: None, seen: HashSet::new(), was: false, held: false, cut: false, vol: [128; 2], list: vec![], now: None, deaths: 0, nessus: Fight::No } }
    fn clear(&mut self) { self.stop_all(); self.v = vec![Voice::default(); VOICES]; self.last = 0; self.tones.clear(); self.next.clear(); self.song = None; self.talk = None; self.seen.clear(); self.was = false; self.held = false; }
    fn dir(&self, bank: i32) -> String { format!("M:\\LANGUAGE\\SONIX{}", self.eng.str(self.eng.u32(DIRS.wrapping_add((bank * 8) as u32))).get(2..).unwrap_or("")) }
    fn bank(&mut self, bank: i32) { let Ok(b) = self.arc.get(&(self.dir(bank) + "SFX.SFX")) else { return }; for i in 0..128 { let n = b.or0(0x44 + i * 2) as i32 | (b.or0(0x45 + i * 2) as i32) << 8; if n != 0 { self.tones.insert(n, Tone { vol: b.or0(0x144 + i) as i32, bank }); } } }
    fn songs(&self, bank: i32) -> Vec<Song> { let Ok(b) = self.arc.get(&(self.dir(bank) + "MUSIC.MUS")) else { return vec![] }; if b.len() < 28 { return vec![]; } let sec = |o: usize| { if o + 4 > b.len() { return (0, 0.0); } let w = b.u32(o); (w >> 24, ((w >> 16 & 255) * 60 + (w >> 8 & 255)) as f64) }; (0..5).map(|i| { let o = b.u32(8 + i * 4) as usize; let (a, z) = (sec(o), sec(o + 4)); Song { track: a.0, from: a.1, to: z.1, end: 0.0 } }).collect() } // 5 pairs of 0, second, minute, track
    fn load_level(&mut self, tables: &Tables, level: i32) { // LoadLevelSonix 004016b0
        self.clear(); let mut a = tables.u32(sonix(level)); let mut s = || { let v = tables.byte(a) as i8 as i32; a = a.wrapping_add(1); v }; let mut c = s(); self.vol = [128; 2]; if c == -1 { self.vol = [s(), s()]; c = s(); } if c == -2 { s(); c = s(); } self.list = self.songs(c); loop { c = s(); if c == -1 { break; } if c != 99 { self.bank(c); } }
    }
    fn load_title(&mut self, tally: bool) { self.clear(); self.vol = [0x55, 0x6e]; self.list = self.songs(OPTIONS); self.bank(if tally { TALLY } else { 25 }); } // 10016470, 100164b0
    fn swap(&mut self) { self.tones.retain(|_, t| t.bank != 16); for i in 0..VOICES { if self.v[i].on && !self.tones.contains_key(&self.v[i].id) { self.off(i); } } self.bank(17); self.list = self.songs(NESSUS); self.music(0); } // 1000e8d0, 1000ed40: Forest's bank and music make way for those of Nessus
    fn sfx_vol(&self) -> i32 { self.option[1] * self.vol[1] >> 8 }
    fn wave(&mut self, id: i32) -> Option<Arc<Wave>> { let arc = &self.arc; self.waves.entry(id).or_insert_with(|| arc.sound(id).ok().map(Arc::new)).clone() }

    // ---- voices (0040f940, 0040fbf0) ----
    fn key(&mut self, id: i32, g: &Ear, free: bool) -> Option<usize> { // free: without a bank. a wave has four buffers used in turn; one that still plays goes on instead of starting again
        if !self.on || !free && !self.tones.contains_key(&id) { return None; } let w = self.wave(id)?; let mut i = self.last; loop { i = (i + 1) % VOICES; if !self.v[i].on { break; } if i == self.last { return None; } } self.last = i;
        let n = *self.next.get(&id).unwrap_or(&0); self.next.insert(id, (n + 1) & 3); let same = self.v.iter().find(|o| o.on && o.id == id && o.copy == n).map(|o| (o.h, o.left)); let r = &mut self.v[i]; if r.e.is_some_and(|e| g.gone(e)) { r.e = None; }
        let (h, left) = same.unwrap_or((None, if w.looped { i64::MAX } else { ticks_of(&w) })); *r = Voice { on: true, id, copy: n, h, left, w: Some(w), l: 0, r: 0, gain: [0.0; 2], speech: false, heard: false, ..r.clone() }; Some(i)
    }
    fn raw(&mut self, i: usize, l: i32, r: i32) { let v = &mut self.v[i]; v.l = l; v.r = r; let g = gains(l * self.loud >> 14, r * self.loud >> 14); match (v.h, &v.w) { (Some(h), _) => self.out.set(h, g[0], g[1]), (None, Some(w)) => v.h = Some(self.out.start(v.id, w, w.looped, g[0], g[1])), _ => {} } v.gain = g; }
    fn set(&mut self, i: usize, p: [i32; 2]) { let [l, r] = p.map(|v| self.master * v >> 7); self.raw(i, l, r); } // SsUtSetVVol
    fn off(&mut self, i: usize) { let v = &mut self.v[i]; if !v.on { return; } v.e = None; if v.id == 0x338 { return; } let (id, copy, h) = (v.id, v.copy, v.h); for o in &mut self.v { if o.id == id && o.copy == copy { o.on = false; } } if let Some(h) = h { self.out.stop(h); } } // two voices with the same buffer end together
    /// Silence, then the sound of a film; the music comes back with the next screen
    pub fn film(&mut self, w: Option<&Arc<Wave>>) -> u64 { self.stop_all(); self.song = None; self.out.music(None); self.now = None; let g = gains(13000 * self.loud >> 14, 13000 * self.loud >> 14); w.filter(|_| self.on).map_or(0, |w| self.out.start(-1, w, false, g[0], g[1])) } // 00405450
    pub fn stop_all(&mut self) { for i in 0..VOICES { self.off(i); } }
    // ---- Sfx_Play 10006da0. from: where it is heard first, before it moves over to e (100075e3) ----
    fn play(&mut self, id: i32, e: Option<Who>, g: &mut Ear, from: Option<Who>) {
        let (f, n) = (id & 0xf800, id & 0x7ff); let Some(t) = self.tones.get(&n).copied() else { return }; if f != 0 && e.is_none() { return; } let from = from.or(e); let at = if f & 0x4000 != 0 { from.and_then(|w| g.place(w)) } else { None };
        if f & 0x4000 != 0 { if at.is_none() { return; } if let (Some(Who::Thing(w)), Ear::Level(g)) = (from, &*g) { if !self.seen.contains(&w) && g.things().contains(&w) { return; } } } // +0x68: what has not been drawn once is not heard
        if self.v.iter().filter(|v| v.on && v.id == n && v.heard).count() > 5 { return; } let vol = self.sfx_vol(); let mut p = [0, 0]; let q;
        if let Some(a) = at { if !self.held { p = pan(a.0, a.1, f); } q = if self.stereo { p.map(|x| x * vol >> 7) } else { [(p[0] + p[1]) * vol >> 8; 2] }; } else { if f & 0x800 == 0 { p = [vol * 127 >> 7; 2]; } q = p; }
        let Some(i) = self.key(n, g, false) else { return }; self.set(i, q.map(|x| loud(x, t.vol))); let v = &mut self.v[i]; if at.is_some() { v.keep = p.map(|x| loud(x, t.vol)); } v.e = e; v.f = f & !0x4000; v.age = 0; v.tone = t.vol; v.p = p;
    }
    // ---- Sfx_Update 1000666b, once a tick after the picture ----
    fn tick(&mut self, g: &mut Ear, paused: bool) {
        self.ticks += 1.0; let vol = self.sfx_vol(); if self.song.is_some_and(|s| self.ticks >= s.end) { self.cd(0.0); } if let Some(t) = &mut self.talk { t.1 -= 1; if t.1 < 0 { self.talk = None; } } // 00409cd0: a finished stretch starts again
        for i in 0..VOICES {
            let v = &mut self.v[i]; if !v.on { continue; } if v.left != i64::MAX { v.left -= 1; if v.left < 0 { v.on = false; continue; } } v.heard = true;
            if v.e.is_some_and(|e| g.gone(e)) { if v.f & 0x8000 == 0 { self.off(i); continue; } v.e = None; } // RemoveFxLinks_a 10007cde
            let Some(e) = v.e else { let keep = v.keep; if !paused { if self.cut { self.set(i, keep); } let v = &mut self.v[i]; if !v.speech { v.keep = [v.l, v.r]; } } else { if !self.was { self.set(i, [0, 0]); } self.cut = true; } continue };
            if v.f & 0x800 == 0 { if paused { self.set(i, [0, 0]); } continue; } if v.age < 2 { v.age += 1; continue; }
            let Some(at) = g.place(e).filter(|a| a.1 != 0) else { if paused { self.set(i, [0, 0]); } continue }; let p = pan(at.0, at.1, v.f); v.p = if paused { [0, 0] } else { [v.p[0] + (p[0] - v.p[0] >> 1), v.p[1] + (p[1] - v.p[1] >> 1)] };
            let q = v.p.map(|x| loud(x, v.tone)); v.keep = q; self.set(i, if self.stereo { q.map(|x| x * vol >> 7) } else { [(q[0] + q[1]) * vol >> 8; 2] });
        }
        self.was = paused; self.held = paused; if !paused { self.cut = false; }
    }
    // ---- speech 00401dd0: one at a time, only when its sound bank is loaded, always in the middle at 8000 of 16384 ----
    fn speak(&mut self, id: i32, g: &Ear) { if self.talk.is_some() { return; } let Some(i) = self.key(id, g, matches!(g, Ear::Title(_))) else { return }; /* the original never loads the lines of the password screen and the tally, although their files are there: Meg is mute in it. Here they are heard */ self.v[i].speech = true; self.raw(i, 8000, 8000); let n = self.v[i].w.as_ref().map_or(0, |w| ticks_of(w)); self.talk = Some((id, n + match id { 1002 => 44, 1039 => 46, 1108.. => 13, _ => 0 })); } // the original counts down a length from HERCULES.EXE 004352b8 instead. Lines 1000 to 1021 are only heard on the password screen, which counts for itself (HOLD in menu.rs); 1024 and 1027 are held 10 and 5 ticks longer, which no caller notices
    fn hush(&mut self) { let Some((id, _)) = self.talk.take() else { return }; for i in 0..VOICES { if self.v[i].on && self.v[i].id == id { self.off(i); } } }
    // ---- music 004017d0, 00409e60 ----
    fn music(&mut self, n: i32) { self.song = None; self.out.music(None); let Some(s) = usize::try_from(n).ok().and_then(|n| self.list.get(n)).copied() else { return }; if self.option[0] * self.vol[0] >> 8 == 0 { return; } self.song = Some(s); self.cd(0.0); }
    fn cd(&mut self, done: f64) { let Some(s) = &mut self.song else { return }; s.end = self.ticks + round((s.to - s.from) / TICK) - done; if self.music_on && s.track != 0 && s.to > s.from { self.out.music(Some((s.from + done * TICK, s.to))); } }
    pub fn set_music(&mut self, on: bool) { if on == self.music_on { return; } self.music_on = on; let Some(s) = self.song else { return }; if on { self.cd(self.ticks - s.end + round((s.to - s.from) / TICK)); } else { self.out.music(None); } } // 00409db0, 00409f60: its clock runs on in the silence
    // ---- one call after every game tick ----
    pub fn step(&mut self, game: &mut Flow) {
        let (mut play, screen) = (game.play.take(), game.screen.take()); let level = play.is_some(); let kind = screen.as_ref().map(|s| s.base().kind); let leaves = !level && screen.as_ref().is_some_and(|s| s.base().out.is_some());
        if let Some(mut g) = match (&mut play, &screen) { (Some(g), _) => Some(Ear::Level(&mut **g)), (_, Some(s)) => Some(Ear::Title(&**s)), _ => None } { self.hear(game, &mut g, kind, leaves); } game.play = play; game.screen = screen;
    }
    fn hear(&mut self, game: &mut Flow, g: &mut Ear, kind: Option<Kind>, leaves: bool) {
        let fading = matches!(g, Ear::Level(_)) && game.fades(); let deaths = if let Ear::Level(g) = g { g.stat().deaths } else { 0 };
        if self.now != Some(game.scene) { if let Ear::Level(g) = g { if g.skip() { self.clear(); return; } let t = g.tables(); self.load_level(&t, g.number()); self.music(0); } else { self.load_title(kind == Some(Kind::Tally)); self.music(kind.map_or(-1, music)); } self.now = Some(game.scene); self.deaths = deaths; self.nessus = Fight::No; }
        self.master = if leaves { 0.max(self.master - 1) } else if !fading { 0x69 } else { 0.max(self.master - if game.quick { 8 } else { 4 }) }; // Snd_SetFade 00401b90: out by 4 a tick (by 1 when a title screen is left, by 8 at the end of the Titans), back at once; heard in new sounds and in those that follow a thing
        if deaths != self.deaths { self.deaths = deaths; self.hush(); self.stop_all(); } // Level_Reset after ClearAllSoundFx; the music goes on
        if self.nessus == Fight::Begun { self.nessus = Fight::On; self.swap(); } if let Ear::Level(g) = g { if g.number() == 3 && g.arena() && self.nessus == Fight::No { self.nessus = Fight::Begun; } } // the bank goes at the start of the next tick
        for s in std::mem::take(&mut game.sounds) { if s.id < 0 { for i in 0..VOICES { let v = &self.v[i]; if v.on && (s.id == -0x800 || v.id == -s.id & 0x7ff) && (s.at.is_none() || v.e == s.at) { self.off(i); } } } else { self.play(if s.at.is_some() && s.id & 0x1f800 == 0 { s.id | flags(s.id) } else { s.id }, s.at, g, s.from); } } if let Ear::Level(g) = g { self.seen.extend(g.things()); }
        if game.speech != 0 { if game.speech < 0 || !matches!(g, Ear::Level(_)) { self.hush(); } if game.speech > 0 || game.speech < -1 { self.speak(game.speech.abs(), g); } /* -1 = silence, other negatives cut off the old one */ game.speech = 0; } let paused = if let Ear::Level(g) = g { g.paused() } else { false }; self.tick(g, paused);
    }
}

// ---- the mixer: every sound that plays, added up, and the CD track ----
struct Tone1 { h: u64, w: Arc<Wave>, looped: bool, at: f64, l: f32, r: f32 }
/// A stretch of the CD track: pairs of samples at `rate`
struct Track { pcm: Vec<i16>, rate: f64, at: f64 }
/// Turns the voices into samples for the sound card. `frozen`: a window of the game is open, the sounds wait; `away`: another program is in front, they run on unheard and the music waits
#[derive(Default)]
pub struct Mixer { list: Vec<Tone1>, count: u64, cd: Option<Track>, pub frozen: bool, pub away: bool }
/// Between two samples of a wave by linear interpolation; past the end nothing, or the start again in a loop
fn between(p: &[i16], at: f64, looped: bool) -> f32 { let n = at as usize; let (a, t) = (p.get(n).copied().unwrap_or(0) as f32, at.fract() as f32); let b = match p.get(n + 1) { Some(b) => *b, None if looped => p[0], None => 0 } as f32; (a + (b - a) * t) / 32768.0 }
impl Mixer {
    /// Pairs of left and right at `rate`, over what was there
    pub fn fill(&mut self, out: &mut [f32], rate: f64) {
        out.fill(0.0);
        if !self.frozen { for v in &mut self.list { let step = v.w.rate as f64 / rate; let n = v.w.pcm.len() as f64; for o in out.chunks_exact_mut(2) { if v.at >= n { if !v.looped { break; } v.at %= n; } let s = between(&v.w.pcm, v.at, v.looped); if !self.away { o[0] += s * v.l; o[1] += s * v.r; } v.at += step; } } self.list.retain(|v| v.looped || v.at < v.w.pcm.len() as f64); }
        if let (Some(c), false) = (&mut self.cd, self.away) { let step = c.rate / rate; let n = c.pcm.len() / 2; for o in out.chunks_exact_mut(2) { let k = c.at as usize; if k >= n { break; } let t = c.at.fract() as f32; for (s, o) in o.iter_mut().enumerate() { let a = c.pcm[k * 2 + s] as f32; let b = c.pcm.get(k * 2 + 2 + s).copied().unwrap_or(0) as f32; *o += (a + (b - a) * t) / 32768.0; } c.at += step; } }
        for o in out { *o = o.clamp(-1.0, 1.0); }
    }
}

/// A WAV file with 16 bits and one or two channels; only the stretch that is asked for is read
pub struct Cd { file: std::fs::File, start: u64, len: u64, rate: u32, channels: u16 }
impl Cd {
    pub fn open(path: &std::path::Path) -> Res<Cd> {
        use std::io::{Read, Seek, SeekFrom}; let bad = |e: std::io::Error| format!("{}: {e}", path.display()); let mut file = std::fs::File::open(path).map_err(bad)?; let size = file.metadata().map_err(bad)?.len(); let mut h = [0; 12]; file.read_exact(&mut h).map_err(bad)?; if &h[..4] != b"RIFF" || &h[8..] != b"WAVE" { return Err(format!("{} is not a WAV file", path.display())); }
        let mut kind = (0, 0, 0, 0);
        loop {
            let mut c = [0; 8]; if file.read_exact(&mut c).is_err() { return Err(format!("{} holds no sound", path.display())); } let n = u32::from_le_bytes([c[4], c[5], c[6], c[7]]) as u64; let at = file.stream_position().map_err(bad)?;
            if &c[..4] == b"fmt " { let mut f = [0; 16]; file.read_exact(&mut f).map_err(bad)?; let w = |o: usize| u16::from_le_bytes([f[o], f[o + 1]]); kind = (w(0), w(2), u32::from_le_bytes([f[4], f[5], f[6], f[7]]), w(14)); }
            if &c[..4] == b"data" { let (tag, channels, rate, bits) = kind; if !(tag == 1 || tag == 0xfffe) || !(1..=2).contains(&channels) || bits != 16 || rate == 0 { return Err(format!("{}: only WAV files with 16 bits, one or two channels can be played", path.display())); } return Ok(Cd { file, start: at, len: n.min(size - at), rate, channels }); }
            file.seek(SeekFrom::Start(at + n + (n & 1))).map_err(bad)?;
        }
    }
    fn read(&mut self, from: f64, to: f64) -> std::io::Result<Track> {
        use std::io::{Read, Seek, SeekFrom}; let one = self.channels as u64 * 2; let at = |s: f64| ((s * self.rate as f64) as u64 * one).min(self.len / one * one); let (a, z) = (at(from), at(to)); let mut b = vec![0; (z - a.min(z)) as usize]; self.file.seek(SeekFrom::Start(self.start + a))?; self.file.read_exact(&mut b)?;
        let s = b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])); let pcm = if self.channels == 1 { s.flat_map(|v| [v, v]).collect() } else { s.collect() }; Ok(Track { pcm, rate: self.rate as f64, at: 0.0 })
    }
}
/// The mixer as the place where the sounds go; the sound card takes them from `m`
pub struct Player { pub m: Arc<Mutex<Mixer>>, pub cd: Option<Cd> }
impl Player { fn with<T>(&self, f: impl FnOnce(&mut Mixer) -> T) -> T { f(&mut self.m.lock().unwrap_or_else(|e| e.into_inner())) } }
impl Out for Player {
    fn start(&mut self, _: i32, w: &Arc<Wave>, looped: bool, l: f64, r: f64) -> u64 { self.with(|m| { m.count += 1; if !w.pcm.is_empty() { m.list.push(Tone1 { h: m.count, w: w.clone(), looped, at: 0.0, l: l as f32, r: r as f32 }); } m.count }) }
    fn set(&mut self, h: u64, l: f64, r: f64) { self.with(|m| if let Some(v) = m.list.iter_mut().find(|v| v.h == h) { v.l = l as f32; v.r = r as f32; }) }
    fn stop(&mut self, h: u64) { self.with(|m| m.list.retain(|v| v.h != h)) }
    fn music(&mut self, part: Option<(f64, f64)>) { let t = part.and_then(|(a, z)| self.cd.as_mut()?.read(a, z).ok()); self.with(|m| m.cd = t) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wave(rate: i32, looped: bool, pcm: &[i16]) -> Arc<Wave> { Arc::new(Wave { rate, looped, pcm: pcm.to_vec() }) }
    fn player() -> Player { Player { m: Default::default(), cd: None } }
    fn take(p: &Player, n: usize, rate: f64) -> Vec<f32> { let mut o = vec![9.0; n * 2]; p.with(|m| m.fill(&mut o, rate)); o }
    #[test] fn sums_with_gains() { let mut p = player(); let a = p.start(0, &wave(100, false, &[16384; 4]), false, 0.5, 0.25); p.start(0, &wave(100, false, &[8192; 4]), false, 1.0, 0.0); assert_eq!(take(&p, 2, 100.0), [0.5, 0.125, 0.5, 0.125]); p.set(a, 0.0, 1.0); assert_eq!(take(&p, 1, 100.0), [0.25, 0.5]); p.stop(a); assert_eq!(take(&p, 1, 100.0), [0.25, 0.0]); assert_eq!(take(&p, 1, 100.0), [0.0, 0.0]); assert!(p.with(|m| m.list.is_empty())); p.set(a, 1.0, 1.0); p.stop(a); }
    #[test] fn resamples() { let mut p = player(); p.start(0, &wave(50, false, &[0, 16384, 0]), false, 1.0, 1.0); let o: Vec<f32> = take(&p, 7, 100.0).chunks(2).map(|c| c[0]).collect(); assert_eq!(o, [0.0, 0.25, 0.5, 0.25, 0.0, 0.0, 0.0]); p.start(0, &wave(200, false, &[1024, 0, 2048, 0]), false, 1.0, 1.0); assert_eq!(take(&p, 3, 100.0), [0.03125, 0.03125, 0.0625, 0.0625, 0.0, 0.0]); }
    #[test] fn loops_across_calls() { let mut p = player(); p.start(0, &wave(50, true, &[0, 16384]), true, 1.0, 1.0); let o: Vec<f32> = [3, 6].iter().flat_map(|n| take(&p, *n, 100.0)).collect::<Vec<_>>().chunks(2).map(|c| c[0]).collect(); assert_eq!(o, [0.0, 0.25, 0.5, 0.25, 0.0, 0.25, 0.5, 0.25, 0.0]); }
    #[test] fn never_past_full() { let mut p = player(); for _ in 0..24 { p.start(0, &wave(100, true, &[-32768; 2]), true, 1.0, 1.0); } assert_eq!(take(&p, 1, 100.0), [-1.0, -1.0]); }
    #[test] fn waits() { let mut p = player(); p.start(0, &wave(100, false, &[1024, 2048, 4096]), false, 1.0, 1.0); p.with(|m| m.frozen = true); assert_eq!(take(&p, 1, 100.0), [0.0, 0.0]); p.with(|m| m.frozen = false); assert_eq!(take(&p, 1, 100.0), [0.03125; 2]); p.with(|m| m.away = true); assert_eq!(take(&p, 1, 100.0), [0.0, 0.0]); p.with(|m| m.away = false); assert_eq!(take(&p, 1, 100.0), [0.125; 2]); }
    #[test] fn cd_track() {
        let path = std::env::temp_dir().join(format!("hercules-cd-{}.wav", std::process::id())); let pcm: Vec<u8> = (0..40i16).flat_map(|v| (v * 512).to_le_bytes()).collect(); let mut f = b"RIFF\0\0\0\0WAVELIST\x02\0\0\0abfmt \x10\0\0\0\x01\0\x02\0".to_vec(); f.extend(10u32.to_le_bytes()); f.extend(40u32.to_le_bytes()); f.extend([4, 0, 16, 0]); f.extend(b"data"); f.extend((pcm.len() as u32).to_le_bytes()); f.extend(&pcm);
        std::fs::write(&path, &f).unwrap(); let mut p = player(); p.cd = Some(Cd::open(&path).unwrap()); p.music(Some((1.0, 1.2))); assert_eq!(take(&p, 3, 10.0), [0.3125, 0.328125, 0.34375, 0.359375, 0.0, 0.0]); p.music(Some((1.0, 9.0))); p.with(|m| m.away = true); take(&p, 5, 10.0); p.with(|m| m.away = false); assert_eq!(take(&p, 1, 10.0)[0], 0.3125); p.music(None); assert_eq!(take(&p, 1, 10.0), [0.0, 0.0]);
        f.truncate(30); std::fs::write(&path, &f).unwrap(); assert!(Cd::open(&path).is_err()); std::fs::write(&path, b"no").unwrap(); assert!(Cd::open(&path).is_err()); drop(p); std::fs::remove_file(&path).unwrap();
    }
}
