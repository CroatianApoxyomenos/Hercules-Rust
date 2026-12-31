//! The side-view levels: Training 1, Forest 3, Thebes 5, Hydra 6, Medusa 7, Titans 9, Vortex 11. This file holds the level itself: things and how they are made, moved, animated and drawn, the ground, the camera, pickups.
//! Numbers and state logic come from ENG1.DLL; addresses name the function or table they were read from.
pub mod arena;
pub mod bits;
pub mod foes;
pub mod hero;
pub mod powers;
pub mod props;
pub mod scenes;
pub mod titans;
pub mod vortex;
use crate::hd;
use crate::data::*;
use crate::ent::*;
use crate::js::{self, i, rand};
use crate::level::*;
use crate::map::GameMap;
use crate::render::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const F: f64 = 65536.0;
const BALL: f64 = 32.0; // radius of the boulder
pub const HERO: Option<Who> = Some(Who::Hero);
pub const NOWHERE: Option<Who> = None;
impl From<Id> for Option<Who> { fn from(e: Id) -> Self { Some(Who::Thing(e)) } }

/// Hercules. Places and speeds are in 1/65536 dots, the depth z in whole ones
#[derive(Clone)]
pub struct Player {
    pub x: f64, pub y: f64, pub z: f64, pub vx: f64, pub vy: f64, pub max: f64, pub acc: f64, pub dec: f64, pub vmax: f64, pub pull: f64, pub brake: f64, pub air: f64, pub left: bool, pub up: bool, pub free: bool, pub ready: bool, pub full: bool, pub done: bool, pub deep: bool, pub glint: bool, pub swoosh_left: bool, pub launched: bool,
    pub state: &'static str, pub anim: &'static str, pub n: i32, pub a: u32, pub i: i32, pub wait_: i32, pub frame: i32, pub bank: i32, pub on: Option<Id>, pub stay: Option<[f64; 2]>, pub mix: Option<i32>, pub glow: Option<f64>, pub cut: Option<f64>, pub above: bool,
    pub leap: i32, pub atk: i32, pub spent: i32, pub swoosh: i32, pub swoosh_for: i32, pub rest: i32, pub power: i32, pub weapon: i32, pub pose: i32, pub roll: i32, pub sheath: i32, pub no_crouch: i32, pub steps: i32, pub load: i32, pub pace: f64, pub aim: i32, pub blink_wait: i32, pub wobble: i32, pub slot: i32,
}
impl Player {
    /// Whole dots
    #[inline] pub fn px(&self) -> f64 { (i(self.x) >> 16) as f64 }
    #[inline] pub fn py(&self) -> f64 { (i(self.y) >> 16) as f64 }
}
/// z is NaN where the camera has no depth of its own
#[derive(Clone, Copy, Debug)]
pub struct Cam { pub x: f64, pub y: f64, pub z: f64 }
/// Distances down and up to the ground
#[derive(Clone, Copy, Debug, Default)]
pub struct Ground { pub down: Option<f64>, pub up: Option<f64> }
#[derive(Clone, Copy, Debug, Default)]
pub struct Deck { pub down: Option<f64>, pub up: Option<f64>, pub land: Option<f64>, pub over: Option<Id>, pub on: Option<Id> }
#[derive(Clone, Copy, Default)]
pub struct Hit { pub c: i32, pub x: f64, pub src: i32 }
#[derive(Clone, Debug)]
pub struct Boss { pub foe: Option<Id>, pub bar: &'static str, pub health: f64, pub x: f64, pub light: i32, pub shown: f64, pub goal: f64, pub hold: i32, pub fade: bool, pub over: f64, pub cut_at: f64 }
impl Default for Boss { fn default() -> Self { Boss { foe: None, bar: "", health: 255.0, x: 0.0, light: 0, shown: 0.0, goal: 0.0, hold: 0, fade: false, over: f64::NAN, cut_at: f64::NAN } } }
/// A place in the lists of the original; e None = the shadow of Hercules
#[derive(Clone, Copy)]
struct Slot { e: Option<Id>, no: f64, of: bool }
/// What is drawn: a thing, or something that only exists in this picture
pub enum Shown { Thing(Id), New(Box<Ent>) }

pub struct Play {
    pub ar: Rc<Archive>, pub t: Rc<Tables>, pub base: u32, pub level: i32, pub difficulty: i32, pub tick: i32, pub map: Rc<GameMap>, pub pal: Rc<Palette>, pub r: Renderer, banks: RefCell<HashMap<i32, Option<Rc<Bank>>>>, pub lens: [f64; 3], pub panel: Bytes,
    pub o: Store, /** things of the level in the order they came */ pub ents: Vec<Id>, /** made in this tick */ pub fx: Vec<Id>, pub solids: Vec<Id>, taken: [HashMap<i32, Slot>; 3], first: [i32; 3], last: [i32; 3], turn: [i32; 3], serial: f64,
    pub p: Player, pub cam: Cam, pub keys: Keys, pub stat: Stat, pub sounds: Vec<Sfx>, pub speech: i32, pub fade: i32, pub paused: bool,
    pub checkpoint: i32, pub invuln: i32, pub carry: Option<Id>, pub mover: Option<Id>, pub push: Option<Id>, pub met: Option<Id>, pub hit: Hit, pub home: [f64; 3], pub depth: Option<[f64; 2]>, pub open: bool, pub dying: bool, pub saved: bool, /** "" no, "yes", "exit" */ pub reached: &'static str, pub pounded: bool, pub fresh: bool, pub life_start: i32, pub last_x: f64, pub last_py: f64, pub cam_at: [f64; 2], pub stiff: bool, golden: i32,
    pub shake: f64, pub shock: i32, pub push5: f64, pub jolts: Vec<f64>, pub sway: f64, pub swayed: f64, pub lift: f64, pub zoom_now: f64, /** what the camera looks at besides him: height and depth */ pub focus: Option<[f64; 2]>, pub cam_min: f64, pub arena: bool, /** surfaces that have changed */ pub gate: Vec<(i32, i32)>, /** the harpies of Thebes: "", "on", "gone" */ pub flock: &'static str, pub halt: i32, pub halt_for: f64,
    pub boss: Option<Boss>, pub bolt: Option<powers::Bolt>, pub rings: Option<[Id; 2]>, pub trails: Vec<powers::Trail>, pub beaming: bool, pub word: Option<bits::Word>,
    pub fo: foes::State, pub pr: props::State, pub sc: scenes::State, pub ar_: arena::State, pub ti: titans::State, pub vt: Option<Box<vortex::State>>, /** only the level, for the editor */ bare: bool,
}

#[inline] pub fn overlap(a: Option<Box6>, b: Option<Box6>) -> bool { match (a, b) { (Some(a), Some(b)) => a[0] <= b[3] && b[0] <= a[3] && a[1] <= b[4] && b[1] <= a[4] && a[2] <= b[5] && b[2] <= a[5], _ => false } }
/// 1002a810: whole dots
#[inline] pub fn within(b: Option<Box6>, x: f64, y: f64, z: f64) -> bool { let Some(b) = b else { return false }; let (x, y, z) = (x.floor(), y.floor(), z.floor()); x >= b[0] && x <= b[3] && y >= b[1] && y <= b[4] && z >= b[2] && z <= b[5] }
/// 0 actor, 1 object, 2 effect
#[inline] pub fn kind(ty: i32) -> usize { if ty >= 0x4000 { 1 } else if ty >= 0x2000 { 2 } else { 0 } }
#[inline] pub fn lying(e: &Ent) -> bool { matches!(e.ball, Some(Ball::Rest | Ball::Roll)) }
#[inline] pub fn some(base: i32, span: i32) -> f64 { (base + rand(span)) as f64 / 256.0 }
fn deep(b: Option<Box6>) -> Option<Box6> { b.map(|b| [b[0], b[1], -1e9, b[3], b[4], 1e9]) } // exit and checkpoints are met in any lane: 1002a4d0 compares x and y only
#[inline] fn num(v: f64) -> Option<f64> { if v.is_nan() { None } else { Some(v) } }

// height of the water surface, 100718e0
const fn water_of(l: i32) -> f64 { match l { 1 => 864.0, 3 => 737.0, _ => 0.0 } }
fn settles(l: i32, ty: i32) -> bool { match l { 1 => [0x25, 0x31, 0x42].contains(&ty), 3 => [0x25, 0x28].contains(&ty), 5 => [0x25, 0x28, 0x2d, 0x30, 0x31, 0x32, 0x49].contains(&ty), _ => false } } // actors whose setup puts them on the ground
fn grips(ty: i32) -> bool { [0x2005, 0x202b, 0x2030].contains(&ty) } // things to swing from
/// Enemies: damage class given to Player hurt code, hit points, extra kind. From each type's handler
pub fn foe_of(l: i32, id: i32) -> Option<Foe> {
    let f = |hurt, hp: f64| Some(Foe { hurt, hp, bird: false, fish: false }); let b = |hurt| Some(Foe { hurt, hp: 1.0, bird: true, fish: false }); const N: f64 = f64::NAN;
    match (l, id) { (1, 0x36) => f(1, 1.0), (1, 0x38) => b(0x11), (1, 0x3c) => f(0x13, N), (1, 0x3d) => f(0x13, 5.0), (1, 0x2b..=0x2d) => f(3, N),
        (3, 0x26) => f(4, 9.0), (3, 0x27) => f(3, 5.0), (3, 0x29) => f(4, 7.0), (3, 0x2b) => Some(Foe { hurt: 0, hp: N, bird: false, fish: true }), (3, 0x2e) => b(0x12), (3, 0x46) => f(4, 6.0), (3, 0x47) => f(4, 1.0),
        (5, 0x26) => f(4, 9.0), (5, 0x27) => f(3, 5.0), (5, 0x34) => f(1, N), (5, 0x37) => f(3, 6.0), (5, 0x38) => f(3, 3.0), (5, 0x3e) => f(3, 3.0), (5, 0x3f | 0x40) => f(2, N), (5, 0x47) => f(3, N), _ => None }
}
/// Shadow kind of the actors: 8 = drawing flag 8, 9 = the same while the ground of the map is less than 257 below (1000ef10), 0x22 = round blob, 0x23 and 0x24 = their own picture lying on the floor (10027cd0's callers)
fn shade_of(l: i32, id: i32) -> f64 {
    let v = match (l, id) { (1, 0x25 | 0x38) => 9, (1, 0x31) => 8, (1, 0x30 | 0x2a | 0x3a | 0x36) => 0x22, (3, 0x25..=0x27) => 8, (3, 0x28 | 0x2b | 0x2c | 0x2f | 0x4a | 0x4d) => 0x24, (3, 0x29 | 0x2d | 0x2a | 0x2e | 0x30 | 0x46 | 0x47) => 0x23, (5, 0x38 | 0x47) => 9, (5, 0x25..=0x2d | 0x30..=0x34 | 0x3e..=0x40 | 0x44) => 8, _ => return f64::NAN }; v as f64
}
/// Actors that are taken away when they are this far beside (and above or below) the picture, and made anew when their place comes near again: 1002a9e0 and 1002aa30 in their handlers
fn reach_of(l: i32, id: i32) -> Option<[f64; 2]> {
    let one = |v| Some([v, f64::NAN]); let two = |v| Some([v, v]);
    match (l, id) { (1, 0x36 | 0x37 | 0x3c) => one(512.0), (1, 0x3d) => one(800.0), (3, 0x26 | 0x27) => one(380.0), (3, 0x28) => two(622.0), (3, 0x29 | 0x2b | 0x46 | 0x47 | 0x4c | 0x4d | 0x4e | 0x51) => two(512.0), (3, 0x31) => one(555.0), (3, 0x52) => two(300.0),
        (5, 0x26 | 0x27) => one(380.0), (5, 0x28 | 0x2d | 0x33) => one(320.0), (5, 0x2a | 0x2c) => one(1024.0), (5, 0x2b | 0x30..=0x32 | 0x44) => one(512.0), (5, 0x3e) => one(128.0), _ => None }
}

impl Play {
    /// difficulty: 0 easy, 1 medium, 2 hard
    pub fn new(ar: &Rc<Archive>, t: &Rc<Tables>, level: i32, difficulty: i32) -> Res<Play> {
        if ![1, 3, 5, 6, 7, 9, 11].contains(&level) { return Err("This level is not rebuilt yet".into()); }
        let dir = format!("O:\\{}\\", level_dir(level)); let mut map = GameMap::new(ar.get(&(dir.clone() + "MAP_PSX.BIN"))?)?; if let Some(l) = ar.things(&dir)? { map.areas[0].place = l.concat().iter().map(|q| crate::map::Place { x: q[0], y: q[1], z: q[2], kind: q[3] }).collect(); } let map = Rc::new(map); let pal = Rc::new(Palette::new(&ar.get(&(dir + "MAP_PSX.CIF"))?)); let r = Renderer::new(map.clone(), pal.clone(), level); let s = t.start(level);
        let p = Player { x: s.0 as f64 * F, y: s.1 as f64 * F, z: s.2 as f64, vx: 0.0, vy: 0.0, max: 262144.0, acc: 0.0, dec: 32768.0, vmax: 0.0, pull: 0.0, brake: 0.0, air: 0.0, left: false, up: false, free: false, ready: false, full: false, done: false, deep: false, glint: false, swoosh_left: false, launched: false, state: "fall", anim: "", n: 7, a: 0, i: 0, wait_: 0, frame: 0, bank: 0, on: None, stay: None, mix: None, glow: None, cut: None, above: false, leap: 0, atk: 0, spent: 0, swoosh: 0, swoosh_for: 0, rest: 0, power: 0, weapon: 0, pose: 0, roll: 0, sheath: 0, no_crouch: 0, steps: 0, load: 0, pace: 0.0, aim: 0, blink_wait: 0, wobble: 0, slot: 0 };
        let mut g = Play { ar: ar.clone(), t: t.clone(), base: t.level(level)?, level, difficulty, tick: 0, map, pal, cam: Cam { x: if r.ring { s.0 as f64 } else { (s.0 as f64).max(160.0) }, y: s.1 as f64 - 84.0, z: f64::NAN }, r, banks: Default::default(), lens: match level { 6 => [160.0, 136.0, 32.0], 7 => [96.0, 232.0, 60.0], _ => [128.0, 168.0, 60.0] }, panel: ar.get("M:\\LANGUAGE\\SRCLANG\\STPANEL1.DAT")?, // lens: screen row of the camera height, twice the height it keeps above the feet, and how far it looks ahead
            o: Store::default(), ents: vec![], fx: vec![], solids: vec![], taken: Default::default(), first: [0; 3], last: [0; 3], turn: [0; 3], serial: 0.0, p, keys: Keys::default(), stat: Stat::default(), sounds: vec![], speech: 0, fade: 0, paused: false,
            checkpoint: 0, invuln: 0, carry: None, mover: None, push: None, met: None, hit: Hit::default(), home: [0.0; 3], depth: None, open: true, dying: false, saved: false, reached: "", pounded: false, fresh: false, life_start: 0, last_x: 0.0, last_py: 0.0, cam_at: [0.0; 2], stiff: false, golden: 0,
            shake: 0.0, shock: 0, push5: 0.0, jolts: vec![], sway: 0.0, swayed: 0.0, lift: 0.0, zoom_now: 0.0, focus: None, cam_min: 0.0, arena: false, gate: vec![], flock: "", halt: 0, halt_for: f64::NAN, boss: None, bolt: None, rings: None, trails: vec![], beaming: false, word: None,
            fo: Default::default(), pr: Default::default(), sc: Default::default(), ar_: Default::default(), ti: Default::default(), vt: None, bare: false };
        g.play("fall"); g.spawn(); g.last_x = g.p.x; g.sounds.clear(); g.stat.total = g.ents.iter().filter(|e| [24.0, 25.0].contains(&g.o[**e].pick)).count() as i32; // three lives when a level is started alone; Flow in menu.rs puts in the number chosen in the options
        g.begin(); if g.r.ring { g.arena_start(); } if level == 9 { g.titans_start(); } if level == 11 { g.vortex_start(); } Ok(g)
    }
    /// A table of the level's record at 10068af0
    #[inline] pub fn d(&self, k: u32) -> u32 { self.t.u32(self.base + k) }
    pub fn bank(&self, n: i32) -> Option<Rc<Bank>> { if let Some(b) = self.banks.borrow().get(&n) { return b.clone(); } let b = if n != 0 { self.ar.bank(&(self.t.bank_path(n) + "\\ANIMPSX.BIN")).ok().map(Rc::new) } else { None }; self.banks.borrow_mut().insert(n, b.clone()); b }
    pub fn frame_of(&self, bank: i32, n: i32) -> Option<Rc<Frame>> { self.bank(bank).and_then(|b| b.frame(n)) }
    #[inline] pub fn water(&self) -> f64 { water_of(self.level) }

