//! The running levels Gauntlet (2), Cyclops (8) and Torment (10): things in pools, scripts, movement, camera. Rules from ENG3.DLL, addresses in comments.
//! All numbers are whole; they are kept in 64 bits because the JavaScript version compares sums that no longer fit into 32. What was never set there and counts as 0 is 0 here.
//! Hercules himself is a thing too (`p`), so sounds always name a `Who::Thing`; `Who::Hero` means the present Hercules.
mod hero;
mod l10;
mod l2;
mod l8;
pub mod map;
mod shared;
mod view;
use crate::data::*;
use crate::ent::Id;
use crate::js;
use crate::level::{Keys, Level, Over, Sfx, Stat, Who};
use map::{Ground, RunMap, NONE};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use view::{Cam, RunView, Span};

pub const CHECK: (u32, i32) = (0x1003b900 + 0x90, 10);
const F: i64 = 65536;
/// Name of the folder of a running level
pub fn run_dir(l: i32) -> Option<&'static str> { match l { 2 => Some("GAUNTLET"), 8 => Some("CYCLOPS"), 10 => Some("TORMENT"), _ => None } }

/// Cut to 32 bits, and a shift to the right that cuts first
trait Num { fn i(self) -> i64; fn sh(self, n: u32) -> i64; }
impl Num for i64 { #[inline] fn i(self) -> i64 { self as i32 as i64 } #[inline] fn sh(self, n: u32) -> i64 { (self as i32 >> n) as i64 } }
impl Num for f64 { #[inline] fn i(self) -> i64 { js::i(self) as i64 } #[inline] fn sh(self, n: u32) -> i64 { (js::i(self) >> n) as i64 } }
fn s16(v: i64) -> i64 { v as i16 as i64 }
/// Whole part of a quotient; 0 when divided by 0
fn div(a: i64, b: i64) -> i64 { if b == 0 { 0 } else { (a / b).i() } }
/// Nothing is drawn for n below 1
fn rnd(n: i64) -> i64 { if n > 0 { (js::random() * n as f64).floor() as i64 } else { 0 } }
static SIN: LazyLock<Vec<i64>> = LazyLock::new(|| (0..4096).map(|i| js::round(js::sin(i as f64 * std::f64::consts::PI / 2048.0) * 4096.0) as i64).collect()); // table 0x100407b4: the way and the camera are reckoned in whole numbers, places as 20.12
static WAVE: LazyLock<Vec<i64>> = LazyLock::new(|| (0..1024).map(|i| js::round(32767.0 * js::sin(i as f64 * std::f64::consts::PI / 512.0)) as i64).collect()); // table 0x10038688
fn si(a: i64) -> i64 { SIN[(a & 4095) as usize] }
fn co(a: i64) -> i64 { si(a + 1024) }
fn wave(i: i64) -> i64 { WAVE[(i & 1023) as usize] }

macro_rules! ents { ($($n:ident)*) => {
    /// vx, mx, ax, bx = speed, limit, gain, loss along the way; the same for y and z
    #[derive(Clone, Default)] pub struct Ent {
        $(pub $n: i64,)* pub vx0: f64, pub vz0: f64, pub gone: bool, pub shown: bool, pub any_row: bool, pub dead: bool, /** his place in the map: way and number */ pub src: Option<(usize, usize)>,
        pub link: Option<Id>, pub prev: Option<Id>, pub next: Option<Id>, pub up: Option<Id>, pub down: Option<Id>, pub foe: Option<Id>, pub boss: Option<Id>, pub head: Option<Id>, pub load: Option<Id>, pub pal: Option<Id>, pub k1: Option<Id>, pub k2: Option<Id>, pub w1: Option<Id>, pub w2: Option<Id>, pub d1: Option<Id>, pub d2: Option<Id>,
        pub kids: Option<Vec<Id>>, /** what the list of parts still holds behind its end */ pub rest: Vec<Id>, pub trail: Vec<[i64; 4]>,
    }
    impl Ent { /** All whole numbers, for tests */ pub fn numbers(&self) -> Vec<i64> { vec![$(self.$n,)*] } }
} }
ents! { ty kind slot x y z px py pz sx sy otz ox oy oz bank lim gy st t i frame frame2 path sc ys zs br lerp fl df a rx ry rz dx dy dz cb s98 hit_ground low vx mx ax bx vy my ay by vz mz az bz u0 u1 u2 inv ed hp f0 f4 f8 list an hit parts c11e call s126 yaw mode vy0 y0 t8e t90 t92 }
impl Ent { fn new(ty: i64) -> Ent { Ent { ty, bank: 1, i: -1, sc: 256, ys: 256, zs: 256, br: 0x80, fl: 2, df: -2147483648, hp: 1, an: -1, ..Default::default() } } }

/// A thing as it stands in the map
#[derive(Clone, Copy)]
pub struct Rec { pub x: i64, pub y: i64, pub z: i64, pub f: i64, pub st: i64, pub ty: i64 }
/// What the sound may still ask about the things of an earlier life
struct Old { gone: bool, shown: bool, sx: i32, otz: i32 }
type Box3 = [i64; 6];
/// The keys as the level reads them
#[derive(Clone, Copy, Default)]
struct Pad { up: bool, down: bool, left: bool, right: bool, jump: bool, jump_now: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State { Idle = 0, Run = 1, Jump = 2, Fall = 3, Hurt = 5, Dying = 6, Power = 8, Win = 9, Drag = 10 }

pub struct Run {
    /// Things of this life; `v[0]` has the number `base`. shortcut: grows by about 700 bytes for every thing made until the life ends; sweep it if a life ever lasts for hours
    v: Vec<Ent>, base: u32, old: Vec<Old>, ar: Rc<Archive>, t: Rc<Tables>, pub level: i64, pub map: Rc<RunMap>, pal: Rc<Palette>, pub view: RunView, banks: HashMap<i64, Option<Rc<Bank>>>, desc: u32, rows: u32, fog: [i64; 2], panel: Bytes, dusk: i64, pause: bool,
    pub difficulty: i64, pub stat: Stat, sounds: Vec<Sfx>, pub speech: i32, pub fade: i32, born: bool, pub checkpoint: i64, pub reached: i64, pub tick: i64, slots: [i64; 3], pub recs: Vec<Vec<Rec>>, highest: i64,
    /// Actors, objects and effects in the order of their slots, in which they act and are drawn
    pub pools: [Vec<Id>; 3], pub p: Id, pub state: State, air: bool, slowed: bool, walk: bool, pub power: bool, wall_l: bool, wall_r: bool, lane: i64, face: i64, gain: i64, pub shake: i64, thrown: Option<Id>, over: i64, blink: i64, track: i64, steps: [i64; 2], land_once: bool, main: i64, side: i64, k: Pad,
    quake: Vec<i64>, yaw_to: Vec<i64>, yaw: i64, pitch: i64, wob: i64, wob2: i64, face_v: i64, face_to: i64, face_up: i64, face_t: i64, life_v: i64, life_to: i64, life_up: bool, life_t: i64, life_got: bool, odd: bool, meter: i64, letter_show: i64, letter_t: i64, letter_n: i64, pub letters: Vec<Id>,
    deep: i64, slack: i64, pub cam: Cam, /** the view looks through this camera, not through that of an earlier life */ live: bool, want: i64, rows_far: i64, target: Id, easy: bool, pub intro: Option<Id>, seen: HashMap<i64, [i64; 3]>, spans: Vec<Span>,
    top: Option<Id>, carry: Vec<Id>, cover: Vec<Id>, soft: Vec<Id>, haz: Vec<Id>, edges: Option<[i64; 3]>, found: i64, bags: i64, pub boss: Option<Id>, turn: i64, was_cam: i64, now_cam: i64, block: bool,
}
impl std::ops::Index<Id> for Run { type Output = Ent; #[inline] fn index(&self, i: Id) -> &Ent { &self.v[(i.0 - self.base) as usize] } }
impl std::ops::IndexMut<Id> for Run { #[inline] fn index_mut(&mut self, i: Id) -> &mut Ent { &mut self.v[(i.0 - self.base) as usize] } }
/// Sets several fields of a thing, one after the other
macro_rules! put { ($g:ident[$e:expr], $($f:ident: $v:expr),* $(,)?) => {{ $({ let v = $v; $g[$e].$f = v; })* }} }
use put;

impl Run {
    pub fn new(ar: &Rc<Archive>, t: &Rc<Tables>, level: i32, difficulty: i32) -> Res<Run> {
        let dir = format!("O:\\{}\\", run_dir(level).ok_or("This level is not a running level")?); let mut map = RunMap::new(ar.get(&(dir.clone() + "MAP_PSX.BIN"))?)?; if let Some(l) = ar.things(&dir)? { for (p, l) in map.paths.iter_mut().zip(l) { p.place = l.iter().map(|q| { let [x, y, z, kind] = q.map(i64::from); map::Place { x, y, z, kind } }).collect(); } } let map = Rc::new(map); let pal = Rc::new(Palette::new(&ar.get(&(dir + "MAP_PSX.CIF"))?));
        let (mut desc, mut a) = (0, CHECK.0 - 0x90); while t.u16(a) != 999 && a < 0x1003c000 { if t.u16(a) == level { desc = a; } a += 0x48; } let cfg = 0x10039870 + level as u32 * 0x20; let b = |k| t.byte(cfg + k); let view = RunView::new(map.clone(), pal.clone(), pal.nearest([b(0), b(1), b(2)]));
        let mut g = Run {
            v: vec![], base: 0, old: vec![], ar: ar.clone(), t: t.clone(), level: level as i64, view, banks: HashMap::new(), desc, rows: 0x10038528 + level as u32 * 0x18, fog: [b(12) as i64, b(13) as i64], panel: ar.get("M:\\LANGUAGE\\SRCLANG\\STPANEL2.DAT")?, map, pal, dusk: 128, pause: false,
            difficulty: (difficulty & 3) as i64, stat: Stat::default(), sounds: vec![], speech: 0, fade: 0, born: false, checkpoint: 0, reached: 0, tick: 0, slots: [8, 10, 12].map(|k| t.u16(desc + k) as i64), recs: vec![], highest: 0,
            pools: Default::default(), p: Id(0), state: State::Idle, air: false, slowed: false, walk: false, power: false, wall_l: false, wall_r: false, lane: 0, face: 0, gain: 0, shake: 0, thrown: None, over: 0, blink: 0, track: 0, steps: [0; 2], land_once: false, main: 0, side: 0, k: Pad::default(),
            quake: vec![], yaw_to: vec![], yaw: 0, pitch: 0, wob: 0, wob2: 0, face_v: 0, face_to: 0, face_up: 0, face_t: 0, life_v: 0, life_to: 0, life_up: false, life_t: 0, life_got: false, odd: false, meter: 0, letter_show: 0, letter_t: 0, letter_n: 0, letters: vec![],
            deep: 0, slack: 0, cam: Cam::default(), live: false, want: 0, rows_far: 0, target: Id(0), easy: false, intro: None, seen: HashMap::new(), spans: vec![], top: None, carry: vec![], cover: vec![], soft: vec![], haz: vec![], edges: None, found: 0, bags: 0, boss: None, turn: 0, was_cam: 0, now_cam: 0, block: false,
        };
        g.recs = (0..g.map.paths.len()).map(|p| (0..g.map.paths[p].place.len()).map(|i| g.rec(p, i)).collect()).collect(); g.stat.total = g.coins_of(0); g.reset(); Ok(g)
    }
    fn rec(&self, p: usize, i: usize) -> Rec { let q = self.map.paths[p].place[i]; let e = self.d(0x40).wrapping_add(q.kind as u32 * 10); let t = |k| self.t.s16(e.wrapping_add(k)) as i64; Rec { x: (q.x + t(0)) * F, y: (q.y + t(2)) * F, z: (q.z + t(4)) * F, f: t(6) & 0xffff, st: 0, ty: t(8) & 0xffff } }
    fn coins_of(&self, path: i64) -> i32 { self.recs.get(path as usize).map_or(0, |l| l.iter().filter(|r| r.ty == 6 && r.f & 255 == 2).count() as i32) } // 1001c010
    fn bank(&mut self, i: i64) -> Option<Rc<Bank>> {
        if let Some(b) = self.banks.get(&i) { return b.clone(); } let p = self.t.str(self.t.u32(0x10039548u32.wrapping_add((i * 20) as u32))) + "\\ANIMPSX.BIN";
        let b = if i == 0 || !self.ar.has(&p) { None } else { self.ar.bank(&p).ok().map(Rc::new) }; self.banks.insert(i, b.clone()); b
    }
    fn frame(&mut self, bank: i64, n: i64) -> Option<Rc<Frame>> { self.bank(bank)?.frame(n as i32) }
    fn d(&self, k: u32) -> u32 { self.t.u32(self.desc + k) }
    // the tables by an address kept in a thing
    fn t16(&self, a: i64) -> i64 { self.t.s16(a as u32) as i64 }
    fn t32(&self, a: i64) -> i64 { self.t.u32(a as u32) as i64 }
    fn new_ent(&mut self, ty: i64) -> Id { let id = Id(self.base + self.v.len() as u32); self.v.push(Ent::new(ty)); id }
    /// Level_Reset 1001a560, 1001c720, 100178a0; after a death the counters stay
    pub fn reset(&mut self) {
        let t = self.t.clone(); let s = t.u32(self.rows + 12).wrapping_add(self.checkpoint as u32 * 24); let l = self.level; self.pools = Default::default(); self.tick = 0; let mut old = std::mem::take(&mut self.v); self.base += old.len() as u32; self.old.extend(old.drain(..).map(|e| Old { gone: e.gone, shown: e.shown, sx: e.sx as i32, otz: e.otz as i32 })); if self.live { self.view.c = self.cam; self.live = false; }
        for p in 0..self.recs.len() { for i in 0..self.recs[p].len() { self.recs[p][i].f &= !0x8000; if self.recs[p][i].f & 0x200 != 0 { self.recs[p][i] = Rec { ty: self.recs[p][i].ty, ..self.rec(p, i) }; } } } // 1001c010: taken things stay away unless flag 0x200 brings them back
        let p = self.new_ent(1); self.p = p; let w = |k: u32| t.u16(s.wrapping_add(k)) as i64; put!(self[p], x: w(0) * F, y: w(2) * F, z: t.byte(s.wrapping_add(4)) as i64 * 128 * F, path: t.byte(s.wrapping_add(5)) as i64, hp: 0);
        self.state = State::Idle; self.air = false; self.slowed = false; self.walk = false; self.power = false; self.wall_l = false; self.wall_r = false; self.lane = 0; self.face = 0; self.gain = 0; self.shake = 0; self.thrown = None; self.over = 0; self.fade = 0; self.blink = 0; self.steps = [0; 2]; self.land_once = false; self.boss = None; self.quake.clear(); self.yaw_to.clear(); self.yaw = 0; self.pitch = 0;
        self.top = None; self.carry.clear(); self.cover.clear(); self.soft.clear(); self.haz.clear(); self.intro = None;
        self.face_v = 0xb9; self.face_to = 0xb9; self.life_v = 0x7d; self.life_to = 0x7d; self.face_up = 0; self.life_up = false; self.life_t = 100; self.face_t = 0; self.life_got = false; self.odd = false; self.meter = 0; self.letter_show = 0; self.letter_t = 0; self.letter_n = 0;
        if l == 2 || l == 8 { self[p].y = 0x1c00000; } if l == 8 { self[p].z = 0x400000; } self.deep = if l == 2 { 0x1e1 } else { 600 }; self.slack = if l == 2 { 8 } else if l == 8 { 0x10 } else { 2 }; self.stat.health = 128;
        let e = &self[p]; self.cam = Cam { path: e.path, x: e.x.sh(16), y: e.y.sh(16), z: e.z.sh(16), dist: 0x140, high: if l == 2 { -0x100 } else if l == 10 { 0xc4 } else { 0xe8 }, shake: 0, far: 0 }; self.want = 0x140; self.rows_far = if l == 2 { 0x18 } else if l == 8 { 0x10 } else { 0xe }; self.target = p; self.easy = false; self[p].y = self[p].y.min(0x2000000);
        self.letters.clear(); for i in 0..8u32 { let e = self.new_ent(6); let x = t.s32(0x10038100 + i * 4) as i64; put!(self[e], df: -0x40000000, bank: 8, x: x, frame: t.s16(0x10038120 + i * 4) as i64, shown: true, sx: x.sh(16), otz: 4); self.letters.push(e); } // 10017130
        self.fx_on(p, 0x2018); self.fall_start(); // 100178a0 starts him in state 0 at 0,0,0, where nothing carries him: every level begins with a fall, straight down until he lands
        if w(0x16) != 0 { let path = self[p].path; self.intro = self.make(0, w(0x16), w(16) * F, w(18) * F, w(20) * F, path); }
        if l == 8 { l8::begin(self); } self.follow(); let path = self[p].path as usize; for i in 0..self.recs.get(path).map_or(0, |l| l.len()) { let r = self.recs[path][i]; let x = r.x.sh(16); if r.f & 0xc800 == 0x800 || r.f & 0xc000 == 0 && self.win(path as i64).is_some_and(|w| x > w[0] - 0x100 && x < w[1] + 0x100) { self.from_place(path, i); } } self.easy = false; self.follow();
    }

