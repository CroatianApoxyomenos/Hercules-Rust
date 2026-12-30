//! Titans (level 9): Hercules flies on Pegasus while the picture scrolls. Numbers and state logic are those of ENG1.DLL.
use super::*;
use crate::map::Part;

const ADD: f64 = 1.0; // additive blend table
const ITEM: [i32; 15] = [0x19, 0x19, 0x18, 0x13, 0x12, 0x1a, 0x1b, 0x1c, 0x1d, 0x1d, 2, 0x15, 0x16, 0x17, 0x14]; // items by drop number (10052b90)
const HEROES: u32 = 0x10063530; // his pictures: list of scripts
struct Ride { fly: u32, hurt: u32, die: u32 }
const BODY: Ride = Ride { fly: 0x10063318, hurt: 0x10063350, die: 0x100634b0 }; const FALL: u32 = 0x100634e0;
const WING: Ride = Ride { fly: 0x10063338, hurt: 0x10063378, die: 0x100634d8 };
const ROW: [[f64; 3]; 8] = [[288.0, 6.0, 10.0], [224.0, 2.0, 12.0], [64.0, -8.0, 9.0], [192.0, 0.0, 12.0], [160.0, -2.0, 12.0], [128.0, -4.0, 11.0], [256.0, 4.0, 11.0], [96.0, -6.0, 10.0]]; // rocks of a shower: x, speeds (10038b30)
const POOL: [(usize, usize); 3] = [(4, 60), (5, 40), (10, 40)]; // places for actors, objects and effects (10068d78, 100280f0). Actors 2 and 3 are the rain and the scrolling point, objects 0 to 4 belong to Hercules, effects 2 to 9 are the letters of his name (10012960)
/// How far the view moves back or closer
fn dolly(ty: i32) -> f64 { match ty { 70 => 128.0, 71 => 64.0, 72 => 32.0, 73 => -32.0, 74 => -64.0, _ => -128.0 } }
/// Clouds: list, rows, turn per tick, gone this far behind
fn cloud(ty: i32) -> Option<(u32, u32, f64, f64)> { match ty { 64 => Some((0x10064510, 28, 23.0, 320.0)), 66 => Some((0x100646e0, 14, 15.0, 320.0)), 67 => Some((0x100647d0, 8, 8.0, 320.0)), _ => None } }
/// Actors of this level that are rebuilt
fn known(id: i32) -> bool { matches!(id, 40..=53 | 55 | 57..=75 | 81..=83 | 86 | 87 | 91..=93 | 97..=104) }
fn power(pick: f64) -> bool { (20.0..=23.0).contains(&pick) }
fn r256(n: i32) -> f64 { rand(n) as f64 / 256.0 }
fn bit(v: f64, m: i32) -> bool { i(v) & m != 0 }
/// Drawn at a place on the screen, not in the world
fn screen(e: &mut Ent, x: f64, y: f64, order: f64) { e.sx = x; e.sy = y; e.order = order; }
fn fall(e: &mut Ent, g: f64) { e.vy += g; e.x += e.vx; e.y += e.vy; e.z += e.vz; }
fn fall2(e: &mut Ent) { e.vy += 0.5; e.x += e.vx * 2.0; e.y += e.vy * 2.0; e.z += e.vz * 2.0; }
fn spin(e: &mut Ent, x: f64, y: f64, z: f64) { e.ax += x; e.ay += y; e.az += z; }

/// A placed thing: which one stands for it now, and whether it is used up
struct Spot { x: i32, y: i32, z: i32, ty: i32, flags: i32, live: Option<Id>, used: bool }
/// Piece of the lightning: where it is drawn, its turn, where it hits, its picture
#[derive(Clone, Copy)]
pub struct Piece { dx: i32, dy: i32, a: i32, x: i32, y: i32, f: i32 }
#[derive(Default)]
struct Rain { on: bool, count: i32, wind: i32, goal: i32, x: f64, y: f64, drops: Vec<[i32; 3]> }
#[derive(Default)]
pub struct State {
    /** the point that the view follows */ pub x: f64, pub y: f64, z: f64, pub speed: f64, dolly: f64, wave: i32, turn: i32, whirl: i32, titan: f64, quake: i32, pub sway: f64, swayed: f64, safe: i32, calm: i32, depth: f64, wing_key: f64, scr: [f64; 2], end: i32,
    aims: Vec<Id>, shots: Vec<Id>, pub bolt: Option<Vec<Piece>>, reach: usize, from: [i32; 2], wave0: i32, bends: Option<[i32; 20]>, /** lightning of the shot before, still to be seen */ traces: Vec<(Id, Vec<[i32; 3]>)>,
    left: i32, left_goal: i32, left_up: bool, wait: i32, right: i32, right_goal: i32, right_up: bool, gauge: i32, beat: i32, lives: i32, rain: Rain,
    /** places of actors, objects and effects; true: only the shadow of the thing */ pool: [Vec<Option<(Id, bool)>>; 3], seat: [usize; 3], spots: Vec<Spot>, met: bool, vase: i32, given: i32, cycle: Option<i32>,
    pub hero: Id, pub horse: Id, pub wings: Id, me: Option<Box6>, blow: Option<Box6>,
}
impl State {
    /// All numbers that matter, for the comparison
    pub fn dump(&self) -> Vec<f64> {
        let r = &self.rain; let b = |v: bool| v as i32 as f64; let mut v = vec![self.x, self.y, self.z, self.speed, self.dolly, self.turn as f64, self.whirl as f64, self.titan, self.quake as f64, self.sway, self.safe as f64, self.calm as f64, self.depth, self.scr[0], self.scr[1], self.aims.len() as f64, self.shots.len() as f64, self.bolt.as_ref().map_or(-1.0, |b| b.len() as f64), if self.bolt.is_some() { self.reach as f64 } else { 0.0 }];
        v.extend([self.left, self.left_goal, self.left_up as i32, self.wait, self.right, self.right_goal, self.right_up as i32, self.gauge, self.vase, self.given].map(|v| v as f64)); v.extend([b(r.on), r.count as f64, r.wind as f64, r.goal as f64]); for q in self.bolt.iter().flatten() { v.extend([q.dx, q.dy, q.a, q.x, q.y, q.f].map(|v| v as f64)); } v.extend(self.spots.iter().map(|q| b(q.used))); v
    }
}

impl Play {
    fn sin9(&self, a: f64) -> f64 { self.sine(i(a)) as f64 / 32768.0 }
    /// What a new actor of each type starts with
    fn init9(&mut self, e: Id) {
        let t = self.t.clone(); let ty = self.o[e].ty; let tx = self.ti.x; let speed = self.ti.speed; let (x, y, z) = self.at(e); let hy = self.p.py();
        match ty {
            40 => { self.titan_start(e, 130.0, 1); } 41 => { self.titan_start(e, 128.0, 1); }
            42 => { // 10038f50
                if self.titan_start(e, 130.0, 3) { for (x, y, size) in [(80.0, 300.0, 1.75), (246.0, 300.0, 1.75), (168.0, 290.0, 1.5)] { self.actor9(49, 0.0, 0.0, 0.0, |q| { q.sx = x; q.sy = y; q.size = size; }); } } self.sfx(0x246, NOWHERE); self.o[e].mix = ADD;
            }
            43 => { self.titan_start(e, 80.0, 1); let q = &mut self.o[e]; q.mix = 0.0; q.size = 1.125; self.sfx(0x256, NOWHERE); self.ti.rain.on = true; } // 10039f20
            44..=48 | 69 => { let q = &mut self.o[e]; q.z += 12.0; if ty == 48 || ty == 69 { q.flip = true; q.dir = true; } q.st = 53.0; self.set_anim(e, 0); } // 1003abd0
            49 => { let q = &mut self.o[e]; let (a, b) = (q.sx, q.sy); screen(q, a, b, 1203.0); q.n = 120.0; q.st = 54.0; q.mix = ADD; }
            50 => { self.set_anim(e, 0); let vy = (rand(0x400) - 0x1400) as f64 / 256.0; let vx = (0x200 - rand(0x400)) as f64 / 256.0; let size = 1.0 + r256(0x80); let q = &mut self.o[e]; q.vy = vy; q.up = true; q.vx = vx; q.size = size; q.mix = ADD; let n = rand(0x80) >> 4; if n < 3 { self.sfx(0x6a49 + n, NOWHERE); } } // 10039460
            51 => { let vy = (rand(0x300) - 0x600) as f64 / 256.0; let vx = (0x400 - rand(0x800)) as f64 / 256.0; let q = &mut self.o[e]; q.order = 1207.0; q.size = 0.125; q.mix = 3.0; q.vy = vy; q.vx = vx; } // 100396e0
            52 => { let q = &mut self.o[e]; q.order = 0.0; q.size = 1.5; q.turn = 384.0; q.n = 96.0; q.mix = ADD; } // 10039870
            53 => { let q = &mut self.o[e]; screen(q, 300.0, 170.0, 0.0); q.n = 0.0; self.sfx(0x6a4e, NOWHERE); }
            57 => { let q = &mut self.o[e]; q.order = 1207.0; q.n = 5.0; q.size = 0.875; q.vx = (160.0 - q.sx) / 5.0; q.vy = 46.0; } // 10036d10
            58 => self.o[e].y0 = y,
            59 => self.fireballs9(e, false), 60 => { self.o[e].x -= 624.0; self.fireballs9(e, true); }
            61 => { let q = &mut self.o[e]; q.size = 2.0; q.mix = ADD; }
            62 => { // 1003a610: six rocks in a ring, and a cloud
                self.o[e].ay = 0.0; for n in 0..6u32 { let r = self.actor9(63, x, y + t.s16(0x100644f8 + n * 4) as f64, z, |q| { q.of = Some(e); q.ang = (n * 1024 / 6) as f64; }); self.play1(r, t.s16(0x100644fa + n * 4)); } self.actor9(64, x, y, z, |_| {});
            }
            97 => { let n = self.ti.wave; self.ti.wave += 1; let q = &mut self.o[e]; q.n = 0.0; q.at = t.u32((0x10064d28 + n * 4) as u32) as f64; }
            64 | 66 | 67 => self.o[e].ay = 0.0,
            65 => { let q = &mut self.o[e]; q.y0 = y; q.vx = speed + (0x400 - rand(0x800)) as f64 / 256.0; q.vy = -21.0; let n = rand(6); self.play1(e, n); } // 1003a7a0
            70..=75 => if x < tx { self.o[e].gone = true; } else { self.ti.dolly += dolly(ty); }, // 1003b050
            81 => if x - tx < 192.0 { self.o[e].gone = true; },
            82 | 83 => { let y = self.ti.y - 512.0 + r256(0xc00); let q = &mut self.o[e]; q.y = y; q.size = 2.0; q.ax = 640.0; q.ay = 32.0; q.sz = rand(0x20) as f64; } // 10038950
            86 => { let q = &mut self.o[e]; q.order = 4.0; q.size = 1.75; q.vx = -40.0; q.mix = ADD; } // 10039c20
            87 => { let q = &mut self.o[e]; q.size = 2.0; q.ax = 960.0; q.ay = 768.0; q.az = rand(0x400) as f64; q.vx = -12.0; } 91 => { let q = &mut self.o[e]; q.size = 2.0; q.ax = rand(0x400) as f64; q.ay = rand(0x400) as f64; q.vx = 12.0; }
            92 => { self.o[e].z += 8.0; self.play1(e, 0); let q = &mut self.o[e]; q.wait = 0.0; q.homing = true; q.gx = 0.0; q.gy = 0.0; q.gz = 0.0; } // 1003b190
            93 => { let z = self.p.z + 8.0; let q = &mut self.o[e]; q.z = z; if x < tx { q.gone = true; return; } q.hp = 4.0; q.gx = 0.0; q.gy = 0.0; q.gz = 0.0; q.wait = 0.0; self.play1(e, 0); self.o[e].st = 55.0; } // 1003bc20
            98 => { let x = tx + 350.0; self.o[e].x = x; let y = self.middle9(x); self.o[e].y = y; self.wing9(e, 8, |q, n| { q.x = x; q.y = y; q.st = 79.0; q.n = n as f64 * 128.0; }, 0.0); } // 1003b7f0
            99 => { // 1003b530
                let k = self.ti.turn & 3; self.ti.turn += 1; let y = y + [-100.0, 100.0, 0.0, 0.0][k as usize]; self.wing9(e, 6, |q, n| { q.x = x + 300.0 + n as f64 * 64.0; q.y = y; q.st = if k == 2 { 16.0 } else { 2.0 }; q.prog = if k == 3 { 0x10064db0u32 } else { 0x10064d80 } as f64; q.wait = 1.0 + n as f64 * 4.0; }, 0.0);
            }
            100 => { let k = self.ti.turn & 1; self.ti.turn += 1; self.column9(e, hy + if k != 0 { 100.0 } else { -100.0 }, 0.0, if k != 0 { 0x10064ea8 } else { 0x10064e08 }); }
            101 => { let y = self.middle9(x + 300.0) - 96.0; self.column9(e, y, 512.0, 0x10064f48); }
            102 | 103 => self.column9(e, hy - 100.0, 0.0, 0x10065008),
            104 => { let a = rand(0x400) as f64; let q = &mut self.o[e]; q.size = (0x40 + rand(0x180)) as f64 / 256.0; q.vx = speed - r256(0x800); q.vy = -5.0 - r256(0x100); q.vz = 0.5 - r256(0x400); q.ax = a; q.ay = a; q.az = a; } // 10038740 (the last rand is written to all three turns)
            _ => {}
        }
    }