    // ---- placing ----
    fn spawn(&mut self) {
        self.fx = vec![]; if self.level == 9 { return; } let (t, m, l) = (self.t.clone(), self.map.clone(), self.level); let pt = self.d(0x40); let mut out: Vec<Id> = vec![]; let places = &m.areas[0].place;
        for q in places { let e = pt + q.kind as u32 * 10; let ty = t.u16(e + 8); let (k, id) = (ty & 0x7000, (ty & 0xfff) as u32); let (a, bank) = if k == 0 { let r = self.d(0x18) + id * 16; (t.u32(r), t.byte(r + 12)) } else if k == 0x4000 || k == 0x2000 { let r = self.d(if k == 0x4000 { 0x20 } else { 0x28 }) + id * 8; (t.u32(r), t.byte(r + 6)) } else { continue };
            if a == 0 || bank == 0 { continue; } let w = t.u16(e + 6); out.push(self.o.add(Ent { x: (q.x + t.s16(e)) as f64, y: (q.y + t.s16(e + 2)) as f64, z: (q.z + t.s16(e + 4)) as f64, ty, bank, a, left: 0.0, flip: w & 0x1000 != 0, tag: (w & 63) as f64, mark: w, ..Default::default() })); }
        let have: std::collections::HashSet<(i32, i32, i32)> = out.iter().map(|e| { let e = &self.o[*e]; (e.x as i32, e.y as i32, e.ty) }).collect();
        for q in places { // adds what the plain list lacks: script lists for actors, letters, checkpoints, enemy roles
            let e = pt + q.kind as u32 * 10; let (ty, w) = (t.u16(e + 8), t.u16(e + 6)); let k = ty & 0x7000; let (x, y, z) = (q.x + t.s16(e), q.y + t.s16(e + 2), q.z + t.s16(e + 4)); let base = Ent { x: x as f64, y: y as f64, z: z as f64, ty, left: 0.0, flip: w & 0x1000 != 0, tag: (w & 63) as f64, mark: w, wide: w & 0x40 != 0, ..Default::default() }; if have.contains(&(x, y, ty)) { continue; }
            if ty == 0x200b { let n = w & 0x3f; let a = t.u32(0x100537e0 + n as u32 * 4); if n < 8 { out.push(self.o.add(Ent { letter: n as f64, a, bank: 2, ..base })); } }
            else if k == 0 {
                let r = self.d(0x18) + (ty & 0xfff) as u32 * 16; let (list, bank) = (t.u32(r + 4), t.byte(r + 12)); if list != 0 && bank != 0 { let a = t.u32(list); out.push(self.o.add(Ent { list, bank, a, i: -1, anim: 0.0, pairs: true, ..base.clone() })); } else if ty == 4 && l == 5 { out.push(self.o.add(Ent { ball: Some(Ball::Rest), crate_: true, tall: 48.0, frame: 3, vx: 0.0, vy: 0.0, ..base.clone() })); }
                else if ty == 0x4c && l == 1 || ty == 0x48 && l == 5 { let looks = t.u32(r) + 4; let frame = t.u16(looks + if ty == 0x48 { rand(8) as u32 * 2 } else { 0 }); out.push(self.o.add(Ent { ball: Some(Ball::Rest), crate_: ty == 0x48, looks, frame, vx: 0.0, vy: 0.0, ..base.clone() })); } else if t.u32(r) == 0 || bank == 0 { out.push(self.o.add(base.clone())); }
                let me = out.last().copied(); let part = t.u32(r + 8); if part != 0 { for n in 0..24 { let o = part + n * 12; let id = t.u16(o + 6); let k = id & 0x7000; if id == 0 { break; } if k != 0x2000 && k != 0x4000 { continue; }
                    let s = self.d(if k == 0x4000 { 0x20 } else { 0x28 }) + (id & 0x1ff) as u32 * 8; let a = t.u32(s); if a != 0 || grips(id) || id == 0x4023 { let word = if id == 0x4023 || id == 0x2027 { t.u16(o + 10) as f64 } else { f64::NAN }; out.push(self.o.add(Ent { x: base.x + t.s16(o) as f64, y: base.y + t.s16(o + 2) as f64, z: base.z + t.s16(o + 4) as f64, ty: id, a, bank: t.u16(s + 6) & 255, of: me, frame: if id == 0x4023 { t.s16(o + 8) } else { 0 }, word, ..base.clone() })); } } }
            } else if grips(ty) || l == 5 && ty == 0x202d { out.push(self.o.add(base)); }
        }
        if l == 1 { for id in [0x41, 0x47] { let mut two: Vec<Id> = out.iter().copied().filter(|e| self.o[*e].ty == id).collect(); two.sort_by(|a, b| self.o[*a].x.total_cmp(&self.o[*b].x)); for e in two.iter().skip(1) { out.retain(|q| q != e); } } } // 10026640: both ends of a bridge are in the list, it is built once, from the left one
        if l == 1 || l == 5 { for e in out.clone() { if props::has_kids(l, self.o[e].ty) { out.retain(|q| self.o[*q].of != Some(e)); let k = self.kids(e); out.extend(k); } } } // groups whose parts have handlers of their own: props.rs
        self.ents = out.clone(); for e in &out { if self.o[*e].of.is_none() && settles(l, self.o[*e].ty) { let y = self.o[*e].y; self.settle(*e); let d = self.o[*e].y - y; for q in &out { if self.o[*q].of == Some(*e) { self.o[*q].y += d; } } } }
        let mut n = 0; while n < self.ents.len() { let e = self.ents[n]; n += 1;
            { let e = &mut self.o[e]; if e.ty == 0x38 && l == 5 { e.far = true; } e.hx = e.x; e.hy = e.y; e.hz = e.z; } let (ty, k, id) = (self.o[e].ty, self.o[e].ty & 0x7000, self.o[e].ty & 0xfff);
            if k == 0x2000 && [2, 0xb, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d].contains(&id) { self.o[e].pick = id as f64; }
            if !self.o[e].pick.is_nan() && l < 6 { let e = &mut self.o[e]; e.cast = 9.0; if e.letter.is_nan() { e.i = i(e.x + e.y) >> 1 & 7; } } if grips(ty) { self.o[e].grip = true; if ty == 0x202b && l == 5 { self.o[e].frame = 0xb; } }
            if ty == 0x200a { self.o[e].exit = true; self.o[e].cast = 9.0; let (x, y, z) = self.at(e); let f = self.floor(x, y, z); if let Some(d) = f.down { if l < 6 && d < 320.0 { self.o[e].y += d; } } } // 10013840
            if self.o[e].ball.is_some() { self.drop(e); }
            if k == 0x4000 && (10..=15).contains(&id) { self.o[e].check = (id - 10) as f64; }
            if !self.o[e].check.is_nan() || [2.0, 18.0, 19.0, 26.0, 27.0, 28.0, 29.0].contains(&self.o[e].pick) { let (x, y, z) = self.at(e); let f = self.floor(x, y, z); let e = &mut self.o[e]; match (f.up, f.down) { (Some(u), _) if u < 40.0 => e.y -= u, (_, Some(d)) => e.y += d, _ => {} } e.hy = e.y; }
            if k == 0 { let b = Rc::new(self.o[e].clone()); self.o[e].base = Some(b); self.o[e].reach = reach_of(l, id); self.enter(e); }
            if self.o[e].cast.is_nan() && k == 0 { self.o[e].cast = shade_of(l, id); }
        }
        let slab = |s: &Self, e: Id| s.o[e].of.filter(|q| !s.o[*q].slab.is_nan()); for e in self.ents.clone() { if let Some(q) = slab(self, e) { self.o[q].parts.push(e); } } self.ents = self.ents.iter().copied().filter(|e| slab(self, *e).is_none()).collect();
    }
    #[inline] pub fn at(&self, e: Id) -> (f64, f64, f64) { let e = &self.o[e]; (e.x, e.y, e.z) }
    fn enter(&mut self, e: Id) {
        let id = self.o[e].ty & 0xfff; if let Some(f) = foe_of(self.level, id) { self.o[e].foe = Some(f); self.o[e].hp = f.hp; if f.bird { self.bird_start(e); } if f.fish { self.o[e].wait = rand(60) as f64; self.set_anim(e, 0); } } self.foe_start(e, id); if self.level == 5 && (0x30..=0x32).contains(&id) { let n = rand(12); self.set_anim(e, n); } // 100342f0: also when made again
    }
    /// Made anew at its place, nothing remembered
    pub fn revive(&mut self, e: Id) { let q = &self.o[e]; let (base, reach, cast) = (q.base.clone(), q.reach, q.cast); let b = match &base { Some(b) => (**b).clone(), None => Ent::default() }; self.o[e] = Ent { id: Some(e), base, reach, cast, ..b }; self.enter(e); }
    // ---- animation ----
    /// The upper bits of id are explained in audio.rs; a negative one stops the sound
    pub fn sfx(&mut self, id: i32, at: impl Into<Option<Who>>) { let mut at = at.into(); if id < 0 { self.sounds.push(Sfx { id, at, from: None }); return; } let id = id & 0x1ffff; if id & 0x7ff == 0 { return; } if at.is_none() && id & 0xf800 != 0 || self.level == 9 && at == Some(Who::Thing(self.ti.hero)) { at = HERO; } /* on Pegasus his script belongs to a thing without a place */ self.sounds.push(Sfx { id, at, from: None }); }
    /// At a column, in his height and lane
    pub fn sfx_x(&mut self, id: i32, x: f64) { let at = Some(Who::Spot(x, self.p.py(), self.p.z)); self.sfx(id, at); }
    pub fn set_anim(&mut self, e: Id, n: i32) { let (t, l) = (self.t.clone(), self.o[e].list); let at = |n: i32| l.wrapping_add((n * 4) as u32); let mut n = n; let mut a = t.u32(at(n)); if a == 0 { n = t.s16(at(n + 1)); a = t.u32(at(n)); } let e = &mut self.o[e]; e.anim = n as f64; e.a = a; e.i = -1; e.left = 0.0; }
    /// sub_100283e0: returns true when the script ends or loops
    pub fn pair_step(&mut self, e: Id) -> bool {
        { let e = &mut self.o[e]; e.left -= 1.0; if e.left >= 0.0 { return false; } } let t = self.t.clone(); let mut done = false;
        for _ in 0..64 {
            let (c, v) = { let e = &mut self.o[e]; e.i += 1; let a = e.a.wrapping_add((e.i * 4) as u32); (t.s16(a), t.s16(a.wrapping_add(2))) }; let vf = v as f64;
            if c >= 0 { let e = &mut self.o[e]; e.frame = c; e.left = vf; return done; }
            let q = &mut self.o[e];
            match c {
                -1 | -4 => { if c == -4 { let n = q.anim as i32 + 1; self.set_anim(e, n); if self.o[e].a == 0 { return true; } } self.o[e].i = -1; if done && c == -1 { return done; } done = true; }
                -41 => q.st = vf, -10 => self.think(e), -11 => self.cue(e, v), -13 => q.on = false, -14 => q.on = true, -15 => q.on = !q.on, -16 => q.pace = vf + 1.0, -43 => q.run = vf / 256.0, -44 => q.vy = vf / 256.0, -2 => q.dir = !q.dir, -3 => q.flip = !q.flip,
                -40 => self.sfx(if v & 0xf800 != 0 { v } else { v | 0x10000 }, e), /* without flags the sound has no place, 10006da0 */ -39 => self.sfx(v, NOWHERE),
                -6 | -7 => { q.dead = true; return true; } -18 => q.bank = v & 255, -24 => q.part = vf, -32 => q.gear = vf, -46 => self.sfx(-0x800, e), /* all sounds of this thing stop, 10007ef6 */ -31 => self.shed(e, v),
                -26 => q.x += if q.dir { -vf } else { vf }, -27 => q.y += vf, -28 => q.z += vf, -25 => { q.x = q.hx; q.y = q.hy; q.z = q.hz; }
                -12 => { self.set_anim(e, v); done = true; } _ => {}
            }
        }
        done
    }
    /// Anim_Step for objects and effects: frames and the commands that matter for looks
    pub fn step(&mut self, e: Id) {
        { let e = &mut self.o[e]; let l = e.left; e.left -= 1.0; if l > 0.0 { return; } } let t = self.t.clone(); let word = |q: &Ent, n: i32| q.a.wrapping_add((n * 2) as u32); let mut dur = t.s16(self.o[e].a);
        for _ in 0..64 {
            let q = &mut self.o[e]; q.i += 1; let c = t.s16(word(q, q.i)); if c >= 0 { q.frame = c; q.left = dur as f64; return; } let v = word(q, q.i + 1);
            match c { -1 => q.i = 0, -9 => dur = t.s16(v), -0x12 => q.bank = t.byte(v), -0x1f => if !q.x.is_nan() { self.shed(e, t.u16(v)); }, -3 => q.flip = !q.flip, -6 | -7 | -8 => { if q.temp { q.dead = true; return; } q.i = 0; } _ => {} }
            if [-0x29, -0x28, -0x27, -0x1f, -0x12, -0x11, -0x10, -9].contains(&c) { self.o[e].i += 1; }
        }
    }
    /// Entity_GetHitBox 1002a880: x0, y0, z0, x1, y1, z1 in the world, in whole dots
    pub fn boxn(&self, e: Id, n: usize) -> Option<Box6> { let q = &self.o[e]; self.box_at(q, n, q.flip).map(|b| b.map(f64::floor)) }
    pub fn box0(&self, e: Id) -> Option<Box6> { self.boxn(e, 0) }
    /// The same with the fraction of its place; for things to stand on, where a turned model counts as it is, 1002a220
    pub fn box_at(&self, e: &Ent, n: usize, turned: bool) -> Option<Box6> {
        let s = if e.size.is_nan() { 256 } else { i(e.size * 256.0) }; let grow = |v: i32| (v.wrapping_mul(s) >> 8) as f64; // 10031ec0, 10030e40: boxes grow with the picture
        if e.bank == 0 && e.frame != 0 { let m = self.map.c.model(e.frame)?; let b = m.boxes.get(n)?.map(grow); return Some([if turned { e.x - b[0] - b[3] } else { e.x + b[0] }, e.y + b[1], e.z + b[2], if turned { e.x - b[0] } else { e.x + b[0] + b[3] }, e.y + b[1] + b[4], e.z + b[2] + b[5]]); }
        let f = self.frame_of(e.bank, e.frame)?; let q = f.boxes.get(n)?; if q.iter().all(|v| *v == 0) { return None; }
        let (x, y, z) = (grow(q[0]), grow(q[1]), grow(q[2] >> 1)); let w = x + grow(q[3] - q[0]); Some([if e.flip { e.x - w } else { e.x + x }, e.y + y, e.z + z, if e.flip { e.x - x } else { e.x + w }, e.y + y + grow(q[4] - q[1]), e.z + z + grow((q[5] >> 1) - (q[2] >> 1))])
    }
    pub fn body(&self, n: usize) -> Option<Box6> {
        let p = &self.p; let f = self.frame_of(p.bank, p.frame); if p.bank == 0 { return self.box_at(&Ent { frame: p.frame, x: p.px(), y: p.py(), z: p.z, flip: p.left, ..Default::default() }, n, p.left).map(|b| b.map(f64::floor)); } let f = f?; let q = f.boxes.get(n)?; if q.iter().all(|v| *v == 0) { return None; } let (px, py) = (p.px(), p.py()); let g = q.map(|v| v as f64); let (a, b) = ((q[2] >> 1) as f64, (q[5] >> 1) as f64);
        Some([if p.left { px - g[3] } else { px + g[0] }, py + g[1], p.z + a, if p.left { px - g[0] } else { px + g[3] }, py + g[4], p.z + b].map(f64::floor))
    }