    // ---- things ----
    fn start(&mut self, e: Id) { let (k, n) = (self[e].kind, self[e].ty); if k == 2 || n < 41 { shared::start(self, k, n, e) } else { match self.level { 2 => l2::start(self, k, n, e), 8 => l8::start(self, k, n, e), _ => l10::start(self, k, n, e) } } }
    fn act(&mut self, e: Id) { let (k, n) = (self[e].kind, self[e].ty); if k == 2 || n < 41 { shared::tick(self, k, n, e) } else { match self.level { 2 => l2::tick(self, k, n, e), 8 => l8::tick(self, k, n, e), _ => l10::tick(self, k, n, e) } } }
    fn call(&mut self, v: i64, e: Id) { if v == 3 { match self.level { 8 => l8::voice(self, e), 10 => l10::blow(self, e), _ => {} } } }
    /// 1001cb00, 1001d110, 1001d670 with 10022bd0; kind 0 actor, 1 object, 2 effect. The search for a free slot goes on from the last (1001c8a0, 1001cf00, 1001d430)
    fn make(&mut self, kind: i64, ty: i64, x: i64, y: i64, z: i64, path: i64) -> Option<Id> {
        let t = self.t.clone(); let id = ty & 0xfff; let k = kind as usize; let (first, end) = (t.u16(self.desc + 8 + k as u32 * 2) as i64, t.u16(self.desc + 2 + k as u32 * 2) as i64); let at = self.slots[k]; let used = |g: &Run, s: i64| g.pools[k].iter().any(|&e| !g[e].gone && g[e].slot == s);
        let mut slot = at; while slot < end && used(self, slot) { slot += 1; } if slot >= end { slot = first; while slot < at && used(self, slot) { slot += 1; } if slot >= at { return None; } } self.slots[k] = slot;
        let e = self.new_ent(id); let q = self.d(0x18 + k as u32 * 8).wrapping_add(id as u32 * if k != 0 { 8 } else { 16 }); let w = |n: u32| t.u32(q.wrapping_add(n)) as i64; put!(self[e], kind: kind, x: x, px: x, y: y, py: y, z: z, pz: z, path: path, a: w(0), bank: t.byte(q.wrapping_add(if k != 0 { 6 } else { 12 })) as i64, slot: slot); if k == 0 { put!(self[e], list: w(4), parts: w(8)); }
        let i = self.pools[k].iter().position(|&o| self[o].slot > slot).unwrap_or(self.pools[k].len()); self.pools[k].insert(i, e); Some(e)
    }
    /// set: what the maker changes before the thing starts
    fn add_with(&mut self, ty: i64, x: i64, y: i64, z: i64, path: i64, set: impl FnOnce(&mut Run, Id)) -> Option<Id> { let e = self.make(if ty & 0x4000 != 0 { 1 } else if ty & 0x2000 != 0 { 2 } else { 0 }, ty, x, y, z, path)?; set(self, e); self.start(e); Some(e) }
    pub fn add(&mut self, ty: i64, x: i64, y: i64, z: i64, path: i64) -> Option<Id> { self.add_with(ty, x, y, z, path, |_, _| {}) }
    fn child(&mut self, p: Id, ty: i64, x: i64, y: i64, z: i64) -> Option<Id> { // 10022cb0
        let path = self[p].path; self.add_with(ty, x, y, z, path, |g, e| { if g[e].kind != 2 { put!(g[e], dx: g[p].dx, dy: g[p].dy, dz: g[p].dz); } if g[e].kind == 0 && g[p].kind == 0 { let mut q = p; while let Some(n) = g[q].down { q = n; } g[q].down = Some(e); g[e].up = Some(q); } })
    }
    fn from_place(&mut self, path: usize, i: usize) { // Actor_SpawnPlaced and the like
        let r = self.recs[path][i]; let k = r.ty & 0x7000; if k != 0 && k != 0x4000 && k != 0x2000 { return; } let Some(e) = self.make(if k == 0x4000 { 1 } else if k != 0 { 2 } else { 0 }, r.ty, r.x, r.y, r.z, path as i64) else { return };
        self.recs[path][i].f |= 0x8000; self[e].src = Some((path, i)); if self[e].kind != 2 { self[e].dx = if r.f & 0x1000 != 0 { 255 } else { 0 }; self[e].df |= self[e].dx & 16; } if self[e].kind == 0 { self[e].st = r.st; } self.start(e);
    }
    /// His place in the map, or he himself when he has none
    fn home(&self, e: Id) -> [i64; 3] { let e = &self[e]; match e.src { Some((p, i)) => { let r = &self.recs[p][i]; [r.x, r.y, r.z] } None => [e.x, e.y, e.z] } }
    fn fx_on(&mut self, p: Id, ty: i64) { if self[p].fl & 0x20000 != 0 { return; } if self[p].link.is_some() { self.unlink(p); } let (x, y, z, path) = (self[p].x, self[p].y, self[p].z, self[p].path); self.add_with(ty, x, y, z, path, |g, e| { g[p].link = Some(e); g[e].link = Some(p); g[e].fl = 0x10000; }); } // 1001d600
    fn unlink(&mut self, p: Id) { let Some(e) = self[p].link else { return }; if self[p].fl & 0x20000 != 0 { return; } if self[p].fl & 0x10000 != 0 { self[e].link = None; } else { self[p].link = None; } if self[e].fl & 0x10000 != 0 { self[e].link = None; self.free(e); } }
    fn unchain(&mut self, e: Id) { let (u, d) = (self[e].up, self[e].down); if let Some(u) = u { self[u].down = d; } if let Some(d) = d { self[d].up = u; } }
    fn off(&mut self, e: Id) { if self[e].gone { return; } self[e].gone = true; self.leave(e); self.unchain(e); }
    fn free(&mut self, e: Id) { // Actor_Despawn 1001cb90, 1001d190, 1001d6e0
        if self[e].gone { return; } if self[e].df & 0x800 != 0 && self[e].kind == 0 { self[e].df &= 0x7fffffff; self.unchain(e); self[e].up = None; self[e].down = None; return; }
        if self[e].fl & 0x10000000 == 0 {
            if let Some(l) = self[e].kids.clone() { for k in l { self.free(k); } self[e].kids = None; }
            if let Some((p, i)) = self[e].src { let f = self.recs[p][i].f; if f & 0x2000 != 0 { return; } let q = (self[e].x, self[e].y, self[e].z, self[e].st, self[e].path == self.cam.path); let r = &mut self.recs[p][i]; if f & 0x100 != 0 && q.4 { (r.x, r.y, r.z, r.st) = (q.0, q.1, q.2, q.3); } if f & 0x80 != 0 && q.4 { r.st = q.3; } r.f &= 0x7fff; } self.unlink(e);
        }
        self.off(e);
    }
    fn take(&mut self, e: Id) { if let Some((p, i)) = self[e].src { let r = &mut self.recs[p][i]; r.f = r.f & 0xdfff | 0x4000; } } // 1001cd80: never comes back
    fn vanish(&mut self, e: Id) { self.take(e); self.free(e); } // 1001cd40
    fn kids_new(&mut self, e: Id) { self[e].kids = None; self[e].rest.clear(); let n = self.pools[0].iter().filter(|&&q| self[q].kids.is_some() && !self[q].gone).count(); if (n as i32) < self.t.u16(self.desc + 0x16) { self[e].kids = Some(vec![]); } } // 1001f3c0: 15 lists, 4 in Torment
    fn kid_add(&mut self, e: Id, ty: i64, x: i64, y: i64, z: i64) -> Option<Id> { if self[e].kids.as_ref()?.len() as i32 >= self.t.u16(self.desc + 0x14) { return None; } let path = self[e].path; let k = self.add(ty | 0x4000, x, y, z, path)?; if let Some(l) = &mut self[e].kids { l.push(k); } Some(k) } // 1001f410
    fn kids(&self, e: Id) -> Vec<Id> { self[e].kids.clone().unwrap_or_default() }
    fn kid(&self, e: Id, i: usize) -> Option<Id> { self[e].kids.as_ref()?.get(i).copied() }
    fn kid_drop(&mut self, e: Id, k: Id) { let e = &mut self[e]; let Some(l) = &mut e.kids else { return }; if !l.contains(&k) { return; } e.rest.insert(0, l[l.len() - 1]); l.retain(|&q| q != k); } // 1001f480: the rest moves up, so a loop over the parts misses the next one for a tick
    fn leave(&mut self, e: Id) { let (p, n) = (self[e].prev, self[e].next); if let Some(p) = p { self[p].next = n; } if let Some(n) = n { self[n].prev = p; } self[e].prev = None; self[e].next = None; }
    fn stand(&mut self, e: Id) { // 1001e440
        let Some(mut q) = self.top else { return }; if self[e].fl & 0x80000 != 0 { return; } if self[e].fl & 0x40000 != 0 { while let Some(n) = self[q].next { if self[n].fl & 0x40000 != 0 { break; } q = n; } }
        let n = self[q].next; self[e].next = n; if let Some(n) = n { self[n].prev = Some(e); } self[q].next = Some(e); self[e].prev = Some(q);
    }
    /// Rows of a way drawn in this frame, in units
    fn win(&self, path: i64) -> Option<[i64; 3]> { self.seen.get(&path).copied() }
    fn far(&self, e: Id, m: i64) -> bool { let x = self[e].x.sh(16); self.win(self[e].path).is_none_or(|w| x < w[0] - m || x > w[1] + 0x100 + m) } // 1001b920