    /// One tick of each type
    fn act9(&mut self, e: Id) {
        let ty = self.o[e].ty; let tick = self.tick; let (tx, tty) = (self.ti.x, self.ti.y); let to_titan = self.ti.titan - self.cam.x; let st = self.o[e].st;
        match ty {
            40 => { // Rock: 10038100
                if self.ti.quake != 0 { self.ti.quake += 1; let v = self.t.s32((0x100638f8 + self.ti.quake * 4) as u32) as f64 / F; self.ti.sway = v; if v == 0.0 { self.ti.quake = 0; } }
                if st == 55.0 { self.o[e].n += 4.0; if self.o[e].n >= 255.0 { self.titan_next(e); } }
                else if st == 57.0 { self.pair_step(e); self.o[e].n += 1.0; if self.o[e].n > 200.0 { return self.titan_gone(e); } }
                else if st == 13.0 { if self.pair_step(e) { self.o[e].st = 14.0; self.play1(e, 4); } }
                else if self.pair_step(e) { self.titan_next(e); } else { let q = &self.o[e]; if q.st == 14.0 && q.i == 8 && q.left == 1.0 { let (x, y, z) = (q.sx + 16.0, q.sy - 96.0, q.z); self.actor9(57, 0.0, 0.0, z, |q| { q.sx = x; q.sy = y; }); } }
                self.o[e].sx = 400.0 + to_titan / 6.0;
            }
            41 => { // Ice: 10038610
                let end = self.pair_step(e); let st = self.o[e].st; if st == 55.0 { self.o[e].n += 4.0; if self.o[e].n >= 255.0 { self.titan_next(e); } } else if st == 57.0 { self.o[e].n += 1.0; if self.o[e].n > 200.0 { return self.titan_gone(e); } } else if end { self.titan_next(e); } self.o[e].sx = 400.0 + to_titan / 6.0;
            }
            42 => { // Lava: 10039090. Its plain moves run on into the case of the throw, so they are stepped twice
                if st == 55.0 {
                    self.pair_step(e); self.o[e].n += 2.0; let n = self.o[e].n; if n >= 255.0 { self.o[e].n = 255.0; self.titan_next(e); } else if !bit(n, 7) && n < 144.0 { let z = self.ti.z; self.actor9(86, 0.0, 0.0, z, |q| { q.sx = 320.0; q.sy = 300.0 - n; }); let s = 0x6a4c + rand(2); self.sfx(s, NOWHERE); }
                } else if st == 57.0 { self.single9(e); } // 10039090 steps the pairs as single frames here
                else { if st != 49.0 && self.pair_step(e) { self.titan_next(e); } if self.pair_step(e) { self.titan_next(e); } else if self.o[e].i == 13 { for y in [46.0, 50.0, 52.0, 54.0] { let (x, y) = (self.o[e].sx, self.o[e].sy - y); self.actor9(51, 0.0, 0.0, 0.0, |q| { q.sx = x; q.sy = y; }); } } }
                self.o[e].sx = 400.0 + to_titan / 6.0; if self.o[e].sx < -40.0 { self.titan_gone(e); }
            }
            43 => { // Tornado: 1003a040. Its states 0x2b and 0x2c (grow, shrink) are never entered
                let tz = self.ti.z;
                if st == 55.0 { self.pair_step(e); self.o[e].n += 4.0; let n = self.o[e].n; if n >= 255.0 { self.o[e].n = 255.0; self.titan_next(e); } else if !bit(n, 31) { let y = tty + rand(50) as f64 + 30.0 - n; let r = self.actor9(87, tx + 300.0, y, tz, |_| {}); self.play1(r, i(n) >> 5 & 3); } }
                else if st == 57.0 { self.pair_step(e); self.o[e].n += 1.0; let n = self.o[e].n; if n > 200.0 { return self.titan_gone(e); } if !bit(n, 15) && n < 160.0 { let y = tty + rand(30) as f64 - 300.0 + n * 2.0; let r = self.actor9(91, tx - 150.0, y, tz, |_| {}); self.play1(r, i(n) >> 4 & 1); } }
                else { self.ti.whirl += 1; let n = self.ti.whirl as f64; let (a, b) = (self.sin9(n * 16.0) * 1.5, (288.0 + self.sin9(n * 8.0) * 32.0).floor() / 256.0); let q = &mut self.o[e]; q.sy += a; q.size = b; if self.pair_step(e) { self.titan_next(e); } } // 10039ff0
                self.o[e].sx = 400.0 + to_titan / 12.0; if self.o[e].sx < -40.0 { self.ti.rain.on = false; self.sfx(-0x256, NOWHERE); self.titan_gone(e); }
            }
            44..=48 => { // 1003ac80: touched, the god rises and leaves items
                let end = self.pair_step(e); let st = self.o[e].st; if st == 53.0 { if self.touch9(e, None) { self.sfx(0x627b, e); self.o[e].st = 45.0; self.play1(e, 1); } } else if st == 45.0 { if end { self.o[e].st = 2.0; self.play1(e, 2); } }
                else { let q = &mut self.o[e]; q.x += 6.0; q.y -= 6.0; if end { self.maybe_drop(e); } if tick & 9 == 0 { self.maybe_drop(e); } if self.p.y / F - self.o[e].y > 400.0 { let q = &mut self.o[e]; q.gone = true; q.done = true; } }
                if self.away9(e, 512.0, 512.0) { let q = &mut self.o[e]; q.gone = true; q.done = true; }
            }
            69 => { // Zeus ends the level: 1003adc0
                if self.o[e].x - tx < 200.0 { self.ti.speed = (self.ti.speed - 6553.0 / F).max(0.0); } self.pair_step(e);
                if self.o[e].st == 45.0 { self.o[e].n -= 1.0; let n = self.o[e].n; if n == 16.0 { self.fade = 2; /* the sound goes twice as fast */ } if n < 1.0 { self.stat.over = Over::Complete; } } else if self.touch9(e, None) { self.sfx(0x627b, e); let q = &mut self.o[e]; q.st = 45.0; q.n = 120.0; self.play1(e, 1); }
            }
            49 => { self.single9(e); let q = &mut self.o[e]; if q.st == 54.0 { q.sy -= 0.5; q.n -= 1.0; if q.n == 0.0 { q.st = 1.0; q.n = 480.0; } } else if q.st == 1.0 { let n = q.n; q.n -= 1.0; if n < 0.0 { q.st = 28.0; } } else { q.sy += 1.0; if q.sy > 300.0 { q.gone = true; } self.sfx(-0x246, NOWHERE); } } // 100393b0
            50 => { // 10039530
                self.o[e].vy += 0.5; if self.o[e].up && self.o[e].vy > 0.0 { self.o[e].up = false; self.set_anim(e, 1); } let hz = self.p.z; let q = &mut self.o[e]; q.y += q.vy; q.x += q.vx; q.z = (q.z - 2.0).max(hz); self.pair_step(e);
                if self.touch9(e, Some(3)) || self.away9(e, 200.0, 200.0) { self.o[e].gone = true; }
            }
            51 => { let q = &mut self.o[e]; q.size += 12.0 / 256.0; q.vy += 36864.0 / F; q.sy += q.vy; q.sx += q.vx; self.single9(e); let q = &mut self.o[e]; if q.sy > 220.0 || q.sx > 360.0 || q.sx < -40.0 { q.gone = true; } } // 10039750
            52 => { // 100398b0: an arm of 90 dots; its tip burns within 50 dots
                let [hx, hy] = self.ti.scr; let depth = self.ti.depth; let q = &mut self.o[e]; q.turn -= 8.0; q.sx -= 2.0; q.order = depth; self.single9(e); let (sx, sy, turn) = (self.o[e].sx, self.o[e].sy, self.o[e].turn);
                let x = sx.floor() + (self.sin9(turn) * 90.0).floor() - hx; let y = sy.floor() + (-self.sin9(turn + 256.0) * 90.0).floor() - hy; if x * x + y * y < 2500.0 { self.wound9(2); } let q = &mut self.o[e]; let n = q.n; q.n -= 1.0; if n < 0.0 { q.gone = true; }
            }
            53 => { let q = &mut self.o[e]; q.n += 1.0; if q.n > 800.0 { q.gone = true; return; } q.sx -= 2.0; if q.n < 100.0 && !bit(q.n, 7) { let (x, y) = (q.sx + 48.0, q.sy); self.actor9(52, 0.0, 0.0, 0.0, |q| { q.sx = x; q.sy = y; }); } } // 100399f0
            55 => { let (x, y, z) = (self.p.x / F, self.p.y / F, self.p.z); if tick & 31 == 0 { self.actor9(50, x + 64.0, y + 128.0, z + 128.0, |_| {}); } if x - self.o[e].x > 256.0 { self.o[e].gone = true; } } // 10039a70
            57 => { let q = &mut self.o[e]; q.size += 55.0 / 256.0; q.sx += q.vx; q.sy += q.vy; self.single9(e); self.o[e].n -= 1.0; if self.o[e].n < 0.0 { self.shatter9(); self.settle9(); self.o[e].gone = true; } } // 10036d70
            58 => { let q = &mut self.o[e]; fall2(q); if q.y > q.y0 { q.gone = true; } } // 10036e10
            61 => { self.graze9(e); self.o[e].x -= 2.0; self.single9(e); if tx - self.o[e].x > 300.0 { self.o[e].gone = true; } } // 10039b00
            62 => { let q = &mut self.o[e]; if tx - q.x > 320.0 { q.gone = true; } else { q.ay += 23.0; } } // 1003a700
            63 => { let Some(o) = self.o[e].of else { return }; let o = &self.o[o]; if o.gone { self.o[e].gone = true; return; } let (ox, a) = (o.x, self.o[e].ang + o.ay); let x = ox + self.sin9(a) * 256.0; let z = self.p.z + 128.0 - self.sin9(a + 256.0) * 256.0; let q = &mut self.o[e]; q.x = x; q.z = z; q.ay += 34.0; } // 1003a550. It would hurt in state 2, but nothing ever puts a rock of the ring into that state
            64 | 66 | 67 => { let c = cloud(ty).unwrap(); let q = &mut self.o[e]; q.ay -= c.2; if tx - q.x > c.3 { q.gone = true; } }
            65 => { let q = &mut self.o[e]; fall(q, 45056.0 / F); q.z -= 10.0; spin(q, 12.0, 2.0, 1.0); self.stone_hit(e); let q = &mut self.o[e]; if q.y > q.y0 { q.gone = true; } } // 1003a810
            68 => { if tick & 13 == 0 && rand(0x8000) < 0x3000 { let x = self.o[e].x + r256(0x6000); let z = self.ti.z + 512.0; self.actor9(65, x, tty + 150.0, z, |_| {}); } if tx - self.o[e].x > 160.0 { self.o[e].gone = true; } } // 1003a980
            70..=75 => if self.o[e].x < tx { self.o[e].gone = true; }, // 1003b170
            81 => { // 10038b30
                let (x, y, z) = self.at(e); let n = ((x - tx).floor() / 64.0).trunc() + 3.0; if tick & 15 == 0 && (0.0..8.0).contains(&n) { let [dx, vx, vy] = ROW[n as usize]; self.actor9(if tick & 16 != 0 { 82 } else { 83 }, x + dx, y, z, |q| { q.vx = vx; q.vy = vy; }); } if self.p.x / F - x > 304.0 { self.o[e].gone = true; }
            }
            82 | 83 => { // 100389c0
                let y = self.p.y / F; let q = &mut self.o[e]; if !q.told.t() && y - q.y < 32.0 { q.told = 1.0; let s = 0x243 + rand(3); self.sfx(s, e); } let q = &mut self.o[e]; q.az += q.sz; q.x += q.vx; q.y += q.vy; self.single9(e);
                if self.struck9(e) { self.burst9(e); self.maybe_drop(e); let (x, y, z) = self.at(e); self.sfx(0x243, Some(Who::Spot(x, y, z))); /* it is gone already, so the sound is not tied to it */ } else if self.touch9(e, Some(2)) { self.burst9(e); } else if self.o[e].y - y > 512.0 { self.o[e].gone = true; }
            }
            86 => { // 10039c50 with the test on the screen, 1003c510
                let [hx, hy] = self.ti.scr; self.ti.me = self.box_at(&Ent { bank: 48, frame: self.p.frame, x: hx, y: hy, z: 0.0, ..Default::default() }, 0, false).map(|b| b.map(f64::floor)); let q = &self.o[e]; let q = Ent { x: q.sx.floor(), y: q.sy.floor(), z: 0.0, ..q.clone() }; let b = if q.frame != 0 { self.box_at(&q, 0, q.flip).map(|b| b.map(f64::floor)) } else { None }; if overlap(self.ti.me, b) { self.wound9(2); } // his box is left at his place on the screen, so nothing after the wave touches him in this tick
                self.o[e].sx += self.o[e].vx; self.single9(e); if self.o[e].sx < -50.0 { self.o[e].gone = true; }
            }
            87 => { self.stone_hit(e); let q = &mut self.o[e]; fall(q, 0.75); spin(q, -12.0, 0.0, 20.0); if tx - q.x > 300.0 { q.gone = true; } } 91 => { self.stone_hit(e); let q = &mut self.o[e]; fall(q, 0.75); spin(q, 12.0, 0.0, 20.0); if q.x - tx > 300.0 { q.gone = true; } } // 1003aa70, 1003ab50
            92 => { // harpy: 1003b310
                if tick & 15 == 0 && rand(0x8000) < 600 { let s = 0x25b + rand(2); self.sfx(s, e); }
                if st == 35.0 { let q = &mut self.o[e]; q.vy += 0.5; q.y += q.vy; if self.pair_step(e) { self.o[e].gone = true; return; } }
                else if st == 64.0 { let v = self.ti.speed; let q = &mut self.o[e]; q.x += v; q.n -= 1.0; if q.n < 0.0 { q.st = 2.0; } }
                else {
                    if st == 16.0 { self.level9(e); } else if st == 79.0 { self.o[e].n += 8.0; let n = self.o[e].n; let (ox, oy, _) = self.o[e].of.map_or((f64::NAN, f64::NAN, 0.0), |o| self.at(o)); let (a, b) = (self.sin9(n + 256.0), self.sin9(n)); let q = &mut self.o[e]; q.x = ox + a * 128.0; q.y = oy - b * 128.0; }
                    if self.pair_step(e) && self.o[e].st == 9.0 { self.play1(e, 0); self.o[e].st = 2.0; } self.program9(e); self.glide9(e); self.harpy_hit(e);
                }
                if tx - self.o[e].x > 400.0 { self.o[e].gone = true; if self.o[e].st != 35.0 { if let Some(o) = self.o[e].of { self.o[o].left -= 1.0; } } }
            }
            93 => { // spy: 1003bde0. The scrolling stops for the fight and starts again when the spy is beaten
                if st == 55.0 { self.o[e].x = tx + 272.0; self.pair_step(e); self.ti.speed -= 2184.0 / F; if self.ti.speed < 2.0 { self.o[e].st = 21.0; self.sfx(0x25f, NOWHERE); } }
                else if st == 21.0 { self.o[e].x = tx + 272.0; self.pair_step(e); self.ti.speed -= 2184.0 / F; if self.ti.speed < 0.0 { self.ti.speed = 0.0; self.play1(e, 0); self.o[e].st = 80.0; } }
                else if st == 80.0 { self.o[e].x -= 2.0; self.level9(e); if self.o[e].x - tx < 144.0 { self.o[e].st = 2.0; self.play1(e, 0); let q = &mut self.o[e]; q.prog = 0x100651f8u32 as f64; q.wait = 1.0; } else { self.pair_step(e); } }
                else if st == 36.0 { if self.pair_step(e) { let q = &mut self.o[e]; q.prog = 0x100652e8u32 as f64; q.wait = 1.0; q.st = 2.0; self.play1(e, 0); } }
                else if st == 35.0 { if self.ti.speed < 4.0 { self.ti.speed += 4369.0 / F; } let q = &mut self.o[e]; q.vy += 0.5; q.y += q.vy; self.pair_step(e); if self.o[e].y - tty > 300.0 { self.ti.speed = 4.0; self.o[e].gone = true; } }
                else { if st == 2.0 { self.level9(e); } self.pair_step(e); self.spy_hit(e); self.program9(e); self.glide9(e); }
            }
            97 => { // 1003ba00: list of (wave, ticks) pairs
                self.o[e].n -= 1.0; if self.o[e].n >= 0.0 { return; } let at = self.o[e].at as u32; let k = self.t.s32(at); if k == 0 { let q = &mut self.o[e]; q.gone = true; q.done = true; return; } let id = match k { 1 => 99, 2 => 98, 3 => 100, 4 => 101, 5 => 102, 6 => 103, _ => return }; let z = self.p.z; self.actor9(id, tx + if k == 1 { 0.0 } else { 300.0 }, tty, z, |_| {}); let n = self.t.s32(at + 4) as f64; let q = &mut self.o[e]; q.n = n; q.at += 8.0;
            }
            98..=103 => { let v = self.ti.speed / 2.0; let q = &mut self.o[e]; q.x += v; if q.left < 1.0 { q.gone = true; } } // 1003b980
            104 => { let q = &mut self.o[e]; fall2(q); spin(q, 6.0, 10.0, 14.0); if q.y - tty > 100.0 { q.gone = true; } } // 100387f0
            _ => {}
        }
    }