    // ---- ground ----
    /// Arenas are 4096 round
    #[inline] pub fn lap(&self, x: i32) -> i32 { if self.r.ring { (x.wrapping_sub(64) & 4095) + 64 } else { x } }
    /// Collision_FloorHeight: distance down and up to the ground of the map alone
    pub fn map_floor(&self, x: f64, y: f64, z: f64) -> Ground {
        let x = self.lap(i(x)); let m = &self.map; let a = &m.areas[0]; let row = (a.rows - 1).min((i(z + 63.0) & 0xffff) >> 7); let sec = m.section_at(x >> 6); let yy = y - 32.0; let zz = 63 - ((i(z + 63.0) >> 1) & 63); let mut g = Ground::default(); let mut end = a.h - 1; let c0 = i(yy) >> 6; if yy < 0.0 || c0 >= a.h || yy.is_nan() { return g; } // z is taken without its sign: in front of the first row counts the last one
        for c in c0..a.h { let h = self.col_height(m.cell(&sec, row, x >> 6, c), x & 63, zz); let d = (c * 64 - h) as f64 - yy; if h >= 0 && d >= 0.0 { g.down = Some(d); end = c; break; } }
        for c in (0..=end).rev() { let h = self.col_height(m.cell(&sec, row, x >> 6, c), x & 63, zz); let d = (h - c * 64) as f64 + yy; if h >= 0 && d >= 0.0 { g.up = Some(d); break; } } g
    }
    fn col_height(&self, w: u32, x: i32, z: i32) -> i32 {
        let n = (w >> 1 & 0x3ff) as i32; if n == 0 { return -1; } let b = self.map.c.block(n); if b.col == 0 { return -1; } let x = if w & 1 != 0 { 63 - x } else { x }; let u = &self.map.c.b; let c = u.or0(b.col) as usize; let q = b.col + 1; const MUL: [i32; 5] = [4, 8, 16, 32, 64]; const MASK: [i32; 5] = [63, 31, 15, 7, 3]; const CNT: [i32; 5] = [1, 2, 4, 8, 16];
        let val = |k: usize| (u.or0(k) & 0x3f) as i32 * 2; let (nx, sx) = (c & 15, c >> 4); if nx > 4 || sx > 5 { return -1; } let fx = (x & MASK[nx]) * MUL[nx]; let mut k = q; if sx > 0 { k += ((MUL[sx - 1] * z >> 8) * (CNT[nx] + 1)) as usize; } k += (MUL[nx] * x >> 8) as usize;
        let c = u.or0(k); if c & 0x80 != 0 { return -1; } if c & 0x40 != 0 { return val(k); } let a = val(k) + ((val(k + 1) - val(k)) * fx >> 8); if sx == 0 { return a; }
        let r = k + CNT[nx] as usize + 1; let b = val(r) + ((val(r + 1) - val(r)) * fx >> 8); let nz = sx - 1; a + ((b - a) * (z & MASK[nz]) * MUL[nz] >> 8)
    }
    /// Boulder: actor 2, made by the spawner 0x4c. Walk into it to lift it, sword button to put it down
    pub fn ball_at(&self, x: f64, y: f64) -> Option<Id> { self.solids.iter().copied().find(|e| lying(&self.o[*e]) && within(self.box0(*e), x, y, self.p.z)) }
    pub fn drop(&mut self, b: Id) { let (x, y, z) = self.at(b); if let Some(d) = self.map_floor(x, y, z).down { let r = self.radius(b); self.o[b].y += d - r; } }
    fn radius(&self, b: Id) -> f64 { let t = self.o[b].tall; if t.t() { t } else { BALL } }
    /// 100296e0: the same for boulders, slabs and platforms, whose tops can be stood on; `on` is the nearest of them. `land` and `over` are for the end of a fall (10029870): only what is above, and the distance to anything but a slab is rounded up
    pub fn deck_at(&self, x: f64, y: f64, z: f64) -> Deck {
        let mut g = Deck::default(); let mut best = None;
        let mut put = |top: f64, b: Id, slab: bool| { let d = top - y; if d >= 0.0 { if g.down.is_none_or(|v| d.floor() < v) { g.down = Some(d.floor()); g.on = Some(b); } return; } let n = (-d).floor(); let l = if slab { n } else { (-d).ceil() }; if g.up.is_none_or(|v| n < v) { g.up = Some(n); best = Some(b); } if g.land.is_none_or(|v| l < v) { g.land = Some(l); g.over = Some(b); } };
        for &id in &self.ents { let b = &self.o[id];
            if lying(b) { let tall = b.tall.t(); if Some(id) != self.mover && (x - b.x).abs() <= if tall { 24.0 } else { BALL } && (z - b.z).abs() <= if tall { 24.0 } else if b.crate_ { 32.0 } else { 28.0 } { put(b.y - self.radius(id), id, !b.slab.is_nan()); } }
            else if !b.slab.is_nan() && i(b.top) < 3 { if let Some(q) = self.box_at(b, 0, false) { if z >= q[2] && z <= q[5] { if let Some(v) = self.top_of(id, x) { put(v, id, true); } } } } // 1002a330
            else if b.deck && !b.gone && Some(id) != self.mover { if let Some(q) = self.box_at(b, 0, false) { if x >= q[0] && x <= q[3] && z >= q[2] && z <= q[5] { put(q[1], id, !b.slab.is_nan()); } } } }
        if let Some(u) = g.up { if g.down.is_none_or(|d| u < d) { g.on = best; } } g
    }
    /// 10029b70: how high its top is there, whatever the depth; None = beside it
    pub fn top_of(&self, id: Id, x: f64) -> Option<f64> {
        let b = &self.o[id]; if lying(b) { return if (x - b.x).abs() <= if b.tall.t() { 24.0 } else { BALL } { Some(b.y - self.radius(id)) } else { None }; } let q = self.box_at(b, 0, false)?; if x < q[0] || x > q[3] { return None; } if b.slab.is_nan() { return Some(q[1]); }
        let n = i(b.top); let v = if n < 3 { let a: u32 = *[0x10051ff8u32, 0x10052050, 0x100520a8].get(n as usize)?; self.t.byte(a + (i(x - q[0]) >> 2) as u32) as i8 as i32 } else { 127 }; if v == 127 { None } else { Some(q[1] + v as f64) } // 1002a330
    }
    pub fn floor(&self, x: f64, y: f64, z: f64) -> Ground { let mut f = self.map_floor(x, y, z); let o = self.deck_at(x, y, z); if let Some(d) = o.down { if f.down.is_none_or(|v| d < v) { f.down = o.down; } } if let Some(u) = o.up { if u < 40.0 && f.up.is_none_or(|v| u < v) { f.up = o.up; } } f }
    /// Surface attribute of a point, looked up in the level's flag table (10020d30, z without its sign as in floor)
    pub fn attr(&self, x: f64, y: f64, z: f64) -> i32 {
        let (x, yy, z) = (self.lap(i(x)), i(y + 32.0), i(z)); let m = &self.map; let a = &m.areas[0]; let b = &m.c.b; let row = (a.rows - 1).min((z & 0xffff) + 64 >> 7); let n = (m.cell(&m.section_at(x >> 6), row, x >> 6, yy >> 6) >> 24 & 0x7f) as i64; if n == 0 { return 0; }
        let e = (m.c.blocks as i64 + 4 * [10, 12, 14, 16, 18].iter().map(|k| b.u16(*k) as i64).sum::<i64>() - 4 + n * 4) as usize; if e + 4 > b.len() { return 0; } let q = e as i64 + b.s32(e) as i64; if q < 0 || q as usize + 2 > b.len() { return 0; } let q = q as usize; let h = b.u16(q) as usize; let q = q + 2; if h == 0 { return b.or0(q) as i32; }
        let (nx, ny, nz) = (h & 15, h >> 4 & 15, h >> 8); if nx > 4 || ny > 4 || nz > 4 { return 0; } const MUL: [i32; 5] = [0, 8, 16, 32, 64]; const CNT: [i32; 5] = [1, 2, 4, 8, 16]; let k = (MUL[nx] * (x & 63) >> 8) + (MUL[ny] * (yy & 63) >> 8) * CNT[nx] + (MUL[nz] * (z + 63 >> 1 & 63) >> 8) * CNT[nx] * CNT[ny]; b.or0(q + k as usize) as i32
    }
    pub fn flags(&self, x: f64, y: f64) -> i32 { self.flags_at(x, y, self.p.z) }
    /// Things that stand in the way come first (1002a170); 7 = boulders and blocks
    pub fn flags_at(&self, x: f64, y: f64, z: f64) -> i32 { let e = self.solids.iter().copied().find(|e| within(self.box0(*e), x, y, z)); self.kind_of(match e { Some(e) => { let s = self.o[e].solid; if s.t() { s as i32 } else { 7 } } None => self.attr(x.floor(), y.floor(), z.floor()) }) }
    pub fn kind_of(&self, n: i32) -> i32 { let f = match self.gate.iter().find(|g| g.0 == n) { Some(g) if g.1 != 0 => g.1, _ => self.t.u16(self.d(0x44) + n as u32 * 2) }; if f & 0x8000 != 0 { 0 } else { f } }

