//! The two round arenas: Hydra (level 6) and Medusa (level 7). Numbers and state logic are those of ENG1.DLL.
use super::*;
use crate::map::Part;

const NECKS: u32 = 0x100574d8;
fn drops_of(l: i32, d: i32) -> u32 { let t: [u32; 3] = if l == 6 { [0x10056048, 0x100560e0, 0x10056168] } else { [0x10058b08, 0x10058ba0, 0x10058c40] }; t.get(d as usize).copied().unwrap_or(0) } // drop lists: easy, medium, hard
fn next_of(grown: i32) -> Option<usize> { match grown { 4 => Some(2), 5 => Some(4), 6 => Some(0), 7 => Some(6), _ => None } } // which extra neck joins, by the number grown so far (1001c3f0)
const RISE: u32 = 0x10058d98; const WALK: u32 = 0x10058f18; const STEP: u32 = 0x10058ef8; const STOP: u32 = 0x10058f80; const TURN: u32 = 0x10058e68; const BACK: u32 = 0x10059140; const WAIT: u32 = 0x10058eb8; const HURT: u32 = 0x100590d0; const STAND: u32 = 0x10058d88;
const BLOWS: [u32; 3] = [0x10058f98, 0x10059008, 0x10059078];
// groups of the sounds that are made once a tick
const CALL: i32 = -1; const CUT: i32 = -2;
const FLOOR: Pose = Pose { x: 1024.0, y: 992.0, z: 656.0, ax: 0.0, ay: 512.0, az: 0.0, size: 1023.0 / 128.0, mirror: false, glow: None, wheel: false, mean: false, off: None };

fn gap(a: f64, b: f64) -> f64 { ((i(a - b + 512.0) & 1023) - 512) as f64 }
fn clamp(v: f64, n: f64) -> f64 { v.min(n).max(-n) }
fn pace2(v: f64, w: f64) -> f64 { v + 2.0 * js::sign(w.floor() - v.floor()) } // 10022b60: always two whole dots, so an odd distance ends in a tremble
fn r(n: i32) -> f64 { rand(n) as f64 }
fn side(left: bool) -> f64 { if left { -1.0 } else { 1.0 } }

/// List of the things that are dropped
#[derive(Default)] pub struct Drops { pub at: i32, pub list: u32, pub num: i32, pub den: i32 }
/// A script of shapes: a blends into b, k = how much of it. fine: counted 256 times finer
#[derive(Clone)] pub struct Morph { pub lists: u32, pub list: u32, pub anim: i32, pub i: i32, pub left: i32, pub a: i32, pub b: i32, pub k: f64, pub to: f64, pub rate: f64, pub fine: bool }
impl Default for Morph { fn default() -> Self { Morph { lists: 0, list: 0, anim: 0, i: -1, left: 0, a: 0, b: 0, k: f64::NAN, to: f64::NAN, rate: f64::NAN, fine: false } } }
/// Its place, turns, size and speed are those of the thing `e`, which is in no list
#[derive(Clone)] pub struct Head { pub e: Id, pub m: Morph, pub limp: bool, pub cut: bool }
#[derive(Clone)] pub struct Neck { pub id: usize, pub m: Morph, pub x: f64, pub y: f64, pub z: f64, pub turn: i32, pub off: [f64; 3], pub reach: f64, pub tilt: f64, pub x0: f64, pub x1: f64, pub size: [f64; 10], pub len: [f64; 11], pub tab: i32, pub sway: i32, pub st: i32, pub t: i32, pub grow: f64, pub dx: f64, pub aim: f64, pub flag: i32, pub roar: i32, pub wait: i32, pub pts: Vec<Pose>, pub linked: bool, pub facing: bool, pub end: bool, pub born: i32, pub seen: Option<Vec<P3>>, pub head: Option<Head> }
#[derive(Default)] pub struct Tail { pub at: i32, pub t: i32, pub amp: f64, pub lash: bool, pub pose: bool, pub wave: i32 }
#[derive(Default)] pub struct Rain { pub level: i32, pub wait: i32, pub seen: i32, pub mix: i32, pub speed: i32, pub wind: i32, pub roll: i32, pub drops: Vec<[f64; 3]> }
pub struct Stone { pub p: Pose, pub frame: i32, pub stop: f64, pub vy: f64, pub down: bool }
#[derive(Clone)] pub struct Bud { pub p: Pose, pub id: u32, pub born: i32, pub hold: Option<i32> }
pub struct Pool { pub p: Pose, pub frame: i32, pub t: i32 }
#[derive(Default)] pub struct Hydra { pub heads: i32, pub grown: i32, pub necks: [Option<Neck>; 8], pub got: i32, pub split: f64, pub rock: i32, pub storm: i32, pub end: usize, pub wait: i32, pub stones: Vec<Stone>, pub buds: Vec<Bud>, pub out: i32, pub tail: Tail, pub rain: Rain, pub flash: Option<i32>, pub light: i32, pub goal: i32, pub tint: i32, pub pool: Option<Pool>, pub body: Pose, pub shape: Morph, pub breath: [f64; 3], pub quiet: i32, pub bare: bool }
/// parts: the pillar or its pieces, glass: the mirror
pub struct Post { pub x: f64, pub st: i32, pub parts: Vec<Id>, pub glass: Option<Id> }
#[derive(Clone)] pub struct Beam { pub x: f64, pub y: f64, pub z: f64, pub st: i32, pub eye: f64, pub post: Option<usize>, pub back: Option<[f64; 3]> }
pub struct Halo { pub p: Pose, pub i: u32, pub left: i32, pub frame: i32 }
#[derive(Default)] pub struct Medusa { pub hits: i32, pub idle: i32, pub timer: i32, pub asked: bool, pub hit: bool, pub skel: i32, pub next: i32, pub order: u32, pub told: bool, pub sparks: i32, pub said: i32, pub snake: i32, pub beams: Vec<Beam>, pub posts: Vec<Post>, pub her: Option<Id>, pub ring: Option<Halo>, pub dying: i32, pub gone: bool }
#[derive(Default)] pub struct State { /** shaking of the ground, seen one tick later */ pub bumped: f64, pub bump: f64, pub quake: i32, pub clock: i32, once: Vec<i32>, ground: f64, /** where Hercules was drawn */ stood: Option<P3>, pub drops: Drops, pub hy: Hydra, pub md: Medusa }

// scripts of (from, percent, ticks) triples: -24 names the shape to go to, -42 ends and names the next script (1001dd50, 10028aa0)
fn morph_set(t: &Tables, o: &mut Morph, n: i32) { o.anim = n; o.list = t.u32(o.lists.wrapping_add((n * 4) as u32)); o.i = -1; o.left = 0; }
fn morph(t: &Tables, o: &mut Morph, fast: bool) -> bool {
    o.left -= 1; if o.left >= 0 { o.k = if o.left != 0 { o.k + o.rate } else { o.to }; return false; } let mut end = false;
    for _ in 0..40 {
        o.i += 1; let a = o.list.wrapping_add((o.i * 6) as u32); let (c, v, w) = (t.s16(a), t.s16(a.wrapping_add(2)), t.s16(a.wrapping_add(4)));
        if c == -42 { morph_set(t, o, v); end = true; } else if c == -24 { o.b = w; o.to = v as f64 / 256.0; } else if c == -1 { o.i = -1; end = true; }
        else if c >= 0 { let mut d = if w & 0x4000 != 0 { (w & 0x3fff) + rand(6) } else { w }; if fast { d = (d / 3).max(1); } o.a = c; o.k = v as f64 / 256.0; o.left = d; let u = if o.fine { F } else { 256.0 }; o.rate = ((o.to - o.k) * u / d.max(1) as f64).trunc() / u; return end; /* 10028aa0 counts body and heads in whole 256ths, 1001dd50 the necks 256 times finer */ }
    }
    end
}