    // ---- scripts ----
    fn sfx(&mut self, v: i64, e: Option<Id>) { if v & 0x7ff != 0 { self.sounds.push(Sfx { id: (v & 0xffff) as i32, at: e.map(Who::Thing), from: None }); } } // Sfx_Play 1000bc47: audio.rs does the rest
    fn snd(&mut self, v: i64, e: Id) { self.sfx(v, Some(e)); }
    fn rewind(&mut self, e: Id) { self[e].i = 0; self[e].t = 0; } // 1001e2d0
    fn anim(&mut self, e: Id, n: i64) { let a = self.t32(self[e].list + n * 4); put!(self[e], an: n, a: a, i: -1, t: 0); } // Actor_SetAnim
    fn next_anim(&mut self, e: Id) { self[e].an += 1; let l = self[e].list; let mut a = self.t32(l + self[e].an * 4); if a == 0 { let n = self.t16(l + (self[e].an + 1) * 4); self[e].an = n; a = self.t32(l + n * 4); } self[e].a = a; }
    fn pairs(&mut self, e: Id) -> bool { // Actor_Animate 1001dbc0: (frame, ticks) pairs, true when the script ends or starts again
        let mut end = false; self[e].t -= 1; if self[e].t >= 0 { return end; }
        for _ in 0..200 {
            if self[e].gone { break; } self[e].i += 1; let q = self[e].a + self[e].i * 4; let (c, v) = (self.t16(q), self.t16(q + 2)); if c >= 0 { self[e].frame = c; self[e].t = v; return end; } let (x, y, z, path) = (self[e].x, self[e].y, self[e].z, self[e].path); let me = &mut self[e];
            match -c {
                0x30 => me.df &= !0x800000, 0x2d => me.vz = v << 8, 0x2c => me.vy = v << 8, 0x2b => me.vx = v << 8, 0x29 => me.st = v, // 0x2f and 0x30 also speak to a companion, which nothing in these levels has
                0x28 => self.snd(v, e), 0x27 => self.sfx(v, None), 0x20 => me.lerp = v, 0x1f => { self.add(v & 0xffff, x, y, z, path); } 0x1e => me.fl &= !v, 0x1d => me.fl |= v, 0x1c => me.z += v * F, 0x1b => me.y += v * F, 0x1a => me.x += if me.dx != 0 { -v * F } else { v * F },
                0x19 => if me.src.is_some() { let h = self.home(e); put!(self[e], x: h[0], y: h[1], z: h[2]); }, 0x18 => me.frame2 = v, 0x17 => me.df &= !(v << 16), 0x16 => me.df &= !v, 0x15 => me.df |= v << 16, 0x14 => me.df |= v, 0x12 => me.bank = v & 255, 0x11 => me.s98 = v, 0x10 => me.f4 = v,
                15 => { me.c11e = -me.c11e; me.f8 = 0; } 14 => { me.c11e = me.c11e.abs(); me.f8 = 0; } 13 => { me.c11e = -me.c11e.abs(); me.f8 = 0; } 12 => { self.anim(e, v); end = true; }
                11 => self.call(v, e), 8 => self.take(e), 7 => { self.vanish(e); return end; } 6 => { self.free(e); return end; } 5 => { self.child(e, v & 0xffff, x, y, z); }
                4 => { self.next_anim(e); self[e].i = -1; end = true; } 1 => { me.i = -1; end = true; } 3 => me.df ^= 16, 2 => me.dx = !me.dx & 255, _ => {}
            }
        }
        end
    }
    fn single(&mut self, e: Id) -> bool { // Anim_Step 1001e000: first word = ticks per frame
        let mut end = false; self[e].t -= 1; if self[e].t >= 0 { return end; }
        for _ in 0..200 {
            if self[e].gone { break; } self[e].i += 1; let a = self[e].a; let c = self.t16(a + self[e].i * 2); if c >= 0 { let n = self.t16(a); self[e].frame = c; if self[e].t < 0 { self[e].t = n; } return end; }
            let v = if matches!(-c, 0x29 | 0x28 | 0x27 | 0x1f | 0x12 | 0x11 | 0x10 | 9) { self[e].i += 1; self.t16(a + self[e].i * 2) } else { 0 }; let (x, y, z, path) = (self[e].x, self[e].y, self[e].z, self[e].path); let me = &mut self[e];
            match -c { 0x29 => me.st = v & 255, 0x28 => self.snd(v, e), 0x27 => self.sfx(v, None), 0x1f => { self.add(v & 0xffff, x, y, z, path); } 0x12 => me.bank = v & 255, 0x11 => me.s98 = v & 255, 0x10 => me.f4 = v, 9 => me.t = v, 8 => self.take(e), 7 => { self.vanish(e); return end; } 6 => { self.free(e); return end; } 3 => me.df ^= 16, 2 => me.dx = !me.dx & 255, 1 => { me.i = 0; end = true; } _ => {} }
        }
        end
    }