    // ---- places: a new thing takes the first free place of its kind after the last one given out (10026f70, 100275d0, 10027b00). The places are worked through in order: it moves in the same tick unless its place has had its turn, and at one depth the lower place lies on top ----
    pub fn reset_places(&mut self) { self.taken = Default::default(); let a = [8, 12, 16].map(|n| self.d(n)); let (lo, hi) = (|v: u32| (v & 0xffff) as i32, |v: u32| (v >> 16) as i32); self.first = [lo(a[0]), hi(a[0]), lo(a[1])]; self.last = [hi(a[1]), lo(a[2]), hi(a[2])]; self.turn = self.first; self.serial = 0.0; self.taken[2].insert(self.first[2], Slot { e: None, no: f64::NAN, of: false }); /* the shadow of Hercules */ for e in &self.ents { self.o[*e].place = f64::NAN; } }
    pub fn live(&self, e: Id) -> bool { let e = &self.o[e]; !e.gone && !e.asleep && e.awake != Some(false) && !e.anew && !(e.own && e.of.is_some_and(|q| self.o[q].anew)) } // a group is taken away with its parts, 1003cb90, and their places are free
    /// maker: still has its own place while it makes something, even if it is gone after that; false = no place left, then it is not made
    fn give(&mut self, e: Id, maker: Option<Id>) -> bool {
        let k = kind(self.o[e].ty); let Some(at) = self.free(k, maker) else { return false }; self.serial += 1.0; let no = self.serial; self.taken[k].insert(at, Slot { e: Some(e), no, of: false }); let q = &mut self.o[e]; q.no = no; q.place = at as f64; q.drawn_at = None;
        if q.cast >= 34.0 { let k = kind(0x2000 | i(q.cast)); if let Some(at) = self.free(k, maker) { self.taken[k].insert(at, Slot { e: Some(e), no, of: true }); self.o[e].shade_at = at as f64; } } true
    }
    fn free(&mut self, k: usize, maker: Option<Id>) -> Option<i32> {
        let lo = self.first[k]; let n = self.last[k] - lo;
        for j in 0..n { let at = lo + (self.turn[k] - lo + j) % n; if let Some(c) = self.taken[k].get(&at) { let busy = match c.e { None => true, Some(e) => c.no == self.o[e].no && (Some(e) == maker || self.live(e)) }; if busy { continue; } } self.turn[k] = at; return Some(at); } None
    }
    fn arrive(&mut self, maker: Option<Id>) { for e in std::mem::take(&mut self.fx) { if self.give(e, maker) { self.ents.push(e); } else { self.o[e].gone = true; } } } // shortcut: places are given when the maker is done, not while it works; ask for them in fx.push if one that goes first and makes after that ever matters
    fn stir(&mut self, e: Id) { // Placement_SpawnNearCamera 10026480, before anything moves: what was taken away is made again just outside the picture
        if self.o[e].ball.is_some() && self.o[e].looks != 0 { self.renew(e); } if !self.live(e) { self.o[e].place = f64::NAN; } let q = &self.o[e]; if q.gone { return; } let far = (or(q.hx, q.x) - self.cam.x).abs(); let wide = if q.base.as_ref().map_or(q.wide, |b| b.wide) { 661.0 } else { 417.0 };
        if q.asleep { if !(far > 191.0 && far < wide) { return; } self.revive(e); } if self.o[e].awake == Some(false) { let w = self.wakes(self.o[e].of.unwrap_or(e)); self.o[e].awake = Some(w); } let q = &mut self.o[e]; if q.anew && far < wide { q.anew = false; q.remade = true; }
    }
    /// Placed things are made when their place comes near: 100262a0 at the start of a life, 10026480 later, only outside the picture
    fn wakes(&self, e: Id) -> bool { let e = &self.o[e]; let d = e.hx - self.cam.x; let wide = e.mark & 0x40 != 0; if self.fresh { return e.mark & 0x800 != 0 || d >= if wide { -660.0 } else { -546.0 } && d <= if wide { 660.0 } else { 540.0 }; } d.abs() > 191.0 && d.abs() < if wide { 661.0 } else { 417.0 } }
    fn renew(&mut self, b: Id) { // Spawner_Update 100103c0: made with its place, it makes the thing while that place is just off the screen, and again when it is lost
        if self.level == 5 && self.p.z > 112.0 && self.ents.iter().any(|e| self.o[*e].ai == Some(Ai::Minotaur) && self.o[*e].st == 9.0) { self.o[b].gone = true; self.o[b].looks = 0; return; } // the Minotaur is down: no more blocks, not even the one on his shoulder
        if !self.o[b].maker { let w = self.wakes(b); self.o[b].maker = w; if !w { return; } } let q = &self.o[b]; let (x, y, z) = (q.hx, q.hy, q.hz); let home = Ent { x, y, z, ..Default::default() }; let far = self.off_at(&home, 512.0, f64::NAN);
        if !self.o[b].gone { if far && self.off(b, 512.0, f64::NAN) { self.o[b].gone = true; self.o[b].maker = false; } return; } // both far away: taken away, and made anew
        if far { self.o[b].maker = false; } else if self.off_at(&home, 48.0, f64::NAN) { let crate_ = self.o[b].crate_; let frame = self.t.u16(self.o[b].looks + if crate_ { rand(8) as u32 * 2 } else { 0 }); let q = &mut self.o[b]; q.x = x; q.y = y; q.z = z; q.gone = false; q.ball = Some(Ball::Rest); q.turn = 0.0; q.vx = 0.0; q.vy = 0.0; q.frame = frame; self.drop(b); if crate_ { self.make_fx(Ent { ty: 0x202c, temp: true, hide: true, ai: Some(Ai::Gravel), wait: 60.0, left: 0.0, ..home }); } }
    }
    /// A new thing of this tick; it joins the others when its maker is done
    pub fn make_fx(&mut self, e: Ent) -> Id { let e = self.o.add(e); self.fx.push(e); e }
    pub fn play_world(&mut self) { // everything except Hercules
        let me = self.body(0); self.tick += 1; self.map.animate(self.tick); self.street(); self.nessus_arena(); if self.stat.quick != 0 { self.stat.quick -= 1; }
        if self.life_start != 0 { self.life_start -= 1; } if !self.r.ring { self.aim_now(); } self.slab_hit(); let old = self.r.ring || self.level > 5; let mut n = 0; while n < self.ents.len() { let e = self.ents[n]; self.stir(e); n += 1; }
        if !old { for e in self.ents.clone() { if self.o[e].place.is_nan() && self.live(e) { self.give(e, None); } } self.arrive(None); }
        for k in 0..3 { // 10025d00: actors, then objects, then effects
            if k == 1 { self.use_powers(); } if !old { for at in self.first[k]..self.last[k] { let Some(Slot { e: Some(e), no, of: false }) = self.taken[k].get(&at).copied() else { continue }; if no == self.o[e].no && self.live(e) { self.move_one(e, me); self.arrive(Some(e)); } } continue; }
            for e in self.ents.clone() { if kind(self.o[e].ty) == k { self.move_one(e, me); } } // shortcut: in the arenas and the vortex, whose helpers are not all things of the original, a new thing always comes after its maker; give those their own lists before numbering the places
            for _ in 0..9 { let (l, rest): (Vec<Id>, Vec<Id>) = self.fx.iter().partition(|e| kind(self.o[**e].ty) == k); if l.is_empty() { break; } self.fx = rest; self.ents.extend(&l); for e in l { self.move_one(e, me); } }
        }
        let o = &self.o; self.ents.retain(|e| !(o[*e].temp && o[*e].gone)); self.pounded = false; self.fresh = false;
    }
    /// 1002a170 asks the objects first, then the actors, by place
    pub fn list_solids(&mut self) { let o = &self.o; let mut l: Vec<Id> = self.ents.iter().copied().filter(|e| (o[*e].solid.t() || lying(&o[*e])) && !o[*e].gone).collect(); l.sort_by(|a, b| kind(o[*b].ty).cmp(&kind(o[*a].ty)).then(or(o[*a].place, 0.0).total_cmp(&or(o[*b].place, 0.0)))); self.solids = l; }
    fn move_one(&mut self, e: Id, me: Option<Box6>) {
        let dx = (self.o[e].x - self.cam.x).abs(); if !self.live(e) { return; }
        if let Some(r) = self.o[e].reach { if !self.o[e].asleep && self.off(e, r[0], r[1]) { let q = &mut self.o[e]; if !(q.hp > 0.0) && q.ai == Some(Ai::Skeleton) { q.x = q.hx; q.y = q.hy; q.z = q.hz; q.anew = true; self.settle(e); return; } /* only its state is kept: the bones lie at its first place when he comes back */ if q.hp <= 0.0 || q.st == 35.0 || q.st == 37.0 { q.gone = true; } else { self.rest(e); } return; } }
        { let q = &mut self.o[e]; q.was = Some([q.x, q.y, match q.was { Some(w) if kind(q.ty) == 1 => w[2], _ => q.z }]); if q.safe.t() { q.safe -= 1.0; } } // 100258e0: of an object the depth stays the one it was made at
        if self.o[e].ball.is_some() { if Some(e) == self.carry { self.haul(); if Some(e) != self.carry || self.p.pose > 0 { return; } } match self.o[e].ball { Some(Ball::Roll) => self.roll(e), Some(Ball::Thrown) => self.hurl(e), _ => if !self.o[e].tall.t() { let y = self.o[e].y; self.settle(e); if self.o[e].y != y { self.o[e].y -= BALL; } } } return; } // at rest it goes down to the ground of the map, whatever it lies on (10013d70)
        let q = &self.o[e]; if !q.slab.is_nan() { return; } if q.rock.t() { self.rock_hit(e); return; } if !q.column.is_nan() || !q.boulder.is_empty() { self.missile(e); return; }
        if q.exit { let m = overlap(me, deep(self.box0(e))); self.gateway(e, m); }
        if self.o[e].ai.is_some() { self.act(e); let q = &mut self.o[e]; if q.dead || q.st == 35.0 && dx > 400.0 && q.ai != Some(Ai::Nessus) { q.gone = true; } return; }
        if !self.o[e].check.is_nan() { let c = self.o[e].check as i32; if c != self.checkpoint && overlap(me, deep(self.box0(e))) { self.checkpoint = c; self.sfx(0x28, NOWHERE); } let a = if c == self.checkpoint { 0x10053370 } else { 0x100533c8 }; let q = &mut self.o[e]; if q.a != a { q.a = a; q.i = 0; q.left = 0.0; } } // 100139f0
        if !self.o[e].pick.is_nan() && self.level < 6 { let again = self.again(e, 256.0); let q = &mut self.o[e]; if again { q.i = if q.letter.is_nan() { i(q.x + q.y) >> 1 & 7 } else { 0 }; q.left = 0.0; } q.disc = q.i as f64; } // 10012c00
        let q = &self.o[e]; let foe = q.foe; if foe.is_some_and(|f| f.bird) { self.bird(e); return; } if foe.is_some_and(|f| f.fish) { self.fish(e); } else if q.pairs { self.pair_step(e); } else if q.a != 0 { self.step(e); }
        if self.o[e].dead { self.o[e].gone = true; return; }
        if !self.o[e].pick.is_nan() { self.swap(e); if !self.dying && overlap(me, self.box0(e)) { self.take(e); } }
        else if !self.o[e].check.is_nan() { self.sign9(e); }
        else if let Some(f) = self.o[e].foe.filter(|f| f.hurt != 0) { let q = &self.o[e]; let n = if q.hp.t() && !q.safe.t() { self.struck(e, false, 100.0) } else { 0.0 }; if n.t() { let q = &mut self.o[e]; q.hp -= n; q.safe = 10.0; if q.hp <= 0.0 { self.kill(e); } } else if overlap(me, self.box0(e)) { let x = self.o[e].x; self.hurt(f.hurt, x, 0); } }
    }
    fn act(&mut self, e: Id) {
        use Ai::*; match self.o[e].ai.unwrap() {
            Thug => self.thug(e), Skeleton => self.skeleton(e), Centaur => self.centaur(e), Griffon => self.griffon(e), Hopper => self.hopper(e), Minotaur => self.minotaur(e), Harpy => self.harpy(e), Guard => self.guard(e), Citizen => self.citizen(e), Nessus => self.nessus(e),
            Piece => self.piece(e), Dropped => self.dropped(e), Gear => self.gear(e), Group => self.group(e), Target => self.target(e), Roller => self.roller(e), Hub => self.hub(e), Pot => self.pot(e), Dropper => self.dropper(e), Head => self.head(e), Spit => self.spit(e), Barrel => self.barrel(e), Leaf => self.leaf(e), Tub => self.tub(e), Fish1 => self.fish1(e), Fish2 => self.fish2(e), StoneGate => self.stone_gate(e), LiftGate => self.lift_gate(e), Bridge => self.bridge(e), Windmill => self.windmill(e), Idler => self.idler(e), Range => self.range(e), Popup => self.popup(e), Prize => self.prize(e), Statue => self.statue(e), Phil => self.phil(e),
            Fireball => self.fireball(e), Thrower => self.thrower(e), Rock => self.rock(e), Splash => self.splash(e), Bit => self.bit(e), Feather => self.feather(e), Ring => self.ring(e), Salmon => self.salmon(e), Voice => self.voice(e), Mist => self.mist(e), Falls => self.falls(e), Stream => self.stream(e), Gravel => self.gravel(e), Sign => self.sign(e), Runner => self.runner(e), Walker => self.walker(e), Vendor => self.vendor(e), Shaker => self.shaker(e), StoneFall => self.stone_fall(e), SplinterFall => self.splinter_fall(e), Gloomy => self.gloomy(e), Stormy => self.stormy(e), Strike => self.strike(e), Charger => self.charger(e), Bone => self.bone(e),
            Goat => self.goat(e), Blaze => self.blaze(e), Cinder => self.cinder(e), Arrow => self.arrow(e), Crumb => self.crumb(e), SlabPiece => self.slab_piece(e), Puff => self.puff(e), Glitter => self.glitter(e),
            Mote => self.mote(e), Rockfall => self.rockfall(e), Child => self.child(e), Torch => self.torch(e), Blast => self.blast(e), Snakes => self.snakes(e), Bones => self.bones(e), _ => {}
        }
    }
    pub fn effect(&mut self, x: f64, y: f64, z: f64, id: i32) {
        let (mut y, mut z) = (y, z); if self.level == 1 && (id == 0x2d || id == 0x2e) { y = self.water(); z -= 16.0; } /* 100417e0 */ if id == 0x2a && self.level == 5 { let a = self.t.u32(0x1005e678 + rand(3) as u32 * 4); self.make_fx(Ent { x, y, z, a, bank: 20, left: 0.0, temp: true, ty: 0x202a, ai: Some(Ai::Cinder), mix: 1.0, glow: 160.0, ..Default::default() }); return; }
        let r = self.d(0x28) + id as u32 * 8; let a = self.t.u32(r); if a != 0 { let (mix, glow) = if self.level == 1 && id == 0x33 || id == 0x27 { (1.0, 96.0) } else if id == 0x11 { (1.0, 160.0) } else { (f64::NAN, f64::NAN) }; let bank = self.t.u16(r + 6) & 255; self.make_fx(Ent { x, y, z, a, bank, left: 0.0, temp: true, ty: 0x2000 | id, mix, glow, ..Default::default() }); }
    }
    pub fn take(&mut self, e: Id) { // sub_10012ef0
        let q = &mut self.o[e]; q.gone = true; let (id, letter, x, y, z) = (q.pick as i32, q.letter, q.x, q.y, q.z); let mut snd = 0x3e; if let Some(c) = &mut self.pr.coach { c.bored = 0.0; } let s = &mut self.stat;
        match id { 2 => s.max = (s.max + 32).min(255), 0x12 => { s.lives = (s.lives + 1).min(9); s.had = 0; snd = 0x3d; } // had: the panel shows the lives even if there are nine already
            0x13 => { s.health = (s.health + 32).min(s.max); snd = if s.quick != 0 { 0x3f } else { 0x3b }; if s.quick == 0 { s.quick = 50; } } 0x14..=0x17 => { let n = [4, 1, 2, 3][id as usize - 0x14]; s.ammo[n] = (s.ammo[n] + 128).min(255); } 0x18 | 0x19 => { s.coins += 1; snd = 0x3f; }
            0xb => { s.letters |= 1 << i(letter); snd = 0x3c; self.name(i(letter)); } _ if id >= 0x1a => s.vases |= 1 << (id - 0x1a), _ => {} }
        self.sfx(snd | 0xc000, e); self.effect(x, y - 8.0, z, 0x11);
    }
    /// 10020000, 1003fc60, 1003fcf0
    pub fn smash(&mut self, b: Id) {
        self.o[b].gone = true; if self.level == 5 { return self.break_stone(b); } self.sfx(0x8071, b); let t = self.t.clone(); let (x, y, z) = self.at(b); let mut a = 0x100661a0;
        while t.u16(a + 6) != 0 { let (u, v, w) = (some(0x300, 1024), some(0x300, 1024), some(0x200, 256)); let (dir, near) = (rand(2) == 0, rand(2) == 0); let mx = [u / 2.0, u, (0x6000 + rand(0x1000)) as f64 / F, 0.0]; let my = [v, v, 0.0, (0x4000 + rand(0x2000)) as f64 / F]; let mz = [w / 2.0, w, (0x2000 + rand(0x1000)) as f64 / F, 0.0];
            self.object(0x403d, x + t.s16(a) as f64, y + t.s16(a + 2) as f64, z + t.s16(a + 4) as f64, |e| { e.still = true; e.a = 0; e.bank = 0; e.frame = t.u16(a + 8); e.ai = Some(Ai::Piece); e.dir = dir; e.near = near; e.up = true; e.mx = Some(mx); e.my = Some(my); e.mz = Some(mz); }); a += 12; }
    }

