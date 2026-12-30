//! Training: Phil, target groups with their gates, traps, bridges, target ranges; statues of Training and Thebes; dropped items.
//! Handlers and tables are those of ENG1.DLL; speeds are px per tick (30 ticks a second).
use super::foes::lane;
use super::*;

const ZONES: u32 = 0x10065678; // Training's sections (x limits, 12 bytes each)
const SCRIPT: u32 = 0x10065750; // Phil's script (3 numbers a line)
const N: f64 = f64::NAN;
/// What Phil has seen and where he stands
#[derive(Clone)]
pub struct Coach { pub zone: f64, pub mine: f64, pub own: f64, pub score: i32, pub hurts: i32, pub knocks: i32, pub bored: f64, pub quiet: i32, pub t: [i32; 3], pub s: [i32; 3], pub b1: i32, pub b2: i32, pub lever: i32, pub lever2: i32, pub need: i32, pub turning: i32, pub gear: i32, pub hum: i32, pub opened: bool, pub group: Option<Id>, pub gate: Option<Id>, pub winch: f64, pub handle: f64 }
impl Default for Coach { fn default() -> Self { Coach { zone: 255.0, mine: 0.0, own: N, score: 0, hurts: 0, knocks: 0, bored: 0.0, quiet: 0, t: [0; 3], s: [10; 3], b1: 0, b2: 0, lever: 0x66, lever2: 0x83, need: 0, turning: 0, gear: 0, hum: 0, opened: false, group: None, gate: None, winch: N, handle: N } } }
/// gate_st: states of the gates, kept over a life; places: pots and gates by section
#[derive(Default)]
pub struct State { pub coach: Option<Coach>, talk: i32, angry: i32, gate_st: HashMap<i32, f64>, paid: Vec<f64>, ranges_done: i32, lives_dropped: i32, vase_next: i32, places: Option<[HashMap<i32, Id>; 2]> }

/// Target groups: child that must be beaten, how far the reward sinks with the score and when all are beaten, own height shift, x shift
fn group_of(id: i32) -> Option<[f64; 5]> { Some(match id { 0x32 => [48.0, 64.0, 128.0, 128.0, 0.0], 0x33 => [48.0, 64.0, 160.0, 0.0, -2.0], 0x35 => [42.0, 64.0, 96.0, 0.0, 0.0], 0x39 => [58.0, 80.0, 128.0, 0.0, 0.0], 0x3e => [77.0, 64.0, 96.0, 0.0, 0.0], _ => return None }) }
/// Groups whose parts have handlers of their own
pub fn has_kids(level: i32, ty: i32) -> bool { match level { 1 => [0x32, 0x33, 0x35, 0x39, 0x3e, 0x3f, 0x41, 0x44, 0x45, 0x46, 0x47, 0x49, 0x4e].contains(&ty), 5 => ty == 0x49, _ => false } }
const LANES: [f64; 4] = [1.0, 2.0, 4.0, 3.0]; // depth texture row of the four rolling targets (100686c0)
/// Flying pieces, per axis: max speed (1/256), its spread, pull (1/65536), its spread; part: sideways they start with a part of the limit
struct Fling { x: [i32; 4], y: [i32; 4], z: [i32; 4], part: f64 }
const PIECE: Fling = Fling { x: [0x300, 0x200, 0x6000, 0x1000], y: [0x800, 0x200, 0x8000, 0x2000], z: [0x300, 0x200, 0x6000, 0x1000], part: 2.0 };
fn sin(a: f64) -> f64 { js::sin(a * std::f64::consts::PI / 512.0) } // full circle = 1024
pub fn frac(base: i32, span: i32) -> f64 { (base + rand(span)) as f64 / F }

impl Play {
    fn coach(&mut self) -> &mut Coach { self.pr.coach.get_or_insert_with(Coach::default) }
    // ---- movement with a speed, a limit and two pulls per axis (1002b4c0, 1002bc50) ----
    pub fn glide(&mut self, e: Id) {
        let q = &mut self.o[e]; let go = |a: &mut Option<[f64; 4]>, back: bool| a.as_mut().map_or(0.0, |a| { a[0] = (a[0] + a[2] - a[3]).max(0.0).min(a[1]); if back { -a[0] } else { a[0] } });
        q.x += go(&mut q.mx, q.dir); q.y += go(&mut q.my, q.up); q.z += go(&mut q.mz, q.near);
    }
    /// 1 = touched the ground, 3 = and lies still. 1002bc50; with keep 1002bd20, where the way sideways is not halved
    pub fn bounce(&mut self, e: Id, keep: bool) -> i32 {
        self.glide(e); let q = &mut self.o[e]; let Some(my) = &mut q.my else { return 0 }; if my[0] == 0.0 { my[2] = my[3]; my[3] = 0.0; q.up = false; if let Some(m) = &mut q.mx { m[3] = m[2]; m[2] = 0.0; } } if q.up { return 0; } q.vy = my[0]; if !self.try_land(e, keep) { return 0; }
        let q = &mut self.o[e]; let my = q.my.as_mut().unwrap(); my[3] = my[2]; my[2] = 0.0; my[0] = (my[0] * F / 2.0).floor() / F; let still = my[0] == 0.0; q.up = true; if let Some(m) = &mut q.mx { if !keep { m[1] /= 2.0; } m[2] = m[3]; m[3] = 0.0; } if let (Some(m), false) = (&mut q.mz, keep) { m[1] /= 2.0; } if still { 3 } else { 1 }
    }
    /// 1002a9e0 and 1002aa30: it was not to be seen in the last picture, and its place there lies so far outside; never in the first four ticks of a life (10071376). What has no picture asks for its place now (1002ae50). dy NaN = only sideways
    pub fn off(&mut self, e: Id, dx: f64, dy: f64) -> bool { let q = &self.o[e]; let a = if q.frame != 0 && !q.hide { if q.unseen == Some(true) { q.drawn_at } else { None } } else { let (x, y, z) = (q.x, q.y, q.z); self.spot_at(x, y, z) }; self.outside(a, dx, dy) }
    pub fn off_at(&mut self, e: &Ent, dx: f64, dy: f64) -> bool { let a = self.spot_at(e.x, e.y, e.z); self.outside(a, dx, dy) }
    fn outside(&self, a: Option<P3>, dx: f64, dy: f64) -> bool { self.life_start == 0 && a.is_some_and(|a| a[0] + dx < 0.0 || a[0] - dx > 319.0 || !dy.is_nan() && (a[1] + dy < 0.0 || a[1] - dy > 239.0)) }
    pub fn aim_now(&mut self) { let mut v = self.view(); v.y += self.sway.floor(); self.r.aim(v); } // World_SelectVisible comes before the things move, 10020300
    /// 10032300: nothing is worked out for what is behind the camera
    pub fn spot_at(&mut self, x: f64, y: f64, z: f64) -> Option<P3> { if z.floor() - (self.r.far as f64) < 32.0 { return None; } let s = self.r.spot(x, y, z); Some(self.r.see(s)) }
    /// Sprites_Build 10003a50, 100313e0: where everything is drawn (+0xc, +0xe) and whether something of it shows (bit 2 of +0x1f, unseen = false). Its handler asks in the next tick
    pub fn mark(&mut self) {
        for n in 0..self.ents.len() {
            let e = self.ents[n]; let q = &mut self.o[e]; if q.gone || q.asleep || q.awake == Some(false) { continue; } q.unseen = Some(true); if q.hide || q.frame == 0 { continue; } let (x, y, z) = (q.x, q.y, q.z); let Some(at) = self.spot_at(x, y, z) else { continue }; // shortcut: a sprite behind the camera takes the place of the one drawn before it in the original; here its own last one stays
            let q = &mut self.o[e]; q.drawn_at = Some(at); let z = i(at[2]) >> 1; let k = i((or(q.size, 1.0) * 256.0 * 160.0 / z as f64).floor()); let [x, y, _] = at; let inside = x >= 0.0 && x <= 320.0 && y >= 0.0 && y <= 240.0; let (bank, frame, flip, cast) = (q.bank, q.frame, q.flip, q.cast); if z < 1 || z > if bank != 0 { 0x480 } else { 0x440 } { continue; }
            if bank == 0 { let m = self.map.c.model(frame); let r = m.as_ref().map_or(0, |m| k.wrapping_mul(m.reach) >> 8) as f64; self.o[e].unseen = Some(m.is_none() || !inside && !(x >= -r && x <= 320.0 + r && y >= -r && y <= 240.0 + r)); continue; } // 10032050: a model shows while a ball around it touches the picture
            let Some(f) = self.frame_of(bank, frame) else { continue }; let [x0, x1, y0, y1] = f.edge; let (xx, yy) = (x + if flip { -f.ox } else { f.ox } as f64, y + f.oy as f64); let part = |n: i32| { let g = |v: i32, n: i32| (v.wrapping_mul(k).wrapping_mul(n) >> 7) as f64; xx + g(if flip { -x0 } else { x1 }, n) >= 0.0 && xx + g(if flip { -x1 } else { x0 }, n) <= 320.0 && yy + g(y1, 1) >= 0.0 && yy + g(y0, 1) <= 240.0 };
            self.o[e].unseen = Some(!inside && !part(1) && !((cast == 8.0 || cast == 9.0) && part(2))); // 10030d00; a picture with a slanted shadow is taken twice as wide
        }
    }
    /// Did it show in the last picture
    pub fn in_picture(&self, e: Id) -> bool { self.o[e].unseen == Some(false) }
    /// d 0: did it show in the last picture; 32 for all that ask through 1002ae50
    pub fn seen(&mut self, e: Id, d: f64) -> bool { if !d.t() { return self.in_picture(e); } if self.life_start != 0 { return true; } let (x, y, z) = self.at(e); self.spot_at(x, y, z).is_some_and(|q| q[0] >= -d && q[0] <= 320.0 + d && q[1] >= -d && q[1] <= 240.0 + d) }
    /// A new object (0x4000) or effect; `set` changes what differs from the usual. Its first picture comes with its first step, in arrive()
    pub fn object(&mut self, ty: i32, x: f64, y: f64, z: f64, set: impl FnOnce(&mut Ent)) -> Id { let r = self.d(if ty & 0x4000 != 0 { 0x20 } else { 0x28 }) + (ty & 0x1ff) as u32 * 8; let mut e = Ent { x, y, z, ty, a: self.t.u32(r), bank: self.t.u16(r + 6) & 255, left: 0.0, temp: true, ..Default::default() }; set(&mut e); self.make_fx(e) }
    fn pieces(&mut self, n: i32, x: f64, y: f64, z: f64, ty: i32, q: &Fling, mut make: impl FnMut(&mut Ent)) {
        for _ in 0..n { let (dir, near) = (rand(2) == 0, rand(2) == 0); let mx = self.axis(q.x, q.part); let my = self.axis(q.y, 0.0); let mz = self.axis(q.z, q.part); self.object(ty, x, y, z, |e| { e.still = true; e.ai = Some(Ai::Piece); e.dir = dir; e.near = near; e.up = true; e.mx = Some(mx); e.my = Some(my); e.mz = Some(mz); make(e); }); }
    }
    /// Sideways it starts with a part of the limit; part 0 = none
    pub fn axis(&self, q: [i32; 4], part: f64) -> [f64; 4] { let m = some(q[0], q[1]); let g = frac(q[2], q[3]); if part.t() { [m / part, m, g, 0.0] } else { [m, m, 0.0, g] } }
    pub fn piece(&mut self, e: Id) { // flying debris: 10041f00, 10040de0, 100408b0, 1003fe00, 10043330, 10043ea0
        if self.o[e].a != 0 { self.step(e); } let chip = self.o[e].ty == 0x4041; let q = &mut self.o[e]; if q.tumble { q.ax = (1024 - (i((q.z * 8.0).floor()) & 1023)) as f64; q.ay = (1024 - (i((q.x * 8.0).floor()) & 1023)) as f64; } let n = self.bounce(e, chip); let q = &mut self.o[e]; if q.spin.t() { q.az = or(q.az, 0.0) + q.spin; }
        if q.shrinks { let (x, y, z) = (q.x + if q.dir { -8.0 } else { 8.0 }, q.y, q.z); if self.flags_at(x, y, z) & 1 != 0 { self.o[e].dir = !self.o[e].dir; } let q = &mut self.o[e]; if q.my.is_some_and(|m| m[0] >= 1.0) { q.az = or(q.az, 0.0) - if q.dir { 8.0 } else { 0.0 }; } else { if rand(0x800) < 0x100 { q.size -= 0.0625; } if q.size < 0.125 { q.gone = true; } } return; } // 100408b0
        if n == 3 || self.off(e, 128.0, if chip { 400.0 } else { 128.0 }) || chip && (self.o[e].z < -64.0 || self.o[e].y > 832.0) { self.o[e].gone = true; }
    }
    pub fn rubble(&mut self, x: f64, y: f64, z: f64) { self.pieces(8 + rand(8), x, y, z, 0x4037, &PIECE, |e| { e.y = y - rand(32) as f64; e.frame = 1 + rand(11); e.spin = 4.0; }); } // 10041da0
    // ---- things that fall out of enemies, pots and vendors: Item_Drop 100131c0, 10013570 ----
    pub fn item(&mut self, x: f64, y: f64, z: f64, bits: u32) -> Id {
        let mut bits = bits; let hard = self.difficulty != 0; let s = &mut self.stat; let mut k = bits & 15; if k == 4 && s.lives >= 9 { k = 3; } if k == 4 { if if hard { self.pr.lives_dropped != 0 } else { self.pr.lives_dropped > 1 } { k = 3; } self.pr.lives_dropped = (self.pr.lives_dropped + 1).min(6); }
        if k == 10 && s.max == 255 { k = 3; } if k == 9 { self.pr.vase_next += 1; let n = self.pr.vase_next as u32; k = if n < 5 { 4 + n } else { 2 }; } if k > 4 && k < 9 && s.vases >> (k - 5) & 1 != 0 { k = 2; }
        let z = if !self.r.ring { lane(z) } else { z }; let life = bits >> 16 & 255; let wait = if bits & 0x2000 != 0 { rand(20) } else { (bits >> 24 & 31) as i32 };
        let mut e = Ent { x, y, z, ty: 0x4012, pick: (self.t.u32(0x10052b90 + k * 8) & 0xfff) as f64, a: self.t.u32(0x10052b94 + k * 8), bank: 2, left: 0.0, temp: true, ai: Some(Ai::Dropped), cast: 35.0, up: true, need: 3.0, life: if life != 0 { life } else { 250 } as f64, wait: wait as f64, glow: if (11..=13).contains(&k) { 1.0 } else { 0.0 }, ..Default::default() };
        if k == 1 || k == 2 { s.total += 1; } if bits & 0x1000 != 0 { bits = bits & !0x460 | 0x880; e.near = true; e.mz = Some([8.0, 8.0, 0.0, 0.25]); }
        let v = if bits & 0x800 != 0 { 6.0 } else if bits & 0x400 != 0 { 4.0 } else { some(0x500, 256) }; e.my = Some([v, v, 0.0, if bits & 0x800 != 0 { 20480.0 / F } else if bits & 0x400 != 0 { 12288.0 / F } else { frac(0x4000, 0x1000) }]);
        if bits & 0xe0 != 0 { let d = (bits & 0xe0) >> 6; e.dir = if d > 1 { rand(2) == 0 } else { d != 0 }; let w = if bits & 0x200 != 0 { 3.0 } else if bits & 0x100 != 0 { 1.0 } else { some(0x80, 512) }; e.mx = Some([w, w, 0.0, 0.0625]); } self.make_fx(e)
    }
    pub fn dropped(&mut self, e: Id) {
        if self.o[e].wait.t() { self.o[e].wait -= 1.0; self.o[e].frame = 0; return; } self.step(e); let n = self.bounce(e, false); let (x, y, z) = self.at(e);
        if n == 0 { let q = &self.o[e]; let (up, fell) = (q.up, q.fell); if up && (q.my.is_some_and(|m| m[0] > 2.0) || self.tick & 3 == 0) { let d = x + rand(12) as f64 - 6.0; self.twinkle(d, y + 2.0, z, 0, 0x100535b0); if !fell { let d = x + rand(12) as f64 - 6.0; self.twinkle(d, y + 2.0, z, 1, 0x100535b0); } } if !up { self.o[e].fell = true; } }
        else { let q = &mut self.o[e]; if q.a == 0x10053548 { q.a += 8; } if q.need.t() { q.need -= 1.0; } let need = q.need; if n == 1 { self.sfx(if need == 1.0 { 0x335 } else if need == 2.0 { 0x334 } else { 0x336 }, e); } }
        let l = self.flags_at(x - 32.0, y - 1.0, z) & 1 != 0; let r = self.flags_at(x + 32.0, y - 1.0, z) & 1 != 0; if l && r { return; } if l { self.o[e].x += 2.0; } if r { self.o[e].x -= 2.0; }
        if overlap(self.body(0), self.box0(e)) { if self.o[e].need < 3.0 && !self.dying { self.take(e); } return; } let q = &mut self.o[e]; q.life -= 1.0; if q.life <= 0.0 { q.gone = true; let x = q.x; self.effect(x, y - 16.0, z, 0x11); } else if self.off(e, 256.0, N) { self.o[e].gone = true; }
    }