    // ---- movement ----
    fn move_xy(&mut self, e: Id) { let e = &mut self[e]; e.vx = (e.vx + e.ax - e.bx).max(0).min(e.mx); e.vy = (e.vy + e.ay - e.by).max(0).min(e.my); e.x += if e.dx != 0 { -e.vx } else { e.vx }; e.y += if e.dy != 0 { -e.vy } else { e.vy }; } // 1001f550
    fn move_z(&mut self, e: Id) { let e = &mut self[e]; e.vz = (e.vz + e.az - e.bz).max(0).min(e.mz); e.z += if e.dz != 0 { -e.vz } else { e.vz }; } // 1001f620
    fn moved(&mut self, e: Id) { self.move_xy(e); self.move_z(e); } // 1001f690
    fn floor(&self, e: Id) -> Ground { let e = &self[e]; self.map.ground(e.x.sh(16), e.y.sh(16), e.z.sh(16), e.path) }
    fn snap(&mut self, e: Id) { let f = self.floor(e); let e = &mut self[e]; if f.down > 0x1ff { if f.up < 0x100 { e.y -= f.up * F; } } else { e.y += (f.down - if e.df & 0x10000000 != 0 { 0x20 } else { 0 }) * F; } } // 1001eeb0
    fn on_top(&mut self, e: Id, both: bool) -> Ground { // 1001e540, 1001e6d0: things that carry others
        let (mut up, mut down, mut a, mut b) = (NONE, NONE, None, None); self.top = None; let (ex, ey, ez) = (self[e].x, self[e].y, self[e].z);
        for q in self.carry.clone() {
            if q == e || self[q].gone { continue; } let (fl, qx, qy, qz, px, pz) = { let q = &self[q]; (q.fl, q.x, q.y, q.z, q.px, q.pz) }; let y;
            if fl & 0x200000 == 0 { let Some(h) = self.box_of(q, 1) else { continue }; if ez < h[0] * F + qz || ez > h[3] * F + qz || ex < h[2] * F + qx || ex > h[5] * F + qx { continue; } y = h[1] * F + qy; } else { if fl & 0x40000 == 0 && !(qx <= ex && ex < px && ez < qz && pz < ez) { continue; } y = self.slope(q, ex, ez); }
            let d = y - ey; if d >= 0 { if both && d.sh(16) < down { down = d.sh(16); b = Some(q); } } else { let n = if both || fl & 0x200000 != 0 { (-d).sh(16) } else { -d.sh(16) }; if n < up { up = n; a = Some(q); } }
        }
        self.top = if up < down { a } else { b.or(a) }; Ground { up, down }
    }
    fn slope(&mut self, q: Id, x: i64, z: i64) -> i64 { let Some(h) = self.box_of(q, 1) else { return NONE }; let q = &self[q]; if q.u0 == 0 { return NONE; } let (zz, xx) = (h[0] * F + q.z, h[2] * F + q.x); if z < zz || z > h[3] * F + zz || x < xx || x > h[5] * F + xx { return NONE; } let v = self.t.byte((q.u0 + div((x - xx).sh(16), q.lim)) as u32) as i64; if v == 0x7f { NONE } else { h[1] * F + q.y + v * F } } // 1001ef50
    fn walk_on(&mut self, e: Id) -> bool { // Entity_FollowGround 1001e8e0
        let q = &self[e]; let mut d = s16((q.x - q.px).sh(16)).abs(); d = if d < 4 { d + 4 } else { d + 2 }; d += s16((q.z - q.pz).sh(16)).abs();
        if self[e].fl & 0x80000 == 0 {
            if let Some(mut q) = self[e].prev { while let Some(n) = self[q].prev { if self[q].fl & 0x40000 != 0 { break; } q = n; } let (x, z) = (self[e].x, self[e].z); let y = self.under(q, x, z); if y != NONE { self[e].y = y; return true; } self.leave(e); }
            if !self.carry.is_empty() { let p = self.on_top(e, true); if p.up != NONE || p.down != NONE { if p.up > d { if p.down <= d { self[e].y = (self[e].y & !0xffff).i() + p.down * F; self.stand(e); return true; } } else { self[e].y -= p.up * F; } } }
        }
        let f = self.floor(e); if f.up != NONE || f.down != NONE { if f.up <= d { self[e].y = (self[e].y & !0xffff).i() - f.up * F; return true; } if f.down <= d { self[e].y += f.down * F; return true; } } false
    }
    fn under(&mut self, q: Id, x: i64, z: i64) -> i64 { let (fl, qx, qy, qz, px, pz) = { let q = &self[q]; (q.fl, q.x, q.y, q.z, q.px, q.pz) }; if fl & 0x200000 == 0 { return self.box_of(q, 0).filter(|h| x >= h[0] * F + qx && x <= h[3] * F + qx).map_or(NONE, |h| h[1] * F + qy); } if fl & 0x40000 != 0 || qx <= x && x < px && z <= qz && pz < x { self.slope(q, x, z) } else { NONE } } // 1001e830
    fn land(&mut self, e: Id) -> bool { // 1001eaf0
        let q = &self[e]; let (y, x, z) = (s16((q.y - q.py).sh(16)).abs(), s16((q.x - q.px).sh(16)).abs(), s16((q.z - q.pz).sh(16)).abs()); if self[e].fl & 0x80000 == 0 { if self[e].prev.is_some() { self.leave(e); } if !self.carry.is_empty() { let q = self.on_top(e, false); if q.up != NONE && q.up <= y + 2 + x { self[e].y -= q.up * F; self.stand(e); return true; } } }
        let f = self.floor(e); if f.up == NONE && f.down == NONE { return false; } if f.down == 0 { return true; } if f.up <= (z + x + self.slack + y) * 2 { self[e].y -= f.up * F; return true; } false
    }
    fn land2(&mut self, e: Id) -> bool { let q = &self[e]; let (y, x, z) = ((q.y - q.py).sh(16).abs(), (q.x - q.px).sh(16).abs(), (q.z - q.pz).sh(16).abs()); let f = self.floor(e); if f.up == NONE && f.down == NONE { return false; } if f.down == 0 { return true; } if f.up <= y + z + self.slack + x { self[e].y -= f.up * F; return true; } false } // 1001ec20
    fn lift(&mut self, e: Id) { let d = (self[e].x - self[e].px).sh(16).abs().max(4) + self.slack; let f = self.floor(e); if f.up == NONE && f.down == NONE || d < f.up { return; } self[e].y = (self[e].y & !0xffff).i() - f.up * F; } // 1001ea60
    fn halve(&mut self, e: Id) -> bool { let e = &mut self[e]; e.ax = e.bx; e.by = e.ay; e.ay = 0; e.dy = 255; e.vy = e.vy.sh(1); e.mx = e.mx.sh(1); e.bx = 0; e.hit_ground = 1; e.mz = e.mz.sh(1); e.vy == 0 }
    fn turn_down(&mut self, e: Id) { let e = &mut self[e]; e.hit_ground = 0; if e.vy == 0 { e.ay = e.by; e.by = 0; e.dy = 0; e.bx = e.ax; e.ax = 0; } }
    fn bounce(&mut self, e: Id) -> bool { // 10001460: falls, jumps back with half the speed; true when it has come to rest
        let mut y = 0; if self.level == 8 { let x = self[e].x; let r = (x & !0x7fffff).i(); y = if self[self.p].path == 0 && x > 0x37000000 && r < 0x41000000 && r > 0x37000000 { 0x1400000 } else { 0x1c00000 }; } self.moved(e); self.turn_down(e);
        self[e].dy == 0 && (if self.level == 8 { self[e].y >= y } else { self.land(e) }) && self.halve(e)
    }
    fn bounce2(&mut self, e: Id) -> bool { // 10001600: the same for models, which touch the ground with the lower edge of their box
        let y = if self.level == 2 { 0x1c00000 } else { 0 }; self.moved(e); self.turn_down(e); if self[e].dy != 0 { return false; } let b = if self[e].df & 0x10000000 != 0 && self[e].frame != 0 { self.box_of(e, 1) } else { None }; let h = b.map_or(0, |b| (b[3] - b[0]) * 0x8000); self[e].y += h; // half its width, not its height
        let v = (if self.level == 2 { self[e].y >= y } else { self.land(e) }) && self.halve(e); self[e].y -= h; v
    }