impl Play {
    pub fn sin(&self, a: i32) -> f64 { self.sine(a) as f64 / 32768.0 }
    pub fn arena_start(&mut self) { // also after every lost life: the original starts the whole fight again
        self.fx.clear(); let o = &self.o; self.ents.retain(|e| !o[*e].temp); self.reached = ""; self.shake = 0.0; self.saved = false; let a = &mut self.ar_; a.clock = 0; a.bump = 0.0; a.bumped = 0.0; a.quake = 0; a.once.clear(); // boss bar of both arenas: fades in 4 of 128 per tick, then fills, each blow takes 32 of 255, fades out 8 per tick (states 5 to 8 of 10012040)
        self.boss = Some(Boss { fade: true, ..Default::default() });
        self.ar_.drops = Drops { at: 0, list: drops_of(self.level, self.difficulty), num: 1, den: 1 };
        if self.level == 6 { self.hydra_start(); } else { self.cam.z = self.p.z - 320.0; self.p.x = 952.0 * F; self.p.z = 76.0; self.medusa_start(); } [self.cam.x, self.cam.y] = self.cam_at; self.cam.x = self.near(self.cam.x); self.follow(); // Level_Reset 1001f320: from the place in the level record one step towards him
    }
    pub fn arena_tick(&mut self) {
        let x = self.p.px(); let d = ((x - 64.0) / 4096.0).floor() * 4096.0; if d != 0.0 { self.p.x -= d * F; self.last_x -= d * F; self.cam.x -= d; } let a = &mut self.ar_; a.clock += 1; a.once.clear(); a.bumped = a.bump; a.bump = 0.0; let v = self.view(); self.r.aim(v); if self.saved && self.stat.health < 11 { self.stat.health = 10; } // 10072014: once the boss is as good as beaten Hercules cannot die (10015780)
        for e in self.ents.clone() { let x = self.near(self.o[e].x); self.o[e].x = x; }
        if self.level == 6 { self.hydra_tick(); } else { self.medusa_tick(); }
    }
    /// The copy of a place that is closest to Hercules
    fn near(&self, x: f64) -> f64 { x + js::round((self.p.px() - x) / 4096.0) * 4096.0 }
    /// The original's once-a-tick flags
    fn one(&mut self, id: i32, group: i32) { if self.ar_.once.contains(&group) { return; } self.ar_.once.push(group); self.sfx(id, NOWHERE); }
    fn jolt(&mut self, n: f64) { let n = n * if self.ar_.clock & 1 != 0 { 1.0 } else { -1.0 }; self.ar_.bump = if n > 8.0 { n - n / 8.0 } else { n / 2.0 }; } // height of the camera (10070cbc) after the first step of 10026730; World_SelectVisible has run by then, so the next tick shows it
    fn running(&self) -> bool { self.p.vx >= F }
    pub fn arena_scene(&mut self) { if self.level == 6 { let h = std::mem::take(&mut self.ar_.hy); self.hydra_draw(&h); self.ar_.hy = h; } else { let m = std::mem::take(&mut self.ar_.md); self.medusa_draw(&m); self.ar_.md = m; } }
    pub fn next_drop(&mut self) -> i32 { // 1001b760: positive = item number, 0 = the next two numbers are the chance from here on, -1 = start again
        let t = self.t.clone(); let d = &mut self.ar_.drops; let mut n = 0; let at = |l: u32, k: i32| t.s32(l.wrapping_add((k * 4) as u32)); let mut v;
        loop { v = at(d.list, d.at); if v >= 1 { break; } n += 1; if n > 20 { break; } d.at += 1; if v < 0 { d.at = 0; } else { d.num = at(d.list, d.at); d.den = at(d.list, d.at + 1); d.at += 2; } }
        if rand(d.den) + 1 > d.num || d.num == d.den { d.at += 1; return v; } 0
    }
    /// 100131c0; dir true = to the left
    fn drop1(&mut self, x: f64, y: f64, z: f64, n: i32, dir: Option<bool>) { if n != 0 { self.item(x, y, z, (n | 0x200 | match dir { None => 0x80, Some(true) => 0x40, _ => 0x20 }) as u32); } }
    /// Small sprite: frame..last, one step per `every` ticks, then gone
    fn speck(&mut self, x: f64, y: f64, z: f64, o: Ent) { self.make_fx(Ent { x, y, z, ai: Some(Ai::Mote), temp: true, vx: or(o.vx, 0.0), vy: or(o.vy, 0.0), vz: or(o.vz, 0.0), g: or(o.g, 0.0), every: or(o.every, 1.0), ..o }); }
    pub fn mote(&mut self, e: Id) {
        let (clock, low) = (self.ar_.clock, self.ar_.ground); let q = &mut self.o[e]; if q.life.is_nan() { q.life = 0.0; } q.life += 1.0; q.x += q.vx; q.y += q.vy; q.z += q.vz; q.vy += q.g; if q.shrink.t() { q.size -= q.shrink; if q.size < 0.03 { q.gone = true; } } if q.spin.t() { q.az = or(q.az, 0.0) + q.spin; }
        if q.loud && !q.gone { let n = self.ar_.md.sparks; self.ar_.md.sparks += 1; if n & 15 == 0 { let s = 0xd1e7 + rand(3); self.sfx(s, e); } }
        let q = &mut self.o[e]; if q.y >= low && q.g.t() && !q.last.t() {
            if q.hops.t() { let turns = q.spin.t(); let half = |v: f64| if turns { (v / 2.0).trunc() } else { (i(v) >> 1) as f64 }; q.hops -= 1.0; q.vy = -(q.vy / 2.0).trunc(); q.y = low + q.vy; q.vx = half(q.vx); q.vz = half(q.vz); if turns { q.spin = (i(q.spin) >> 1) as f64; let n = rand(10); if n < 5 { self.sfx(0xd9e0 + n, e); } let q = &mut self.o[e]; if q.vy > -3.0 { q.gone = true; } } } else { q.gone = true; } }
        let q = &mut self.o[e]; if q.last.t() && if q.every.t() { q.life % q.every == 0.0 } else { clock & 1 != 0 } { q.frame += 1; if q.frame as f64 > q.last { q.gone = true; } }
    }
    fn dust(&mut self, x: f64, y: f64, z: f64) { let bank = if self.level == 6 { 79 } else { 77 }; let o = Ent { bank, frame: 1 + rand(8), size: 1.0, shrink: 1.0 / 64.0, vx: r(12) - 6.0, vy: -(4.0 + r(8)), g: 1.0, hops: 0.0, flip: rand(2) != 0, ..Default::default() }; self.speck(x, y, z, o); }
    fn boulder(&mut self, x: f64, y: f64, z: f64, aimed: bool) { // HYDRA_actor51 / MEDUSA_actor52 aimed at Hercules, with their shadows; aimed = false: HYDRA_actor47, which only falls
        let hydra = self.level == 6; let k = rand(4) as usize; let f = (if hydra { [0x42, 0x44, 0x40, 0x45] } else { [2, 3, 1, 12] })[k]; let w = (if hydra { [0x14, 0x20, 0xf, 0x18] } else { [0x1c, 0x1c, 0x1c, 0xc] })[k] as f64; let turn = || r(64) - 32.0;
        let o = Ent { x, y, z, frame: f, ai: Some(Ai::Rockfall), temp: true, aimed, vx: if hydra { 0.0 } else { r(10) - 5.0 }, vy: 0.0, vz: if hydra { 0.0 } else { r(10) - 5.0 }, size: 1.0, ax: r(1024), ay: r(1024), az: r(1024), spin3: Some([turn(), turn(), turn()]), shade: if aimed { w } else { 0.0 }, ..Default::default() }; self.make_fx(o);
    }
    pub fn rockfall(&mut self, e: Id) { // 1001e600, 10021d10, and 1001e3f0 for the ones that are not aimed
        let hydra = self.level == 6; let low = self.ar_.ground; let q = &mut self.o[e]; q.x += q.vx; q.y += q.vy; q.z += q.vz; q.vy += if q.aimed { 1.0 } else { 2.0 }; let s = q.spin3.unwrap_or([0.0; 3]); q.ax += s[0]; q.ay += s[1]; q.az += s[2]; let (y, aimed) = (q.y, q.aimed);
        if !aimed { if y < low { return; } self.o[e].gone = true; self.ar_.quake = 1; if rand(2) != 0 { let n = rand(3); self.sfx(0x188 + n, NOWHERE); } return; }
        let hit = overlap(self.body(0), self.box0(e)); if y < low && !hit { return; } if hit { let x = self.o[e].x; self.hurt(0, x, 0); } else if hydra { self.o[e].y = low; }
        self.o[e].gone = true; self.ar_.quake = if hydra { 1 } else { 3 }; let (x, y, z) = self.at(e); let mut n = 0; loop { self.dust(x, y, z); n += 1; if n > rand(4) { break; } }
        if hydra { self.speck(x, y + 16.0, z, Ent { bank: 79, frame: 0x3e, life: -1.0, last: 76.0, every: 2.0, mix: 1.0, ..Default::default() }); let n = rand(3); self.sfx(0x188 + n, NOWHERE); let n = if hit { 0 } else { self.next_drop() }; let at = self.lap(self.p.px() as i32); if n != 0 { let z = self.p.z; self.drop1(x, y, z, n, if at <= 0x4e0 { Some(false) } else if at >= 0xca0 { Some(true) } else { None }); } }
        else { self.smoke(x, y + 16.0, z); if rand(2) != 0 { let s = [0xd1cf, 0xd1d0, 0xd1d2, 0xd1d1][(rand(10) / 3) as usize]; self.sfx(s, e); } }
    }
    fn shades(&mut self) { // 1001e810, 10021f00: only the width grows
        let hydra = self.level == 6; let y = if hydra { 992.0 } else { 736.0 }; let f = self.frame_of(if hydra { 79 } else { 77 }, if hydra { 0x3e } else { 0x19 });
        for e in &self.ents { let e = &self.o[*e]; if e.shade.t() && !e.gone { let w = (i(e.shade * 256.0 / 20.0) + (i(y - e.y) >> 3)).min(1023) as f64 / 256.0; self.r.sprite(f.clone(), e.x, y, e.z, false, w, Some(0), Look { lit: Some(0.0), sy: Some(1.0), ..Default::default() }); } }
    }