    pub fn titans_start(&mut self) { // 100374c0, 1003c170, 1003aef0; also after every lost life
        let t = self.t.clone(); let a = t.u32(0x1005a690 + 9 * 0x18 + 12) + self.checkpoint as u32 * 24; let (x, y, z) = (t.u16(a) as f64, t.u16(a + 2) as f64, (t.byte(a + 4) * 128) as f64);
        self.tick = -1; self.empty9(); self.stat.ammo = [0; 5];
        if !self.ti.met { self.ti.met = true; self.stat.total = 0; self.ti.vase = 1; self.ti.given = 0; let m = self.map.clone(); let pt = self.d(0x40); for q in &m.areas[0].place { let e = pt + q.kind as u32 * 10; let ty = t.u16(e + 8); if ty == 0x2018 { self.stat.total += 1; } self.ti.spots.push(Spot { x: q.x + t.s16(e), y: q.y + t.s16(e + 2), z: q.z + t.s16(e + 4), ty, flags: t.u16(e + 6), live: None, used: false }); } }
        for q in &mut self.ti.spots { q.live = None; if q.flags & 0x200 != 0 { q.used = false; } }
        let p = &mut self.p; p.x = x * F; p.y = y * F; p.z = z; p.vx = 0.0; p.vy = 0.0; p.left = false; p.state = "fly"; p.weapon = 0; self.cam = Cam { x, y, z: 0.0 }; self.shake = 0.0;
        let mut old = std::mem::take(&mut self.ti); self.stat.shown = 0; // the bar fills again (10011fc0); the two counters run on
        old.rain.on = false; if old.rain.drops.is_empty() { old.rain = Rain { on: false, count: 10, wind: 0, goal: 0, x, y, drops: (0..224).map(|_| drop9()).collect() }; } let part = |bank, a, list, x| Ent { x, bank, a, list, ..Default::default() };
        let (hero, horse, wings) = (self.o.add(part(48, 0, HEROES, 0.0)), self.o.add(part(48, 0, 0, f64::NAN)), self.o.add(part(48, 0, 0, f64::NAN)));
        self.ti = State { x, y, z, speed: 4.0, dolly: 0.0, wave: t.s32((0x10065580 + self.checkpoint * 4) as u32), titan: 0.0, quake: 0, sway: 0.0, swayed: 0.0, safe: 0, calm: 5, depth: 0.0, wing_key: f64::NAN, scr: [0.0; 2], end: 0, aims: vec![], shots: vec![], bolt: None, reach: 0, traces: vec![], left: 125, left_goal: 125, left_up: false, wait: 100, right: 185, right_goal: 185, right_up: false, gauge: 0, lives: self.stat.lives, hero, horse, wings, ..old };
        self.ride9("fly"); self.hero_anim9(0); self.word = None; self.near9(-386.0, 700.0, false); self.follow9(); self.near9(-386.0, 700.0, false); // Level_Reset 1001f320 looks around twice, before and after the camera has moved
    }
    // ---- places: a new thing takes the first free place after the last one given out (10026f70, 100275d0, 10027b00); the places are worked through in order, so it moves in the same tick unless its place has had its turn ----
    fn empty9(&mut self) { self.ti.pool = POOL.map(|p| vec![None; p.1]); self.ti.seat = [0; 3]; self.ents.clear(); self.fx.clear(); }
    fn free9(&mut self, q: usize, e: Id, shadow: bool) -> bool {
        let (lo, hi) = POOL[q]; let n = hi - lo; for k in 0..n { let at = lo + (self.ti.seat[q] + k) % n; if self.ti.pool[q][at].is_some_and(|(o, _)| !self.o[o].gone) { continue; } self.ti.pool[q][at] = Some((e, shadow)); self.ti.seat[q] = at - lo; return true; } false
    }
    fn seat9(&mut self, e: Id) { let q = &self.o[e]; let thrown = q.thrown.t(); let k = if thrown || q.kind.t() || q.ty >> 12 == 4 { 1 } else if q.ty < 0x2000 { 0 } else { 2 }; if !self.free9(k, e, false) { self.o[e].gone = true; } else if thrown { self.free9(2, e, true); } } // an item brings its shadow, which never shows here but needs a place
    fn settle9(&mut self) { for e in std::mem::take(&mut self.fx) { if !self.o[e].gone { self.seat9(e); } } }
    fn list9(&mut self) { self.settle9(); let o = &self.o; self.ents = self.ti.pool.iter().flatten().flatten().filter(|(e, shadow)| !shadow && !o[*e].gone).map(|(e, _)| *e).collect(); }
    // ---- animation ----
    fn play1(&mut self, e: Id, n: i32) { self.set_anim(e, n); self.pair_step(e); }
    /// Anim_Step on a script of single frames behind their common time; true when it starts again
    fn single9(&mut self, e: Id) -> bool {
        let t = self.t.clone(); let q = &mut self.o[e]; if q.i != 0 { let l = q.left; q.left -= 1.0; if l > 0.0 { return false; } } let mut end = false;
        for _ in 0..40 { let q = &mut self.o[e]; q.i += 1; let c = t.s16(q.a.wrapping_add((q.i * 2) as u32)); if c >= 0 { q.frame = c; q.left = t.s16(q.a) as f64; return end; } match c { -1 => { q.i = 0; end = true; } -6 => { q.gone = true; return true; } -40 => { q.i += 1; let v = t.s16(q.a.wrapping_add((q.i * 2) as u32)); self.sfx(v, NOWHERE); } -31 => q.i += 1, _ => {} } }
        end
    }
    fn hero_anim9(&mut self, n: i32) { let h = self.ti.hero; self.play1(h, n); self.p.frame = self.o[h].frame; self.p.bank = 48; }
    fn ride9(&mut self, name: &str) { for (e, s, body) in [(self.ti.horse, BODY, true), (self.ti.wings, WING, false)] { let q = &mut self.o[e]; q.a = match name { "fly" => s.fly, "hurt" => s.hurt, _ => s.die }; q.i = 0; if name != "die" || !body { self.single9(e); } } } // 10037080 leaves the first step of the body to 10037390
    // ---- world ----
    /// Its place comes before those of its children
    fn actor9(&mut self, id: i32, x: f64, y: f64, z: f64, set: impl FnOnce(&mut Ent)) -> Id {
        let r = self.d(0x18) + id as u32 * 16; let t = &self.t; let mut e = Ent { ty: id, x, y, z, a: t.u32(r), list: t.u32(r + 4), bank: t.byte(r + 12), left: 0.0, vx: 0.0, vy: 0.0, vz: 0.0, ax: 0.0, ay: 0.0, az: 0.0, size: 1.0, n: 0.0, st: 2.0, temp: true, ..Default::default() }; set(&mut e);
        let still = e.bank != 0 || e.list == 0; let e = self.make_fx(e); if !still { self.play1(e, 0); } self.init9(e); e
    }
    /// 10020ea0: ceiling (0) and floor (1) of the flight, lines in MAP_PSX.BIN
    fn curve9(&self, n: usize, x: f64) -> f64 {
        let v = &self.map.c.b; let u = |k: usize| if k + 2 <= v.len() { v.u16(k) } else { 0 }; let e = self.map.c.blocks + 4 * ((u(12) + u(14) + u(16) + u(18)) as usize + n); let o = (e as i64 + v.s32(e) as i64) as usize; let n = u(o); let mut q = o + 4; let end = o as i64 + 4 + (n as i64 - 2) * 16; let x = x.floor().max(0.0); while (q as i64) < end && u(q + 16) as f64 <= x { q += 16; }
        let (x0, y0, x1) = (u(q), u(q + 2), u(q + 16)); (y0 + if x1 == x0 { 0 } else { i((y0 - u(q + 18)) as f64 * ((x - x0 as f64) * F / (x0 - x1) as f64).trunc()) >> 16 }) as f64
    }
    fn middle9(&self, x: f64) -> f64 { ((self.curve9(0, x) + self.curve9(1, x)) / 2.0).trunc() } // 1003c1e0
    fn place9(&self, x: f64, y: f64, z: f64) -> [f64; 2] { let c = &self.cam; let q = 320.0 / (z - c.z).max(24.0); [160.0 + (x - c.x) * q, 128.0 + (y - c.y) * q].map(f64::floor) }
    fn away9(&self, e: Id, a: f64, b: f64) -> bool { if self.ti.calm != 0 { return false; } let Some([x, y]) = self.o[e].scr else { return false }; y < -b || y > 239.0 + b || x < -a || x > 319.0 + a } // 1002aa30: by its place in the last picture; never in the first four ticks
    fn near9(&mut self, lo: f64, hi: f64, gap: bool) { // 100262a0 (all around the start) and 10026480 (just outside the screen)
        let t = self.t.clone(); for n in 0..self.ti.spots.len() {
            let q = &self.ti.spots[n]; let d = q.x as f64 - self.cam.x + 160.0; if q.used || q.live.is_some_and(|e| !self.o[e].gone) || d < lo || d > hi || gap && d > -32.0 && d < 352.0 { continue; } let (id, k) = (q.ty & 0xfff, q.ty & 0x7000); if q.ty == 0 { continue; } let (ty, flags, gx, gy) = (q.ty, q.flags, q.x, q.y); let (x, y, z) = (q.x as f64, q.y as f64, q.z as f64);
            let e = if k == 0 { if !known(id) { continue; } self.actor9(id, x, y, z, |_| {}) }
            else if k == 0x2000 { let r = self.d(0x28) + id as u32 * 8; let letter = flags & 0x3f; let mut e = Ent { x, y, z, ty, pick: id as f64, bank: 2, a: if id == 0xb { t.u32(0x100537e0 + letter as u32 * 4) } else { t.u32(r) }, letter: letter as f64, left: 0.0, ..Default::default() }; if id == 0x12 && self.stat.lives >= 9 || id == 2 && self.stat.max >= 255 { e.pick = 19.0; e.a = 0x10053550; } if id != 0xb { e.i = gx + gy >> 1 & 7; } self.make_fx(e) } // 10012c00
            else { let a = if id - 10 == self.checkpoint { 0x10053370 } else { 0x100533c8 }; let e = self.o.add(Ent { x, y, z, ty, check: (id - 10) as f64, bank: 2, a, left: 0.0, ..Default::default() }); self.step(e); self.fx.push(e); e }; // 10013990
            self.ti.spots[n].live = Some(e); self.settle9();
        }
    }
    /// 1002a880: whole dots, and nothing before the first picture
    fn box9(&self, e: Id) -> Option<Box6> { if self.o[e].frame != 0 { self.box0(e) } else { None } }
    fn touch9(&mut self, e: Id, cls: Option<i32>) -> bool { let hit = overlap(self.ti.me, self.box9(e)); if let (true, Some(c)) = (hit, cls) { self.wound9(c); } hit }
    fn graze9(&mut self, e: Id) { if self.p.state != "hurt" && self.p.state != "dead" { self.touch9(e, Some(2)); } } // 1003c4d0
    fn struck9(&self, e: Id) -> bool { overlap(self.ti.blow, self.box9(e)) }
    fn shot9(&mut self, e: Id) -> bool { // Entity_HitTest 10026de0: lightning, fireballs, then the sword
        let Some(b) = self.box9(e) else { return false }; let z = self.p.z; if let Some(l) = &self.ti.bolt { if let Some(n) = l.iter().take(self.ti.reach).position(|q| { let (x, y) = (q.x as f64, q.y as f64); overlap(Some([x - 8.0, y - 8.0, z - 16.0, x + 8.0, y + 24.0, z + 16.0]), Some(b)) }) { self.ti.reach = n + 1; return true; } }
        let f = self.ti.shots.iter().copied().find(|q| { let q = &self.o[*q]; q.x >= b[0] && q.x <= b[3] && q.y >= b[1] && q.y <= b[4] && q.z >= b[2] && q.z <= b[5] });
        if let Some(f) = f { if self.o[f].kind == 5.0 { self.fire_out9(f); } else { self.o[f].gone = true; } return true; } if overlap(self.ti.blow, Some(b)) { self.sfx(0x6010, NOWHERE); return true; } false
    }
    fn drop9(&mut self, x: f64, y: f64, z: f64, bits: i32) { // Item_Drop 100131c0: low four bits are the item, 0xe0 its side, 0x200 a steady 3 dots
        let given = self.ti.given; let s = &mut self.stat; let mut n = bits & 15; if n == 4 && (s.lives >= 9 || given > if self.difficulty != 0 { 0 } else { 1 }) { n = 3; } if n == 4 { self.ti.given += 1; }
        if n == 9 { n = if self.ti.vase < 5 { self.ti.vase += 1; 3 + self.ti.vase } else { 2 }; if n > 4 && s.vases >> (n - 5) & 1 != 0 { n = 2; } } if n == 10 && s.max >= 255 { n = 3; } let id = ITEM.get(n as usize).copied().unwrap_or(0); if id == 0x18 || id == 0x19 { s.total += 1; }
        let top = some(0x500, 256); let side = if bits & 0xe0 != 0 { if (bits & 0xe0) >> 6 != 0 { -1.0 } else { 1.0 } } else { 0.0 }; let a = self.t.u32((0x10052b94 + n * 8) as u32); let vx = side * if bits & 0x200 != 0 { 3.0 } else { some(128, 512) }; let g = (0x4000 + rand(0x1000)) as f64 / F;
        self.make_fx(Ent { x, y, z: (i(z + 64.0) & !127) as f64, ty: 0x2000 | id, pick: id as f64, a, bank: 2, left: 0.0, thrown: 250.0, vx, vy: -top, top, g, ..Default::default() });
    }
    fn aim_drop(&mut self, e: Id, n: i32) { let q = &self.o[e]; let x = q.scr.map_or(0.0, |s| s[0]); let (a, b, c) = (q.x, q.y - 32.0, q.z); self.drop9(a, b, c, n | if x < 41.0 { 0x20 } else if x > 200.0 { 0x240 } else { 0 }); } // 1003c410
    fn maybe_drop(&mut self, e: Id) { let n = rand(0x8000); if n < 0x3000 { self.aim_drop(e, if n < 0x800 { 3 } else { 1 }); } } // 1003c490
    fn item9(&mut self, e: Id) { // placed items and letters (10012d80), thrown items (10013570)
        let dead = self.p.state == "dead"; let thrown = self.o[e].thrown.t(); let hit = !thrown && self.touch9(e, None);
        if hit && !dead { let n = self.fx.len(); self.take(e); self.use9(e); let f = self.fx.get(n).copied(); self.fx.truncate(n); let at = self.ti.pool[2].iter().position(|q| *q == Some((e, false))); if let (Some(f), Some(at)) = (f, at) { self.o[f].frame = self.o[e].frame; self.ti.pool[2][at] = Some((f, false)); } return; } // the item itself turns into the flash, which starts in the next tick
        if !thrown { if !hit && self.away9(e, 256.0, f64::INFINITY) { self.o[e].gone = true; } let q = &mut self.o[e]; q.halo = q.i as f64; self.step(e); return; }
        self.step(e); let speed = self.ti.speed; let q = &mut self.o[e]; q.halo = q.i as f64;
        if q.vy < 0.0 { q.vx = js::sign(q.vx) * (q.vx.abs() - 1.0 / 16.0).max(0.0); q.vy = (q.vy + q.g).min(0.0); } else { q.vy = (q.vy + q.g).min(q.top); } // 1002bc50, 1002b4c0: falls no faster than it rose
        q.x += speed + q.vx; q.y += q.vy; let vy = q.vy; let (x, y, z) = self.at(e); if vy < -2.0 || vy < 0.0 && self.tick & 3 == 0 { for n in [0, 1] { let x = x + rand(12) as f64 - 6.0; self.spark9(x, y + 2.0, z, n, 0x100535b0); } }
        if self.touch9(e, None) { if !dead { self.take(e); } return; } self.o[e].thrown -= 1.0; if self.o[e].thrown == 0.0 { self.effect(x, y - 16.0, z, 0x11); self.settle9(); self.o[e].gone = true; } else if self.away9(e, 256.0, f64::INFINITY) { self.o[e].gone = true; }
    }
    /// Its place on the map stays empty from now on
    fn use9(&mut self, e: Id) { if let Some(q) = self.ti.spots.iter_mut().find(|q| q.live == Some(e)) { q.used = true; } }
    fn spark9(&mut self, x: f64, y: f64, z: f64, drift: i32, a: u32) { let turn = rand(1024) as f64; self.make_fx(Ent { ty: 0x2010, x, y, z, a, drift: drift as f64, sway: 0.0, bank: 2, left: 0.0, temp: true, mix: ADD, lit: 128.0, turn, ..Default::default() }); } // effect 16: 10012a10
    fn sparkle9(&mut self, e: Id) { let q = &mut self.o[e]; q.y += q.drift; q.turn += 4.0; q.sway += 1.0; q.x += match i(q.sway) & 15 { 2 => 2.0, 4 => 1.0, 10 => -2.0, 12 => -1.0, _ => 0.0 }; q.lit = (q.lit - 12.0).max(1.0); self.single9(e); } // 10012b00
    fn post9(&mut self, e: Id) { // 100139f0; the flame that is lit gives off sparks
        const LIT: u32 = 0x10053370; let own = self.o[e].check == self.checkpoint as f64; let flat = |b: Option<Box6>| b.map(|b| [b[0], b[1], 0.0, b[3], b[4], 0.0]); /* 1002a4d0: at any depth */ let mut a = 0; if self.o[e].a != LIT { if own || overlap(flat(self.ti.me), flat(self.box9(e))) { self.checkpoint = self.o[e].check as i32; self.sfx(0x28, NOWHERE); a = LIT; } } else if !own { a = 0x100533c8; } if a != 0 { let q = &mut self.o[e]; q.a = a; q.i = 0; q.left = 0.0; }
        self.step(e); if self.away9(e, 320.0, f64::INFINITY) { self.o[e].gone = true; } if self.o[e].check != self.checkpoint as f64 { return; }
        let [x, y] = self.spot(e); let z = self.o[e].z; let s = |g: &mut Self, n: i32, r: i32, a: u32| { let x = x + rand(r) as f64; let y = y + rand(r) as f64; g.spark9(x, y, z, n, a); }; s(self, 2, 5, 0x100535b0); if self.tick & 1 != 0 { s(self, 0, 2, 0x100535a8); s(self, 1, 5, 0x100535b0); }
    }
    // ---- Hercules on Pegasus ----
    pub fn titans_tick(&mut self, k: &Keys) {
        if self.stat.over != Over::No { return; } self.keys = *k; self.tick += 1; if self.tick == 0 { self.ti.lives = self.stat.lives; } if self.ti.calm != 0 { self.ti.calm -= 1; } self.ti.swayed = self.ti.sway; self.settle9(); self.ti.scr = self.place9(self.p.px(), self.p.py(), self.p.z);
        for e in self.ents.clone() { let q = &self.o[e]; if q.frame != 0 && (!q.sx.is_nan() || q.z - self.cam.z >= 32.0) { let s = if q.sx.is_nan() { self.place9(q.x, q.y, q.z) } else { [q.sx.floor(), q.sy.floor()] }; self.o[e].scr = Some(s); } } /* +0xc, as last drawn */ self.follow9(); // before everything that moves, 10020300
        self.near9(-256.0, 576.0, true); self.list9(); self.ti.aims = self.ents.iter().copied().filter(|e| self.o[*e].homing).collect();
        if self.ti.safe != 0 { self.ti.safe -= 1; } self.dial_tick(k); if self.stat.quick != 0 { self.stat.quick -= 1; } self.fly9(k); if self.steer9(k) { return; } // a new life has begun
        self.name_tick(); self.ti.me = self.body(0); self.ti.blow = if self.p.state == "dead" { None } else { self.body(1) }; self.settle9(); self.ti.shots = self.ti.pool[1].iter().flatten().filter(|(e, s)| !s && !self.o[*e].gone && self.o[*e].kind.t()).map(|(e, _)| *e).collect(); // start of 10025d00
        // 1003af20: the point that the view follows. It moves on by itself and holds Hercules within -112..160
        let q = &mut self.ti; q.rain.x = q.x; q.rain.y = q.y; q.x += q.speed; if q.dolly != 0.0 { let d = js::sign(q.dolly) * 2.0; q.z += d; q.dolly -= d; } let (x, ty) = (q.x, q.y); self.p.x = js::round((self.p.x / F).min(x + 160.0).max(x - 112.0) * F); let y = self.p.y / F; self.ti.y = ty.min(y + 160.0).max(y).min(self.curve9(1, x) - 16.0);
        for q in 0..3 { if q == 1 && self.ti.bolt.is_some() { self.bolt_shape9(); } for n in POOL[q].0..POOL[q].1 { if let Some((e, false)) = self.ti.pool[q][n] { if !self.o[e].gone { self.move9(e); self.settle9(); } } } }
        self.list9(); let o = &self.o; self.ti.traces.retain(|q| !o[q.0].gone); self.ti.wing_key = self.ti.depth - 2.0; self.ti.depth = ((self.p.z - self.cam.z) / 2.0).floor(); self.rain9();
        let s = &mut self.stat; for _ in 0..2 { s.shown += (s.health - s.shown).signum(); } for _ in 0..3 { s.shown_max += (s.max - s.shown_max).signum(); }
    }
    fn move9(&mut self, e: Id) {
        let cx = self.cam.x; let q = &mut self.o[e]; if !q.sx.is_nan() { q.x = cx; }
        if !q.pick.is_nan() { self.item9(e); } else if !q.check.is_nan() { self.post9(e); } else if !q.drift.is_nan() { self.sparkle9(e); } else if q.kind.t() { self.fire_fly9(e); } else if known(q.ty) && !q.puff { self.act9(e); } else if self.single9(e) && self.o[e].once || self.o[e].frame == 0 && self.ti.traces.iter().any(|q| q.0 == e) { self.o[e].gone = true; }
        if self.o[e].gone && self.o[e].done { self.use9(e); }
    }
    fn fly9(&mut self, k: &Keys) { // 100377f0, held between the two lines by 10037770
        if self.p.state == "dead" && self.o[self.ti.hero].anim != 8.0 { self.p.x -= 2.0 * F; self.p.y += 3.0 * F; return; } let speed = self.ti.speed; let (mut vx, mut vy) = (self.p.vx / F, self.p.vy / F);
        if k.down && vy < 7.5 { vy += 2.0; } if k.up && vy > -7.5 { vy -= 2.0; } let (x, y) = (self.p.x / F, self.p.y / F); self.p.y = y.min(self.curve9(1, x) - 64.0).max(self.curve9(0, x)) * F; if if vy < 1.0 / F { !k.down } else { !k.up } { vy = js::sign(vy) * (vy.abs() - 1.0).max(0.0); }
        if k.right && vx < speed + 7.5 { vx += 2.0; } if k.left && vx > speed - 7.5 { vx -= 2.0; } if if vx > speed { !k.left } else { !k.right } { vx = if vx > speed { speed.max(vx - 1.0) } else { speed.min(vx + 1.0) }; } let p = &mut self.p; p.vx = vx * F; p.vy = vy * F; p.x += p.vx; p.y += p.vy;
    }
    fn go9(&mut self, state: &'static str, n: i32) { self.p.state = state; self.hero_anim9(n); }
    fn hand9(&self) -> [i32; 2] { [self.p.px() as i32 + 52, self.p.py() as i32 - 20] }
    /// 100379e0; p.weapon: 0 sword, 1 lightning, 2 fireball, 3 and 4 do nothing on this level. True: a new life has begun
    fn steer9(&mut self, k: &Keys) -> bool {
        let (hero, horse, wings) = (self.ti.hero, self.ti.horse, self.ti.wings); let end = self.pair_step(hero); self.p.frame = self.o[hero].frame;
        match self.p.state {
            "fly" => if k.sword { match self.p.weapon { 0 => self.go9("sword", 2), 1 => self.go9("aim", 3), 2 => self.go9("hurl", 6), _ => {} } },
            "dead" => { if end && self.ti.end == 2 { self.fade = 1; self.sfx(-0x800, NOWHERE); } if end { let n = self.ti.end; self.ti.end -= 1; if n < 1 { let s = &mut self.stat; s.deaths += 1; if s.lives < 1 { s.over = Over::Lost; } else { s.health = 128; self.titans_start(); return true; } } } }
            "hurt" => if end { self.go9("fly", 0); self.ride9("fly"); self.ti.safe = 15; },
            "sword" | "lower" => if end { self.go9("fly", 0); self.o[hero].i = (self.o[wings].i - 1).max(0); }, // 100372b0 keeps the seat in step with the wings
            "aim" => if end { self.go9("bolt", 4); self.ti.bolt = Some(vec![]); self.ti.wave0 = 1; self.drain9(1); self.ti.from = self.hand9(); },
            "bolt" => if !k.sword || self.p.weapon != 1 { self.go9("lower", 5); self.unbolt9(); } else { self.drain9(1); self.ti.from = self.hand9(); },
            "hurl" => if end { self.go9("hurled", 7); self.fire_start9(); self.drain9(12); },
            "hurled" => if end { self.go9("lower", 5); }, _ => {}
        }
        if self.single9(horse) && self.p.state == "dead" && self.o[horse].a == BODY.die { let q = &mut self.o[horse]; q.a = FALL; q.i = 0; self.single9(horse); } if self.p.state != "dead" { self.single9(wings); } false
    }
    fn drain9(&mut self, n: i32) { let w = self.p.weapon; let a = &mut self.stat.ammo[w as usize]; *a -= n; if *a < 1 { *a = 0; self.p.weapon = 0; if w == 1 { self.unbolt9(); } } }
    fn unbolt9(&mut self) { if self.ti.bolt.take().is_some() { self.sfx(-0x26, NOWHERE); } } // 1001a410; the drain is 100371a0, 10019f50
    fn wound9(&mut self, cls: i32) { // 10037e30
        if self.p.state == "dead" || self.ti.safe != 0 { return; } self.unbolt9(); if self.p.state == "hurt" { return; }
        self.stat.health -= self.t.u16((0x10055348 + (cls + self.difficulty * 8) * 4) as u32); if self.stat.health < 1 { return self.fallen9(); } let s = 0x6278 + rand(2); self.sfx(s, NOWHERE); self.go9("hurt", 1); self.ride9("hurt");
    }
    fn fallen9(&mut self) { let s = &mut self.stat; s.health = 0; if !s.endless { s.lives -= 1; } self.sfx(0x601c, NOWHERE); self.p.state = "dead"; self.ti.end = 3; self.hero_anim9(8); self.ride9("die"); } // 10037080
    fn follow9(&mut self) { // camera flags 0x5e: two steps per tick, by way of the tables that other levels use too
        let t = self.t.clone(); let ease = |tab: u32, d: f64| { let mut n = 0; while n < 20 && (t.u16(tab + n * 2) as f64) < d.abs() { n += 1; } if d < 1.0 { -(n as i32) } else { n as i32 } }; let (tx, ty, tz) = (self.ti.x.trunc(), self.ti.y.trunc(), self.ti.z); let c = &mut self.cam;
        for k in 0..2 { c.x += ease(0x1005e058, (tx - c.x) * 2.0 + 60.0) as f64; let n = ease(0x1005e0a8, (tz - 320.0 - c.z) * 2.0); c.z += n as f64; if !(k != 0 && n & 1 != 0) { c.y += ease(0x1005e080, (ty - c.y) * 4.0 - 272.0) as f64; } }
        let a = &self.map.areas[0]; c.x = c.x.min((a.w * 64 - 160) as f64).max(160.0); c.y = c.y.min((a.h * 64 - 64) as f64).max(124.0);
    }
    // ---- lightning and fireball ----
    /// Pieces of 16 dots, each turned a little against the one before
    fn line9(&self, a: i32, bends: &[i32; 20]) -> Vec<[i32; 3]> { let [mut x, mut y] = self.ti.from; let mut a = a; bends.iter().enumerate().map(|(n, w)| { a -= w; if n != 0 { x += self.sine(a - 0x200) * 2 >> 12; y -= self.sine(a - 0x100) * 2 >> 12; } [x, y, a] }).collect() }
    fn bolt_shape9(&mut self) { // 1001a5a0. It runs after the actors, so what they touch is the shape of the tick before; the picture (100304f0) puts a piece one turn further than its box
        if self.ti.wave0 == 1 { let l = self.line9(0x2ff, &self.ti.bends.unwrap_or([0; 20])); let a = self.t.u32(self.d(0x28) + 4 * 8); let e = self.o.add(Ent { ty: 0x2004, a, bank: 2, left: 0.0, ..Default::default() }); self.ti.traces.push((e, l)); self.single9(e); self.fx.push(e); } // effect 4 (1001a950), to be seen for two ticks: it has the bends of the shot before
        let mut phase = self.tick * 128; let pace = (self.sine(self.tick * 16) * 0x7e >> 16) + 0xbc; let bends: [i32; 20] = std::array::from_fn(|_| { let v = self.sine(phase) * 36 >> 16; phase += pace; v }); self.ti.bends = Some(bends);
        let [mut x, mut y] = self.ti.from; let mut f = self.t.s16(0x100554f0 + 2 + ((self.ti.wave0 >> 1) % 8 * 2) as u32); self.ti.wave0 += 1; let mut l = vec![]; for [dx, dy, a] in self.line9(0x300, &bends) { l.push(Piece { dx, dy, a, x, y, f }); x += self.sine(a - 0x200) * 2 >> 12; y -= self.sine(a - 0x100) * 2 >> 12; f += 1; if f > 20 { f = 5; } } self.ti.bolt = Some(l); self.ti.reach = 20;
    }
    fn fire_start9(&mut self) { // 10019f50
        let a = self.t.u32(self.d(0x20) + 5 * 8); let p = &self.p; let e = self.make_fx(Ent { ty: 0x4005, kind: 5.0, x: p.x / F + 60.0, y: p.y / F - 24.0, z: p.z, a, bank: 2, left: 0.0, turn: 0.0, vx: 10.0, vy: 0.0, up: true, mix: ADD, lit: 224.0, flat: Some([0.0, 0.0]), order: self.ti.depth - 16.0, ..Default::default() }); self.o[e].prey = self.aim9(e); self.sounds.push(Sfx { id: 0x4811, at: Some(Who::Thing(e)), from: HERO }); // heard at him first, then it goes with the ball
    }
    fn aim9(&self, e: Id) -> Option<Id> { // 1002aea0
        let e = &self.o[e]; let (mut far, mut best) = (320.0, None); for &id in &self.ti.aims { let q = &self.o[id]; if (q.z.floor() - e.z).abs() >= 48.0 { continue; } let (x, y) = ((e.x.floor() - q.x.floor()).abs(), (e.y.floor() - q.y.floor()).abs()); let n = i(x.min(y)); let d = x.max(y) + (n >> 2) as f64 + (n >> 3) as f64; if d < far { far = d; best = Some(id); } } best
    }
    fn fire_fly9(&mut self, e: Id) { // 1001a0f0 with the homing of 1002b5e0, which tests both speeds against the limit for x; the burst is 1000ee70
        let i0 = self.o[e].i; self.single9(e); if self.o[e].kind != 5.0 { if self.away9(e, 132.0, 132.0) { self.o[e].gone = true; } return; } self.o[e].turn -= 128.0;
        if i0 != 0 && self.o[e].i != i0 { let a = self.t.u32(self.d(0x28) + 3 * 8); let (x, y, z) = self.at(e); let (turn, order) = (((self.tick & 7) << 7) as f64, self.ti.depth - 16.0); self.make_fx(Ent { ty: 0x2003, x, y, z, a, bank: 2, left: 0.0, puff: true, mix: ADD, lit: 160.0, turn, flat: Some([0.0, 0.0]), order, ..Default::default() }); }
        if let Some(q) = self.o[e].prey { if self.o[q].gone || !self.o[q].homing { self.o[e].prey = None; } } else { self.o[e].prey = self.aim9(e); } let q = self.o[e].prey; let b = q.and_then(|q| self.box0(q));
        if let Some(q) = q { // `dir`: it flies back
            let (qx, qy, _) = self.at(q); let mid = |a: f64, b: f64| a + (i(b - a) >> 1) as f64; let (gx, gy) = b.map_or((qx, qy), |b| (mid(b[0], b[3]), mid(b[1], b[4]))); let steer = |v: &mut f64, side: &mut bool, at: f64, goal: f64, more: f64, less: f64, max: f64| { *v += if if *side { goal <= at } else { goal >= at } { more } else { -less }; if *v < 0.0 { *v = 0.0; *side = !*side; } if *v > 15.0 { *v = max; } };
            let q = &mut self.o[e]; steer(&mut q.vx, &mut q.dir, q.x, gx, 0.625, 0.9375, 15.0); steer(&mut q.vy, &mut q.up, q.y, gy, 0.5, 0.625, 10.0);
        } else { let q = &mut self.o[e]; q.vx = (q.vx + 0.625).min(15.0); }
        let r = &mut self.o[e]; r.x += if r.dir { -r.vx } else { r.vx }; r.y += if r.up { -r.vy } else { r.vy }; let m = if q.is_some() { 256.0 } else { 64.0 }; if self.away9(e, m, m) { self.o[e].gone = true; }
    }
    fn fire_out9(&mut self, e: Id) { let a = self.t.u32(self.d(0x20) + 9 * 8); let q = &mut self.o[e]; q.kind = 9.0; q.a = a; q.i = 0; self.single9(e); } // 10030290
    // ---- the four titans in the background ----
    fn titan_start(&mut self, e: Id, y: f64, n: i32) -> bool { let first = self.o[e].ty == 40; if !first && self.ti.titan != 0.0 { self.o[e].gone = true; return false; } let q = &mut self.o[e]; screen(q, 400.0, y, 1211.0); q.st = 55.0; q.n = 0.0; self.play1(e, n); self.ti.titan = self.cam.x; if first { self.ti.quake = 0; } true }
    fn titan_next(&mut self, e: Id) { // 10037fe0, 100384c0, 10038ea0, 10039dc0
        let n = rand(0x8000); let ty = self.o[e].ty; if self.o[e].sx < 0.0 { let q = &mut self.o[e]; q.n = 0.0; q.st = 57.0; return self.play1(e, 1); } let mut go = |st: f64, a: i32| { self.o[e].st = st; self.play1(e, a); };
        if ty == 43 { if n < 0x2000 { go(46.0, 1); } else if n < 0x7000 { go(50.0, 2); let s = 0x257 + rand(4); self.sfx(s, NOWHERE); } else { go(52.0, 4); } return; }
        if n < 0x3000 { go(46.0, 1); } else if ty == 41 { if rand(0x8000) < 0x4000 { go(47.0, 2); } else { go(48.0, 3); } } else if n < 0x6000 { go(26.0, 2); } else { go(if ty == 40 { 13.0 } else { 49.0 }, 3); }
    }
    fn titan_gone(&mut self, e: Id) { self.ti.titan = 0.0; let q = &mut self.o[e]; q.gone = true; q.done = true; } // 10037fa0, 10038490
    fn shatter9(&mut self) { // 10036e90: the thrown rock breaks in front of the view
        let t = self.t.clone(); let (x, y, z) = (self.ti.x + 48.0, self.ti.y + 80.0, self.ti.z + 380.0); self.sfx(0x252, NOWHERE);
        for (rows, k, span, base, more, vz) in [(6, 1, 0x400, -0xc00, 0x180, -2.0), (12, 2, 0xc00, -0x200, 0x200, -1.0)] { for n in 0..rows { let o = |j: u32| (t.s16(0x100632b8 + n * 8 + j * 2) * k) as f64; let vx = (span / 2 - rand(span)) as f64 / 256.0; let vy = (base - rand(more)) as f64 / 256.0; let e = self.actor9(58, x + o(0), y + o(1), z + o(2), |q| { q.vx = vx; q.vy = vy; q.vz = vz; }); self.play1(e, n as i32 & 7); } } self.ti.quake = 1;
    }
    fn fireballs9(&mut self, e: Id, back: bool) { self.sfx(0x6a4e, NOWHERE); let (x, y, z) = self.at(e); for n in 0..3 { self.actor9(61, x, y - n as f64 * 80.0, z, |q| q.flip = back); } } // 10039b60
    // ---- rocks ----
    fn burst9(&mut self, e: Id) { // 10038880
        let t = self.t.clone(); self.sfx(0x242, e); let n = rand(0x8000); let (x, y, z) = self.at(e); for k in 0..12 { let o = |j: u32| t.s16(0x10063c80 + k * 8 + j * 2) as f64; let r = self.actor9(104, x + o(0), y + o(1), z + o(2), |_| {}); self.play1(r, n + k as i32 & 3); } self.settle9(); self.o[e].gone = true;
    }
    fn stone_hit(&mut self, e: Id) { if self.struck9(e) { self.o[e].vy = 0.0; self.maybe_drop(e); self.sfx(0x243, e); } else if self.touch9(e, Some(2)) { self.o[e].vy = 0.0; self.sfx(0x243, e); } } // 10039d40
    // ---- harpies and spies ----
    fn wing9(&mut self, e: Id, n: i32, make: impl Fn(&mut Ent, i32), z: f64) { self.o[e].left = n as f64; for k in 0..n { let z = z + self.p.z; let h = self.actor9(92, 0.0, 0.0, z, |q| q.of = Some(e)); make(&mut self.o[h], k); } }
    fn column9(&mut self, e: Id, y: f64, z: f64, prog: u32) { let x = self.o[e].x + 300.0; self.wing9(e, 6, |q, n| { q.x = x; q.y = y; q.st = 64.0; q.n = n as f64 * 8.0; q.prog = prog as f64; q.wait = 1.0 + n as f64 * 4.0; }, z); } // 1003b640, 1003b730, 1003b8b0
    fn level9(&mut self, e: Id) { let hy = self.p.y / F; let q = &mut self.o[e]; let d = q.y - hy; if d.abs() > 8.0 { q.y -= js::sign(d) * 2.0; } } // 1003c5c0
    fn program9(&mut self, e: Id) { // 1003c230: (ticks, command, value) numbers; negative ticks go straight on
        let q = &mut self.o[e]; if !q.wait.t() { return; } q.wait -= 1.0; if q.wait != 0.0 { return; } let t = self.t.clone(); let mut a = q.prog as u32;
        loop {
            let (w, c, v) = (t.s32(a), t.s32(a.wrapping_add(4)), t.s32(a.wrapping_add(8))); let q = &mut self.o[e]; q.wait = w as f64; if c == 0 { q.wait = 0.0; return; } a = a.wrapping_add(if c == 4 { 8 } else { 12 }); let f = v as f64 / F;
            match c { 5 => self.play1(e, v), 9 => a = v as u32, 10 => q.st = v as f64, 1 => q.vx = f, 2 => q.vy = f, 3 => q.vz = f, 6 => q.gx = f, 7 => q.gy = f, 8 => q.gz = f, _ => {} } if w >= 0 { break; }
        }
        self.o[e].prog = a as f64;
    }
    fn glide9(&mut self, e: Id) { let v = self.ti.speed / 2.0; let q = &mut self.o[e]; q.vx += q.gx; q.x += v + q.vx; q.vy += q.gy; q.y += q.vy; q.vz += q.gz; q.z += q.vz; let (x, up) = (q.x, q.vy < 0.0); let y = if up { self.curve9(0, x) } else { self.curve9(1, x) - 64.0 }; let q = &mut self.o[e]; q.y = if up { q.y.max(y) } else { q.y.min(y) }; } // 1003c330
    fn harpy_hit(&mut self, e: Id) { // 1003b200
        if !self.shot9(e) { return self.graze9(e); } let s = 0x25d + rand(2); self.sfx(s, e); self.maybe_drop(e); let r = self.d(0x20) + 42 * 8; let (a, bank) = (self.t.u32(r), self.t.u16(r + 6) & 255); let (x, y, z) = self.at(e); self.make_fx(Ent { ty: 0x402a, x, y, z, a, bank, left: 0.0, puff: true, once: true, size: 1.5, ..Default::default() });
        let q = &mut self.o[e]; q.homing = false; q.st = 35.0; q.vy = 0.0; self.play1(e, 1); let Some(o) = self.o[e].of else { return }; if self.o[o].left == 1.0 { let n = self.ti.cycle.map_or(0, |n| (n + 1) % 10); self.ti.cycle = Some(n); let n = self.t.s32((0x100655a8 + n * 4) as u32); self.aim_drop(e, n); } self.o[o].left -= 1.0; // 1003c460: the last of a group leaves the next item of a list, whose counter 100655a4 starts at -1
    }
    fn spy_hit(&mut self, e: Id) { // 1003bcb0
        if self.o[e].st == 34.0 { return self.graze9(e); } if !self.shot9(e) { return; } let s = 0x264 + rand(2); self.sfx(s, e); let (x, y, z) = self.at(e); self.drop9(x, y, z, 0x241); self.o[e].vy = 0.0; self.play1(e, 2); let q = &mut self.o[e]; q.st = 36.0; q.hp -= 1.0; if q.hp < 1.0 { let (x, y, z) = self.at(e); self.drop9(x, y, z, 0x24a); self.drop9(x + 32.0, y - 40.0, z, 0x243); let q = &mut self.o[e]; q.st = 35.0; q.vy = -8.0; }
    }
    // ---- rain: actor 56 (1003a390, 1003a340) ----
    fn rain9(&mut self) { let r = &mut self.ti.rain; if !r.on { r.wind = 0; r.count = 10; return; } r.wind += (r.goal - r.wind).signum() * (r.goal - r.wind).abs().min(2); r.count -= 1; if r.count < 1 { r.count = rand(16) + 1; r.goal = self.t.s32(0x10064478 + rand(8) as u32 * 4); } for k in 0..4 { r.drops[((k + self.tick * 8) % 224) as usize] = drop9(); } }
    fn rain_draw9(&mut self) { // 10002920, header 100644d0: thin triangles from each drop up to the top edge; the third corner's height is never written, so it stays 0. 100027a0 cuts the 224 of the header to 20 and turns them slowly
        let q = &self.ti.rain; if !q.on { return; } let wind = q.wind; let part = Part { v: q.drops[..20].to_vec(), f: vec![], off: [0; 3], ex: vec![] }; let pose = Pose { x: q.x + 32.0, y: q.y + 32.0, z: self.p.z, size: 2.25, ay: self.tick as f64 / 8.0, ..Default::default() }; let light = 0x40 * self.r.dusk >> 7;
        let roll = i(self.tick as f64) * 12; let px = (0..256).map(|y: i32| { let k = (y - roll & 255) >> 1; let n = (k / 42).min(2); let q = k - n * 42; if q < 4 && self.t.u32(0x1006449c + ((n * 4 + q) * 4) as u32) != 0 { 255 } else { 0 } }).collect(); let s = Rc::new(Pic::new(1, 256, px)); // 10002500, 10002ac0: three dashes of light
        for (n, q) in self.r.points(&part, &pose, None).into_iter().enumerate() { let Some(q) = q else { continue }; if q[1] <= 0.0 { continue; } let x = js::round(q[0]); let c = n as i32 * 68 % 171; let x1 = x - (q[2] / 1024.0).trunc() + 2.0; let s = s.clone(); self.r.list.push((q[2] / 2.0, Item::Draw(Box::new(move |r| { r.ras.poly(&[[x, q[1]], [x1, q[1]], [x + wind as f64, 0.0]], &[[0, c + 85], [0, c + 85], [0, c]], &Tex::Pic(s), &[], 1, 0, light, 0, H); })))); }
    }
    // ---- picture ----
    fn strips9(&mut self) { // 1003c600: far, middle and near land, 512 dots round
        let m = self.map.clone(); let v = m.c.vram.borrow(); let x0 = self.cam.x; const P: usize = 65536; for (div, y0, h, at) in [(12.0, 0, 128, [0, 0x8000]), (6.0, 112, 80, [14 * P, 15 * P]), (3.0, 152, 88, [14 * P + 0x8000, 15 * P + 0x8000])] { let x0 = i((x0 / div).floor()); for y in 0..h { for x in 0..320 { let u = (x as i32 + x0 & 511) as usize; let c = v[at[u >> 8] + y * 256 + (u & 255)]; if c != 0 { self.r.ras.px[(y0 + y) * 320 + x] = c; } } }
            if hd::on() { const K: usize = hd::K; m.c.hd(&self.pal.rgb, |v| hd::draw(|c| for y in 0..h { let mut x = 0; while x < 320 { let u = (x + x0 & 511) as usize; let n = (256 - (u & 255)).min(320 - x as usize); for k in 0..K { let at = (at[u >> 8] & !0xffff) * K * K + (((at[u >> 8] >> 8 & 255) + y) * K + k) * 256 * K + (u & 255) * K; c.row(x, (y0 + y) * K + k, &v[at..at + n * K]); } x += n as i32; } })); }
        }
    }
    pub fn titans_draw(&mut self) -> Vec<u8> {
        let (c, z) = (self.cam, self.p.z); let (x, y) = (self.p.x / F, self.p.y / F); self.r.begin(View { x: c.x, y: c.y + self.ti.swayed, z: c.z, cy: 128.0, py: self.p.py(), pz: z }); self.strips9(); let tint = self.r.tint(); let lit = |v: f64| Some((tint * if v.t() { i(v) } else { 128 } >> 7) as f64); self.r.world(); // 100311a0: light of the level times +0x4a, seen on blended things only
        // Sprites_Build 10003a50: at one depth effects lie under objects, those under actors and Hercules; the first place lies on top, and models over everything
        let glow = |v: f64, turn: f64| Look { lit: lit(v), sy: Some(1.0), ang: turn, ..Default::default() }; let (b2, b48) = (self.bank(2), self.bank(48)); let of = |b: &Option<Rc<Bank>>, n: i32| b.as_ref().and_then(|b| b.frame(n)); let list: Vec<Id> = self.ents.iter().rev().copied().collect();
        for part in 0..3 {
            if part == 1 { // Hercules' horse and lightning
                let card = Look { flat: Some([0.0, 0.0]), ..Default::default() }; let f = of(&b48, self.o[self.ti.wings].frame); if f.is_some() { self.r.sprite(f, x, y, z, false, 1.0, None, card.clone()); if let Some(q) = self.r.list.last_mut() { q.0 = self.ti.wing_key; } } self.r.sprite(of(&b48, self.o[self.ti.horse].frame), x, y, z, false, 1.0, None, card);
                for q in self.ti.bolt.iter().flatten() { for _ in 0..2 { self.r.sprite(of(&b2, q.f), q.dx as f64, q.dy as f64, z, false, 1.0, Some(1), glow(224.0, q.a as f64)); } } // the lightning is laid on twice, 100304f0
            }
            if part == 2 { let h = self.o[self.ti.hero].frame; let own = Look { sy: Some(1.0), ..Default::default() }; self.r.sprite(of(&b48, h), x, y, z, false, 1.0, None, own.clone()); if h > 83 && h < 89 && self.o[self.ti.hero].anim == 2.0 { self.r.sprite(of(&b48, h + 44), x, y, z, false, 1.0, Some(1), own); } }
            for &id in &list {
                let e = &self.o[id]; if part != if e.bank == 0 { 2 } else { (e.ty < 0x2000) as i32 } { continue; }
                if let Some(q) = self.ti.traces.iter().find(|q| q.0 == id) { for (n, q) in q.1.iter().enumerate() { for _ in 0..2 { self.r.sprite(of(&b2, e.frame + (n as i32 & 1)), q[0] as f64, q[1] as f64, z, false, 1.0, Some(1), glow(224.0, q[2] as f64)); } } continue; }
                if let Some((a, n, ..)) = cloud(e.ty) { let (s, k) = (self.sin9(e.ay), self.sin9(e.ay + 256.0)); for n in 0..n { let q = a + n * 16; let at = |k: u32| self.t.s32(q + k) as f64 / F; let (dx, dz, f) = (at(0), at(8), self.t.s16(q + 12)); if f > 0 { let mix = match self.t.u16(q + 14) & 7 { 5 => Some(1), 4 => Some(0), 7 => Some(3), _ => None }; for _ in 0..2 { self.r.sprite(of(&b48, f), e.x + dx * k + dz * s, e.y + at(4), e.z + dz * k - dx * s, false, 1.0, mix, Look { sy: Some(1.0), ..Default::default() }); } } } continue; } // 100304f0
                if e.frame == 0 || e.gone { continue; } if e.bank == 0 { if !e.st.is_nan() { if let Some(m) = self.map.c.model(e.frame) { self.r.solid(&m, &Pose { mirror: false, ..Self::pose(e) }, None, None, None); } } continue; } let Some(f) = self.frame_of(e.bank, e.frame) else { continue };
                let hot = power(e.pick); let mix = if hot { Some(1) } else if e.mix.is_nan() { None } else { Some(e.mix as i32) }; let l = lit(if hot { 160.0 } else if e.lit.t() { e.lit } else { e.glow }); let turn = or(e.turn, 0.0); let size = or(e.size, 1.0);
                if !e.sx.is_nan() { self.r.list.push((e.order, Item::Sprite(Sprite { sp: f, p: [e.sx, e.sy, 320.0], at: [0; 3], mirror: e.flip, size, mix, look: Look { ang: turn, ..Default::default() }, light: l.map_or(128, i) }))); }
                else { let n = self.r.list.len(); self.r.sprite(Some(f), e.x, e.y, e.z, e.flip, size, mix, Look { flat: e.flat, ang: turn, lit: l, sy: Some(size), ..Default::default() }); if !e.order.is_nan() { if let Some(q) = self.r.list.get_mut(n) { q.0 = e.order; } } }
                if hot && !e.halo.is_nan() { let f = of(&b2, self.t.s16((0x100534d0 + i(e.halo) * 2) as u32)); self.r.sprite(f, e.x, e.y, e.z, false, 1.0, Some(1), Look { sy: Some(1.0), ..Default::default() }); } // glow behind a power item (10013570)
            }
        }
        if self.ti.wing_key.is_nan() { let k = if self.checkpoint == 1 { 0.0 } else { 80.0 }; for q in &mut self.r.list { q.0 = k; } } // before the first tick of a life only Hercules is there and js/ has no depth for the wings yet; this is where its sort leaves him: at his depth, at checkpoint 1 over everything
        self.rain_draw9(); self.r.end(); let mut px = self.r.ras.px.clone(); self.hud(&mut px); self.dials9(&mut px); self.name_draw(&mut px); px
    }
    fn dial_tick(&mut self, k: &Keys) { // 10012040: twelve pictures from one face to the next; the weapon only changes while its dial rests
        let t = self.t.clone(); let spin = |v: i32, goal: i32, up: bool| { if v == goal { return v; } let v = v + if up { 1 } else { -1 }; if v % 12 != 0 { v } else { goal + if up { -5 } else { 6 } } }; let steps = |v: i32| (v + 7 >> 4).min(16); let q = &mut self.ti; let s = &self.stat;
        if s.lives > q.lives && q.wait > 10 { q.wait = 10; } q.wait -= 1; if q.wait == 0 { q.left_up = s.lives > q.lives || q.left_goal == 125; q.left_goal = if q.left_up { t.s16((0x10055330 + s.lives * 2) as u32) } else { 125 }; q.lives = s.lives; q.wait = 127; }
        let rest = self.p.state != "dead" && q.right % 12 == 5; if rest && (k.weapon || k.prev) { let old = self.p.weapon; q.right_up = k.prev; let mut w = old; loop { w = (w + if k.prev { 4 } else { 1 }) % 5; if w == 0 || s.ammo[w as usize] != 0 { break; } } self.p.weapon = w; if w != old { self.sfx(0x27, NOWHERE); } }
        let w = self.p.weapon; let q = &mut self.ti; if rest { q.right_goal = t.s16((0x10055310 + w * 2) as u32); }
        q.beat += 1; if q.beat & 1 != 0 { q.left = spin(q.left, q.left_goal, q.left_up); } q.right = spin(q.right, q.right_goal, q.right_up);
        let d = if w != 0 { steps(self.stat.ammo[w as usize]) } else { 16 } - steps(q.gauge); if d < 0 { q.gauge = (q.gauge - 16).max(0); } else if d > 0 { q.gauge = if q.gauge + 16 > 254 { 255 } else { q.gauge + 16 }; }
    }
    fn dials9(&self, px: &mut [u8]) { // 10032bd0: the right dial shows the weapon, its bolt fills with what is left of the power; the left dial shows Hercules and the number of lives in turn
        let mut put = |x: i32, y: i32, u: i32, v: i32, w: i32, h: i32| { crate::hd::parts(&self.panel, &self.pal.rgb, &[[x, y, u, v, w, h]], crate::hd::SOLID); for j in 0..h { for k in 0..w { let c = self.panel.or0(((v + j) * 256 + u + k) as usize); if c != 0 { px[((y + j) * 320 + x + k) as usize] = c; } } } };
        let (a, b) = (self.icon(self.ti.right), self.icon(self.ti.left)); put(0x103, 0x17, a[0], a[1], 24, 24); put(0x2b, 0x17, b[0], b[1], 24, 24); let h = self.ti.gauge * 18 >> 8; if h != 0 { put(0x116, 0x27 - h, 200, 18 - h, 24, h); }
    }
}
fn drop9() -> [i32; 3] { let x = 120 - rand(240); [x, 0, 60 - rand(120)] }