    // ---- boxes ----
    fn box_of(&mut self, e: Id, n: usize) -> Option<Box3> { // 10023860, 10024870: box n (0 = the first of any) relative to the thing: across, down, along
        let (bank, frame, sc, ys, zs, own) = { let e = &self[e]; (e.bank, e.frame, e.sc, e.ys, e.zs, e.df & 0x80 != 0) }; if frame == 0 { return None; } let k = |v: i64| if sc == 256 { v } else { (v * sc).sh(8) }; let n = if n > 0 { n - 1 } else { 0 };
        if bank == 0 { let m = self.map.model(frame)?; let b = m.boxes.get(n)?.map(|v| v as i64); let kz = |v: i64| if own { (v * zs).sh(8) } else { k(v) }; let ky = |v: i64| if own { (v * ys).sh(8) } else { k(v) }; let (x, y, z) = (k(b[0]), ky(b[1]), kz(b[2])); return Some([x, y, z, x + k(b[3]), y + ky(b[4]), z + kz(b[5])]); }
        let ky = |v: i64| if own && ys != 256 { (v * sc).sh(8) } else if own { v } else { k(v) }; let f = self.frame(bank, frame)?; let b = f.boxes.get(n)?.map(|v| v as i64); if b == [0; 6] { return None; } let (x, y, z) = (k(b[0]), ky(b[1]), k(b[2] >> 1)); Some([x, y, z, x + k(b[3] - b[0]), y + ky(b[4] - b[1]), z + k((b[5] >> 1) - (b[2] >> 1))])
    }
    fn boxed(&mut self, e: Id) -> Option<Box3> { // 1001f1a0
        let b = self.box_of(e, 0)?; if b[3] == b[0] && b[4] == b[1] { return None; } let e = &self[e]; let (x, y, z) = (e.x.sh(16), e.y.sh(16), e.z.sh(16)); let mut r = [b[0] + z, 0, 0, b[3] + z, 0, 0];
        if e.df & 16 != 0 { r[5] = x - b[2]; r[2] = r[5] - (b[5] - b[2]); } else { r[2] = x + b[2]; r[5] = x + b[5]; } if e.df & 32 != 0 { r[4] = y - b[1]; r[1] = r[4] - (b[4] - b[1]); } else { r[1] = y + b[1]; r[4] = y + b[4]; } Some(r)
    }
    fn touch(&mut self, a: Id, b: Id) -> bool { let Some(p) = self.boxed(b) else { return false }; self.boxed(a).is_some_and(|q| q[0] <= p[3] && p[0] <= q[3] && q[1] <= p[4] && p[1] <= q[4] && q[2] <= p[5] && p[2] <= q[5]) } // 1001eff0
    fn close(&self, a: Id, b: Id, d: i64) -> bool { let (a, b) = (&self[a], &self[b]); let (x, y, z) = ((b.x - a.x).sh(16), (b.y - a.y).sh(16), (b.z - a.z).sh(16)); x * x + y * y + z * z < d * d } // 10001140
    fn diff(&self, a: Id, b: Id) -> [i64; 3] { let (a, b) = (&self[a], &self[b]); [s16((a.x - b.x).sh(16)), s16((a.y - b.y).sh(16)), s16((a.z - b.z).sh(16))] } // 10001420
    fn angle(&self, x1: i64, z1: i64, x2: i64, z2: i64) -> i64 { let (dz, dx) = ((z2 - z1).abs().sh(16), (x2 - x1).abs().sh(16)); let t = if dz != 0 { ((js::atan2(dx as f64, dz as f64) * 512.0 / std::f64::consts::PI).floor() as i64).min(255) } else { 256 }; if x2 >= x1 { if z2 < z1 { 0x2ff - t } else { t + 0x100 } } else if z2 < z1 { t + 0x300 } else { 0xff - t } } // 10001050
    fn steer(&mut self, e: Id, p: Id, w: i64, d: i64, a: i64, m: i64) { let q = self.diff(e, p); if q[2] > -w && q[2] < w && q[0] > -0x80 && q[0] < d { let right = self[p].z < 1; put!(self[e], st: if right { 2 } else { 4 }, az: a, mz: m); if q[0] > 0 { self[e].dz = if right { 0 } else { 255 }; } } } // 10001260, 10001300: rolls towards the middle
    fn collide(&mut self, e: Id, list: Vec<Id>) { for q in list { if self[q].gone { continue; } match self[q].cb { 1 => self.steer(e, q, 0x80, 0x352, 0x8000, 0x70000), 2 | 3 => self.steer(e, q, 0x4a, 0x226, 0x7000, 0x60000), _ => {} } } } // 100013a0, 100013e0, table 10033078
    fn scene(&mut self, e: Id) { // 10001890: camera flight, rows of 7 words
        self[e].f8 -= 1; if self[e].f8 < 0 { loop { self[e].f4 += 1; let q = self[e].f0 + self[e].f4 * 14; if self.t16(q) != 0x7fff { self[e].f8 = self.t16(q + 12); break; } let c = self.t16(q + 2); if c == -0x19 { if let Some(l) = self[e].link { self.target = l; } } else if c == -6 { self.off(e); if self.intro == Some(e) { self.intro = None; } return; } } }
        let q = self[e].f0 + self[e].f4 * 14; let w: [i64; 6] = std::array::from_fn(|k| self.t16(q + k as i64 * 2)); let e = &mut self[e]; e.x += w[0] * F; e.y += w[1] * F; e.z += w[2] * F; e.t90 = (e.t90 + w[3]) & 0xfff; e.t92 = (e.t92 + w[4]) & 0xfff; e.t8e += w[5];
    }