    // ---- Hydra: setup 1001ac10, tick 1001ae00 ----
    fn hydra_start(&mut self) {
        let t = self.t.clone(); let old = &self.ar_.hy; let mut m = Hydra { heads: 8, rock: old.rock, storm: old.storm, /* 1006f4a4 and 1006f180 run on through a new life */ tail: Tail { at: 0xb40, ..Default::default() }, rain: Rain { level: -1, seen: -1, wind: 100, ..Default::default() }, light: 128, goal: 128, tint: 128, body: Pose { x: 2176.0, y: 845.0, z: 768.0, size: 2.0, ax: 1008.0, ..Default::default() }, ..Default::default() }; self.ar_.ground = 984.0;
        let kids: Vec<Id> = self.ents.iter().copied().filter(|e| self.o[*e].ty & 0xfff == 0x31).collect(); for (n, e) in kids.into_iter().enumerate() { let e = &mut self.o[e]; e.x = [916.0, 3562.0].get(n).copied().unwrap_or(f64::NAN); e.z = 128.0; e.frame = 9 + n as i32; }
        m.shape = Morph { lists: 0x10056680, ..Default::default() }; morph_set(&t, &mut m.shape, 0); morph(&t, &mut m.shape, false); self.ar_.hy = m; self.regrow(None); self.ar_.hy.rain.drops = vec![[0.0; 3]; 88]; for n in 0..88 { self.raindrop(n); } self.sfx(0x180, NOWHERE); self.sfx(0x193, NOWHERE);
        for (x, frame, last) in [(2144.0, 0x50, 93.0), (2272.0, 0x60, 103.0)] { self.make_fx(Ent { x, y: 1006.0, z: 640.0, bank: 79, frame, first: frame as f64, last, ai: Some(Ai::Child), temp: true, ..Default::default() }); } // 1001dac0, 1001db40: the two children who called for help run out of the cave
    }
    pub fn child(&mut self, e: Id) { let e = &mut self.o[e]; e.frame += 1; if e.frame as f64 > e.last { e.frame = e.first as i32; } e.z -= 7.0; if e.z < 64.0 { e.gone = true; } } // 1001daf0, 1001db70
    // ---- rain and thunder: 1001ed30, 1001ebf0, drops 10002500, 10002920 ----
    fn raindrop(&mut self, n: usize) { let a = rand(1024); let q = (0xc0 + rand(0x60)) as f64; let d = [self.sin(a) * q, 0.0, self.sin(a - 256) * q]; self.ar_.hy.rain.drops[n] = d; }
    fn weather(&mut self) {
        let t = self.t.clone(); let clock = self.ar_.clock; let w = &mut self.ar_.hy.rain; if w.wait > 0 { w.wait -= 1; if w.wait == 0 && w.level < 5 { w.level += 1; } } w.roll = w.roll + w.speed & 255; for n in 0..4 { self.raindrop(((n + clock * 8) % 88) as usize); }
        let h = &mut self.ar_.hy; let w = &mut h.rain; let mut first = false; if w.seen != w.level { // the original blends one step only, so its wind and lightning hardly change after the first cut
            w.seen = w.level; let l = w.level as u32; let light = t.byte(0x100589fb + l * 6); w.speed = t.byte(0x100588e4 + l * 36).min(8); if l == 0 { h.goal = light; first = true; } else { if w.mix == 0 { h.goal = light; } w.mix += 2; w.wind = 100 + ((t.s32(0x100589bc + l * 8) - 100) * w.mix >> 8); }
        }
        if first { self.sfx(0x192, NOWHERE); } let h = &self.ar_.hy; let odds = t.s32(0x100589b8); let d = h.goal - h.light; let clap = |s: &mut Self| { let n = if rand(2) != 0 { 0x190 } else { 0x18b }; s.sfx(n, NOWHERE); };
        if h.rain.level < 0 { if rand(odds) == 10 { self.sfx(0x19c, NOWHERE); } } else if h.flash.is_none() { self.ar_.hy.flash = Some(9); clap(self); } else { if rand(odds) == 0 { self.ar_.hy.flash = Some(4); clap(self); } if rand(odds * 2) == 10 { self.sfx(0x19c, NOWHERE); } }
        let h = &mut self.ar_.hy; match h.flash { Some(n) if n >= 0 => { h.tint = t.byte(0x10058a23 + n as u32 * 6); if clock & 1 != 0 { h.flash = Some(n - 1); } } /* game + 0x38 goes on from the menus, so either half is right */ _ => if d != 0 { h.light += d.signum() * (d.abs() + 1 >> 1); h.tint = h.light; } } self.r.even = h.tint; // on the PC the light changes blended things only
    }
    fn storm_draw(&mut self, h: &Hydra) { // 20 thin triangles from the floor to the top edge, filled with a column of 256 rows with a few lit ones that rolls down
        let w = &h.rain; if w.level < 0 { return; } let skew = (self.sin(256 + (i(2176.0 - self.cam.x) >> 2)) * w.wind as f64).floor();
        let px = (0..256).map(|y| { let k = (y - w.roll & 255) >> 1; let n = (k / 42).min(2); let q = k - n * 42; if q < 4 && self.t.u32(0x100588ac + ((n * 4 + q) * 4) as u32) != 0 { 255 } else { 0 } }).collect(); let s = Rc::new(Pic::new(1, 256, px));
        let r = &mut self.r; let l = r.drops(&w.drops[..20], &Pose { x: 2176.0, y: 992.0, z: 640.0, ay: self.ar_.clock as f64 / 8.0, size: 576.0 / 256.0, ..Default::default() });
        for (n, q) in l.into_iter().enumerate() {
            let Some(q) = q else { continue }; let x = js::round(q[0]); let c = n as i32 * 68 % 128; let x1 = x - (q[2] / 1024.0).trunc() + 2.0; if q[1] <= 0.0 { continue; }
            let s = s.clone(); r.list.push((q[2] / 2.0, Item::Draw(Box::new(move |r| { let light = 32 * r.dusk >> 7; r.ras.poly(&[[x, q[1]], [x1, q[1]], [x + skew, 0.0]], &[[0, c + 128], [0, c + 128], [0, c]], &Tex::Pic(s), &[], 1, 0, light, 0, H); }))));
        }
    }
    fn regrow(&mut self, n: Option<usize>) { // 1001c3f0: the first cut brings three necks, each later one the same neck and another. The place of n is empty already
        let g = self.ar_.hy.grown; if g == 0 { self.neck(7); self.ar_.hy.grown = 1; } else if g == 1 { for k in [3, 1, 5] { self.neck(k); } self.ar_.hy.grown = 4; } else { if let Some(n) = n { self.neck(n); } if let Some(k) = next_of(g) { self.ar_.hy.grown += 1; self.neck(k); } }
    }
    fn neck(&mut self, id: usize) { // 1001c4d0 with HYDRA_actor41_init and HYDRA_actor45_init
        let t = self.t.clone(); let g = |k: u32| t.s32(NECKS + id as u32 * 84 + k * 4) as f64; let first = self.ar_.hy.grown == 0; let mut size = [0.0; 10]; let mut len = [0.0; 11]; let full = 212.0 / 256.0;
        for k in 0..10 { size[k] = t.s16(0x10057778 + (id * 10 + k) as u32 * 4) as f64 / 256.0; len[k + 1] = t.s32(0x100578b8 + (id * 16 + k + 1) as u32 * 4) as f64; }
        let mut n = Neck { id, x: g(0) / F, y: g(1) / F, z: g(2) / F, turn: g(3) as i32 + 512, off: [g(6), g(7), g(8)], reach: g(9), tilt: g(13), x0: g(16), x1: g(17), size, len, m: Morph { lists: 0x10057450, fine: true, ..Default::default() }, tab: id as i32, sway: rand(1024), st: if first { 3 } else { 0 }, t: if first { 60 } else { 0 }, grow: 0.0, dx: 0.0, aim: f64::NAN, flag: 0, roar: 30 + rand(30), wait: 0, pts: vec![], linked: id & 1 != 0, facing: false, end: false, born: 0, seen: None, head: None };
        let e = self.o.add(Ent { size: if first { full } else { 144.0 / 256.0 }, ax: 768.0, ay: 0.0, az: 512.0, vx: (5.0 + r(5)) * (r(2) * 2.0 - 1.0), vy: -4.0, vz: -5.0, hops: 0.0, ..Default::default() }); let mut m = Morph { lists: 0x100565f8, ..Default::default() };
        morph_set(&t, &mut n.m, id as i32); morph(&t, &mut n.m, false); morph_set(&t, &mut m, 0); morph(&t, &mut m, false); n.head = Some(Head { e, m, limp: false, cut: false }); self.neck_shape(&mut n); self.ar_.hy.necks[id] = Some(n); if !first { self.one(0x183, CALL); }
    }
    fn in_reach(&self, n: &Neck) -> bool { let x = self.p.px(); x >= n.x0 && x <= n.x1 }
    fn neck_shape(&mut self, n: &mut Neck) { // 1001c720: ten rings, each turned against the one before by a blend of two rows of the angle table
        let t = self.t.clone(); let tab = t.u32(0x10057498 + n.tab as u32 * 4); let row = |r: i32, k: usize| t.s16(tab.wrapping_add(((r * 11 + k as i32) * 2) as u32)); let heads = self.ar_.hy.heads; let mut br = self.ar_.hy.breath; let (mut y, mut z, mut th, mut a, mut b) = (n.y, n.z, n.turn, -512, -512); let off = n.off; let sum = |br: [f64; 3]| Some(std::array::from_fn(|k| off[k] + br[k])); n.pts.clear(); n.pts.push(Pose { x: n.x, y, z, ax: n.turn as f64, size: n.size[0], off: sum(br), ..Default::default() }); n.facing = false;
        for k in 1..11 {
            let mut x = n.x; let kf = k as f64; let mut len = n.len[k]; let wave = self.sin(n.sway + k as i32 * 0x66) * kf; let (lo, hi) = (t.s32(0x10057ab8 + k as u32 * 4), t.s32(0x10057ae8 + k as u32 * 4)); br = br.map(|v| (i(v) >> 1) as f64);
            if n.st < 2 { len = if n.t < lo { 0.0 } else if n.t > hi { len } else { (len * (n.t - lo) as f64 / (hi - lo) as f64).trunc() }; if n.st == 0 && k == 1 && n.t < 24 { len += ((24 - n.t) * match n.id { 1 => 110, 3 => 40, 5 => 114, _ => 0 } / 24) as f64; } }
            if n.st == 2 { len = 0.0; } else if n.st == 1 { x += wave * 32.0; } else if n.st == 4 { len += n.grow; x += n.dx * kf / 10.0 + wave * 3.0 * if n.t < 17 { (16 - n.t) as f64 / 16.0 } else if n.t >= 56 { (n.t - 56) as f64 / 8.0 } else { 0.0 }; } else { x += wave * 3.0; }
            y += self.sin(th) * len; z -= self.sin(th + 256) * len; a += row(n.m.a, k); b += row(n.m.b, k); th = n.turn - i(((b - a) as f64 * n.m.k).floor()) - a; n.pts.push(Pose { x, y, z, ax: (th + 512) as f64, size: n.size[k - 1], off: sum(br), ..Default::default() });
        }
        let Some(h) = &mut n.head else { return }; if n.st == 1 || n.st == 2 || h.cut { return; } let e = h.e; let p10 = n.pts[10].clone(); { let q = &mut self.o[e]; q.x = p10.x; q.y = p10.y; q.z = p10.z; q.off = p10.off; }
        if heads < 1 { let q = &mut self.o[e]; q.ax -= clamp(gap(q.ax, 384.0), 8.0); if !h.limp { h.limp = true; morph_set(&t, &mut h.m, 3); self.one(0x19e, CALL); } if rand(0x78) == 0 { self.sfx(0x184, NOWHERE); } } else { self.o[e].ax = n.tilt + p10.ax; }
        if self.in_reach(n) { n.facing = true; let a = self.towards(self.p.z - self.o[e].z, self.p.x / F - self.near(self.o[e].x)) + 512.0; let q = &mut self.o[e]; q.ay -= clamp(gap(q.ay, a), if n.st == 4 && n.t > 37 { 0.0 } else { 12.0 }); } else { let s = (self.sin(n.sway * 2 + 256) * 64.0).floor(); let q = &mut self.o[e]; q.ay -= clamp(gap(q.ay, s), 4.0); }
        let q = &self.o[e]; let p = &mut n.pts[10]; p.ax = q.ax - 96.0; p.ay = q.ay; p.az = q.az + 512.0;
    }
    fn towards(&self, dz: f64, dx: f64) -> f64 { let (dz, dx) = (dz.floor(), dx.floor()); let (a, b) = (dz.abs(), dx.abs()); let at = |v: f64, w: f64| self.t.s16(0x10055c28u32.wrapping_add((i((v * 512.0 / w).floor()) * 2) as u32)) as f64; let mut v = if a == b { if a != 0.0 { 128.0 } else { 0.0 } } else if b < a { at(b, a) } else { 256.0 - at(a, b) }; if dz < 0.0 { v = 512.0 - v; } if dx < 0.0 { 1024.0 - v } else { v } } // 1001ce80: whole angles from a table
    fn hydra_tick(&mut self) {
        let t = self.t.clone(); let (px, pz) = (self.p.px(), self.p.z); let h = &mut self.ar_.hy; h.bare = h.out > 1; /* 1001bab0: she is gone the tick after the second stone */ let mut live: Vec<(f64, usize)> = h.necks.iter().flatten().map(|n| ((n.x - px).abs(), n.id)).collect(); live.sort_by(|a, b| a.0.total_cmp(&b.0));
        if h.heads > 0 { morph(&t, &mut h.shape, false); } let b = self.shape_shift(&self.ar_.hy.shape, 0x10056398); self.ar_.hy.breath = b; let torn = self.ar_.hy.split.t();
        for (_, id) in live { let Some(mut n) = self.ar_.hy.necks[id].take() else { continue }; let fast = n.facing && n.m.anim < 8; n.end = morph(&t, &mut n.m, fast); if n.end { n.tab = n.m.anim; } if n.st < 5 { self.neck_shape(&mut n); } if self.neck_state(&mut n) { continue; } if self.ar_.hy.out != 0 { if n.head.is_none() { continue; } self.behead(&mut n); n.st = 5; } self.ar_.hy.necks[id] = Some(n); }
        self.tail_tick(); let h = &mut self.ar_.hy; if torn && h.split < 1.0 { h.split += 1.0 / 16.0; }
        if h.heads > 0 { h.rock -= 1; if h.rock < 1 { h.rock = 30 + rand(75); let d = if self.running() { (234.0 + r(64)) * side(self.p.left) } else { r(96) - 48.0 }; self.boulder((px + d).min(3424.0).max(1056.0), 192.0, pz, true); } } let mut jolt = 0.0;
        if self.ar_.hy.storm > 0 { self.ar_.hy.storm -= 1; jolt = if self.ar_.hy.storm != 0 { 3.0 } else { 0.0 }; if self.ar_.clock & 3 == 0 { let x = self.near(r(4096)); let z = 256.0 - r(128); self.boulder(x, 192.0, z, false); let x = self.near(r(4096)); let z = 256.0 - r(128); self.dust(x, 192.0, z); } } if self.ar_.quake > 0 { self.ar_.quake -= 1; jolt = 9.0; } if jolt != 0.0 { self.jolt(jolt); } if self.ar_.hy.heads < 1 { self.hydra_end(); }
        for id in 0..8 { let Some(mut n) = self.ar_.hy.necks[id].take() else { continue }; if n.head.is_some() { self.head_tick(&mut n); } self.ar_.hy.necks[id] = Some(n); } let q = self.r.project(px, self.p.py(), pz); self.ar_.stood = Some(q); self.weather(); // from here on the handlers, 10025d00
        let h = &mut self.ar_.hy; if let Some(b) = &mut self.boss { b.health = (255 - 32 * (8 - h.heads)).max(0) as f64; } if let Some(q) = &mut h.pool { if q.frame < 0x2d { q.t += 1; if q.t % 3 == 0 { q.frame += 1; } } }
        for k in 0..self.ar_.hy.stones.len() { let s = &mut self.ar_.hy.stones[k]; if s.down { continue; } s.p.y += s.vy; s.vy += 2.0; if s.p.y >= s.stop { s.p.y = s.stop; s.down = true; self.ar_.quake = 1; self.sfx(0x188, NOWHERE); self.ar_.hy.out += 1; if self.ar_.hy.out == 1 { self.sfx(0x19f, NOWHERE); self.sfx(0x193, NOWHERE); self.sfx(-0x180, NOWHERE); self.ar_.hy.pool = Some(Pool { p: Pose { x: 3840.0, y: 984.0, z: 623.0, ax: 768.0, size: 1023.0 / 256.0, ..Default::default() }, frame: 0x1d, t: 0 }); } } } // 1001ea90
    }
    /// Shift of a part for the body's present shape
    fn shape_shift(&self, s: &Morph, a: u32) -> [f64; 3] { std::array::from_fn(|j| { let v = |f: i32| self.t.s32(a.wrapping_add(((f - 34) * 12 + j as i32 * 4) as u32)) as f64; v(s.a) + ((v(s.b) - v(s.a)) * js::round(s.k * 256.0) / 255.0).trunc() }) }
    fn tail_tick(&mut self) { let q = &mut self.ar_.hy.tail; q.at = (q.at + 0x2d00 - 0x51) % 0x2d00; q.pose = q.lash; if q.lash { q.t -= 0x96; q.wave = q.t; if q.t < -0x1680 { q.t = rand(100); q.lash = false; } } else { q.t -= 1; if q.t < 0 { q.t = 0; q.lash = true; q.amp = 8.0 + r(16); } } } // 1001bce0, 1001bf40
    /// true: new necks have taken its place
    fn neck_state(&mut self, n: &mut Neck) -> bool {
        let t = self.t.clone(); let clock = self.ar_.clock;
        if n.st == 0 { n.t += 1; n.sway += 20; if let Some(e) = &n.head { self.o[e.e].size = (144.0 + 68.0 * n.t as f64 / 64.0).trunc() / 256.0; } if n.t > 63 { if let Some(e) = &n.head { self.o[e.e].size = 212.0 / 256.0; } n.st = 3; } else { self.buds_grow(); } }
        else if n.st == 1 { // the stump thrashes and draws back, then the next necks grow
            let q = &n.pts[10]; let o = Ent { bank: 79, frame: 15, last: 20.0, every: 3.0, size: 2.0, vx: r(30) - 15.0, vy: -4.0 - r(8), g: 2.0, ..Default::default() }; self.speck(q.x, q.y, q.z, o); // 1001c720: in every tick, some ring is always drawing back
            if n.t < 1 { self.buds_grow(); let h = &mut self.ar_.hy; if h.quiet > 0 { h.quiet -= 1; } else { n.st = 2; } return false; } n.sway += 80;
            n.t -= 1; let h = &mut self.ar_.hy; if n.t == 1 { if n.head.is_some() { n.t = 2; } else if !h.split.t() { h.split = 1.0 / 16.0; h.quiet = 5; if h.grown == 1 { h.buds = (0..3).map(|k| { let g = |j: u32| t.s32(0x10057b18 + k * 40 + j * 4) as f64; Bud { p: Pose { x: g(1) / F, y: g(2) / F, z: g(3) / F, ax: g(4), ay: g(5), az: g(6), size: 0.25, ..Default::default() }, id: g(7) as u32, born: clock, hold: None } }).collect(); } } }
        } else if n.st == 2 { self.buds_grow(); if self.ar_.hy.heads > 0 { self.regrow(Some(n.id)); return true; } // 1001da00: after the last blow the stump stays
        } else if n.st == 3 { // 1001d170
            let heads = self.ar_.hy.heads; n.sway += 6; if n.end && { n.wait -= 1; n.wait < 0 } && self.stat.health > 0 && self.in_reach(n) && n.flag == 0 && heads > 0 {
                let aim = (self.p.x / F + r(32) - 16.0 + n.off[0] / 512.0).min(3312.0).max(1152.0); if !self.ar_.hy.necks.iter().flatten().any(|o| o.st == 4 && (o.aim - aim).abs() <= 124.0) { n.aim = aim; n.st = 4; n.t = 0; morph_set(&t, &mut n.m, 8 + n.id as i32); n.tab = 8 + n.id as i32; n.flag = 1; }
            } n.roar -= 1; if n.roar < 0 && n.wait >= 0 && self.in_reach(n) && n.flag == 0 && heads > 0 { n.flag = 2; }
        } else if n.st == 4 { // 1001d360
            let k = n.t; n.t += 1; n.sway += 6; if let Some(h) = &mut n.head { let e = h.e; if k == 0x1c { morph_set(&t, &mut h.m, 2); n.flag = 0; let s = rand(4); self.sfx(0x598c + s, e); } if k == 0x28 { let s = rand(4); self.sfx(0x5196 + s, e); } if k == 0x2d && rand(2) == 0 { let s = rand(2); self.sfx(0x51a0 + s, e); } }
            let f = if k > 27 && k < 39 { Some((k - 28) as f64 / 10.0) } else if k > 52 && k < 64 { Some((63 - k) as f64 / 10.0) } else { None }; if let Some(f) = f { n.dx = (n.aim - n.x) * f.min(1.0); n.grow = (n.reach * f).trunc(); } if n.end { n.st = 3; morph_set(&t, &mut n.m, n.id as i32); n.grow = 0.0; n.wait = 0; }
        } false
    }
    fn buds_grow(&mut self) { // 1001d910: the three blood fountains of the first cut; every cut or growing neck moves them on, so three necks do it three times a tick
        let t = self.t.clone(); let h = &mut self.ar_.hy; let br = h.breath; h.buds.retain_mut(|b| { b.p.off = Some(std::array::from_fn(|k| t.s32(NECKS + b.id * 84 + (6 + k as u32) * 4) as f64 + br[k])); let Some(v) = &mut b.hold else { b.p.size += 90.0 / 256.0; if b.p.size >= 2.25 { b.hold = Some(15); } return true }; *v -= 1; if *v < 0 { b.p.size -= 1.0 / 32.0; return b.p.size >= 1.0; } true });
    }
    fn head_tick(&mut self, n: &mut Neck) { // HYDRA_actor45_draw, cut test 1001b370
        let t = self.t.clone(); let Some(h) = &mut n.head else { return }; let e = h.e; if h.cut {
            morph(&t, &mut h.m, false); let q = &mut self.o[e]; q.x += q.vx; q.y += q.vy; q.z += q.vz; if q.vy < 32.0 { q.vy += 1.0; } let v = (i(q.vy) >> 1) as f64; q.ax += 16.0; q.ay -= v; q.az += v; let mut lost = q.z < 8.0;
            if q.y >= 984.0 { let h = &mut self.ar_.hy; if h.storm == 0 { h.storm = (8 - h.heads) * 30; } self.one(0x188, 0x188); let q = &mut self.o[e]; q.vx = (q.vx / 2.0).trunc(); q.vy = (-q.vy * 2.0 / 3.0).trunc(); q.y = 984.0 + q.vy; let s = self.r.project(q.x, q.y, q.z); let k = q.hops; q.hops += 1.0; if k > 1.0 || s[0] < -32.0 || s[0] > 352.0 || s[1] < -32.0 || s[1] > 272.0 { lost = true; } } // or as soon as it lands off the screen (1002ae50)
            if lost { n.head = None; } return;
        }
        let roar = n.flag == 2; if morph(&t, &mut h.m, false) { if n.flag == 1 { h.m.k = 0.0; h.m.left = 10; } else if roar { n.flag = 3; morph_set(&t, &mut h.m, 1); self.sfx(0x5984, e); } else if n.flag == 3 { n.flag = 0; n.roar = 30 + rand(30); } }
        let now = if n.st == 4 && n.t > 0x24 && n.t < 0x39 { self.jaws(h) } else { None }; let q = std::mem::replace(&mut n.seen, now); if n.st != 4 || n.t < 0x26 || n.t > 0x38 { return; } let (Some(q), Some(at)) = (q, self.ar_.stood) else { return }; let me = self.on_screen(0, at); let blow = if self.p.atk & 0x18 != 0 { self.on_screen(1, at) } else { None }; /* the points and the place of the last picture */ if q.len() < 3 { return; }
        let least = |k: usize| q.iter().fold(f64::INFINITY, |m, v| m.min(v[k])); let most = |k: usize| q.iter().fold(f64::NEG_INFINITY, |m, v| m.max(v[k])); let among = |v: f64, a: f64, b: f64| v >= a && v <= b;
        let meet = |a: Option<[f64; 4]>, x0: f64, y0: f64, x1: f64, y1: f64| a.is_some_and(|a| (among(a[0], x0, x1) || among(a[2], x0, x1)) && (among(a[1], y0, y1) || among(a[3], y0, y1)) || (among(x0, a[0], a[2]) || among(x1, a[0], a[2])) && (among(y0, a[1], a[3]) || among(y1, a[1], a[3]))); // two boxes that cross without a corner in each other do not count
        let x = self.o[e].x; if meet(me, least(0), least(1), most(0), most(1)) { self.hurt(0x22, x, 0); } // the original tests this first
        if meet(blow, q[0][0] - 12.0, q[0][1] - 12.0, q[0][0] + 12.0, q[0][1] + 12.0) { let p = &mut self.p; let b = if p.atk & 8 != 0 { 8 } else { 16 }; p.atk &= !b; p.spent |= b; self.cut(n); } // 10019b40: one swing cuts one head
    }
    fn jaws(&mut self, h: &Head) -> Option<Vec<P3>> { let (a, b) = (self.map.c.model(h.m.a), self.map.c.model(h.m.b)); let pose = Self::pose(&self.o[h.e]); let mut out = vec![]; for (n, q) in a?.parts.iter().enumerate() { if q.ex.is_empty() { continue; } let p = self.r.points(q, &pose, b.as_ref().and_then(|b| b.parts.get(n)).map(|b| (b, or(h.m.k, 0.0)))); for j in &q.ex { out.push(p.get(*j).copied().flatten()?); } } Some(out) }
    fn on_screen(&self, n: usize, q: P3) -> Option<[f64; 4]> { let b = self.body(n)?; let (x, y) = (q[0] - self.p.px(), q[1] - self.p.py()); Some([b[0] + x, b[1] + y, b[3] + x, b[4] + y]) } // Hercules' lane is drawn at full size
    fn cut(&mut self, n: &mut Neck) { // 1001d6c0
        if n.st != 3 && n.st != 4 { return; } let Some(e) = n.head.as_ref().map(|h| h.e) else { return }; let v = match n.id { 0 => 1, 2 => 2, 4 => 4, 6 => 8, _ => 0 }; let item = if v != 0 && self.ar_.hy.got & v == 0 { self.ar_.hy.got |= v; 9 } else { self.next_drop() }; let (x, y, _) = self.at(e); let (x, z) = (self.near(x), self.p.z); self.drop1(x, y, z, item, if n.id < 2 { Some(false) } else if n.id > 4 { Some(true) } else { None });
        let s = rand(3); self.sfx(0x5985 + s, e); if self.stat.health <= 0 { return; } self.behead(n); n.st = 1; n.t = 63; n.born = self.ar_.clock; let h = &mut self.ar_.hy; h.heads -= 1; h.rain.wait = 60; if h.heads == 0 { self.saved = true; }
    }
    fn behead(&mut self, n: &mut Neck) { let Some(h) = &mut n.head else { return }; if h.cut { return; } let e = h.e; h.cut = true; let t = self.t.clone(); morph_set(&t, &mut h.m, 4); if self.ar_.once.contains(&CUT) { return; } self.ar_.once.push(CUT); let s = rand(2); self.sfx(0x5994 + s, e); self.sfx(0x5993, e); self.sfx(0x1a2, NOWHERE); }
    fn hydra_end(&mut self) { // case list of 1001ae00: five rocks close the cave
        const R: [[i32; 5]; 5] = [[0xf00, 0x26f, 1023, 0x4b, 0x3ae], [0x8a, 0x134, 0x27b, 0x4b, 0x3ae], [0x8a0, 0xda, 0x180, 0x48, 0x3bb], [0xc18, 0xda, 0x1dd, 0x4c, 0x3c1], [0x4ca, 0xda, 0x1dd, 0x4d, 0x3bf]];
        let h = &mut self.ar_.hy; if h.end == 0 { h.end = 1; h.wait = 60; h.storm = 900; return; }
        h.wait -= 1; if h.wait > 0 { return; } if h.end < 6 { let [x, z, size, frame, stop] = R[h.end - 1]; h.stones.push(Stone { p: Pose { x: x as f64, y: 80.0, z: z as f64, size: size as f64 / 128.0, ay: 960.0, ..Default::default() }, frame, stop: stop as f64, vy: 0.0, down: false }); h.wait = if h.end == 5 { 60 } else { 30 }; if h.end == 1 { self.speech = 1042; } } else if h.end == 6 { self.reached = "yes"; if let Some(b) = &mut self.boss { b.over = 60.0; } } h.end += 1;
    }
    fn solid(&mut self, n: i32, e: &Pose) { if let Some(m) = self.map.c.model(n) { self.r.solid(&m, e, None, None, None); } }
    fn hydra_draw(&mut self, h: &Hydra) {
        self.r.torn = h.split.t(); // 1001d780: the faces inside the wound show once the body tears
        let map = self.map.clone(); let m = |n: i32| map.c.model(n); let back = self.pal.nearest([0x3f, 0x53, 0x6f]); self.r.ras.fill(back);
        for at in [0xb80, 0x580] { let q = self.r.project(at as f64, 768.0, 0.0); let d = self.lap(i(self.cam.x)) - at; let x = js::round(q[0]) as i32; self.r.sky(100 - d / 8 - (x - 56), 0, x - 56, x + 24, 204); } // 1001efe0: the sky behind the two openings
        if let Some(m) = m(3) { self.r.solid_at(&m, &FLOOR, None, None, None, 768.0); } self.shades(); self.storm_draw(h); if let Some(q) = &h.pool { let f = self.frame_of(79, q.frame); self.r.card(f, &q.p, None); } // 1001e090: her blood spreads on the floor
        for s in &h.stones { self.solid(s.frame, &s.p); }
        if !h.bare {
            let mut out = vec![]; let (s, b) = (&h.shape, &h.body); let to = m(s.b); if let Some(a) = m(s.a) { self.r.solid(&a, b, to.as_deref().map(|o| (o, or(s.k, 0.0))), None, Some(&mut out)); } let body = out.clone();
            let v = self.shape_shift(s, 0x10056338); let links = self.pairs_at(0x10056220); let to = m(46); if let Some(a) = m(47) { self.r.solid(&a, &Pose { x: b.x, y: b.y - 70.0, z: b.z - 60.0, size: 2.0, ax: 1009.0, off: Some([v[0] - 31.0, v[1] + 8.0, v[2] - 5.0]), ..Default::default() }, to.as_deref().map(|o| (o, h.split)), Some(&links), Some(&mut out)); }
            let (edge, links) = (self.pairs_at(0x100561f0), self.pairs_at(0x10056208)); let rings = self.tail_rings(h); self.tube(5, &rings, &edge, &body, Some(&links)); for n in h.necks.iter().flatten() { self.neck_draw(n, &out); }
            for q in &h.buds { let f = self.frame_of(79, 21 + (self.ar_.clock - q.born + 1) / 3 % 8); self.r.card(f, &q.p, None); }
        }
    }
    fn tail_rings(&self, h: &Hydra) -> Vec<Pose> { // 1001bce0 sways, 1001bf40 lashes: a wave runs down the tail and lifts it
        let (q, b) = (&h.tail, &h.body); let wave = |v: i32| self.sin(i((((v / 16) as f64) * F / 45.0).trunc()) + 256 >> 9); /* 1002bec0: whole degrees to the nearest step */ let mut off = self.shape_shift(&h.shape, 0x100562d8); let (y0, z0) = (b.y + 107.0, b.z + 191.0); let mut l = vec![Pose { x: b.x, y: y0, z: z0, ax: 456.0, off: Some(off), ..Default::default() }];
        for k in 1..11 { off = [if k > 1 { (i(off[0]) >> 1) as f64 } else { off[2] }, 0.0, 0.0]; let at = (k - 1) * 0x140; let kf = k as f64; let up = if q.pose { (wave(at + q.wave) * q.amp).min(0.0) * self.t.u16(0x100562b8 + k as u32 * 2) as f64 / 4.0 } else { 0.0 }; l.push(Pose { x: b.x + wave(q.at + at) * 16.0 * kf, y: (y0 + 4.0 + kf * 4.0 + up).min(992.0), z: z0 + 16.0 + 16.0 * kf, ax: if q.pose { 512.0 } else { 482.0 }, off: Some(off), size: [272.0, 240.0, 208.0, 176.0, 144.0, 112.0, 80.0, 48.0, 16.0, 2.0][k as usize - 1] / 256.0, ..Default::default() }); } l
    }
    fn pairs_at(&self, a: u32) -> Vec<[usize; 2]> { (0..self.t.byte(a) as u32).map(|k| [self.t.byte(a + 1 + k * 2) as usize, self.t.byte(a + 2 + k * 2) as usize]).collect() }
    /// Rings of one tube model from the body outwards. edge = [own vertex, the one that takes the place of the ring before] pairs (10031990); links = first ring taken from the body's exported points
    fn tube(&mut self, n: i32, rings: &[Pose], edge: &[[usize; 2]], out: &[Option<P3>], links: Option<&[[usize; 2]]>) {
        let Some(m) = self.map.c.model(n) else { return }; let part = &m.parts[0]; let mut p; if let Some(l) = links { p = vec![]; for [a, b] in l { put(&mut p, *a, out.get(*b).copied().flatten()); } } else { p = self.r.points(part, &rings[0], None); self.skin(part, &p, false); }
        for g in &rings[1..] { let mut q = self.r.points(part, g, None); for [a, b] in edge { put(&mut q, *b, p.get(*a).copied().flatten()); } self.skin(part, &q, false); p = q; }
    }
    fn skin(&mut self, part: &Part, p: &[Option<P3>], bright: bool) { let light = if bright { 153 } else { self.r.tint() }; self.r.faces(part, p, false, 0.0, bright, light, false); }
    fn neck_draw(&mut self, n: &Neck, out: &[Option<P3>]) {
        if let Some(h) = &n.head { let to = self.map.c.model(h.m.b); if let Some(m) = self.map.c.model(h.m.a) { let e = Self::pose(&self.o[h.e]); self.r.solid(&m, &e, to.as_deref().map(|o| (o, or(h.m.k, 0.0))), None, None); } } if n.st == 5 { return; }
        if n.st == 1 { let (x, y, z) = if n.born == self.ar_.clock { (n.x, n.y, n.z + 32.0) } else { let q = &n.pts[10]; (q.x, q.y, q.z) }; let f = self.frame_of(79, 21 + (self.ar_.clock - n.born + 1) / 3 % 8); self.r.card(f, &Pose { x, y, z: z - 32.0, ..Default::default() }, None); } // 1001df50: faces the camera; made at the root of the neck, its first of three ticks is the one of the cut
        let edge = self.pairs_at(0x10056240); let links = if n.linked { Some(self.pairs_at(match n.id { 1 => 0x100562a0, 3 => 0x10056270, 5 => 0x10056288, _ => 0x10056258 })) } else { None }; self.tube(if n.id == 1 || n.id == 5 { 0x4e } else { 4 }, &n.pts, &edge, out, links.as_deref());
    }