    // ---- camera and picture ----
    pub fn follow(&mut self) { // Camera_Follow 1002fb70
        let t = self.t.clone(); let ease = |tab: u32, d: f64| { let mut n = 0; while n < 20 && (t.u16(tab + n * 2) as f64) < d.abs() { n += 1; } if d < 1.0 { -(n as f64) } else { n as f64 } }; let p = &self.p; let (px, py, left) = match self.focus { Some(f) => (p.px(), (i(p.y + f[0] * F) >> 16) as f64, false), None => (p.px(), p.py(), p.left) };
        let c = &mut self.cam; let side = [1, 3, 5].contains(&self.level) || !c.z.is_nan(); /* Medusa: 1002fb70 brings the camera to his depth */ let z = p.z - 320.0 + self.zoom_now + self.focus.map_or(0.0, |f| f[1]); let zoom = self.vt.as_ref().map_or(0.0, |v| v.zoom);
        let out = self.lens[0] + self.sway.floor() + ((p.py() - c.y) * if side && !c.z.is_nan() { 320.0 / (p.z - c.z) } else { 320.0 / (320.0 - zoom) }).trunc(); let d = (32.0 - out).max(out - 216.0); let k = if d > 0.0 && !self.r.ring { ((d + 16.0) * 16.0).min(512.0) / 256.0 } else { 1.0 }; // hurry when he leaves the picture
        if side && c.z.is_nan() { c.z = z; } for n in 0..2 { let mut w = self.deepen(); let c = &mut self.cam; c.x += ease(0x1005e058, (px - c.x) * 2.0 + if left { -1.0 } else { 1.0 } * self.lens[2]); if side && self.stiff { c.z = z; } else if side { w = ease(0x1005e0a8, (z - c.z) * 2.0); c.z += w; } if n == 1 && i(w) & 1 != 0 { break; } c.y += ease(0x1005e080, (((py - c.y) * 2.0 - 104.0) * k).floor() - (self.lens[1] - 104.0) + self.lift); }
        let (w, h) = (self.map.areas[0].w as f64 * 64.0, self.map.areas[0].h as f64 * 64.0); let c = &mut self.cam; if !self.r.ring { c.x = c.x.min(w - 160.0).max(if self.cam_min.t() { self.cam_min } else { 160.0 }); } c.y = c.y.min(h - 64.0).max(124.0);
    }
    pub fn view(&self) -> View { let (p, c) = (&self.p, &self.cam); let mut v = View { x: c.x, y: c.y, z: if c.z.is_nan() { p.z - 320.0 } else { c.z }, cy: self.lens[0], py: p.py(), pz: p.z }; if self.r.ring && self.ar_.bumped.t() { v.y += self.ar_.bumped.floor(); } if let Some(q) = &self.vt { v.z += q.zoom; } v }
    // shadows and reflections: effects 0x22 (1000efe0), 0x23 (1000f0a0) and 0x24 (1000f180). 8 lies at the feet without a look at the ground; only 0x24 knows what can be stood on besides the map
    fn shadow(&mut self, e: &mut Ent, kind: i32, out: &mut Vec<Box<Ent>>) {
        if kind == 0x24 { e.cut = f64::NAN; e.above = false; } /* 1000f1d8: hidden only while it is under water */ let q = self.water(); let y0 = (i(e.y) - if kind > 0x22 { 2 } else { 0 }) as f64; let (x, z) = (i(e.x) as f64, i(e.z) as f64); let d = match kind { 8 => i(e.low) as f64, 0x24 => match self.floor(x, y0, z).down { Some(d) => d, None => return }, _ => match self.map_floor(x, y0, z).down { Some(d) => d, None => return } };
        let size = or(e.size, 1.0); if d > 256.0 || kind == 9 && e.z < -16.0 { return; } if kind == 9 { e.low = d; } let y = y0 + d; let s = Ent { x: e.x, y, z: e.z, ty: 0x2000 | kind, mix: 0.0, glow: 0.0, ..Default::default() };
        if kind == 0x22 { if self.level != 3 || y <= 728.0 { out.push(Box::new(Ent { bank: 39, frame: 9, size: 1.0 - d / 256.0, flat: Some([0.0, 0.0]), ..s })); } return; } /* a card turned with the camera, 10030a20 */ let less = (i(d) >> 1) as f64 / 256.0; let mut own = Ent { bank: e.bank, frame: e.frame, flip: e.flip, size: size - less, sy: size - less, flat: Some([-255.0, 64.0]), ..s };
        if kind == 8 || kind == 9 { own.size = 1.0; own.sy = 1.0; own.flat = Some([-256.0, 0.0]); out.push(Box::new(own)); return; } // flag 8 of the actor, 10030790: thrown straight back on the ground
        if kind == 0x23 { own.glow = 16.0; out.push(Box::new(own)); return; } if q == 0.0 || y <= q { out.push(Box::new(own)); return; }
        let deep = i(e.y) as f64 - q; let wave = |n: i32| js::sin(n as f64 * std::f64::consts::PI / 512.0); // over water: a wobbling mirror image, and what is under the surface is hidden
        own.flat = Some([255.0, (wave((self.tick & 127) * 8) * 32.0).trunc()]); own.sy += ((wave((self.tick + 16) * 16) * 40.0).trunc() + 32.0) / 256.0; own.z = e.z - 4.0; own.mix = 1.0; own.glow = or(e.glow, 128.0); own.y = q; if deep > 0.0 { e.cut = deep; e.above = true; own.y = q + deep - 1.0; own.cut = deep - 1.0; } out.push(Box::new(own));
    }
    fn look(&mut self) { // Hercules after a hit: see-through, fading by the table 100552d0, 254 = the next blend
        let p = &mut self.p; p.mix = None; p.glow = None; p.cut = None; p.above = false; if p.weapon == 4 { p.mix = Some(0); self.golden = self.golden - 1 & 15; p.glow = Some(self.t.u16(0x100552a8 + self.golden as u32 * 2) as f64); return; } /* goes on only while it is chosen */ if self.invuln == 0 { return; } let mut n = 59 - self.invuln; let (mut mix, mut v, mut k) = (1, 0, 0); while k <= n { v = self.t.u16(0x100552d0 + k as u32 * 2); if v == 0 { return; } if v == 0xfe { mix = 0; n += 1; } k += 1; } p.mix = Some(mix); p.glow = Some(v as f64);
    }
    /// The level as it stands before anything moves, seen from x, y in lane z; without Hercules and the panel. For the editor
    pub fn survey(&mut self, x: f64, y: f64, z: f64) -> Vec<u8> {
        if !self.bare { self.bare = true; self.p.frame = 0; for e in self.ents.clone() { let q = &self.o[e]; if q.frame != 0 { continue; } if q.pairs { self.pair_step(e); } else if q.a != 0 { self.step(e); } } self.sounds.clear(); }
        let g = self.map_floor(x, y, z); let feet = match (g.down, g.up) { (Some(d), _) => y + d, (_, Some(u)) => y - u, _ => self.p.py() }; self.p.x = x * F; self.p.y = feet * F; self.p.z = z; self.cam = Cam { x, y, z: z - 320.0 }; self.picture()
    }
    pub fn picture(&mut self) -> Vec<u8> {
        if self.level == 9 { return self.titans_draw(); } self.look(); let mut all = self.ents.clone(); if let Some(v) = &self.vt { let (l, g) = (v.lord, v.glow); all.retain(|e| *e != l && *e != g); all.push(l); all.push(g); } // Hades lies over the actors made after him, his glow over him (10005370)
        all.retain(|e| !self.o[*e].gone && !self.o[*e].hide); let mut low: Vec<Box<Ent>> = vec![]; let (ring, cx) = (self.r.ring, self.cam.x);
        let whole = std::mem::replace(&mut self.ents, all.clone()); // what is hidden cannot be stood on in the picture
        for &e in &all { let c = self.o[e].cast; if c.t() && (ring || (self.o[e].x - cx).abs() < 400.0) { let n = low.len(); let mut q = self.o[e].clone(); self.shadow(&mut q, i(c), &mut low); let at = q.shade_at; let w = &mut self.o[e]; w.cut = q.cut; w.above = q.above; w.low = q.low; if let Some(s) = low.get_mut(n) { s.place = at; } } }
        let p = &self.p; let mut me = Ent { x: p.px(), y: p.py(), z: p.z, bank: p.bank, frame: p.frame, flip: p.left, ..Default::default() }; if let (Some(s), true) = (p.stay, p.state == "ledge" || p.state == "grab") { me.x = s[0]; me.y = s[1]; } let n = low.len(); self.shadow(&mut me, 0x24, &mut low); if let Some(s) = low.get_mut(n) { s.place = 0.0; } self.p.cut = num(me.cut); self.p.above = me.above;
        let mut list: Vec<Shown> = low.into_iter().map(Shown::New).collect(); list.extend(all.iter().map(|e| Shown::Thing(*e))); for e in all { if (self.o[e].x - cx).abs() < 500.0 { self.trappings(e, &mut list); } } self.draw_powers(&mut list);
        let cy = self.cam.y; self.cam.y += self.swayed.floor(); /* 10026730 comes after World_SelectVisible: seen a tick later */ self.draw_all(list); self.cam.y = cy; self.ents = whole; let mut px = self.r.ras.px.clone(); if self.bare { return px; } self.hud(&mut px); self.name_draw(&mut px); self.boss_bar(&mut px); px
    }
    fn draw_all(&mut self, list: Vec<Shown>) {
        let v = self.view(); self.r.begin(v); let c = self.cam; let (x, y) = (i(c.x), i(c.y)); let whole = |d: f64| i((c.y - 592.0) / d);
        // backdrop offset below which the first colour fills the area outside the sky picture, then the two colours
        let sky = match self.level { 1 => Some((x >> 2, whole(3.0), 32, [63, 117, 188], [127, 139, 71])), 3 => Some((x >> 2, (y >> 2) - 48, 81, [87, 171, 243], [163, 167, 87])), 5 => Some((x >> 2, whole(5.0), 80, [161, 188, 187], [17, 30, 57])), 11 => Some((x >> 3, (y >> 2) - 64, 0, [0, 32, 0], [0, 32, 0])), _ => None };
        if let Some((sx, sy, at, a, b)) = sky { let c = self.pal.nearest(if sy < at { a } else { b }); self.r.ras.fill(c); self.r.sky(sx, sy, 0, W, H); } else { self.arena_scene(); } self.r.world();
        let ents: Vec<Ent> = list.into_iter().map(|s| match s { Shown::Thing(e) => self.o[e].clone(), Shown::New(e) => *e }).collect(); let mut all: Vec<&Ent> = ents.iter().collect(); if !self.r.ring { all.reverse(); }
        let layer = |e: &Ent| match e.ty & 0x7000 { 0x2000 => 0, 0x4000 => 1, _ => 2 }; all.sort_by(|a, b| layer(a).cmp(&layer(b)).then(or(b.place, 1e9).total_cmp(&or(a.place, 1e9)))); // at one depth effects lie under objects and those under actors (10005370); of one kind the older place in the pool lies on top. Sprites_Build 10003a50: shapes are entered before all pictures, Hercules among them, so they lie on top at the same depth
        for e in all.iter().filter(|e| e.bank != 0) { self.draw_one(e); }
        let p = &self.p; let (px, py, z) = (p.px(), p.py(), p.z); if let Some(b) = self.bank(p.bank) { let look = Look { glow: p.glow, cut: p.cut, above: p.above, deep: p.deep as i32 as f64, ..Default::default() }; self.r.sprite(b.frame(p.frame), px, py, z, p.left, 1.0, p.mix, look); } if self.p.swoosh != 0 { let f = self.frame_of(1, self.p.swoosh); self.r.sprite(f, px, py, z, self.p.swoosh_left, 1.0, if self.p.glint { None } else { Some(1) }, Look::default()); }
        for e in all.iter().filter(|e| e.bank == 0) { self.draw_one(e); } if self.level == 5 { self.shower(); } self.r.end();
    }
    pub fn pose(e: &Ent) -> Pose { Pose { x: e.x, y: e.y, z: e.z, ax: or(e.ax, 0.0), ay: or(e.ay, 0.0), az: or(e.az, 0.0), size: or(e.size, 1.0), mirror: e.flip, glow: num(e.glow), wheel: e.wheel, mean: e.mean, off: e.off } }
    pub fn looks(e: &Ent) -> Look { Look { lit: num(e.lit), sy: num(e.sy), ang: or(e.ang, 0.0), off: e.off, glow: num(e.glow), deep: or(e.deep, 0.0), flat: e.flat, cut: num(e.cut), above: e.above, dip: or(e.dip, 0.0) } }
    fn draw_one(&mut self, e: &Ent) {
        let ring = self.r.ring; if e.frame == 0 || !ring && !((e.x - self.cam.x).abs() < 700.0) { return; } let mix = num(e.mix).map(i);
        if e.bank == 0 { let m = self.map.c.model(e.frame); if ring { if let Some(m) = m { self.r.solid(&m, &Pose { mirror: false, ..Self::pose(e) }, None, None, None); } return; } let other = if e.shape.t() { self.map.c.model(e.shape as i32) } else { None }; self.r.model(m.as_deref(), &Self::pose(e), or(e.turn, 0.0), other.as_deref().map(|o| (o, e.amount / 256.0))); return; }
        let Some(b) = self.bank(e.bank) else { return }; let f = b.frame(e.frame); if ring && e.az.t() { self.r.card(f, &Self::pose(e), mix); } else { self.r.sprite(f, e.x, e.y, e.z, e.flip, or(e.size, 1.0), mix, Self::looks(e)); }
    }
    pub fn hud(&self, px: &mut [u8]) { // Hud_Draw; later calls lie underneath, so the list is painted backwards
        let s = &self.stat; let mut l: Vec<[i32; 6]> = vec![]; let (up, hot) = (s.gauge * 18 >> 8, s.charge * 20 >> 8); let max = (s.shown_max * 0x92 >> 8).min(255).max(28); let now = (s.shown * 0x92 >> 8).min(max - 1).max(0);
        if up != 0 { l.push([0x116, 0x27 - up, 200, 18 - up, 0x18, up]); } if hot != 0 { l.push([0x3f, 0x39 - hot, 0xd0, 38 - hot, 0x18, hot]); }
        l.extend([[0xec, 0x14, 0x88, 0, 0x40, 0x1f], [max + 0x41, 0x17, 200, 0x50, 0x24, 0x10], [0x10, 0x14, 0, 0, 0x50, 0x25], [0x60, 0x24, 0xc0, 0x20, 0x10, 5]]); let or = |v: Option<i32>, d: i32| v.filter(|v| *v != 0).unwrap_or(d);
        let (a, b) = (self.icon(or(s.icon_lives, 0x7d)), self.icon(or(s.icon_power, 0xb9))); l.push([0x2b, 0x17, a[0], a[1], 24, 24]); l.push([0x103, 0x17, b[0], b[1], 24, 24]);
        let mut x = 0; while x < max - 12 { l.push([0x5c + x, 0x1a, 0x18, 0x28, (max - 12 - x).min(64), 13]); x += 64; } x = 0; while x < now { l.push([0x52 + x, 0x1d, 0, 0x28, (now - x).min(24), 6]); x += 24; } x = now; while x < max { let u = x % 24; let w = (24 - u).min(max - x); l.push([0x52 + x, 0x1d, u, 0x30, w, 6]); x += w; }
        l.reverse(); crate::hd::parts(&self.panel, &self.pal.rgb, &l, crate::hd::SOLID); for [x, y, u, v, w, h] in l { for j in 0..h { for k in 0..w { let c = self.panel.or0(((v + j) * 256 + u + k) as usize); if c != 0 && x + k < W { px[((y + j) * W + x + k) as usize] = c; } } } }
    }
}

impl Level for Play {
    fn update(&mut self, k: &Keys) { if self.vt.as_ref().is_some_and(|v| v.won) && self.stat.health < 11 { self.stat.health = 10; } self.hero_update(*k); } // 10015780: beaten Hades cannot kill him any more; before the test for death
    fn draw(&mut self) -> Vec<u8> { self.picture() }
    fn stat(&mut self) -> &mut Stat { &mut self.stat }
    fn number(&self) -> i32 { self.level }
    fn tables(&self) -> Rc<Tables> { self.t.clone() }
    fn pal(&self) -> Rc<Palette> { self.pal.clone() }
    fn panel(&self) -> Option<Bytes> { Some(self.panel.clone()) }
    fn take_sounds(&mut self) -> Vec<Sfx> { std::mem::take(&mut self.sounds) }
    fn take_speech(&mut self) -> i32 { std::mem::take(&mut self.speech) }
    fn take_fade(&mut self) -> i32 { std::mem::take(&mut self.fade) }
    fn set_dusk(&mut self, v: i32) { self.r.dusk = v; }
    fn set_paused(&mut self, on: bool) { self.paused = on; }
    fn paused(&self) -> bool { self.paused }
    fn set_difficulty(&mut self, d: i32) { self.difficulty = d; }
    fn busy(&self) -> bool { self.p.state == "dead" || self.p.anim == "win" }
    fn start_at(&mut self, checkpoint: i32) { self.checkpoint = checkpoint; self.respawn(); self.invuln = 0; }
    fn place(&mut self, who: Who) -> Option<(i32, i32)> {
        let (x, y, z) = match who { Who::Hero => (self.p.px(), self.p.py(), self.p.z), Who::Thing(e) => self.at(e), Who::Spot(x, y, z) => (x, y, z) }; let q = if self.r.ready { self.r.project(x, y, z) } else { [160.0 + x - self.cam.x, 0.0, 320.0 + z - self.p.z] }; // before the first picture
        let d = i(q[2]) >> 1; if d != 0 && d < 0x480 { Some((i(q[0]), d)) } else { None }
    }
    fn gone(&self, who: Who) -> bool { if let Who::Thing(e) = who { self.o[e].gone || self.o[e].asleep } else { false } }
    fn things(&self) -> Vec<Id> { if self.r.ring { vec![] } else { self.ents.clone() } }
    fn eye(&self) -> Option<(usize, [f64; 3])> { Some((0, [self.cam.x, self.cam.y, self.p.z])) }
    fn arena(&self) -> bool { self.level == 3 && self.arena }
}