    // ---- surfaces ----
    fn under1(&mut self, x: i64, y: i64, z: i64, path: i64) -> i64 { for q in self.cover.clone() { if self[q].gone { continue; } if self.boxed(q).is_some_and(|b| b[2] <= x && x <= b[5] && b[1] <= y && y <= b[4] && b[0] <= z && z <= b[3]) { return self[q].u0; } } self.map.surface(x, y, z, path) } // 1001ecf0
    fn surf(&mut self, e: Id, dx: i64, dz: i64) -> i64 { let q = &self[e]; let (x, y, z, path) = ((q.x + dx).sh(16), q.y.sh(16), (q.z + dz).sh(16), q.path); self.under1(x, y, z, path) }
    fn junction(&mut self, e: Id, c: i64) { let v = self.t.u16(self.d(0x44).wrapping_add((c * 2) as u32)) as i64; if v & 0x8000 != 0 { return; } if v & 0x100 != 0 && self[e].path != v & 255 && self.map.paths.len() as i64 > v & 255 { self.to_path(e, v & 255); } } // 10022b30
    fn to_path(&mut self, e: Id, p: i64) { let d = self.map.paths[p as usize].row * 128; self[e].path = p; self[e].x -= d * F; self[e].px -= d * F; if e == self.target { self.cam.path = p; self.cam.x -= d; } } // 10022620