    // ---- Medusa: setup 10021050, tick 10021210 and MEDUSA_actor46_draw ----
    fn medusa_start(&mut self) {
        self.ar_.ground = 728.0; self.r.even = 77; // header byte 0x2c of the map: the light on blended things
        let old = &self.ar_.md; let mut m = Medusa { hits: 8, idle: 3, timer: 30, next: 500, said: old.said, snake: old.snake, /* 1006fe58 and 1006fe54 start at 0 and outlast a life */ ..Default::default() };
        for k in 0..8 { let x = 160.0 + 512.0 * k as f64; let a = self.o.add(Ent { frame: 16, x, y: 704.0, z: 178.0, size: 2.0, ..Default::default() }); let g = self.o.add(Ent { x, y: 544.0, z: 226.0, ay: 512.0, vy: 0.0, ..Default::default() }); m.posts.push(Post { x, st: 0, parts: vec![a], glass: Some(g) }); }
        let e = self.o.add(Ent { x: 952.0, y: 752.0, z: 640.0, size: 2.0, list: 0x10059398, bank: 77, st: 0.0, frame: 61, on: false, ..Default::default() }); m.her = Some(e); self.ar_.md = m; self.set_anim(e, 0); self.sfx(0x1c6, NOWHERE);
        for k in 0..16 { let odd = r(2); self.make_fx(Ent { x: 32.0 + 256.0 * k as f64, y: 672.0, z: 8.0, bank: 77, frame: 93 + k % 8, ai: Some(Ai::Torch), temp: true, mix: 1.0, lit: 93.0, odd, ..Default::default() }); }
    }
    pub fn torch(&mut self, e: Id) { let (c, px) = ((self.ar_.clock & 1) as f64, self.p.px()); let e = &mut self.o[e]; if c == e.odd { e.lit += 1.0; if e.lit > 100.0 { e.lit = 93.0; } } e.frame = if (e.x - px).abs() < 1024.0 { 0 } else { e.lit as i32 }; } // 10021780: only those across the arena are seen, the near ones hang behind the camera
    pub fn cue(&mut self, e: Id, v: i32) { // callbacks 1 to 6 of her scripts (table at 10058b00 onwards)
        if self.ar_.md.her != Some(e) { return; }
        match v {
            1 => { let m = &mut self.ar_.md; if m.idle != 0 { m.idle -= 1; } else if !m.asked && self.stat.health > 0 && rand(4) < 3 { m.asked = true; self.set_anim(e, 3); if rand(4) == 0 { self.sfx(0x1c2, NOWHERE); } } }
            2 => { let l = [0x10058ce0u32, 0x10058d10, 0x10058d38].get(self.difficulty as usize).copied().unwrap_or(0); let m = &mut self.ar_.md; let mut k = self.t.s32(l + m.order * 4); m.order += 1; if k < 0 { m.order = 1; k = self.t.s32(l); } self.set_anim(e, if k == 0 { 2 } else if k == 1 { 6 } else { 5 }); }
            3 => { self.o[e].st = 2.0; let m = &mut self.ar_.md; m.timer = 180; m.ring = Some(Halo { p: Pose { x: 1024.0, y: 736.0, z: 656.0, ax: 128.0, size: 3.0, ..Default::default() }, i: 0, left: 0, frame: 0 }); self.sfx(0x1d3, NOWHERE); self.sfx(0x1cd, NOWHERE); }
            4 => { self.o[e].st = 1.0; self.sfx(0x1c7, NOWHERE); self.sfx(0x1c8, NOWHERE); let (x, y) = (self.p.x / F, self.o[e].y - 8.0); let o = &self.o; let m = &mut self.ar_.md; m.beams = [(-16.0, 33.0), (16.0, 140.0)].map(|(d, eye)| Beam { x: x + d, y, z: 640.0, st: 0, eye, post: None, back: None }).to_vec(); if m.hits == 1 && m.beams.iter().any(|b| m.posts.iter().any(|q| q.st == 6 && q.glass.is_some_and(|g| (o[g].x - b.x).abs() <= 32.0))) { self.saved = true; } self.beam_tick(); }
            5 => self.medusa_next(),
            6 => { let (x, y, z) = self.at(e); let two = [-1.0, 1.0].map(|d| self.make_fx(Ent { x: x + d * 1023.0, y: y - 96.0, z: z - 100.0, y0: y - 96.0, bank: 77, frame: 0x82, ai: Some(Ai::Snakes), temp: true, mix: 1.0, st: 0.0, way: -d, v: 0.0, life: 2048.0, flip: d > 0.0, ..Default::default() })); self.sfx(0x1e6, NOWHERE); for q in two { self.sounds.push(Sfx { id: 0x59e5, at: q.into(), from: e.into() }); } /* 100075e3: heard at her place first */ self.medusa_rest(); }
            _ => {}
        }
    }
    fn medusa_rest(&mut self) { let m = &mut self.ar_.md; m.asked = false; m.timer = 30; if let Some(e) = m.her { self.o[e].st = 0.0; } } // 100218f0
    fn medusa_next(&mut self) { self.medusa_rest(); let m = &mut self.ar_.md; let Some(e) = m.her else { return }; if m.hits < 1 { if m.dying == 0 { m.dying = 1; self.set_anim(e, 7); self.sfx(0x1c1, NOWHERE); } return; } if !m.hit { self.set_anim(e, 0); return; } m.hits -= 1; m.hit = false; }
    fn medusa_tick(&mut self) {
        let Some(e) = self.ar_.md.her else { return }; let t = self.t.clone(); let (px, py, pz, left) = (self.p.px(), self.p.py(), self.p.z, self.p.left); self.ar_.md.timer -= 1; for k in 0..self.ar_.md.posts.len() { let q = &self.ar_.md.posts[k]; if let Some(g) = q.glass { let x = self.near(self.o[g].x); self.o[g].x = x; } for a in q.parts.clone() { let x = self.near(self.o[a].x); self.o[a].x = x; } let x = self.near(self.ar_.md.posts[k].x); self.ar_.md.posts[k].x = x; }
        if !self.ar_.md.gone { self.pair_step(e); self.o[e].x = px; } if self.o[e].st == 1.0 { self.beam_tick(); } else if self.o[e].st == 2.0 {
            if self.ar_.clock & 3 == 0 { if rand(8) == 0 { let x = self.near(r(4096)); let z = 424.0 - r(348); self.boulder(x, 392.0, z, true); } else { let x = px + if self.running() { (120.0 + r(32)) * side(left) } else { r(64) - 32.0 }; self.boulder(x, py - 280.0, pz, true); } } let x = self.near(r(4096)); let z = 424.0 - r(348); self.dust(x, 392.0, z); self.jolt(4.0); if self.ar_.md.timer < 0 { self.ar_.bump = 0.0; self.medusa_rest(); } }
        if self.ar_.quake > 0 { self.ar_.quake -= 1; self.jolt(10.0); } let m = &mut self.ar_.md; if let Some(w) = &mut m.ring { w.left -= 1; if w.left < 1 { w.left = t.s16(0x10058d50 + w.i * 4); w.frame = 0x76 + t.s16(0x10058d54 + w.i * 4); w.i += 2; if w.left < 0 { m.ring = None; } } } // 100219e0
        for k in 0..self.ar_.md.posts.len() { self.post_tick(k); } let m = &mut self.ar_.md; if let Some(b) = &mut self.boss { b.health = (255 - 32 * (8 - m.hits)).max(0) as f64; }
        if m.hits > 0 { m.next -= 1; if m.next < 1 { m.next = 60 + rand(120); if m.skel < 3 { let d = if self.running() { (496.0 + r(64)) * side(left) } else if rand(2) != 0 { 48.0 + r(96) } else { r(96) - 144.0 }; self.skeleton_new(px + d); } } }
        let (dying, c) = (self.ar_.md.dying, self.ar_.clock); if dying == 2 && c & 3 == 0 || dying == 3 && c & 1 == 0 { self.crumble(e, 1.0); }
        let m = &mut self.ar_.md; if m.dying != 0 && m.timer < 1 { m.timer = 20; m.dying += 1; let n = m.dying; if n == 3 { self.speech = -1039; }
            if n == 4 { m.timer = 90; m.gone = true; m.ring = None; let (ex, ey, ez) = self.at(e); for (x, y, wait) in [(0.0, -72.0, 0.0), (-2048.0, -128.0, 5.0), (2048.0, -56.0, 8.0), (-1024.0, -64.0, 10.0)] { let x = self.near(ex + x); self.make_fx(Ent { x, y: ey + y, z: ez - 8.0, bank: 77, size: 3.0, mix: 1.0, left: wait, ai: Some(Ai::Blast), temp: true, ..Default::default() }); } for _ in 0..100 { self.crumble(e, 2.0); } self.sfx(-0x1c6, NOWHERE); self.sfx(0x1ea, NOWHERE); }
            if n == 5 { self.reached = "yes"; if let Some(b) = &mut self.boss { b.over = 60.0; } } }
    }
    pub fn blast(&mut self, e: Id) { let e = &mut self.o[e]; e.left -= 1.0; if e.left > 0.0 { return; } e.left = 2.0; e.frame = if e.frame != 0 { e.frame + 1 } else { 0x86 }; if e.frame > 0x93 { e.gone = true; } } // 10021940
    fn crumble(&mut self, e: Id, n: f64) { let (x, y, z) = self.at(e); let x = x + r(1600) - 800.0; let o = Ent { bank: 77, frame: 1 + rand(8), size: 1.0, shrink: 1.0 / 64.0, vx: (r(10) - 5.0) * n, vy: -(r(8) + 3.0) * n, vz: -(r(8) + 1.0) * n, g: 1.0, hops: if n > 1.0 { 3.0 } else { 0.0 }, loud: n > 1.0, flip: rand(2) != 0, ..Default::default() }; self.speck(x, y - 128.0, z - 24.0, o); }
    fn smoke(&mut self, x: f64, y: f64, z: f64) { let o = Ent { bank: 77, frame: 9, last: 24.0, every: 0.0, size: 2.0, mix: 3.0, vy: -(1.0 + r(5)) / 2.0, ..Default::default() }; self.speck(x, y, z, o); }
    fn beam_tick(&mut self) { // 10022280, 10022440
        let Some(e) = self.ar_.md.her else { return }; let (px, py, pz) = (self.p.px(), self.p.py(), self.p.z); let even = self.ar_.clock & 1 == 0; let mut l = std::mem::take(&mut self.ar_.md.beams); if l.len() < 2 { return; }
        for k in 0..2 {
            let first = l[0].post.is_some(); let b = &mut l[k]; if b.st < 0 { continue; } // each of the two ends by itself: both groan when both come back
            if b.st == 0 {
                b.z -= 32.0; for n in 0..self.ar_.md.posts.len() { let q = &self.ar_.md.posts[n]; if let (6, Some(g)) = (q.st, q.glass) { if b.z < pz + 164.0 && (self.o[g].x - b.x).abs() <= 32.0 { b.st = 2; b.post = Some(n); self.ar_.md.timer = 30; self.sfx(0x51ce, g); if !self.ar_.md.told { self.ar_.md.told = true; self.speech = 1038; } break; } } if q.st == 0 && b.z < pz + 132.0 && (q.x - b.x).abs() <= 44.0 { b.st = 1; b.post = Some(n); let a = q.parts[0]; self.sfx(0x51c9, a); break; } }
                if b.st == 0 { if b.z < pz + 8.0 { for s in &self.ents { let s = &mut self.o[*s]; if s.ai == Some(Ai::Bones) && !s.gone && (s.x - b.x).abs() <= 15.0 { s.hp = 0.0; } } } if py >= 720.0 && b.z < pz + 8.0 && (px - b.x).abs() <= 16.0 { self.sfx(-0x1c7, NOWHERE); self.hurt(3, b.x, 0); if rand(4) == 0 { self.sfx(0x1c5, NOWHERE); } b.st = -1; } else if b.z < pz - 32.0 { self.sfx(-0x1c7, NOWHERE); b.st = -1; } }
            } else if b.st == 1 { b.y -= 4.0; if even { let x = b.x + r(32) - 16.0; let y = b.y + r(32) - 16.0; self.dust(x, y, b.z); } if b.y < 576.0 { b.st = -1; self.sfx(-0x1c7, NOWHERE); self.sfx(-0x1c9, NOWHERE); let n = b.post.unwrap_or(0); let q = &mut self.ar_.md.posts[n]; if q.parts.len() == 1 { let x = q.x; q.parts = [(11, 704.0), (2, 640.0), (3, 576.0), (4, 512.0)].map(|(frame, y)| self.o.add(Ent { frame, x, y, z: 178.0, size: 1.0, ..Default::default() })).to_vec(); let a = q.parts[3]; if n & 1 == 0 { self.drop1(x, 512.0, pz, 9, None); } self.sfx(0xd1c0, a); } } }
            else { if let Some(g) = b.post.and_then(|n| self.ar_.md.posts[n].glass) { let (gx, gy, _) = self.at(g); b.x = pace2(b.x, gx + if k != 0 { 8.0 } else { -8.0 }); b.y = pace2(b.y, gy); } b.z = pace2(b.z, pz + 164.0); let back = [px + if k != 0 { 204.0 } else { -31.0 }, 671.0, 544.0]; b.back = Some(back); if even { self.smoke(back[0], back[1], back[2]); } if self.ar_.md.timer < 1 { b.st = -1; self.sfx(-0x1c7, NOWHERE); self.set_anim(e, 1); let s = rand(2); self.sfx(0x1c3 + s, NOWHERE); self.ar_.md.hit = true; } }
            if even { self.smoke(b.x, b.y, b.z + 6.0); }
            if let (true, Some(n), false) = (b.st < 0, b.post, k != 0 && first) { self.ar_.md.posts[n].st += 1; } // 10022280
        }
        if l[0].st != l[1].st { if l[0].st > 0 { l[1].st = -1; } else if l[1].st > 0 { l[0].st = -1; } } if l.iter().all(|b| b.st < 0) { self.medusa_next(); } else { self.ar_.md.beams = l; }
    }
    fn post_tick(&mut self, n: usize) { // MEDUSA_actor48_draw (pieces) and MEDUSA_actor45_draw (mirror)
        let px = self.p.px(); let clock = self.ar_.clock; let q = &mut self.ar_.md.posts[n]; let (g, st) = (q.glass, q.st); let fly = st > 4; let parts = q.parts.clone(); /* the mirror sees the state of the tick before */ if q.st > 0 && q.st < 5 { for a in &parts { let a = &mut self.o[*a]; if !a.vz.t() && q.st < 5 { a.vx = (7.0 + r(5)) * if a.x < px { -1.0 } else { 1.0 }; a.vy = -5.0 - r(5); a.vz = -8.0 - r(8); a.hops = 0.0; a.ax = 0.0; q.st += 1; } } }
        if fly { for &e in &parts { if self.o[e].vz.is_nan() { continue; } let (x, y, z) = self.at(e); if clock & 7 == 0 { self.smoke(x, y, z); } let a = &mut self.o[e]; a.x += a.vx; a.y += a.vy; a.z += a.vz; if a.vy < 32.0 { a.vy += 1.0; } a.ax += a.vy + 4.0; if a.y >= 720.0 { let (x, y, z, mut k) = (a.x, a.y, a.z, a.hops); while k < 4.0 { self.dust(x, y, z); k += 1.0; } let a = &mut self.o[e]; if a.hops == 0.0 { self.ar_.quake = 3; } a.hops += 1.0; a.vx = (a.vx / 2.0).trunc(); a.vz = (a.vz / 2.0).trunc(); a.vy = -(a.vy / 2.0).trunc(); a.y = 720.0 + a.vy; if a.vy > -3.0 { a.gone = true; } } } } let o = &self.o; self.ar_.md.posts[n].parts.retain(|a| !o[*a].gone);
        let Some(e) = g else { return }; let g = &mut self.o[e]; let q = &mut self.ar_.md.posts[n]; if st == 5 { g.y += g.vy; if g.vy < 32.0 { g.vy += 1.0; } if g.y >= 720.0 { let rang = g.heard; g.heard = true; g.vy = -(g.vy / 4.0).trunc(); g.y = 720.0 + g.vy; if g.vy > -3.0 { q.st = 6; } if !rang { self.sfx(0x59cb, e); } } }
        else if st == 7 { g.vx = r(4) - 2.0; g.vy = -8.0 - r(8); g.vz = -10.0 - r(8); q.st = 8; self.sfx(0x59ca, e); } else if st == 8 { g.x += g.vx; g.y += g.vy; g.z += g.vz; g.ay += 48.0; if g.vy < 32.0 { g.vy += 1.0; } if g.y >= 720.0 { g.vx = (g.vx / 2.0).trunc(); g.vz = (g.vz / 2.0).trunc(); g.vy = -(g.vy / 2.0).trunc(); g.y = 720.0 + g.vy; if g.vy > -3.0 { q.glass = None; } } }
    }
    pub fn snakes(&mut self, e: Id) { // MEDUSA_actor51_draw
        let pz = self.p.z; if self.ar_.clock & 3 == 0 { let q = &mut self.o[e]; q.frame += 1; if q.frame > 0x85 { q.frame = 0x82; } } let (x, y, z) = self.at(e); if overlap(self.body(0), self.box0(e)) { self.hurt(2, x, 0); self.o[e].gone = true; return; } self.speck(x, y, z, Ent { bank: 77, frame: 0x7a, last: 129.0, mix: 1.0, ..Default::default() });
        let q = &mut self.o[e]; if !q.st.t() { let a = ((540.0 - q.z) * 2048.0 / 464.0).trunc(); q.y = q.y0 - (i(js::round(4096.0 * js::cos((a - 1024.0) * std::f64::consts::PI / 2048.0)) * 1920.0) >> 16) as f64; q.z -= 16.0; if q.z <= pz { q.z = pz; q.st = 1.0; q.flip = !q.flip; let mut n = rand(3); if n == self.ar_.md.snake { n = (n + 2) % 3; } self.ar_.md.snake = n; q.y0 = [680.0, 712.0, 728.0][n as usize]; } }
        else { q.y = pace2(q.y, q.y0); q.x += q.v / 4.0; q.life -= (i(q.v) >> 2).abs() as f64; q.v += q.way * 2.0; if q.life < 1.0 { q.gone = true; } }
    }
    // goal = how near he comes, q = place in his script, script = its start
    fn skeleton_new(&mut self, x: f64) { self.ar_.md.skel += 1; let goal = if self.running() { 100.0 } else { 90.0 }; let e = self.o.add(Ent { x, y: 736.0, z: self.p.z, bank: 78, frame: 62, ai: Some(Ai::Bones), temp: true, hp: 4.0, st: 1.0, left: 0.0, then: 0.0, dir: x < self.p.px(), goal, safe: 50.0, q: RISE as f64, script: RISE as f64, ..Default::default() }); self.ents.push(e); }
    pub fn bones(&mut self, e: Id) { // MEDUSA_actor50_draw 10023b30: scripts of (frame, ticks) numbers, 32 bits each
        fn play(q: &mut Ent, a: u32, then: f64) { q.q = a as f64; q.script = q.q; q.left = 0.0; q.then = then; q.st = 1.0; } fn is(q: &Ent, a: u32) -> bool { q.script == a as f64 } fn walks(q: &Ent) -> bool { is(q, WALK) || is(q, STEP) }
        let d = self.p.px() - self.o[e].x; let near = self.o[e].goal; let (mut hop, mut lit) = (0.0, 0.0); let q = &mut self.o[e]; q.flip = q.dir != (d.abs() > 1024.0);
        for _ in 0..30 {
            let q = &mut self.o[e]; if q.st == 0.0 { if q.dir != (d >= 0.0) { if is(q, WALK) { play(q, STOP, 0.0); } else { play(q, TURN, 2.0); self.sfx(0x51d5, e); } } else if d.abs() > near { let a = if walks(q) { WALK } else { STEP }; play(q, a, 0.0); } else { let k = if self.stat.health > 0 { rand(11) } else { 10 }; if k < 3 { self.sfx(0x51d9, e); } let q = &mut self.o[e]; if k < 9 { play(q, BLOWS[(k / 3) as usize], 0.0); } else if k == 9 { play(q, BACK, 3.0); } else { play(q, WAIT, 0.0); } } }
            let q = &mut self.o[e]; if q.st == 1.0 {
                let mut stay = true; q.left -= 1.0; if q.left < 1.0 { let a = q.q as u32; let (c, v) = (self.t.s32(a), self.t.s32(a.wrapping_add(4))); q.q += 8.0; stay = c > 0; if c == 0 { q.st = q.then; } else if c == -1 { self.sfx(v, e); } else if c == -2 { lit = v as f64; } else { q.frame = c; q.left = v as f64; q.shown = lit; } }
                let q = &mut self.o[e]; if walks(q) && d.abs() <= near && rand(4) != 0 { q.st = 0.0; stay = false; } if stay { break; }
            }
            else if q.st == 2.0 { q.dir = !q.dir; q.flip = !q.flip; play(q, STAND, 0.0); let n = if self.running() { 100.0 } else { 90.0 }; self.o[e].goal = n; } else if q.st == 3.0 { hop = -36.0; play(q, STAND, 0.0); }
        }
        let q = &mut self.o[e]; if is(q, WALK) { hop = 4.0; } q.x += if q.dir { hop } else { -hop }; let b = self.boxn(e, 1); if b.is_some() && overlap(self.body(0), b) { let x = self.o[e].x; if self.hurt(1, x, 0) { self.sfx(0xd1dd, e); } } else if b.is_some() && self.o[e].goal > 70.0 { self.o[e].goal -= 1.0; }
        if !self.o[e].safe.t() { let b = self.box0(e); let shot = self.power_hit(b, false); let hit = !shot && overlap(self.body(1), b); let n = if shot { 128 } else if hit { self.blow(b, true) } else { 0 }; if hit && n == 0 { let s = self.p.spent; self.blow_sound(s, 0x27a); self.o[e].safe = 5.0; } if n != 0 { let q = &mut self.o[e]; q.hp -= n as f64; q.safe = 5.0; if hit { play(q, HURT, 0.0); } self.sfx(0xd1de, e); if self.o[e].hp <= 0.0 && rand(8) == 0 { let mut v = rand(3); if v == self.ar_.md.said { v = (v + 2) % 3; } self.ar_.md.said = v; self.speech = 1039 + v; } } }
        if self.o[e].hp > 0.0 && self.ar_.md.hits > 0 { return; } self.o[e].gone = true; self.ar_.md.skel -= 1; self.sfx(0xd1df, e); let (ex, ey, ez) = self.at(e); if !self.saved { let n = self.next_drop(); let z = self.p.z; self.drop1(ex, ey, z, n, None); }
        let w = if self.o[e].dir { -50.0 } else { 50.0 }; for (x, y, f) in [(-15.0, -15.0, 12), (15.0, -15.0, 12), (-15.0, -15.0, 9), (15.0, -15.0, 9), (0.0, -35.0, 3), (0.0, -45.0, 5), (-20.0, -50.0, 10), (20.0, -50.0, 10), (-30.0, -50.0, 7), (30.0, -50.0, 7), (w, -60.0, 4), (0.0, -65.0, 2)] { let o = Ent { bank: 78, frame: 0x56 + f, vx: r(20) - 10.0, vy: -5.0 - r(8), g: 1.0, hops: 9.0, spin: 5.0 + r(50), flip: x < 0.0, ..Default::default() }; self.speck(ex - x, ey + y, ez, o); }
    }
    fn medusa_draw(&mut self, m: &Medusa) {
        let back = self.pal.nearest([0; 3]); self.r.ras.fill(back); let Some(e) = m.her else { return }; if let Some(f) = self.map.c.model(14) { self.r.solid_at(&f, &Pose { y: 736.0, ..FLOOR }, None, None, None, 768.0); }
        for q in &m.posts { for a in &q.parts { let a = &self.o[*a]; let (n, p) = (a.frame, Self::pose(a)); self.solid(n, &p); } if let Some(g) = q.glass { let p = Self::pose(&self.o[g]); self.solid(15, &p); } } let (x, y, z) = self.at(e); if !m.gone { let f = self.o[e].frame; let mut show = |n: i32, z: f64| { let f = self.frame_of(77, n); self.r.sprite(f, x, y, z, false, 2.0, None, Look::default()); }; show(if m.dying != 0 { 60 } else { f }, z); if m.dying != 0 { show(f, z - 8.0); } } // 100220c0: another actor dies in front of her, she keeps her last picture
        self.shades(); if let Some(w) = &m.ring { let f = self.frame_of(77, w.frame); self.r.card(f, &w.p, Some(1)); }
        for b in &m.beams { if b.st < 0 { continue; } // 10022190: eye, beam and eye again (or the way back from the mirror) joined into one bright strip; brightness 0xff on light 77
            let at = |x: f64, y: f64, z: f64| Pose { x, y, z, ..Default::default() }; let eye = at(x + b.eye, 623.0, 544.0); let back = b.back.map_or(eye.clone(), |b| at(b[0], b[1], b[2])); let links = self.pairs_at(0x10058d78); let mut p: Option<Vec<Option<P3>>> = None; for (n, q) in [(6, eye), (5, Pose { size: 2.0, ..at(b.x, b.y, b.z) }), (6, back)] { let Some(m) = self.map.c.model(n) else { continue }; let part = &m.parts[0]; let mut q = self.r.points(part, &q, None); if let Some(p) = &p { for [a, b] in &links { put(&mut q, *b, p.get(*a).copied().flatten()); } } self.skin(part, &q, true); p = Some(q); }
        } for s in &self.ents { let s = &self.o[*s]; if s.shown.t() && !s.gone { let f = self.frame_of(78, s.shown as i32); self.r.sprite(f, s.x, s.y, s.z - 1.0, s.flip, 1.0, Some(1), Look::default()); } }
    }
}
fn put(l: &mut Vec<Option<P3>>, n: usize, v: Option<P3>) { if l.len() <= n { l.resize(n + 1, None); } l[n] = v; }