    // ---- Training ----
    pub fn zone(&self, x: f64) -> f64 { for n in 0..18 { if x < self.t.u16(ZONES + n * 12) as f64 { return n as f64; } } 255.0 }
    /// Actor_SpawnParts for Training: actors, objects and effects of one group
    pub fn kids(&mut self, e: Id) -> Vec<Id> {
        let t = self.t.clone(); let (x, y, z) = self.at(e); let id = self.o[e].ty & 0xfff; let g = group_of(id); let (sx, sy) = if self.level != 1 { (0.0, 0.0) } else if id == 0x49 { (-2.0, 0.0) } else { g.map_or((0.0, 0.0), |g| (g[4], g[3])) }; /* the parent moves first: 1003ca80, 1003ce10, 1003f620 */ let part = t.u32(self.d(0x18) + id as u32 * 16 + 8); let zone = self.zone(x + g.map_or(0.0, |g| g[4])); self.o[e].zone = zone; let mut out = vec![];
        for n in 0..24 {
            let o = part + n * 12; let ty = t.u16(o + 6); let k = ty & 0x7000; if ty == 0 { break; } let r = self.d(if k == 0x4000 { 0x20 } else if k != 0 { 0x28 } else { 0x18 }) + (ty & 0x1ff) as u32 * if k != 0 { 8 } else { 16 }; let [dx, dy, dz] = [0, 2, 4].map(|k| t.s16(o + k) as f64);
            let mut q = Ent { x: x + dx + sx, y: y + dy + sy, z: z + dz, dx, dy, dz, ty, a: if k != 0 { t.u32(r) } else { 0 }, bank: if k != 0 { t.u16(r + 6) & 255 } else { t.byte(r + 12) }, left: 0.0, frame: t.s16(o + 8), word: t.u16(o + 10) as f64, of: Some(e), own: true, zone, ..Default::default() };
            if ty == 0x4031 { q.ai = Some(Ai::Gear); } if ty == 0x2029 || ty == 0x202b { q.y = 800.0; q.z = 256.0; q.frame = if ty == 0x202b { 0x83 } else { 0x66 }; } /* 1002d9b0, 1002da10 */ if k == 0 { q.list = t.u32(r + 4); q.pairs = q.bank != 0; if q.pairs { q.i = -1; } q.st = 0.0; } out.push(self.o.add(q));
        }
        self.o[e].kids = out.clone(); out
    }
    pub fn train_start(&mut self, e: Id, id: i32) -> bool {
        use Ai::*; let five = self.level == 5; let g = group_of(id); let ai = match id { 0x31 => Phil, 0x36 => Dropper, 0x37 => Head, 0x3c => Fish1, 0x3d => Fish2, 0x2b..=0x2d => Barrel, 0x3f => StoneGate, 0x44 | 0x45 => LiftGate, 0x41 | 0x47 => Bridge, 0x46 => Windmill, 0x49 => if five { Statue } else { Range }, 0x4e => Statue, 0x30 | 0x4d | 0x3a => Target, 0x2a => Roller, 0x43 => Hub, 0x2f => Pot, 0x4a => Popup, 0x4b => Prize, 0x42 => Idler, _ => if g.is_some() { Group } else { return false } };
        let t = self.t.clone(); let zone = or(self.o[e].zone, self.zone(self.o[e].x)); let q = &mut self.o[e]; q.ai = Some(ai); q.st = 0.0; q.mean = ai == Hub; q.zone = zone; q.run = 0.0; q.vy = 0.0; q.g = 0.0; let (of, kids) = (q.of, q.kids.clone()); let zn = i(zone); let gate = self.pr.gate_st.get(&zn).copied().unwrap_or(0.0); let look = t.u16(0x10066040u32.wrapping_add((zn * 2) as u32));
        match ai {
            Phil => { self.settle(e); let q = &mut self.o[e]; q.always = true; q.dir = false; q.flip = false; q.pace = 2.0; q.line = 0.0; q.on = false; self.pr.talk = 0; self.set_anim(e, 0); self.pr.coach = Some(Coach::default()); }
            Group => { let g = g.unwrap(); let q = &mut self.o[e]; q.frame = (id == 0x32 || id == 0x3e) as i32; q.y0 = q.y - if id == 0x32 { 40.0 } else if id == 0x3e { 0.0 } else { 128.0 }; q.y += g[3]; q.x += g[4]; q.top = q.y; q.x0 = q.x; q.deck = q.frame != 0; q.phase = 767.0; q.lean = 0.0; q.anew = true; for q in kids { let q = &mut self.o[q]; if q.ty == 0x4032 || q.ty == 0x4033 { q.frame = 0x7f; if q.ty == 0x4033 { q.sy = 2.0; } } } }
            Target => { let q = &mut self.o[e]; q.hp = if id == 0x3a { 5.0 } else { 3.0 }; q.cast = 34.0; q.noise_n = if id == 0x3a { 20.0 } else { 0.0 }; self.set_anim(e, 13); }
            Roller => { let n = self.o[of.unwrap()].kids.iter().filter(|q| self.o[**q].ty == 0x2a).position(|q| *q == e); let q = &mut self.o[e]; q.hp = 4.0; q.cast = 34.0; q.on = true; q.near = true; q.dir = false; q.flip = false; q.lane = n.and_then(|n| LANES.get(n)).copied().unwrap_or(N); self.set_anim(e, 0); }
            Pot => { let far = self.o[of.unwrap()].ty == 0x39; let q = &mut self.o[e]; q.st = 1.0; q.y1 = q.y; if far { q.z = 128.0; } self.set_anim(e, 0); }
            Hub => { let ay = (self.tick >> 3 & 1023) as f64; let q = &mut self.o[e]; q.frame = 5; q.ay = ay; }
            Dropper => { let m = some(0xe00, 512); let g = frac(0x8000, 0x2000); let q = &mut self.o[e]; q.up = true; q.my = Some([m / 16.0, m, 0.0, g]); q.cast = 34.0; q.rope = true; self.set_anim(e, 13); }
            Head => { self.settle(e); let (a, s) = (rand(256) - 128, 4 + 4 * rand(4)); let q = &mut self.o[e]; q.frame = 0x41; q.ay = a as f64; q.ax = -256.0; q.load = 3.0; q.speed = s as f64; q.solid = 2.0; }
            Fish1 | Fish2 => { let q = &mut self.o[e]; q.hp = 5.0; q.wait = if ai == Fish1 { 30.0 } else { 5.0 }; self.set_anim(e, 0); }
            Barrel => {
                let (x, y, z) = self.at(e); let q = self.o.add(Ent { x, y, z: z + 16.0, ty: 0x3b, frame: 6, ai: Some(Tub), list: 0x100668a0, of: Some(e), ..Default::default() }); self.o[e].tub = Some(q); self.settle(q); self.set_anim(q, 0); self.fx.push(q);
                let (a, b) = (frac(0x6000, 0x4000), frac(0x4000, 0x4000)); let q = &mut self.o[e]; q.y = 904.0; q.my = Some([0.0, 8.0, 0.0, 0.0]); q.dir = true; q.near = true; q.mx = Some([0.0, 8.0, a, b]); q.mz = Some([0.0, 8.0, 0.5, 0.0]); q.hp = 1.0; self.set_anim(e, 0);
            }
            StoneGate => { self.settle(e); let q = &mut self.o[e]; q.frame = 0x35; q.solid = 1.0; q.z1 = q.z + 224.0; q.st = gate; if q.st > 2.0 { q.z = q.z1; } /* an open gate stays open, 10065682 */ let st = q.st; for q in kids { let q = &mut self.o[q]; if q.ty == 0x4039 { q.frame = look; q.solid = 1.0; q.size = 3.0; } else if q.ty == 0x202b { q.frame = if st.t() { 0xa3 } else { 0x83 }; } } }
            LiftGate => { self.settle(e); let q = &mut self.o[e]; q.frame = look; q.size = 3.0; q.solid = 1.0; q.st = gate; q.y1 = q.y; q.up = true; q.my = Some([0.0, 19.0, 0.0, 126976.0 / F]); for q in kids { let q = &mut self.o[q]; q.frame = 0x7f; q.sy = 2.0; if q.ty == 0x403a { q.y = 756.0; q.z = 256.0; } } }
            Bridge => { self.settle(e); self.o[e].wait = 30.0; let y = self.o[e].y; if kids.iter().all(|q| self.o[*q].gone) { self.o[e].gone = true; } else { for q in kids { let q = &mut self.o[q]; q.y = y; q.st = 0.0; q.gone = false; q.deck = true; q.word = (i(q.word) & 15) as f64; } } } // one that fell only in part is whole again in the next life, one that is down stays down
            Windmill => { let q = &mut self.o[e]; q.frame = 0x37; q.wheel = true; q.size = 1.25; q.ax = 768.0; q.v = 0.0; q.ay = 0.0; }
            Range => for q in kids { let q = &mut self.o[q]; if q.ty == 0x4a && q.st != 9.0 { q.st = 0.0; q.ax = -256.0; } }
            Statue => { self.settle(e); self.o[e].hp = if five { 50.0 } else { 35.0 }; let y = self.o[e].y; for q in kids { let q = &mut self.o[q]; q.y = y + q.dy; q.solid = if five { 26.0 } else { 27.0 }; } }
            Popup => { self.settle(e); let two = of.is_some_and(|o| self.o[o].kids.iter().position(|q| *q == e).is_some_and(|n| n % 2 != 0)); let q = &mut self.o[e]; q.frame = if two { 4 } else { 2 }; /* 1003f620: two figures in turn */ q.ax = -256.0; q.wait = 0.0; q.solid = 2.0; }
            Prize => { self.settle(e); let q = &mut self.o[e]; q.frame = 6; q.list = 0x100668c8; self.set_anim(e, 0); }
            _ => {}
        }
        true
    }
    /// Which targets are beaten; the reward sinks while Phil turns the winch (1003eb30 and the draw handlers of 0x32, 0x33, 0x35, 0x39, 0x3e)
    pub fn group(&mut self, e: Id) {
        let id = self.o[e].ty; let g = group_of(id).unwrap(); let kids = self.o[e].kids.clone(); let all: Vec<Id> = kids.iter().copied().filter(|q| self.o[*q].ty as f64 == g[0]).collect(); let n = all.iter().filter(|q| self.o[**q].st == 9.0).count(); let done = n == all.len(); let here = self.coach().zone == self.o[e].zone; self.o[e].done = done; self.o[e].score = n as f64; if here { self.coach().group = Some(e); }
        if self.off(e, 512.0, N) { self.o[e].anew = true; self.sfx(-0x800, e); for q in kids { self.sfx(-0x800, q); } return; } let part = (g[1] * n as f64 / all.len() as f64).trunc(); let goal = self.o[e].top - part;
        if self.o[e].remade { let r = &mut self.o[e]; r.remade = false; r.phase = 767.0; r.sound = 0.0; if id == 0x32 { r.y = goal; } for &k in &kids { let q = &mut self.o[k]; if q.ty == 0x43 { q.noise_n = 0.0; } else if q.ty == 0x2f { q.y = q.y1 + if done { g[2] } else { part }; } else if q.ty as f64 == g[0] { if q.ty == 0x2a { q.z = if q.st == 9.0 { 128.0 } else { q.hz }; q.near = true; } if q.st != 9.0 { let ty = q.ty; self.train_start(k, ty); } } } } // taken away and made anew: what is beaten stays so, the others are whole again, platform and pot hang where they belong (table 10065678)
        if id == 0x32 { if self.o[e].y > goal { self.coach().need = 1; if self.coach().turning != 0 { self.o[e].y -= 1.0; } } let v = -(self.coach().gear >> 4); self.map.slide(5, 0, v); } // platform carried up; the ropes run with it (10002d80)
        let ox = self.o[e].x; let mut swing = 0.0; if id == 0x3e { // swinging platform
            if !self.o[e].sound.t() { self.o[e].sound = 1.0; self.sfx(0x64, e); /* from its first tick on, seen or not: 1003dcd0 */ } else { let q = &mut self.o[e]; q.phase = (i(q.phase) + 8 & 1023) as f64; } let q = &mut self.o[e]; let was = q.lean; q.lean = (sin(q.phase) * 127.99).floor(); let l = q.lean; q.x = q.x0 + sin(l) * 160.0; q.y = q.y0 + js::cos(l * std::f64::consts::PI / 512.0) * 160.0; self.map.slide(1, 0, i(l - was)); swing = was - l;
            if l == 127.0 && self.o[e].sound == 1.0 { self.o[e].sound = 2.0; self.sfx(0x63, e); } if l == -128.0 && self.o[e].sound == 2.0 { self.o[e].sound = 1.0; self.sfx(0x64, e); }
        }
        if self.o[e].deck && self.p.on == Some(e) { self.p.x += (self.o[e].x - ox) * F; if self.pounded { for _ in 0..2 + rand(3) { if let Some(q) = all.iter().copied().find(|q| self.o[*q].st != 9.0 && self.o[*q].hp > 0.0) { self.o[q].hp = -1.0; self.coach().knocks += 1; } } } }
        let hubs: Vec<Id> = kids.iter().copied().filter(|q| self.o[*q].ty == 0x43).collect(); let (mut ring, mut turn) = (-1i32, 0.0); let (ex, ey, x0, y0, lean) = { let q = &self.o[e]; (q.x, q.y, q.x0, q.y0, q.lean) }; let (turning, gear) = { let c = self.coach(); (c.turning, c.gear as f64) };
        for k in kids {
            match self.o[k].ty {
                0x43 => { ring += 1; turn = self.o[k].ay; }
                0x3a => { let quiet = !self.o[k].noise_n.t(); if quiet { turn = (i(turn) & 1023) as f64; } let Some(&h) = hubs.get(ring as usize) else { continue }; let (hx, _, hz) = self.at(h); let a = i(turn) & 1023; let q = &mut self.o[k]; q.x = hx + sin(a as f64) * 120.0; q.z = hz + sin(turn + 256.0) * 120.0; q.ang = (sin(turn - 512.0) * 127.99).floor(); if quiet && hz < 128.0 && a > 504 && a < 520 { self.sfx(0x67, k); self.o[k].noise_n = 20.0; } turn += 256.0; }
                0x2f => { let goal = self.o[k].y1 + if done { g[2] } else { part }; if self.o[k].y < goal { self.coach().need = if done { 2 } else { 1 }; if turning != 0 { let twice = done && turning == 1; self.o[k].y += if twice { 4.0 } else { 2.0 }; if id == 0x32 { self.map.slide(5, 0, if twice { 4 } else { 2 }); } else { self.map.slide(if id == 0x3e { 5 } else { 0 }, 0, if done { if twice { 3 } else { 2 } } else { 1 }); } } } let q = &mut self.o[k]; if done && q.st < 8.0 { q.st = (i(q.st) | 4) as f64; } q.rope = true; q.cut = q.y - y0; }
                0x30 if id == 0x32 => self.o[k].y = ey, 0x4d => { let q = &mut self.o[k]; q.x = q.hx + ex - x0; q.y = ey; }
                0x4032 => { let q = &mut self.o[k]; q.y = ey - if id == 0x32 { 10.0 } else { 8.0 }; if id == 0x32 { q.cut = q.y - y0; } else { q.x = q.hx + ex - x0; q.ang = -lean; } }
                0x4033 => { let dx = ex - 180.0 - (x0 - 348.0); let dy = ey - (y0 + 84.0); let o = self.slope(dx.abs(), dy.abs()); let q = &mut self.o[k]; q.x = ex - 180.0; q.y = ey; q.ang = if dx > 0.0 { if dy > 0.0 { o + 768.0 } else { 767.0 - o } } else if dy > 0.0 { 255.0 - o } else { o + 256.0 }; /* 1002c090 */ q.cut = q.y - y0 - 84.0; }
                0x4031 => { let q = &mut self.o[k]; if id == 0x3e && q.z > 288.0 { q.pull = swing; } else if here { q.pull = gear; } } // the wheels at the back go with the swing
                _ => {}
            }
        }
    }
    pub fn gear(&mut self, e: Id) { let q = &mut self.o[e]; let w = i(q.word); let (n, v) = (w & 31, i(q.pull)); let k = if w & 0x800 != 0 { 768.0 } else { 256.0 }; if !q.set { q.set = true; q.wheel = true; if q.frame == 0x36 { q.size = 0.3125; } if w & 0x100 != 0 { q.az = k; } if w & 0x400 != 0 { q.ax = k; } } let d = (n * v >> 2) as f64; if w & 0x100 != 0 { q.ax = or(q.ax, 0.0) + d; } if w & 0x600 != 0 { q.ay = or(q.ay, 0.0) + d; } } // 10040a50, 10040ab0
    fn beaten(&mut self, e: Id) { self.o[e].st = 9.0; self.set_anim(e, 11); self.coach().score += 1; }
    fn wound(&mut self, cls: i32, e: Id) { let x = self.o[e].x; self.hurt(cls, x, 0); }
    pub fn target(&mut self, e: Id) { // 1003e160, 1003e280, 1003e5d0
        self.pair_step(e); if self.o[e].st == 9.0 { return; } if self.o[e].noise_n.t() { self.o[e].noise_n -= 1.0; } let ty = self.o[e].ty; if !self.o[e].safe.t() { let d = self.struck(e, false, 100.0); if d.t() { self.o[e].hp -= d; self.set_anim(e, 20); } if d.t() || self.grazed(e) { self.o[e].safe = 10.0; } } if self.o[e].hp < 1.0 { return self.beaten(e); } if ty != 0x30 && (!self.o[e].safe.t() || ty == 0x4d) && self.touch(e, 0) { self.wound(1, e); self.coach().hurts += 1; }
    }
    pub fn roller(&mut self, e: Id) { // 1003e3d0: runs to and fro in depth on a lane, 8 a tick (first line of 10066230, 100291d0)
        if self.o[e].of.is_some_and(|o| self.o[o].anew) { return; } self.pair_step(e); let q = &mut self.o[e]; if q.on { q.z += if q.near { -8.0 } else { 8.0 }; self.map.slide(i(q.lane) as usize, 0, if q.near { 8 } else { -8 }); } if self.o[e].z < -24.0 { self.o[e].z = -24.0; self.set_anim(e, 1); self.o[e].near = false; } if self.o[e].z > 304.0 { self.o[e].z = 304.0; self.set_anim(e, 2); self.o[e].near = true; } if self.o[e].st == 9.0 { return; }
        if !self.o[e].safe.t() { let d = self.struck(e, false, 100.0); if d.t() { self.o[e].hp -= d; let n = if self.o[e].st == 1.0 { 5 } else { 8 }; self.set_anim(e, n); self.sfx(-0x800, e); self.o[e].safe = 20.0; if self.o[e].hp < 1.0 { self.beaten(e); } } else if self.grazed(e) { self.o[e].safe = 20.0; } else if self.touch(e, 0) { self.wound(1, e); self.coach().hurts += 3; } }
    }
    pub fn hub(&mut self, e: Id) { if self.o[e].of.is_some_and(|o| self.o[o].anew) { return; } let q = &mut self.o[e]; q.ay = (i(or(q.ay, 0.0)) + if i(q.z) & 128 != 0 { 8 } else { -8 } & 1023) as f64; let w = i(q.word); if !q.noise_n.t() && self.in_picture(e) { self.o[e].noise_n = 1.0; self.sfx(w, e); } }
    pub fn pot(&mut self, e: Id) { // 10040e50: blows only dent it; once the group is beaten a touch opens it
        if self.o[e].st < 8.0 {
            if i(self.o[e].st) & 4 != 0 && self.touch(e, 0) { self.set_anim(e, 13); self.sfx(0x6f, e); let (x, y, z) = self.at(e); let k = self.t.byte(0x10066e88u32.wrapping_add(i(self.o[e].zone) as u32)) as u32; self.item(x, y, z, k); self.effect(x, y + 32.0, z, 0x27); self.coach().opened = true; }
            if self.struck(e, false, 100.0).t() { let n = self.o[e].anim; let mut st = i(self.o[e].st) & !3; if n == 0.0 { self.set_anim(e, 4); st |= 2; } else { if n < 3.0 { self.set_anim(e, 7); } st |= 3; } self.o[e].st = st as f64; }
        } self.pair_step(e);
    }
    pub fn dropper(&mut self, e: Id) { // 1003e770
        self.pair_step(e); if self.o[e].st < 9.0 && (self.struck(e, false, 100.0).t() || self.grazed(e)) { let (x, y, z) = self.at(e); self.item(x, y + 64.0, z, 2); self.set_anim(e, 11); self.o[e].st = 9.0; self.o[e].safe = 30.0; }
        let st = self.o[e].st; let (x, y, z) = self.at(e); if st == 0.0 { if (self.p.px() - x).abs() < 32.0 && (self.p.z - z).abs() < 32.0 { self.set_anim(e, 23); } }
        else if st == 1.0 { let b = self.box0(e); let d = b.map_or(0.0, |b| b[4] - y); let q = &mut self.o[e]; q.y += d; if let Some(w) = &mut q.was { w[1] += d; } if self.bounce(e, false) & 1 != 0 { self.sfx(0x40, e); self.set_anim(e, 11); self.o[e].st = 9.0; self.o[e].safe = 30.0; } self.o[e].y -= d; if overlap(self.body(0), b) { self.wound(1, e); self.coach().hurts += 1; } }
        else { if st == 9.0 && !self.o[e].safe.t() { self.o[e].st = 19.0; self.sfx(0x44, e); } self.o[e].y -= 2.0; /* state 9 falls through into 0x13: it goes up at once */ if self.off(e, 128.0, 64.0) { self.o[e].gone = true; } }
    }
    pub fn head(&mut self, e: Id) { // 1003f1c0: rises, turns and spits along its line of sight
        let q = &mut self.o[e]; if q.load.t() { q.load -= 1.0; } let (x, y, z) = (q.x, q.y, q.z); if !q.st.t() { if !self.in_picture(e) { return; } self.o[e].st = 1.0; self.sfx(0x56, e); } else if q.st == 1.0 { q.ax += 4.0; if q.ax > 0.0 { q.ax = 0.0; q.st = 2.0; } }
        else { q.ay = (i(q.ay + q.speed) & 1023) as f64; let (ay, load) = (q.ay, q.load); let a = self.bearing(i((self.p.x / F - x).floor()), i((self.p.z - z).floor())); if (ay - a as f64).abs() < 12.0 && !load.t() && !self.dying { let (vx, vz) = (-self.sine(a) as f64 * 32.0 / F, -self.sine(a + 256) as f64 * 32.0 / F); self.object(0x4028, x, y - 32.0, z, |q| { q.ai = Some(Ai::Spit); q.vx = vx; q.vz = vz; q.free = 4.0; q.size = 0.5; q.mix = 1.0; }); self.o[e].load = 20.0; } } // the front of the model is angle 0, towards the viewer
        let d = self.struck(e, false, 100.0); if d.t() { self.o[e].load -= d; self.o[e].shy = true; } /* the time to the next shot is also its life; no fireball aims at it any more */ if self.o[e].load < 0.0 || self.thrown_at(e).is_some() { self.o[e].gone = true; self.sfx(0x5a, e); self.rubble(x, y, z); }
    }
    fn bearing(&self, dx: i32, dz: i32) -> i32 { // 1003f1c0 with 1002acf0 and 1002bfb0: 1024 = full circle, as rough as its distance without a square root
        let (x, z) = (dx.abs(), dz.abs()); let m = x.min(z); let d = (m >> 3) + (m >> 2) + x.max(z); let q = if d != 0 { (x as f64 * 32768.0 / d as f64) as i32 } else { 0 }; let (mut lo, mut hi, mut n) = (0, 511, 255); if d == 0 {} else if x == 0 { lo = 255; } else { loop { let v = self.sine(256 + n) - q; if v == 0 { lo = n; break; } if v < 0 { hi = n; } else { lo = n; } if hi - 1 <= lo { break; } n = (hi - lo >> 1) + lo; } }
        (if dx < 0 { if dz < 0 { 0x100 - lo } else { lo + 0x100 } } else if dz < 0 { lo + 0x300 } else { 0x300 - lo }) & 1023
    }
    /// 1002bf30, 1002bef0: the angle of a way in quarters of a degree, 0 = level, as an angle of the circle of 1024
    pub fn slope(&self, dx: f64, dy: f64) -> f64 {
        if !dx.t() { return 256.0; } let t = (dy * F / dx).trunc(); let (mut lo, mut hi, mut n) = (0i32, 0x167i32, 0xb3i32); loop { let v = self.t.s32(0x1005b048 + n as u32 * 4) as f64; if v == t { lo = n; break; } if v < t { lo = n; } else { hi = n; } if hi - 1 <= lo { break; } n = (hi - lo >> 1) + lo; } ((lo << 14) / 45 >> 9) as f64
    }
    pub fn spit(&mut self, e: Id) { // 1003fb00
        let on = self.in_picture(e); self.step(e); if !self.o[e].noise_n.t() && on { self.o[e].noise_n = 1.0; let s = 0x5857 + rand(3); self.sfx(s, e); } let q = &mut self.o[e]; q.x += q.vx; q.z += q.vz; let (x, y, z) = (q.x, q.y, q.z); if overlap(self.body(0), self.dot(e)) { self.wound(1, e); return self.flare(e, 0x4025); /* 10030380 */ }
        if self.o[e].free.t() { self.o[e].free -= 1.0; return; } let row = (i(z + 64.0) & 0xf80) as f64; let s = self.attr(i(x - 16.0) as f64, i(y) as f64, row); let far = i(z) & 128 != 0; if s == 0x18 && !far || s == 0x19 && far || self.flags_at(x - 16.0, y, row) & 7 != 0 { return self.flare(e, 0x4025); } /* always 16 to the left */ if z < -96.0 || z > 512.0 || !on { self.o[e].gone = true; }
    }
    // ---- thugs hidden in barrels: 1003ff30, decisions 100405e0 ----
    pub fn barrel(&mut self, e: Id) {
        self.pair_step(e); let st = self.o[e].st; self.o[e].dust = st == 4.0 || st == 5.0; /* its trail comes the tick after it lands */ if st >= 9.0 { if self.o[e].mad.t() { self.o[e].mad -= 1.0; } return; } /* a beaten top lies there for good and still pushes the others back */ let Some(t) = self.o[e].tub else { return };
        if st == 1.0 || st == 2.0 {
            let q = &mut self.o[e]; let Some(mut my) = q.my else { return }; my[0] = (my[0] + my[2] - my[3]).max(0.0).min(my[1]); q.y += if q.up { -my[0] } else { my[0] }; if let (Some(m), true) = (&mut q.mz, st == 2.0) { m[0] = (m[0] + m[2] - m[3]).max(0.0).min(8.0); q.z -= m[0]; } if my[0] == 0.0 { my[2] = my[3]; my[3] = 0.0; q.up = false; if let (Some(m), true) = (&mut q.mz, st == 2.0) { m[3] = m[2]; m[2] = 0.0; } } q.my = Some(my);
            let (up, y, ta) = (q.up, q.y, self.o[t].anim); if st == 1.0 { if !up && y > 848.0 && ta < 3.0 { self.set_anim(t, 3); } if y > 904.0 { self.o[e].y = 904.0; self.o[e].st = 0.0; } }
            else if !up { if ta < 3.0 { self.set_anim(t, 6); } self.o[e].vy = my[0]; if self.try_land(e, false) { let (a, b) = (frac(0x7000, 0x4000), frac(0x4000, 0x4000)); let q = &mut self.o[e]; q.y = q.y.floor(); q.cast = 8.0; /* its shadow keeps the distance it had last: 1000ef10 */ my[0] = 0.0; q.my = Some(my); q.mz = Some([q.mz.map_or(0.0, |m| m[0]), 6.0, a, b]); q.near = true; q.st = 4.0; self.sfx(0x54, e); } }
            return;
        }
        if st != 4.0 && st != 5.0 { return; } let mut axes = 5; let turn = |g: &mut Self, o: Id| { let q = &mut g.o[o]; q.dir = !q.dir; q.near = !q.near; }; let q = &mut self.o[e]; if q.mad.t() { q.mad -= 1.0; } if q.mad.t() { q.mad -= 1.0; axes = 0x28; } // counted twice a tick: 100256ed for every actor and here
        for n in 0..self.ents.len() { let o = self.ents[n]; let q = &self.o[o]; if o != e && q.ai == Some(Ai::Barrel) && !q.mad.t() && !q.gone && overlap(self.box0(e), self.box0(o)) { turn(self, e); turn(self, o); self.o[e].mad = (10 + rand(10)) as f64; self.o[o].mad = (10 + rand(10)) as f64; axes = 0; } }
        if self.struck(e, true, 100.0).t() || self.grazed(e) { /* it has no hit points: a spent blow ends it too */ self.o[e].mad = (10 + rand(10)) as f64; self.sfx(-0x800, e); self.sfx(0x55, e); self.burst(e); let (x, y, z) = self.at(e); for n in 0..4 { let k = self.t.u32(0x10066738 + (n + rand(4) as u32 * 4) * 4); self.item(x, y - 32.0, z, k); } self.set_anim(e, 4); self.o[e].dust = false; }
        let (x, y, z) = self.at(e); if !self.o[e].mad.t() { if self.touch(e, 0) { self.wound(3, e); turn(self, e); self.o[e].mad = 10.0; axes = 0; self.coach().hurts += 1; } if self.flags_at(x - 24.0, y - 32.0, z + 16.0) & 7 != 0 || self.flags_at(x + 24.0, y - 32.0, z + 16.0) & 7 != 0 { turn(self, e); self.o[e].mad = 10.0; axes = 0; } }
        let (hx, hz) = (self.o[e].hx, self.o[e].hz); let b = if !self.dying && (self.p.px() - hx).abs() < 320.0 { self.body(0) } else { None }; /* measured from his barrel, 1002ad70 */ let mid = |a: f64, b: f64| (i(a + b) >> 1) as f64; self.seek(e, b.map_or([hx, hz], |b| [mid(b[0], b[3]), mid(b[2], b[5])]), axes);
    }
    fn seek(&mut self, e: Id, to: [f64; 2], axes: i32) { // 1002b5e0: 1 and 4 steer x and z towards the goal, 0x20 and 8 let them run on
        let q = &mut self.o[e]; let top = q.mx.map_or(0.0, |m| m[1]); let go = |m: &mut Option<[f64; 4]>, s: &mut bool, at: &mut f64, to: f64, a: i32, b: i32| { let Some(m) = m else { return }; if axes & a != 0 { m[0] += if if *s { to <= *at } else { *at <= to } { m[2] } else { -m[3] }; if m[0] < 0.0 { m[0] = 0.0; *s = !*s; } if m[0] > top { m[0] = m[1]; } /* against the limit for x, 1002b5e0 */ } else if axes & b != 0 { m[0] += m[2] - m[3]; } m[0] = m[0].min(if axes & b != 0 { m[1] } else { 1e9 }).max(0.0); *at += if *s { -m[0] } else { m[0] }; };
        go(&mut q.mx, &mut q.dir, &mut q.x, to[0], 1, 8); go(&mut q.mz, &mut q.near, &mut q.z, to[1], 4, 0x20);
    }
    pub fn barrel_think(&mut self, e: Id) {
        let (x, y, z) = self.at(e); let dx = (x - self.p.x / F).abs().floor(); let st = self.o[e].st; let Some(t) = self.o[e].tub else { return }; if st == 4.0 || st == 5.0 { if self.gap([self.p.px(), self.p.py(), self.p.z], [x, y, z])[4] < 128.0 { let (n, s) = if st == 4.0 { (1, 5.0) } else { (0, 4.0) }; self.set_anim(e, n); self.o[e].st = s; } return; } if st.t() { return; }
        let busy = self.ents.iter().filter(|o| { let o = &self.o[**o]; o.ai == Some(Ai::Barrel) && o.st > 1.0 && o.st < 9.0 && !o.gone }).count(); let go = dx < 256.0 && (busy == 0 || busy == 1 && rand(2) == 0); self.o[e].up = true; self.set_anim(t, 1); let g = if go { frac(0x8000, 0x2000) } else { frac(0x6000, 0x2000) }; let v = if go { 14.0 } else { 10.0 }; let q = &mut self.o[e]; q.my = Some([v, v, 0.0, g]); q.st = if go { 2.0 } else { 1.0 }; if go { q.cast = 9.0; } self.sfx(if go { 0x53 } else { 0x52 }, e);
    }
    fn burst(&mut self, e: Id) { // 100407b0: body parts listed with the actor
        let t = self.t.clone(); let o0 = t.u32(self.d(0x18) + self.o[e].ty as u32 * 16 + 8); let (ex, ey, ez) = self.at(e); for n in 0..24 { let o = o0 + n * 12; let ty = t.u16(o + 6); if ty == 0 { break; } let (x, y, z) = (ex + t.s16(o) as f64, ey + t.s16(o + 2) as f64, ez + t.s16(o + 4) as f64);
            if ty == 0x403c { self.pieces(1, x, y, z, ty, &Fling { x: [0x300, 0x400, 0x1000, 0x4000], y: [0x800, 0x200, 0x8000, 0x2000], z: [0x80, 0x80, 0x1000, 0x1000], part: 2.0 }, |q| { q.frame = t.s16(o + 8); q.bank = 32; q.a = 0; q.size = 1.0; q.dir = t.s16(o + 10) != 0; q.shrinks = true; }); } else if ty == 0x403f { self.scraps(x, y, z); } else if ty & 0x2000 != 0 { self.effect(x, y, z, ty & 0xfff); } }
    }
    pub fn scraps(&mut self, x: f64, y: f64, z: f64) { // 10042390: twelve scraps that shoot up out of the barrel and sink slowly
        let t = self.t.clone(); let mut o = 0x10065b98; while t.u16(o + 6) != 0 { let (u, v, w) = (some(0x600, 1024), some(0x400, 2048), some(0x600, 1024)); let slow = || frac(0xf000, 0x6000); let n = rand(4) + 1; let dir = rand(2) != 0; let wait = 30 + rand(30); let mx = [u, u, 0.0, slow()]; let my = [v, v, 8192.0 / F, frac(0xa000, 0x2000)]; let mz = [w / 2.0, w, 0.0, slow()];
            self.object(0x403f, x + t.s16(o) as f64, y + t.s16(o + 2) as f64 + 64.0, z + t.s16(o + 4) as f64, |e| { e.still = true; e.ai = Some(Ai::Leaf); e.a = t.u32(0x10067070u32.wrapping_add((t.s16(o + 8) * 4) as u32)); e.i = n; e.dir = dir; e.near = true; e.up = true; e.st = 0.0; e.wait = wait as f64; e.mx = Some(mx); e.my = Some(my); e.mz = Some(mz); }); o += 12; }
    }
    pub fn leaf(&mut self, e: Id) { // 10042540
        if self.o[e].st.t() { let w = self.o[e].wait; self.o[e].wait -= 1.0; if !w.t() || self.off(e, 128.0, 128.0) { self.o[e].gone = true; } return; } self.step(e); let q = &mut self.o[e]; let (Some(mx), Some(my), Some(mz)) = (&mut q.mx, &mut q.my, &mut q.mz) else { return }; my[0] = if q.up { (my[0] - my[3]).max(0.0) } else { (my[0] + my[2]).min(my[1]) }; mx[0] = (mx[0] - mx[3]).max(0.0); mz[0] = (mz[0] - mz[3]).max(0.0);
        q.x += if q.dir { -mx[0] } else { mx[0] }; q.y += if q.up { -my[0] } else { my[0] }; q.z += if q.near { -mz[0] } else { mz[0] }; if my[0] == 0.0 { q.up = false; my[1] /= 2.0; } if !q.up && q.y > 768.0 && self.try_land(e, false) { self.o[e].st = 1.0; } if self.off(e, 128.0, 128.0) { self.o[e].gone = true; }
    }
    pub fn tub(&mut self, e: Id) { self.shape_step(e); if self.o[e].of.is_some_and(|o| self.o[o].gone) { self.o[e].gone = true; } } // 10040a00
    pub fn shape_step(&mut self, e: Id) { // 10028aa0: models that change shape (frame -> frame `shape`, amount of 256) and turn
        let t = self.t.clone(); let wrap = |v: f64| (i(v) << 22 >> 22) as f64; self.o[e].left -= 1.0; if self.o[e].left < 0.0 { for _ in 0..64 {
            let q = &mut self.o[e]; q.i += 1; let o = q.a.wrapping_add((q.i * 6) as u32); let (c, s, v) = (t.s16(o), t.s16(o + 2), t.s16(o + 4)); if c >= 0 { q.frame = c; q.left = v.max(1) as f64; q.from = s as f64; q.amount = s as f64; q.grow = ((q.goal - s as f64) / q.left).trunc(); break; }
            match c { -24 => { q.shape = v as f64; q.goal = s as f64; } -40 => self.sfx(v, e), -33 => { q.ax_to = (s & 1023) as f64; q.ax_by = (wrap(s as f64 - or(q.ax, 0.0)) / v as f64).trunc(); } -4 => { let n = i(q.anim) + 1; self.set_anim(e, n); } -1 => q.i = -1, _ => {} }
        } } else { let q = &mut self.o[e]; q.amount = if q.left.t() { q.amount + q.grow } else { q.goal }; }
        let q = &mut self.o[e]; if q.ax_by.t() { if wrap(or(q.ax_to - q.ax, 0.0)).abs() <= q.ax_by.abs() { q.ax = q.ax_to; q.ax_by = 0.0; } else { q.ax = or(q.ax, 0.0) + q.ax_by; } }
    }
    // ---- jumping fish: 100410e0 and 10041490 ----
    fn leap_fish(&mut self, e: Id) {
        self.glide(e); let w = self.water(); let q = &mut self.o[e]; if let Some(m) = &mut q.my { if m[0] == 0.0 { m[2] = m[3]; m[3] = 0.0; q.up = false; if let Some(a) = if q.mz.is_some() { &mut q.mz } else { &mut q.mx } { a[3] = a[2]; a[2] = 0.0; } } } let (x, y, z) = (q.x, q.y, q.z); if q.st == 1.0 && y < w { self.effect(x, y, z, 0x2e); self.sfx(0x5b, e); self.o[e].st = 2.0; } if self.o[e].st < 9.0 && !self.o[e].up && y > 864.0 { self.effect(x, y, z, 0x2d); self.sfx(0x5c, e); self.o[e].st = 9.0; self.o[e].wait = 60.0; }
    }
    pub fn fish1(&mut self, e: Id) { let px = self.p.px(); let q = &mut self.o[e]; if q.frame == 27 && q.my.is_some_and(|m| m[0] < 0.25) && q.left > 0.0 { q.left = 0.0; } self.pair_step(e); let w = self.o[e].wait; self.o[e].wait -= 1.0; if w == 0.0 { let q = &mut self.o[e]; q.x = q.hx; q.y = q.hy; q.z = q.hz; q.up = true; q.near = true; q.my = Some([15.0, 15.0, 0.0, 36864.0 / F]); q.mz = Some([0.0, 3.0, 0.0625, 0.0]); self.settle(e); self.set_anim(e, 3); let q = &mut self.o[e]; q.flip = px < q.x; q.dir = q.flip; } if self.o[e].st.t() { self.leap_fish(e); } if self.touch(e, 0) { self.wound(0x13, e); self.coach().hurts += 1; } }
    pub fn fish2(&mut self, e: Id) {
        let q = &mut self.o[e]; if q.i == 4 && q.mx.is_some_and(|m| m[0] > 9.0) && q.left > 0.0 { q.left = 0.0; } self.pair_step(e); if self.o[e].st == 0.0 { let l = self.p.left; let q = &mut self.o[e]; let w = q.wait; q.wait -= 1.0; if w < 0.0 { q.x = q.hx + if l { -188.0 } else { 188.0 }; q.y = q.hy; q.z = q.hz; q.dir = !l; q.up = true; q.mx = Some([0.0, 12.0, 0.40625, 0.0]); q.my = Some([12.0, 12.0, 0.0, 0.40625]); q.hp = 5.0; self.settle(e); self.set_anim(e, 6); } } if !self.o[e].st.t() { return; } self.leap_fish(e);
        if self.o[e].y > 976.0 { if self.o[e].hp < 1.0 { self.rest(e); } else { let q = &mut self.o[e]; q.wait = if q.st == 20.0 { q.hp } else { 60.0 }; q.st = 0.0; self.set_anim(e, 0); } }
        if self.o[e].st < 20.0 && !self.o[e].safe.t() { let d = self.struck(e, false, 100.0); if d.t() { let q = &mut self.o[e]; q.hp = if q.st == 9.0 { 60.0 } else { 0.0 } - d; if q.up { if let Some(m) = &mut q.my { m[2] = m[3]; m[3] = 0.0; } q.up = false; if let Some(m) = &mut q.mx { m[3] = m[2]; m[2] = 0.0; } q.dir = !q.dir; } self.set_anim(e, 9); self.o[e].st = 20.0; self.o[e].safe = 30.0; } else if self.grazed(e) { let q = &mut self.o[e]; q.safe = 30.0; if q.st != 9.0 { q.st = 21.0; q.hp = -1.0; } } else if self.touch(e, 0) { self.wound(0x13, e); self.coach().hurts += 3; } } let q = &mut self.o[e]; q.flip = q.dir;
    }
    // ---- gates: 1003ecb0 boulder rolled aside, 1003eec0 gate that is lifted and falls shut behind Hercules ----
    fn gate_here(&mut self, e: Id) { let (zone, st) = (self.o[e].zone, self.o[e].st); if self.coach().zone == zone { self.coach().gate = Some(e); } self.pr.gate_st.insert(i(zone), st); }
    pub fn stone_gate(&mut self, e: Id) { self.gate_here(e); let mut v = 0.0; let q = &mut self.o[e]; if q.st == 3.0 { if q.z < q.z1 { q.z += 4.0; v = -32.0; } else { q.st = 9.0; self.sfx(-0x800, e); } } let (x, y, z) = self.at(e); for q in self.o[e].kids.clone() { let q = &mut self.o[q]; if q.ty != 0x202b { q.x = x + q.dx; q.y = y + q.dy; q.z = z + q.dz; if q.ty == 0x4031 { q.pull = v; } } } }
    pub fn lift_gate(&mut self, e: Id) {
        self.gate_here(e); if self.again(e, 512.0) { let q = &mut self.o[e]; q.y = q.y1; let ty = q.ty; self.train_start(e, ty); if self.o[e].anew { return; } } /* left behind it is made again on the ground, and rises again */ let px = self.p.x / F; let q = &mut self.o[e]; if q.st == 1.0 { if q.y > q.y1 - 128.0 { q.y -= 2.0; } if px > q.x + 192.0 { q.st = 2.0; q.up = true; q.my = Some([0.0, 19.0, 0.0, 126976.0 / F]); self.sfx(0x4b, e); } } else if q.st == 2.0 || q.st == 4.0 { let n = self.bounce(e, false); if self.o[e].st == 2.0 && n & 1 != 0 { self.o[e].st = 4.0; self.sfx(0x4c, e); } else if n & 2 != 0 { let q = &mut self.o[e]; q.st = 0.0; q.y = q.y1; } }
        let (x, y, z) = self.at(e); let y1 = self.o[e].y1; for q in self.o[e].kids.clone() { let q = &mut self.o[q]; if q.ty == 0x403b { q.x = x + q.dx; q.y = y + q.dy; q.z = z + q.dz; } else { q.y = (y1 - y) / 4.0 + 756.0; } }
    }
    pub fn bridge(&mut self, e: Id) { // 100418a0, planks 10041ad0 and 10041b70: each waits for the one before it to fall; those that make no sound carry him down
        if self.dying { return; } let water = self.water();
        let on = self.p.on.is_some_and(|o| self.o[o].of == Some(e)); let q = &mut self.o[e]; if !q.st.t() { if on { q.wait -= 1.0; if q.wait < 0.0 { q.st = 1.0; } } else { q.wait = 30.0; } } let mut go = if q.st.t() { 2.0 } else { 0.0 };
        for k in q.kids.clone() { let q = &mut self.o[k]; if q.gone { continue; } if !q.st.t() && go == 2.0 { q.st = 1.0; q.wait = 6.0; } go = or(q.st, 0.0); let mut fall = false; if q.st == 1.0 { q.wait -= 1.0; fall = q.wait < 0.0; }
            if fall { q.st = 2.0; let w = i(q.word); if w != 0 { if q.ty == 0x4035 { q.deck = false; } self.sfx(0xc069 + w, k); } let m = some(0xe00, 1024); let g = frac(0x8000, 0x6000); let q = &mut self.o[k]; q.up = true; q.my = Some([0.0, m, 0.0, g]); }
            if self.o[k].st == 2.0 { let (x, y, z) = self.at(k); let over = self.o[k].ty == 0x403e && y > water; if over { self.effect(x, y, z, 0x2e); } let hit = self.fall_on(k) & 1 != 0; let (x, y, z) = self.at(k); if hit { self.rubble(x, y, z); } if hit || over || y > 2000.0 { self.o[k].gone = true; } } }
    }
    pub fn windmill(&mut self, e: Id) {
        if self.again(e, 512.0) { let q = &mut self.o[e]; q.v = 0.0; q.ay = 0.0; q.shine = 0.0; q.wind = None; } let q = &mut self.o[e]; let v = i(q.v) as f64; q.v = (q.v + 0.0625).min(8.0); q.ay += i(q.v) as f64; let speed = q.v; let w = match q.wind { Some(w) => w, None => { let w = self.o.add(Ent { st: 0.0, goal: 0.0, at: 0.0, ..Default::default() }); self.o[e].wind = Some(w); w } };
        let w = &mut self.o[w]; if w.st == 0.0 { if speed == 8.0 && rand(20) == 1 { let v = rand(1024) as f64 / 256.0; w.st = 2.0; w.goal = (i(8.0 - v) << 5) as f64; self.o[e].v = v; } } else if w.st == 1.0 { if w.goal < w.at { w.at -= 8.0; } else { w.st = 3.0; } } else if w.st == 2.0 { if w.at < w.goal { w.at += 6.0; } else { w.goal = -w.goal; w.st = 1.0; } } else if w.at < 0.0 { w.at += 6.0; } else { w.st = 0.0; w.at = 0.0; }
        for q in self.o[e].kids.clone() { self.o[q].pull = v; } let q = &mut self.o[e]; if !q.shine.t() { q.shine = (96 + rand(128)) as f64; q.gust = (20 + rand(40)) as f64; } let g = q.gust; q.gust -= 1.0; if g < 0.0 { let s = 0x40c3 + rand(2); self.sfx(s, e); self.o[e].gust = (20 + rand(40)) as f64; }
    } // the last two: his wings, effect 0x2c, 10042220 and 10042280
    pub fn idler(&mut self, e: Id) { self.pair_step(e); } // 10041f80
    pub fn range(&mut self, e: Id) { // 1003f720: all five targets of a stand hit = the pot opens
        let kids = self.o[e].kids.clone(); let up = |g: &Self| kids.iter().copied().filter(|q| g.o[*q].ty == 0x4a && g.o[*q].st != 9.0).collect::<Vec<_>>(); if self.off(e, 512.0, N) { for q in up(self) { self.o[q].ax = -256.0; } } /* taken away: they rise again */ let hx = self.o[e].hx; if self.pr.paid.contains(&hx) || !up(self).is_empty() { return; } self.pr.paid.push(hx); /* 10070008: kept over a life */ self.pr.ranges_done += 1; let Some(q) = kids.iter().copied().find(|q| self.o[*q].ty == 0x4b) else { return }; self.set_anim(q, 1); let (x, y, z) = self.at(q); for n in 0..4 { let k = self.t.u32(0x10066e90 + self.pr.ranges_done as u32 * 16 + n * 4); self.item(x, y, z, k); }
    }
    pub fn popup(&mut self, e: Id) { // 1003f8d0: raised while on the screen, hit by a thrown boulder or a blow
        if self.o[e].st == 9.0 { let q = &mut self.o[e]; let w = q.wait; q.wait -= 1.0; if !w.t() { q.wait = 0.0; q.frame = 0; q.solid = 0.0; } return; } let on = self.in_picture(e); let q = &mut self.o[e]; if !q.st.t() { if on { q.st = 1.0; self.sfx(0x56, e); } } else if q.st == 1.0 { q.ax += 4.0; if q.ax > 0.0 { q.ax = 0.0; q.st = 2.0; } } if !on { self.o[e].st = 0.0; } if self.o[e].ax < -192.0 { return; }
        let power = self.power_hit(self.box0(e), false); let ball = !power && self.thrown_at(e).is_some(); if power || ball || self.struck(e, false, 100.0).t() { self.sfx(0x5a, e); let (x, y, z) = self.at(e); self.rubble(x, y, z); let q = &mut self.o[e]; q.st = 9.0; q.wait = if ball { 3.0 } else { 0.0 }; if ball { self.coach().score += 2; } else { q.frame = 0; q.solid = 0.0; } }
    }
    pub fn prize(&mut self, e: Id) { self.shape_step(e); }
    // ---- statues: Training 0x4e (10042770, pieces 10042bd0), Thebes 0x49 (100361a0, pieces 100365f0) ----
    pub fn statue(&mut self, e: Id) {
        let five = self.level == 5; let all: Vec<Id> = self.o[e].kids.iter().copied().filter(|q| !self.o[*q].gone).collect(); if all.is_empty() { self.o[e].gone = true; return; } if !self.o[e].broken && self.off(e, 256.0, N) { let q = &mut self.o[e]; q.hp = if five { 50.0 } else { 35.0 }; q.anew = true; return; } /* taken away, and made anew when he comes back */ if self.o[e].dip.t() { for q in &all { self.o[*q].y -= 2.0; } self.o[e].dip = 0.0; } else if !self.o[e].broken { for q in &all { let q = &mut self.o[*q]; if q.y0.is_nan() { q.y0 = q.y; } if q.y < q.y0 { q.y += 1.0; } } }
        let broke = self.o[e].due; self.o[e].due = false; if !self.o[e].broken && !broke { for &q in &all { // every piece asks for itself, 100365f0
            let mut d = 0.0; let b = self.box0(q); let n = self.p.atk & 0x5f; if self.power_hit(b, false) { let q = &self.o[q]; d = if q.y != q.y0 { 0.0 } else if five { 1.0 } else { 2.0 }; } else if n != 0 && overlap(self.body(1), b) { self.p.atk &= !n; self.p.spent |= n; d = if n & 2 != 0 && self.stat.charge >= 200 { 99.0 } else { 1.0 }; self.blow_sound(n, 0x27a); } if d == 0.0 { continue; }
            let k = if d > 9.0 { 12 + rand(12) } else { 6 + rand(6) }; self.flakes(e, k, if d > 9.0 { 128 } else { 96 }); self.o[e].hp -= d; if d < 9.0 { self.sfx(if five { 0xd151 } else { 0xd070 }, e); } if self.o[e].hp > 0.0 { self.o[e].dip = 1.0; self.sfx(if five { 0xd152 } else { 0xd04c }, e); continue; } self.sfx(if five { 0xd150 } else { 0xd071 }, e); self.o[e].due = true; self.o[e].dip = 0.0; } } // it bursts in the next tick, state 2
        if broke { self.o[e].broken = true; if !five { self.checkpoint = 2; } let (x, y, z) = self.at(e);
            let late = |y: i32, w: i32, s: i32| [(rand(32) - 16) as f64, (y - rand(32)) as f64, -32.0, (w + rand(s)) as f64]; let l = [[16.0, -112.0, 0.0, N], [-24.0, -180.0, -16.0, N], [0.0, -32.0, -32.0, N], late(-64, 4, 8), late(-96, 6, 12)]; for [a, b, c, w] in l { if w.t() { self.late(x + a, y + b, z + c, w); } else { self.effect(x + a, y + b, z + c, 0x27); } }
            for &q in &all { let hx = self.p.x / F; let v = some(0x400, 512); let g = frac(0x5000, 0x2000); let q = &mut self.o[q]; let n = (i(q.word) & 3) as usize; let at = |l: [f64; 3]| l.get(n).copied().unwrap_or(N); let r = at([6.0, 5.0, 4.0]); q.solid = if five { 26.0 } else { 0.0 }; q.dir = hx > q.x; q.near = true; q.up = true; q.my = Some([v, v, 0.0, g]); q.mz = Some([r / 4.0, r, 10240.0 / F, 0.0]); q.mx = Some([1.75, 7.0, 12288.0 / F, 0.0]); q.sx = at([16.0, 8.0, 4.0]); q.sy = at([0.0, 12.0, 16.0]); q.ax = 0.0; q.ay = 0.0; } }
        if self.o[e].broken { for q in all { let r = &mut self.o[q]; r.ax += r.sx; r.ay += r.sy; let hit = self.bounce(q, true) & 1 != 0; let (x, y, z) = self.at(q); if hit { if five { self.sfx(0xd150, q); self.burst_stone(q); } else { self.sfx(0xd071, q); self.effect(x, y - 32.0, z, 0x27); let k = 8 + rand(11); self.flakes(q, k, 48); } } if hit || z < if five { -180.0 } else { -100.0 } || y > if five { 1408.0 } else { 832.0 } || self.off(q, 256.0, N) { self.o[q].gone = true; } } }
    }
    fn flakes(&mut self, e: Id, n: i32, tall: i32) {
        let (ex, ey, ez) = self.at(e); let blow = tall == 96; let w = if tall == 48 { 64 } else { 32 }; let up = if blow { 48.0 } else { 0.0 };
        if self.level == 5 { for _ in 0..n { let x = ex + rand(32) as f64 - 16.0; let y = ey - rand(tall) as f64 - up; let z = ez + rand(32) as f64 - 16.0; let frame = 9 + rand(2); let size = if blow { rand(128 - n * 4) + 64 - n * 4 } else { rand(160 - n * 3) + 64 - n * 2 } as f64 / 256.0; let set = self.chip(); self.splinter(x, y, z, frame, size, set); } return; }
        self.pieces(n, ex, ey, ez, 0x4041, &Fling { x: [0x100, 0x200, 0x1000, 0x1000], y: [0x800, 0x200, 0x4000, 0x2000], z: [0x200, 0x100, 0x2000, 0x1000], part: 1.0 }, |q| { q.x = ex + rand(w) as f64 - (w / 2) as f64; q.y = ey - rand(tall) as f64 - up; q.z = if tall == 48 { ez } else { ez + rand(32) as f64 - 16.0 }; q.bank = 0; q.a = 0; q.frame = [0x58, 0x59][rand(2) as usize]; q.size = if blow { rand(128 - n * 4) + 64 - n * 4 } else if tall == 48 { rand(160 - n * 3) + 72 - n * 3 } else { rand(160 - n * 3) + 64 - n * 2 } as f64 / 256.0; q.tumble = true; });
    } // 10042db0, 100367b0 a blow; 10042f90, 10036990 a charged sword (128); 10043160 a piece that lands (48)
    /// How the splinters of a burst stone fly
    pub fn chip(&self) -> impl FnOnce(&mut Ent) + use<> { let near = rand(2) != 0; let v = some(0x100, 512); let mx = [v, v, frac(0x1000, 0x1000), 0.0]; let v = some(0x800, 512); let my = [v, v, 0.0, frac(0x4000, 0x2000)]; let v = some(0x200, 256); let mz = [v, v, frac(0x2000, 0x1000), 0.0]; move |q| { q.near = near; q.mx = Some(mx); q.my = Some(my); q.mz = Some(mz); } }
    // ---- Phil: 1002cd30, script 1002d440 ----
    pub fn phil_think(&mut self, e: Id) { // table 10068138: 2 = 1002d1f0 beside a winch, which he turns while something waits to be moved, 4 = 1002d320, 0 = he only stands
        let need = self.coach().need; let st = self.o[e].st; if self.pr.talk == 4 { if !st.t() { self.phil_idle(e, 4); } return; } if self.pr.talk != 2 { return; }
        if st == 7.0 { if need != 1 { self.set_anim(e, 19); } } else if need == 1 { self.o[e].dir = false; self.set_anim(e, 17); } else if need == 0 && !st.t() { self.phil_idle(e, 6); }
    }
    fn phil_idle(&mut self, e: Id, n: i32) { let px = self.p.x / F; let q = &self.o[e]; let v = if if q.dir { q.x < px } else { px < q.x } { 3 } else { [22, 25, 28, 37, 40, 43][rand(n) as usize] }; self.set_anim(e, v); } // idle gestures, turning towards Hercules
    pub fn phil(&mut self, e: Id) {
        let px = self.p.px(); let t = self.t.clone(); let st = self.o[e].st; let (dying, n) = (self.dying, self.p.n); if [12, 43, 44, 45].contains(&n) { self.pr.angry = 50; } else if self.pr.angry != 0 { self.pr.angry -= 1; } let angry = self.pr.angry != 0; let mut say = None; let c = self.coach(); // angry, 1006efa4: he has just used a weapon
        for (v, s, n) in [(&mut c.score, 0, 50), (&mut c.knocks, 1, 50), (&mut c.hurts, 2, 12)] { if *v != 0 { c.s[s] -= 1; if c.s[s] == 0 { *v -= 1; c.s[s] = n; } } } // each count fades with time
        if st == 11.0 || st == 0.0 { if c.score == 0 && c.hurts == 0 && c.knocks == 0 { c.bored += 1.0; } } else { c.bored = 0.0; } for v in &mut c.t { if *v != 0 { *v -= 1; } } let z = i(c.mine); let near = z > 0 && z < 6;
        if c.quiet != 0 { c.quiet -= 1; } else if !dying { let cap = if near { t.u16(0x1005c3b8 + z as u32 * 2) } else if z == 12 { 6 } else { i32::MAX }; let hurts = if near { 20 } else if z == 8 || z == 12 { 10 } else { i32::MAX };
            if c.score > cap { say = Some(t.u16(0x1005c3d0 + z as u32 * 2)); c.score = 0; c.quiet = 250; } else if near && c.knocks > 1 { if c.t[0] == 0 { say = Some(26); c.t[0] = 800; c.quiet = 100; c.knocks = 0; } } else if c.hurts > hurts { if c.t[1] == 0 { say = Some(t.u16(0x1005c3f0 + (c.b1 & 3) as u32 * 2)); c.b1 += 1; c.t[1] = 240; c.quiet = 160; c.hurts = 0; } }
            else if (near || z == 8 || z == 12) && !(c.bored < 251.0 || c.t[2] != 0) { say = Some(t.u16(if z != 12 && !angry { 0x1005c3f8 } else { 0x1005c400 } + (c.b2 & 3) as u32 * 2)); c.b2 += 1; c.t[2] = 350; c.quiet = 160; c.bored = 0.0; } } // table 1002d1d4: nothing in the other sections
        if let Some(n) = say { self.speech = 1000 + n; }
        let mine = self.zone(px); self.o[e].x = self.o[e].x.max(1272.0); let own = self.zone(self.o[e].x); let c = self.coach(); c.mine = mine; c.turning = 0; if mine != c.zone && mine != own { self.phil_go(e, mine); } self.coach().own = own; self.phil_step(e);
        if self.o[e].st == 10.0 { self.o[e].hide = true; } else { self.o[e].hide = false; self.pair_step(e); let q = &mut self.o[e]; if q.on { q.x += if q.dir { -1.0 } else { 1.0 } * (q.pace - 1.0); } q.flip = q.dir; let (gear, st, part) = (i(q.gear), q.st, i(q.part)); let c = self.coach(); c.gear = gear; if st == 7.0 { c.turning = 1; c.lever = part; } else if c.need == 2 { c.turning = 2; c.gear = 16; c.lever = 0x66; } c.lever2 = if st == 2.0 || st == 5.0 { part } else { 0 }; }
        let c = self.coach(); c.need = 0; c.winch = N; c.handle = N; let (zone, lever, lever2) = (c.zone, c.lever, c.lever2); for n in 0..self.ents.len() { let q = self.ents[n]; let Some(of) = self.o[q].of else { continue }; if self.off(of, 512.0, N) { continue; } let here = self.o[of].zone == zone; let r = &mut self.o[q]; let x = r.x; match r.ty { 0x2029 => { r.frame = lever; if here { self.coach().winch = x; } } 0x202b => { if lever2 != 0 { r.frame = lever2; } if here { self.coach().handle = x; } } 0x403a if here => self.coach().handle = x - 26.0, _ => {} } }
        let (gear, group, old) = { let c = self.coach(); (c.gear, c.group, c.hum) }; let hum = match group { Some(g) if gear != 0 => if self.o[g].ty == 0x32 { 0x60 } else { 0x5f }, _ => 0 }; if hum != old { if old != 0 { self.sounds.push(Sfx { id: -old, at: NOWHERE, from: None }); } if hum != 0 { self.sounds.push(Sfx { id: hum, at: NOWHERE, from: None }); } self.coach().hum = hum; } // goes on for as long as the winch turns
    }
    fn phil_go(&mut self, e: Id, z: f64) { for n in 0.. { let o = self.t.s16(SCRIPT + n * 6); if o == 20 && self.t.s16(SCRIPT + n * 6 + 4) as f64 == z { self.coach().zone = z; self.o[e].line = n as f64; return; } if o == 0 { return; } } }
    fn phil_warp(&mut self, e: Id, to: f64, n: i32) { // out of sight he follows the edge of the picture
        if self.in_picture(e) { return; } let x = self.cam.x; let d = (self.map.areas[0].row_z.get((i(self.o[e].z) >> 8) as usize).map_or(N, |v| *v as f64) - self.view().z) / 2.0; let c = i(x - 32.0) >> 6; let (mut a, mut j) = (0, 1); while (c + a) as f64 * 64.0 - x <= d { a += 1; } while x - (c - j) as f64 * 64.0 <= d { j += 1; } let lo = (((i(x) >> 6) - j - 2 - n) * 64) as f64; let hi = (((i(x) >> 6) + a + 2 + n) * 64) as f64; /* the columns of the map in sight, 10070e6c */ let q = &mut self.o[e]; if lo < to && q.x < lo { q.x = lo; } if to < hi && q.x > hi { q.x = hi; }
    }
    fn phil_step(&mut self, e: Id) {
        let at = SCRIPT.wrapping_add((i(self.o[e].line) * 6) as u32); let t = self.t.clone(); let (op, a, b) = (t.s16(at), t.s16(at + 2), t.s16(at + 4)); let (af, px) = (a as f64, self.p.px()); let st = self.o[e].st; let rest = st == 0.0 || st == 11.0;
        let Some(places) = &self.pr.places else { let mut m: [HashMap<i32, Id>; 2] = Default::default(); for &q in &self.ents { let r = &self.o[q]; if r.ai == Some(Ai::Pot) { m[0].insert(i(r.zone), q); } if matches!(r.ai, Some(Ai::StoneGate | Ai::LiftGate)) { m[1].insert(i(r.zone), q); } } self.pr.places = Some(m); return; };
        let of = |n: usize, z: i32| places[n].get(&z).map_or(0.0, |q| self.o[*q].st); let next = |q: &mut Ent| q.line += 1.0;
        match op {
            0 | 14 => {} 1 => { let q = &mut self.o[e]; q.x = af; q.y = b as f64; self.settle(e); next(&mut self.o[e]); }
            2 => { let c = self.coach(); let to = if b == 1 && c.winch.t() { c.winch } else if b == 2 && c.handle.t() { c.handle } else { af }; let d = (self.o[e].x - to).abs(); if st == 1.0 { if d < 66.0 { return self.set_anim(e, 8); } self.phil_warp(e, to, 0); let q = &mut self.o[e]; q.dir = q.x >= to; return; } if st == 21.0 { if d > 66.0 { self.set_anim(e, 7); } return; } if st == 22.0 { let q = &mut self.o[e]; if d < 16.0 { q.x = to; } return next(q); } self.set_anim(e, 6); let q = &mut self.o[e]; q.dir = q.x >= to; }
            3 => { self.pr.talk = a; let c = self.coach(); c.zone = b as f64; c.group = None; c.gate = None; c.winch = N; c.handle = N; next(&mut self.o[e]); }
            4 => if self.coach().group.is_some_and(|g| self.o[g].done) { next(&mut self.o[e]); },
            5 | 6 => {
                let z = i(self.pr.coach.as_ref().map_or(N, |c| c.own)); let (pot, shut) = (of(0, z), of(1, z)); let gate = self.coach().gate; let n = if op == 5 { 34 } else { 49 };
                if rest { if pot > 7.0 { if shut == 0.0 { self.set_anim(e, n); } else { self.o[e].st = 4.0; } self.o[e].dir = false; self.coach().opened = false; } else if self.coach().opened { self.set_anim(e, n); self.o[e].dir = false; self.coach().opened = false; } }
                else if st == 5.0 { if let Some(g) = gate { if self.o[g].st == 0.0 { self.o[g].st = if op == 5 { 3.0 } else { 1.0 }; self.sfx(if op == 5 { 0x49 } else { 0x4a }, g); } } } else if st == 9.0 { if let Some(g) = gate { if if op == 5 { self.o[g].st == 9.0 } else { af < self.p.x / F } { next(&mut self.o[e]); } } }
            }
            7 => { self.set_anim(e, 46); next(&mut self.o[e]); } 8 => { self.o[e].z = af; next(&mut self.o[e]); } 9 => if af < self.p.x / F { self.o[e].st = 0.0; next(&mut self.o[e]); } else { self.o[e].st = 10.0; },
            11 => { let q = &mut self.o[e]; q.x = q.x.min(b as f64).max(af); let d = q.x - px; if !self.in_picture(e) { self.phil_warp(e, px, 1); let q = &mut self.o[e]; q.dir = q.x >= px; } let dir = self.o[e].dir; if st == 1.0 { if if dir { d < -24.0 } else { d > 24.0 } { self.set_anim(e, 8); } return; } if st.t() || if dir { d < 1.0 } else { d >= 0.0 } { return; } if d.abs() > 96.0 { self.set_anim(e, 7); } }
            12 => { let n = if of(0, b) > 3.0 { a + 1 } else { 1 }; self.o[e].line += n as f64; } 13 => { self.set_anim(e, 0); next(&mut self.o[e]); } _ => next(&mut self.o[e]),
        }
    }
}