    // ---- one tick, 1/30 s ----
    fn step(&mut self, k: &Keys) {
        if self.stat.over != Over::No { return; } if self.level == 8 { self.was_cam = self.now_cam; self.now_cam = self.cam.x; } /* 1001b9f0 */ self.k = Pad { up: k.up, down: k.down, left: k.left, right: k.right, jump: k.jump, jump_now: k.jump_pressed }; self.quake.clear(); self.yaw_to.clear();
        self.wob = (wave((self.tick & 0x7f) * 8) << 6) >> 16; self.wob2 = (wave(self.tick * 16 + 256) * 0x50) >> 16; self.spawn_places(); self.carry.clear(); self.cover.clear(); self.soft.clear(); self.haz.clear(); self.phase(0); self.hero(); match self.level { 2 => self.edges = Some([0x1e0, 0, 0]), 8 => l8::cyclops(self), _ => {} } self.phase(1); self.settle();
        for n in 0..3 { let mut l = std::mem::take(&mut self.pools[n]); l.retain(|&e| !self[e].gone); self.pools[n] = l; } self.tick += 1; self.counters(); if self.over != 0 { self.end(); return; } self.follow(); self.map.animate(self.tick);
    }
    /// What is made in a later slot acts in the same tick
    fn after(&self, k: usize, s: i64) -> Option<Id> { self.pools[k].iter().copied().find(|&o| self[o].slot > s && !self[o].gone) }
    fn phase(&mut self, n: i64) { // 1001b9f0 (n = 0) and 1001bd40 (n = 1): who has flag 1 acts before Hercules, who has flag 2 after him
        let bit = n + 1; let mut linked = vec![];
        let mut s = -1; while let Some(e) = self.after(2, s) { s = self[e].slot; if self[e].fl & 0x10000 != 0 { linked.push(s); } if self[e].fl & bit != 0 { self.act(e); } }
        s = -1; while let Some(e) = self.after(1, s) { s = self[e].slot; if n == 0 { let q = &mut self[e]; if q.fl & 0x800 == 0 { q.px = q.x; q.py = q.y; } let f = q.fl; if f & 0x40000 != 0 { self.carry.push(e); } if f & 0x100000 != 0 { self.cover.push(e); } if f & 0x400000 != 0 { self.soft.push(e); } } if self[e].fl & bit != 0 { self.act(e); } }
        s = -1; while let Some(e) = self.after(0, s) { s = self[e].slot; if Some(e) == self.intro { continue; } if n == 0 { let q = &mut self[e]; if q.fl & 0x800 == 0 { q.px = q.x; q.py = q.y; q.pz = q.z; } let f = q.fl; if q.inv != 0 { q.inv -= 1; } else { q.ed = 0; } if f & 0x100000 != 0 { self.cover.push(e); } if f & 0x240000 != 0 { self.carry.push(e); } if f & 0x400000 != 0 { self.haz.push(e); } } if self[e].fl & bit != 0 { self.act(e); } }
        if n != 0 { for s in linked { if let Some(e) = self.pools[2].iter().copied().find(|&o| self[o].slot == s && !self[o].gone) { self.act(e); } } /* shadows of things made since then follow a tick later */ if let Some(e) = self.intro { if !self[e].gone { self.act(e); } } }
    }
    fn spawn_places(&mut self) { for path in 0..self.recs.len() { let Some(w) = self.win(path as i64) else { continue }; for i in 0..self.recs[path].len() { let r = self.recs[path][i]; let x = r.x.sh(16); if r.f & 0xc000 == 0 && x > w[0] && x > w[1] && x < w[1] + 0x100 && !(self.intro.is_some() && r.f & 0x400 != 0) { self.from_place(path, i); } } } } // 1001c430
    fn settle(&mut self) { // 1001c5c0: camera roll and turn follow the mean of what the actors asked for
        let mean = |l: &[i64]| if l.is_empty() { 0 } else { l.iter().sum::<i64>() / l.len() as i64 }; let mut v = s16(self.pitch - mean(&self.quake)); if v != 0 { self.pitch += if !(-16..=16).contains(&v) { -(v >> 3) } else if v > 0 { -((v >> 1) + (v & 1)) } else { (v & 1) - (v >> 1) }; }
        v = s16(self.yaw - mean(&self.yaw_to)); if v != 0 { if v > 0x7ff { v = 0x1000 - v; } if v < -0x7ff { v += 0x1000; } self.yaw += if v > -17 && v < 17 { if v < 0 { (v & 1) - (v >> 1) } else { -((v >> 1) + (v & 1)) } } else { -(v >> 4) }; }
    }

    // ---- camera ----
    fn follow(&mut self) { // 100222c0
        let l = self.level; let q = &self[self.target]; let (qx, qy, qz) = (q.x.sh(16), q.y.sh(16), q.z.sh(16)); let tr = self.map.along(self.track, self.cam.x); let map = self.map.clone(); let c = &mut self.cam; c.far = tr.map_or(0, |t| t.far);
        for _ in 0..2 { c.x += ease((qx - c.x) * 2 - c.dist.sh(1)); } for _ in 0..if l == 10 { 1 } else { 2 } { if !self.easy { c.y = qy - 0x40; } else { c.y += ease((qy - c.y + c.high) * 2 - 0x1a8); } } self.easy = true;
        let f = map.ground(c.x - if l == 8 { 0x80 } else { 0 }, c.y - 20, c.z, c.path); if f.up != NONE { c.y -= f.up; } let mut z = qz; if let Some(t) = tr { z = if z > t.z0 { z.min(t.z1) } else { t.z0 }; } c.z += ease((z - c.z) * 2); c.shake = self.shake; self.look();
    }
    fn look(&mut self) { // 10020190: which rows of which ways are drawn
        let (c, map) = (self.cam, self.map.clone()); let p = &map.paths; let n = self.rows_far + c.far; let from = c.x.sh(7) - 1; let (mut spans, mut seen) = (vec![], HashMap::new());
        let mut put = |path: i64, a: i64, k: i64, force: bool| { let q = &p[path as usize]; if path != c.path && !force && a > q.ahead { return; } spans.push(Span { path, from: a, to: a + k }); if a + k > 0 && k > 0 && a < q.rows { /* 100204c0: only a way of which a row was drawn */ seen.insert(path, [a.max(0) * 128, (a + k).max(0) * 128, a]); } };
        let kid = |i: i64, off: i64, any: bool| { let q = &p[i as usize]; let mut k = n - q.row + from; if (any || k >= 0) && k < q.rows { let mut a = 0; k += off; if k > n { a = k - n; k = n; } Some((i, a, k)) } else { None } };
        put(c.path, from, n, false); let q = &p[c.path as usize]; for &i in &q.kids { if let Some((i, a, k)) = kid(i, 0, false) { put(i, a, k, false); } }
        if q.parent != 0x7f { if from < q.back { put(q.parent, q.row + from, n, true); } for &i in &p[q.parent as usize].kids { if i != c.path { if let Some((i, a, k)) = kid(i, q.row, true) { put(i, a, k, false); } } } }
        self.spans = spans; self.seen = seen;
    }

    // ---- picture ----
    /// 10024a80, 10024bb0: puts a thing on the screen; false when it is not to be drawn
    fn project(&mut self, i: Id) -> bool {
        let (path, x, y, z, any) = { let e = &self[i]; (e.path, e.x, e.y, e.z, e.any_row) }; let r = x.sh(23); let Some(w) = self.win(path) else { return false }; if !any && (r < w[2] || r >= w[1] >> 7) { return false; } if self.live { self.view.c = self.cam; } let n = &self.map.paths[path as usize]; let yaw = n.nodes[r.min(n.rows - 1).max(0) as usize].a - self.view.a;
        let q = self.view.at(path, x.sh(16), y.sh(16), z.sh(16), r.max(0), true); let vy0 = y.sh(16) - self.view.y; let e = &mut self[i]; e.sx = q[0] as i64; e.sy = q[1] as i64; e.otz = (q[2] / 2.0).i(); e.vx0 = q[3]; e.vy0 = vy0; e.vz0 = q[4]; e.yaw = yaw; e.otz >= 0x20 && e.otz < 0x641
    }
    fn light_of(&self, e: Id) -> i64 { let e = &self[e]; (if e.df & 0x600 != 0 { self.view.tile_light(e.path, e.x.sh(16), e.z.sh(16)) } else { self.view.tint() } * e.br).sh(7) & 255 } // 10023b00
    fn picture(&mut self) -> Vec<u8> { // Sprites_Build 10008b20 after the map
        self.view.dusk = self.dusk; self.view.begin(self.cam); self.live = true; match self.level { 2 => l2::sky(self), 8 => { shared::sky(self, 6, 0xa8, 0xc0); } _ => {} } let spans = std::mem::take(&mut self.spans); self.view.map(&spans, self.fog); self.spans = spans;
        let all: Vec<Id> = [self.p].into_iter().chain(self.pools.iter().flatten().copied().filter(|&e| Some(e) != self.intro)).collect(); let mut flat = vec![];
        for e in all { let q = &mut self[e]; if q.gone || q.df & 0x80000000 == 0 { continue; } let some = q.df & 0x20000000 != 0 || q.frame != 0; if some && (q.df & 0x10000800 != 0 || q.bank != 0) { q.shown = true; } if q.df & 0x800 != 0 { continue; } if q.df & 0x10000000 != 0 { if some { self.solid_of(e); } } else if q.bank != 0 && q.frame != 0 || q.df & 0x20000000 != 0 { flat.push(e); } }
        for e in flat { self.flat(e); }
        for i in 0..8 { let e = self.letters[i]; let q = &mut self[e]; q.sx = q.x.sh(16); q.sy = q.y.sh(16); q.otz = 4; let n = q.frame; if self.letter_show != 0 { let (f, l) = (self.frame(8, n), self.light_of(e)); let q = &self.v[(e.0 - self.base) as usize]; self.view.sprite(q, f, l); } }
        self.view.end(); let mut px = self.view.ras.px.clone(); self.hud(&mut px); px
    }
    fn flat(&mut self, e: Id) {
        let Some(b) = self.bank(self[e].bank) else { return }; let light = self.light_of(e); if !self.project(e) { return; } let at = (e.0 - self.base) as usize; let q = &mut self.v[at]; if q.df & 0x2000 != 0 || q.mode == 6 { q.otz = q.zs; } let q = &self.v[at]; let f = |n: i64| b.frame(n as i32); let (s, v) = (f(q.frame), &mut self.view);
        if q.df & 8 != 0 { v.shadow(q, s.clone()); } if q.mode == 5 { return v.card(q, s, light); } let two = q.df & 0x8000000 != 0 && q.frame2 != 0; let over = q.df & 0x4000000 != 0; if two && !over { v.sprite(q, f(q.frame2), light); } v.sprite(q, s, light); if two && over { v.sprite(q, f(q.frame2), light); }
    }
    fn solid_of(&mut self, e: Id) {
        self[e].any_row = true; let x = self[e].x.sh(16); if self.win(self[e].path).is_none_or(|w| x >= w[1] || x - (self[e].sc * 32).sh(8) - 48 < w[2] * 128) { self[e].otz = 0; return; } self.project(e); let q = &self.v[(e.0 - self.base) as usize]; if q.otz < 1 || q.otz >= 0x681 { return; }
        let l = self.light_of(e); self.view.model(q, self.map.model(q.frame), l, if q.mode == 3 { self.map.model(q.frame2) } else { None });
    }
}
fn ease(v: i64) -> i64 { const T: [i64; 16] = [0, 20, 39, 57, 74, 90, 106, 123, 140, 158, 176, 195, 214, 234, 254, 296]; let i = T.iter().take_while(|&&t| t < v.abs()).count() as i64; if v < 1 { -i } else { i } } // table 100399f0

impl Level for Run {
    fn update(&mut self, k: &Keys) { self.step(k); }
    fn draw(&mut self) -> Vec<u8> { self.picture() }
    fn stat(&mut self) -> &mut Stat { &mut self.stat }
    fn number(&self) -> i32 { self.level as i32 }
    fn tables(&self) -> Rc<Tables> { self.t.clone() }
    fn pal(&self) -> Rc<Palette> { self.pal.clone() }
    fn panel(&self) -> Option<Bytes> { Some(self.panel.clone()) }
    fn take_sounds(&mut self) -> Vec<Sfx> { std::mem::take(&mut self.sounds) }
    fn take_speech(&mut self) -> i32 { std::mem::take(&mut self.speech) }
    fn take_fade(&mut self) -> i32 { std::mem::take(&mut self.fade) }
    fn take_born(&mut self) -> bool { std::mem::take(&mut self.born) }
    fn set_dusk(&mut self, v: i32) { self.dusk = v as i64; self.view.dusk = self.dusk; }
    fn set_paused(&mut self, on: bool) { self.pause = on; }
    fn paused(&self) -> bool { self.pause }
    fn set_difficulty(&mut self, d: i32) { self.difficulty = d as i64; }
    fn busy(&self) -> bool { self[self.p].dead }
    fn start_at(&mut self, checkpoint: i32) { self.checkpoint = checkpoint as i64; self.reset(); }
    fn place(&mut self, who: Who) -> Option<(i32, i32)> { let i = match who { Who::Hero => self.p, Who::Thing(i) => i, Who::Spot(..) => return None }; if i.0 < self.base { let o = &self.old[i.0 as usize]; return o.shown.then_some((o.sx, o.otz)); } let e = &self[i]; e.shown.then_some((e.sx as i32, e.otz as i32)) }
    fn gone(&self, who: Who) -> bool { match who { Who::Thing(i) if i.0 < self.base => self.old[i.0 as usize].gone, Who::Thing(i) => self[i].gone, _ => false } }
}
/// For the test program: puts him somewhere else, gives him strength, lets something hit him
impl Run {
    pub fn move_to(&mut self, path: i64, x: i64, y: i64, z: i64) { let p = self.p; self.leave(p); put!(self[p], x: x, px: x, z: z, pz: z, path: path, y: y, py: y); self.cam.path = path; self.cam.x = x.sh(16); self.cam.z = z.sh(16); self.fall_start(); }
    pub fn strong(&mut self) { let p = self.p; self[p].hp = 0x56; self.power = true; }
    pub fn struck(&mut self, hit: i64) { let p = self.p; self[p].hit = hit; self.strike(); }
    pub fn blow(&mut self, hit: i64) { let p = self.p; self[p].hit = hit; self.hit_now(); }
}
