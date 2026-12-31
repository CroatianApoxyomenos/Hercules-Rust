//! Forest and Thebes: birds, fish, the rock thrower, rock walls, scenery with a life of its own, people and traffic of the street.
//! Handlers and tables are those of ENG1.DLL; the address of each handler stands at its method.
use super::foes::{lane, lane_of};
use super::props::frac;
use super::*;

const N: f64 = f64::NAN;
/// sold: sellers who have thrown their goods; stream_at: tick of the last step of the water picture; drops: the rain under the cloud
#[derive(Default)]
pub struct State { sold: i32, stream_at: Option<i32>, drops: Vec<[f64; 3]> }
fn ai_of(l: i32, id: i32) -> Option<Ai> {
    use Ai::*; Some(match (l, id) { (3, 0x28) => Thrower, (3, 0x4d) => Salmon, (3, 0x51 | 0x52) => Voice, (3, 0x55) => Mist, (3, 0x31) => Falls, (3, 0x4b) => Stream, (5, 0x28) => Vendor, (5, 0x2a) => Stormy, (5, 0x2b) => Shaker, (5, 0x2c) => Gloomy, (5, 0x2d) => Sign, (5, 0x33 | 0x44) => Walker, (5, 0x34) => Charger, (5, 0x3f | 0x40) => Runner, _ => return None })
}
/// Thebans that walk: pace row, how far ahead they look, which surface flags stop them, script to play then, turn round at once
fn walk_of(id: i32) -> (i32, f64, i32, i32, bool) { if id == 0x33 { (0, 16.0, 6, 0, true) } else { (2, 24.0, 6, 8, false) } }
fn roll8(v: f64) -> f64 { (1024 - (i(v * 8.0) & 1023)) as f64 }

impl Play {
    // ---- helpers ----
    /// 100300c0: a new actor, object or effect of the level's tables
    pub fn make(&mut self, ty: i32, x: f64, y: f64, z: f64, set: impl FnOnce(&mut Ent)) -> Id {
        let k = ty & 0x7000; if k == 0x2000 { self.effect(x, y, z, ty & 0xfff); return self.fx.last().copied().unwrap_or(Id(0)); } if k == 0x4000 { return self.object(ty, x, y, z, set); }
        let r = self.d(0x18) + ty as u32 * 16; let list = self.t.u32(r + 4); let mut e = Ent { x, y, z, hx: x, hy: y, hz: z, ty, a: self.t.u32(r), list, bank: self.t.byte(r + 12), pairs: list != 0, i: if list != 0 { -1 } else { 0 }, left: 0.0, temp: true, st: 0.0, vx: 0.0, vy: 0.0, vz: 0.0, ..Default::default() }; set(&mut e); let e = self.o.add(e); if list != 0 { self.set_anim(e, 0); } self.fx.push(e); e
    }
    /// Script command -31; the types used are effects, or objects without a handler of their own
    pub fn shed(&mut self, e: Id, v: i32) {
        let (x, y, z) = self.at(e); if v == 0x403f && self.level == 1 { return self.scraps(x, y, z); } if v & 0x7000 != 0 { self.make(v, x, y, z, |_| {}); } if v == 0x2003 { let ang = ((self.tick & 7) << 7) as f64; if let Some(q) = self.fx.last() { let q = &mut self.o[*q]; q.mix = 1.0; q.glow = 160.0; q.ang = ang; q.deep = -16.0; q.flat = Some([0.0, 0.0]); } } // 1001a1d0
    }
    fn rows(&self, e: Id, n: i32) -> [f64; 3] { let q = &self.o[e]; let a = self.t.u32(self.d(0x18) + (q.ty & 0xfff) as u32 * 16 + 8).wrapping_add(((i(q.pace) - 1) * n * 2) as u32); [0, 2, 4].map(|k| self.t.s16(a.wrapping_add(k)) as f64) }
    fn stride(&mut self, e: Id) { if !self.o[e].on { return; } let r = self.rows(e, 2); let q = &mut self.o[e]; q.x += if q.dir { -r[0] } else { r[0] }; q.y += r[1]; } // 10029160
    pub fn stride3(&mut self, e: Id) { if !self.o[e].on { return; } let r = self.rows(e, 3); let q = &mut self.o[e]; q.x += if q.dir { -r[0] } else { r[0] }; q.y += r[1]; q.z += if q.near { r[2] } else { -r[2] }; } // 100291d0
    fn shove(&mut self, e: Id, v: f64) { let q = &mut self.o[e]; let x = q.x; q.x += if q.dir { -v } else { v }; let (dir, y, z) = (q.dir, q.y, q.z); if let Some(b) = self.box0(e) { if self.flags_at(if dir { b[0] } else { b[3] }, y, z) & 2 != 0 { self.o[e].x = x; } } } // the step that many Forest handlers share: undone in front of a wall
    pub fn scene_start(&mut self, e: Id, id: i32) -> bool {
        let Some(ai) = ai_of(self.level, id) else { return false }; let t = self.t.clone(); let q = &mut self.o[e]; q.ai = Some(ai); q.st = 0.0; q.on = true; q.pace = 1.0; q.dir = false; q.vx = 0.0; q.vy = 0.0; q.vz = 0.0;
        match ai {
            Ai::Thrower => { self.settle(e); let q = &mut self.o[e]; q.size = 2.0; q.dir = true; q.flip = true; q.st = 10.0; q.run = 2.0; q.hp = 100.0; /* only for the fireball, which steers at him: flag 0x200 */ self.set_anim(e, 2); self.pair_step(e); }
            Ai::Salmon => { let (x, y, z) = self.at(e); let d = self.flags_at(x - 32.0, y - 128.0, z) & 2 == 0; let q = &mut self.o[e]; q.dir = d; q.wait = rand(60) as f64; q.st = 1.0; self.set_anim(e, 0); }
            Ai::Voice => { q.wait = 1.0; q.hide = true; } Ai::Mist => { q.z += 24.0; q.flip = true; self.set_anim(e, 0); }
            Ai::Falls => { for n in 0..11 { let a = 0x100511b0 + n * 24; let s = |k: u32| t.s32(a + k) as f64 / F; if s(0) != q.x { continue; } q.x += s(4); q.y += s(8); q.z += s(12); q.flat = Some([0.0, t.s16(a + 16) as f64]); q.size = t.s16(a + 20) as f64 / 256.0; break; } q.mix = 1.0; self.sfx(0x8ca, e); }
            Ai::Runner => { q.y = 1248.0; q.near = id == 0x3f; let near = q.near; q.st = if near { 2.0 } else { 1.0 }; self.set_anim(e, near as i32); let q = &mut self.o[e]; q.pace = (rand(14) + 2) as f64; q.dust = true; }
            Ai::Stream => { self.settle(e); }
            _ => { self.settle(e); let halt = self.halt; let q = &mut self.o[e]; match ai {
                Ai::Vendor => { q.st = 1.0; q.told = 0.0; self.set_anim(e, 0); } Ai::Stormy => { q.dir = true; q.pace = 11.0; q.on = false; q.hp = (rand(50) + 30) as f64; q.tag = 0.0; q.t = 0.0; q.cloud = 69.0; self.set_anim(e, 0); } Ai::Shaker => self.set_anim(e, 0), Ai::Gloomy => { q.pace = 5.0; q.cloud = 66.0; self.set_anim(e, 0); }
                Ai::Sign => { q.st = halt as f64; self.set_anim(e, if halt != 0 { 0 } else { 2 }); } Ai::Charger => { q.pace = 1.0; q.near = true; q.always = true; self.set_anim(e, 0); }
                _ => if id == 0x33 { let n = rand(23); let dir = rand(2) != 0; let pace = (rand(3) & 1) + 1; q.dir = dir; q.pace = pace as f64; self.set_anim(e, n); } else { q.pace = (walk_of(id).0 + 1) as f64; q.dir = rand(2) != 0; let n = rand(6); self.set_anim(e, n); } } }
        }
        let q = &mut self.o[e]; if !matches!(ai, Ai::Thrower | Ai::Mist | Ai::Salmon) { q.flip = q.dir; } true
    }
    /// 1002ac10: distances in x, y, z, on the plane and in space, without a square root
    pub fn gap(&self, a: [f64; 3], b: [f64; 3]) -> [f64; 5] { let [x, y, z]: [i32; 3] = std::array::from_fn(|k| i((a[k] - b[k]).floor()).abs()); let (m, n) = (x.min(y), x.max(y)); [x, y, z, (m >> 2) + n + (m >> 3), (n.min(z) >> 2) + n.max(z) + (m >> 5) * 11].map(|v| v as f64) }
    pub fn ease_view(&mut self) { // Camera_EaseView, the camera lists of 10011810 and 10036b90, Training_LevelUpdate 1003ca50
        let me = [self.p.px(), self.p.py(), self.p.z]; let mut push = self.push5; let mut n = 1.0; for v in std::mem::take(&mut self.jolts) { push += v; n += 1.0; }
        let s = self.sway; self.swayed = s; let d = s - push / n; self.sway = if d.abs() <= 0.25 { s } else if d <= 8.0 && d > -86.0 { s - d / 2.0 - js::sign(d) * ((i(d * F) & 0x8000) as f64 / F) } else { s - d / 8.0 };
        if self.level == 1 { let z = self.zone(me[0]); let to = if z == 12.0 || z > 14.0 && z < 18.0 { 0.0 } else { 62.0 }; let l = self.lift; self.lift = if l <= to { to } else { l - if l - to < 9.0 { 1.0 } else { 4.0 } }; }
        if self.r.ring || self.level > 5 { return; } let mut far = 0;
        if self.level == 5 { for &e in &self.ents { if self.o[e].ty == 0x202d { let (x, y, z) = self.at(e); let [_, dy, dz, r, _] = self.gap([x, y, z], me); if dz < 65.0 && dy < 129.0 && (x - self.cam.x).abs() < 500.0 { self.lift = if r < 200.0 { if r < 160.0 { 32.0 } else { 32.0 - ((r - 160.0) * 32.0 / 40.0).trunc() } } else { 0.0 }; } } } let r = self.gap([9888.0, 1120.0, 0.0], me)[4]; far = if r < 800.0 { -300 } else if r < 1024.0 { ((600.0 * r / 1024.0) as i32 - 600) / 2 } else { 0 }; } // the arena of the harpies is seen from further away. 10011810 asks for a turn of 256 too, but 10026730 leaves out the first of that list (100268d7) and nobody else asks
        let q = i(self.zoom_now); let w = q - far; self.zoom_now = (q - if w.abs() > 16 { w >> 3 } else if w < 0 { (w >> 1) - (w & 1) } else { (w >> 1) + (w & 1) }) as f64; // 10026730
    }
    // ---- Forest: the giant at the back who throws rocks, actors 0x28 (100086f0) and 0x4a (10009a20) ----
    fn go_on(&mut self, e: Id, st: i32, n: i32) { self.o[e].st = st as f64; self.set_anim(e, n); self.pair_step(e); }
    pub fn thrower(&mut self, e: Id) {
        let (px, py, w) = (self.p.x / F, self.p.py(), self.water()); let st = i(self.o[e].st); let walk = |g: &mut Self| { g.o[e].run = 2.0; g.go_on(e, 10, 2); };
        if st == 9 || st == 10 { let v = self.o[e].run; self.shove(e, v); let q = &self.o[e]; if q.i == 3 && q.left == 0.0 && q.y < w { self.sfx(if st == 9 { 0xe0de } else { 0xe0dd }, e); } } if st < 0x25 { self.settle(e); }
        if st == 0x25 { if self.o[e].y > w { if self.tick & 16 != 0 { let q = &mut self.o[e]; q.sy = (q.sy - 0.015625).max(0.2578125); } if self.pair_step(e) { self.o[e].gone = true; } } else { self.pair_step(e); } return; }
        if !self.pair_step(e) { return; } let (x, y, z) = self.at(e); let dir = self.o[e].dir;
        match i(self.o[e].st) {
            10 => self.go_on(e, 9, 1), 9 => { self.shove(e, -50.0); self.settle(e); let q = &mut self.o[e]; q.flip = q.dir; self.go_on(e, 11, 3); }
            11 => { let n = lane_of(z) - lane_of(self.p.z); if n > 3 || n < 1 || y > w && py < w || (x - px).abs() > 240.0 { walk(self); } else { self.go_on(e, 13, 4); } }
            13 => if self.off(e, 32.0, N) { self.go_on(e, 0x19, 5); } else { self.go_on(e, 15, 7); }
            15 => { let x = x + if dir { -20.0 } else { 20.0 }; let v = (px - x) / 30.0; self.make(0x4a, x, y - 130.0, z, |q| { q.ai = Some(Ai::Rock); q.size = 2.0; q.dir = dir; q.flip = dir; q.vx = if dir { -v } else { v }; q.vy = -12.0; q.vz = 8.0; q.cast = 36.0; q.hp = 1.0; }); self.go_on(e, 0x19, 5); }
            0x19 => walk(self), 0x23 => { self.go_on(e, 0x25, 20); let q = &mut self.o[e]; q.size = 2.0; q.sy = 2.0; } _ => {}
        }
    }
    pub fn rock(&mut self, e: Id) { // strike it to send it back at him
        let water = self.water(); let q = &mut self.o[e]; q.z -= q.vz; let far = (self.p.z - q.z).floor(); if far > 256.0 || far < -512.0 { q.gone = true; return; } q.y += q.vy; let v = q.vx; self.shove(e, v); let q = &mut self.o[e]; q.vy += 1.0; let (x, y, z) = (q.x, q.y, q.z); if y.floor() > water { self.make(0x49, x, water, z, |q| { q.ai = Some(Ai::Splash); q.size = 1.5; q.mix = 1.0; }); self.sfx(0xcb, NOWHERE); self.o[e].gone = true; return; }
        if self.try_land(e, false) { let q = &mut self.o[e]; q.vy = -q.vy / 2.0; self.sfx(0xd0d0, e); } let n = (self.p.atk | self.p.spent) & 0x1b; // a blow that has already hit something counts too
        if n != 0 && overlap(self.body(1), self.box0(e)) { self.blow_sound(n, 0x27a); if n & 0x13 == 0 { self.sfx(0x8cf, e); self.shards(e, 0x100510e0, 12, true); self.o[e].gone = true; return; } self.sfx(0xce, NOWHERE); let q = &mut self.o[e]; q.vz = -5.5; q.vx = -q.vx; q.vy = -q.vy; self.p.atk = 0; self.p.spent = 0; }
        else if self.touch(e, 0) { self.sfx(0xcf, NOWHERE); let x = self.o[e].x; self.hurt(3, x, 0x66); self.shake = 8.0; self.shards(e, 0x100510e0, 12, true); self.o[e].gone = true; return; }
        let q = &self.o[e]; let (x, z) = (q.x, q.z); let g = if q.vy > 0.0 { self.ents.iter().copied().find(|q| { let q = &self.o[*q]; q.ai == Some(Ai::Thrower) && !q.gone && (q.z - z).abs() <= 32.0 && (q.x - x).abs() <= 80.0 }) } else { None }; if let Some(g) = g { self.sfx(0xd0cd, e); self.sfx(0xe0e0, e); self.shards(e, 0x100510e0, 12, true); self.go_on(g, 0x23, 12); self.o[e].gone = true; return; } self.step(e);
    }
    pub fn splash(&mut self, e: Id) { let (n, l) = (self.o[e].i, self.o[e].left); self.step(e); let q = &mut self.o[e]; if q.i < n || q.i == n && q.left >= l { q.gone = true; } } // 1000d440: once through; the small one has a single picture
    // ---- Forest: pieces that fly off and bounce, objects 0x28 to 0x46 (1000c940) and those of Training's birds (10043ea0) ----
    /// A line of a table of pieces: type and place around the thing
    fn piece_at(&self, e: Id, a: u32) -> (i32, f64, f64, f64) { let (x, y, z) = self.at(e); let t = &self.t; (t.u16(a + 6), x + t.s16(a) as f64, y + t.s16(a + 2) as f64, z + t.s16(a + 4) as f64) }
    pub fn shards(&mut self, e: Id, table: u32, n: u32, wet: bool) { self.sfx(0xcc, NOWHERE); for k in 0..n { let (ty, x, y, z) = self.piece_at(e, table + k * 8); self.shard(ty, x, y, z, wet, |_| {}); } }
    fn shard(&mut self, ty: i32, x: f64, y: f64, z: f64, wet: bool, set: impl FnOnce(&mut Ent)) { let vx = some(-0x500, 0xa00); let vy = -some(0x200, 0x600); self.object(ty, x, y, z, |q| { q.ai = Some(Ai::Bit); q.vx = vx; q.vy = vy; q.wet = wet; q.cast = if wet { 36.0 } else { 0.0 }; set(q); }); }
    pub fn bit(&mut self, e: Id) {
        let w = self.water(); let q = &mut self.o[e]; q.vy += 0.5; q.y += q.vy; let (x, y, z, vx, still) = (q.x, q.y, q.z, q.vx, q.still); if vx.t() { if self.level != 1 { self.shove(e, vx); } else if self.flags_at(x + vx + 16.0, y, z) & 7 == 0 { self.o[e].x += vx; } } /* 10043ea0 */ if !still { self.step(e); } let sunk = self.level == 3 && y > w; if self.off(e, 100.0, 200.0) { self.o[e].gone = true; return; } if !self.try_land(e, false) && !sunk { return; }
        let (x, y, z) = self.at(e); if self.p.y / F - y > 64.0 { self.o[e].gone = true; return; } if sunk && self.o[e].wet { self.make(if self.tick & 1 != 0 { 0x48 } else { 0x49 }, x, w, z, |q| { q.ai = Some(Ai::Splash); q.size = 0.5; q.mix = 1.0; }); self.o[e].gone = true; return; }
        let q = &mut self.o[e]; if sunk && q.gone { return; } q.vy = -q.vy / 3.0; if q.vy.abs() < 10240.0 / F { q.vx = 0.0; q.still = true; if !q.melts { q.gone = true; } else if rand(0x800) < 0x100 { q.size = or(q.size, 1.0) / 2.0; if q.size < 0.125 { q.gone = true; } } }
    }
    fn feathers(&mut self, e: Id) { for n in 0..10 { let (_, x, y, z) = self.piece_at(e, 0x10051140 + n * 8); let k = rand(15); let flip = rand(2) == 0; let (vx, vy, size) = (some(-0x100, 0x200), some(0, 0x200), some(0x80, 0x80)); self.object(0x4038, x, y, z, |q| { q.ai = Some(Ai::Feather); q.i = k; q.flip = flip; q.vx = vx; q.vy = vy; q.size = size; }); } } // 1000d0c0
    pub fn feather(&mut self, e: Id) { // 1000cc30
        if self.o[e].lies == 2.0 { self.o[e].left = 999.0; } self.step(e); if self.off(e, 100.0, 200.0) { self.o[e].gone = true; } let q = &mut self.o[e]; if q.lies.t() { if q.lies == 1.0 && (q.i == 3 || q.i == 12) { if rand(0x8000) & 6 == 0 { q.gone = true; } else { q.lies = 2.0; q.left = 999.0; } } return; }
        q.vy += 1536.0 / F; q.y += q.vy; let v = q.vx; self.shove(e, v); if self.try_land(e, false) { if self.p.y / F - self.o[e].y > 64.0 { self.o[e].gone = true; } self.o[e].lies = 1.0; }
    }
    // ---- Forest: rock walls 0x4c and 0x4e (1000a010, 1000a490). Fifty blows, or one full power punch ----
    pub fn rock_hit(&mut self, e: Id) {
        let t = self.t.clone(); let (px, pz) = (self.p.x / F, self.p.z); let q = &mut self.o[e]; let deep = q.ty == 0x4e; if deep && lane_of(q.z) != lane_of(pz) { return; } if q.rec.t() { q.rec -= 1.0; q.y += t.s32(0x1004fc1c + q.rec as u32 * 4) as f64 / F; } if deep { if (q.x - px).abs().floor() > 159.0 { q.rock = 50.0; } } else if self.off(e, 512.0, 512.0) { self.o[e].rock = 50.0; return; } // taken away there and made anew whole
        let b = self.box0(e); let n = self.p.atk & 0x5f; let hit = n != 0 && overlap(self.body(1), b); let full = hit && n & 2 != 0 && self.stat.charge > 200; let shot = !hit && self.power_hit(b, false); if !hit && !shot { return; } let (x, y, z) = self.at(e); if hit { self.p.atk &= !n; self.p.spent |= n; self.blow_sound(n, 0x27a); } else if self.o[e].was.is_some_and(|w| y != w[1]) { return; } // a power is used up all the same
        let crack = if deep { 0xcd } else { 0xcc };
        if !full { self.o[e].rock -= 1.0; if self.o[e].rock > 0.0 { self.p.atk = 0; self.sfx(0xce, NOWHERE); self.o[e].rec = 5.0; let mx = (x + self.p.px()) / 2.0; self.sfx(crack, NOWHERE); for _ in 0..if deep { 2 } else { 4 } { let a = 0x1004fbb8 + rand(12) as u32 * 8; let (vx, vy) = if deep { (some(-0x280, 0x500), -some(0x180, 0x480)) } else { (some(-0x300, 0x600), -some(0x200, 0x600)) }; self.shard(t.u16(a + 6), mx + t.s16(a) as f64, y + t.s16(a + 2) as f64, z + t.s16(a + 4) as f64, !deep, |q| { q.vx = vx; q.vy = vy; if deep { q.cast = 35.0; } }); } self.effect(mx, y, z - 48.0, 0x27); return; } }
        self.o[e].gone = true; self.shake = 8.0; self.sfx(0xcf, NOWHERE); self.sfx(crack, NOWHERE); for n in 0..13 { let (ty, x, y, z) = self.piece_at(e, 0x1004fb50 + n * 8); let vx = some(-0x300, 0x600); let vy = -some(0x200, if deep { 0xa00 } else { 0x600 }); self.shard(ty, x, y, z, !deep, |q| { q.vx = vx; q.vy = vy; }); }
        let back = if deep { -48.0 } else { -16.0 }; for [a, b, c] in [[0.0, -48.0, -16.0], [40.0, -32.0, back], [-40.0, -16.0, back]] { self.effect(x + a, y + b, z + c, 0x27); }
    }
    // ---- Forest: water life and scenery ----
    pub fn fish(&mut self, e: Id) { // actor 0x2b (10008e10) and the ring it leaves, 0x56 (10009100)
        if !self.o[e].out { let q = &mut self.o[e]; let w = q.wait; q.wait -= 1.0; if w >= 0.0 { return; } q.out = true; q.x = q.hx; q.y = q.hy; q.z = q.hz; q.vx = 0.0; q.vz = 0.0; let r = rand(0x8000); let h = r >> 8; let n = r % 3 + 1; let low = (r & 255) as f64 / 256.0;
            if n == 1 { q.x += ((h & 127) - 64) as f64; q.z += ((h & 15) - 8) as f64; q.dir = rand(128) < 65; } else if n == 2 { q.x += ((h & 63) - 32) as f64; q.z += (h & 63) as f64; q.vz = -0.5 - low; q.dir = h & 16 != 0; } else { q.dir = h & 16 == 0; q.vx = -1.0 - low; q.x += if q.dir { -(h & 63) } else { h & 63 } as f64; } q.flip = q.dir; let (x, y, z, vx, vz, dir) = (q.x, q.y, q.z, q.vx, q.vz, q.dir); self.set_anim(e, n);
            let q = self.make(0x56, x - vx, y, z - vz - 4.0, |q| { q.ai = Some(Ai::Ring); q.dir = dir; q.flip = dir; q.vx = vx; q.vz = vz; q.mix = 1.0; }); self.set_anim(q, n); self.pair_step(e); return; }
        let q = &mut self.o[e]; q.x += if q.dir { -q.vx } else { q.vx }; q.z += q.vz; if self.pair_step(e) { self.o[e].out = false; self.o[e].wait = rand(120) as f64; self.set_anim(e, 0); self.pair_step(e); }
    }
    pub fn ring(&mut self, e: Id) { let q = &mut self.o[e]; q.x += if q.dir { -q.vx } else { q.vx }; q.z += q.vz; if !q.vz.t() { if q.vx.t() && q.i > 16 { q.vx /= 2.0; } } else if q.i > 8 { q.vx /= 2.0; q.vz /= 2.0; } if self.pair_step(e) { self.o[e].gone = true; } }
    pub fn salmon(&mut self, e: Id) { // 1000e200
        let q = &mut self.o[e]; if q.st == 1.0 { let w = q.wait; q.wait -= 1.0; if w < 0.0 { q.wait = rand(60) as f64; q.x = q.hx; q.y = q.hy; q.z = q.hz; q.st = 33.0; self.set_anim(e, 1); } self.pair_step(e); return; }
        if q.st == 2.0 { q.y -= 4.0; let (x, y, z) = (q.x + if q.dir { -32.0 } else { 32.0 }, q.y, q.z); if self.flags_at(x, y, z) & 2 != 0 && rand(0x8000) > 0x5ff { self.pair_step(e); return; } self.go_on(e, 0x1d, 3); return; }
        if self.pair_step(e) { let up = self.o[e].st == 33.0; self.o[e].st = if up { 2.0 } else { 1.0 }; self.set_anim(e, if up { 2 } else { 0 }); if !up { self.pair_step(e); } }
    }
    pub fn voice(&mut self, e: Id) { let q = &mut self.o[e]; let w = q.wait; q.wait -= 1.0; if w >= 0.0 { return; } q.wait = (((rand(48) >> 4) + 3) * 30) as f64; let near = if q.ty == 0x51 { 0 } else { 1 }; let s = if rand(0x8000) < 0x2700 { 0xc5 + near } else if rand(0x8000) < 0x4000 { 0xc7 + near } else { 0xc9 }; self.sfx(0x5800 | s, e); } // unseen animals, 1000e470 and 1000e560
    pub fn mist(&mut self, e: Id) { self.pair_step(e); } // 1000c910
    pub fn falls(&mut self, e: Id) { self.step(e); } // 1000d350
    pub fn stream(&mut self, _e: Id) { if self.sc.stream_at != Some(self.tick) { self.sc.stream_at = Some(self.tick); self.map.slide(0, 0, -16); } } // 1000d460: the water picture runs, once a tick
    // ---- birds: Forest 0x2e (1000ae00, 1000b3f0, choices 1000af20), Training 0x38 (100433d0, 10043440, choices 10043b50) ----
    pub fn bird_start(&mut self, e: Id) {
        let one = self.level == 1; let q = &mut self.o[e]; q.vx = 0.0; q.vy = 0.0; q.dir = false; q.turned = 0.0; let (x, y, z) = (q.x, q.y, q.z); let f = self.floor(x, y, z); if one { self.o[e].st = 33.0; self.set_anim(e, 2); } /* 100433d0 sets 1 and goes on to the next */
        else if f.down.is_some_and(|d| d > 128.0) { let d = self.flags_at(x - 32.0, y + 128.0, z) & 2 == 0; self.o[e].dir = d; self.o[e].st = 27.0; self.set_anim(e, 0); } else { self.settle(e); self.o[e].y -= 8.0; self.o[e].st = 38.0; self.set_anim(e, 4); }
        let q = &mut self.o[e]; if one { q.dir = q.flip; } else { q.flip = q.dir; } q.wild = true; q.awake = Some(false);
    }
    fn bird_move(&mut self, e: Id) { // 1000b250, 10043d80
        let q = &mut self.o[e]; q.y += q.vy; let (old, y, z, dir) = (q.x, q.y, q.z, q.dir); let x = old + if dir { -q.vx } else { q.vx }; if self.level != 1 { q.x = x; if let Some(b) = self.box0(e) { if self.flags_at(if dir { b[0] } else { b[3] }, y, z) & 2 != 0 { self.o[e].x = old; } } return; }
        if self.flags_at(x + if dir { -16.0 } else { 16.0 }, y, z) & 7 == 0 { self.o[e].x = x; } else if self.o[e].st != 9.0 && self.o[e].st != 35.0 { self.o[e].st = 9.0; self.set_anim(e, 3); }
    }
    pub fn bird(&mut self, e: Id) {
        let px = self.p.x / F; let one = self.level == 1; if self.o[e].awake != Some(true) { if (self.o[e].x - self.cam.x).abs() > 416.0 { return; } self.o[e].awake = Some(true); } // made 256 px beyond the edge of the picture
        let lift = |g: &mut Self| { let (x, y, z) = g.at(e); let n = if one { 38.0 } else { 40.0 }; if let Some(d) = g.floor(i(x) as f64, i(y) as f64, i(z) as f64).down { if d < n { g.o[e].y += d - n; } } }; let slow = |q: &mut Ent| q.vx = (q.vx - 0.5).max(0.0); let fast = |q: &mut Ent| q.vx = (q.vx + 0.5).min(8.0); let st = i(self.o[e].st); if one || ![0x26, 0x1b, 0x21].contains(&st) { lift(self); }
        let (x, y, z) = self.at(e); let dx = x - px; let a = dx.abs(); let high = if self.attr(i(x) as f64, i(y) as f64, i(z) as f64) == 26 && one { 255.0 } else { y - self.p.y / F }; let same = lane_of(z) == lane_of(self.p.z); let n = self.o[e].i; let steer = |q: &mut Ent| { if !one { return; } if high > -64.0 { q.y -= 6.0; } if high < -128.0 { q.y += 6.0; } };
        let level = |g: &mut Self| { let q = &mut g.o[e]; q.vy = 0.0; q.st = 2.0; q.vx = 8.0; g.set_anim(e, 2); };
        match st {
            2 | 0x27 => if self.pair_step(e) { self.bird_next(e, dx, same); } else { steer(&mut self.o[e]); self.bird_move(e); }
            9 => { if n < 14 { slow(&mut self.o[e]); } else { fast(&mut self.o[e]); } self.bird_move(e); if self.pair_step(e) { self.bird_next(e, dx, same); } else { steer(&mut self.o[e]); } }
            0x1b => { if same && a < (240 + rand(96)) as f64 { self.feathers(e); self.o[e].st = 34.0; self.set_anim(e, 5); self.o[e].i = 10; } self.pair_step(e); }
            0x26 => self.go_on(e, 0x21, 1),
            0x21 => 'b: { if n > 5 { let q = &mut self.o[e]; if n < 10 { (q.vy, q.vx) = if n == 6 { (-1.5, 2.0) } else if n == 7 { (-3.0, 2.667) } else { (-6.0, 4.0) }; } else { q.vx = 8.0; } if !one { self.bird_move(e); if self.pair_step(e) { level(self); self.o[e].i = 2; } break 'b; } q.y += q.vy; let d = if q.dir { -1.0 } else { 1.0 }; let (x, y, z) = (q.x + d * q.vx, q.y, q.z); if self.flags_at(x + d * 16.0, y, z) & 7 == 0 { self.o[e].x = x; } } if self.pair_step(e) { level(self); self.o[e].i = 2; } }
            0x22 => { let q = &mut self.o[e]; if n < 10 { q.vx = (q.vx - 0.25).max(4.0); } else if n < 16 { q.vx = (q.vx + 1.0).min(16.0); q.vy = if q.vy + 1.0 > 12.0 { 6.0 } else { q.vy + 1.0 }; } else if n < 21 { q.vx = (q.vx - 0.5).max(4.0); q.vy = (q.vy - 1.0).max(-6.0); } else { fast(q); } if q.anim != 5.0 { level(self); } self.bird_move(e); self.pair_step(e); }
            0x23 => { self.bird_move(e); lift(self); if self.pair_step(e) { self.o[e].gone = true; } return; }
            0x2b | 0x2c => { let q = &mut self.o[e]; if n < 8 { slow(q); } else if n > 15 { fast(q); } else { q.z += if st == 0x2b { -8.0 } else { 8.0 }; if n == 8 { q.vx = 0.0; } } self.bird_move(e); lift(self); if self.pair_step(e) { self.o[e].z = lane(self.o[e].z); self.bird_next(e, dx, same); } } // into the next lane
            0x2d => { self.o[e].vy -= 0.5; self.bird_move(e); self.pair_step(e); if self.off(e, 100.0, 60.0) { self.rest(e); } }
            _ => { self.o[e].st = 2.0; self.set_anim(e, 2); }
        }
        let q = &mut self.o[e]; q.flip = q.dir; if q.st == 35.0 || q.asleep { return; } let n = if one && self.touch(e, 0) { 0.0 } else { self.struck(e, true, 100.0) }; if one && !n.t() && self.p.spent != 0 && !self.touch(e, 0) && self.grazed(e) { let s = self.p.spent; self.blow_sound(s, 0x27a); } if !n.t() && self.touch(e, 0) { let x = self.o[e].x; self.hurt(if one { 0x11 } else { 0x12 }, x, 0); if let Some(c) = &mut self.pr.coach { c.hurts += 2; } } if n.t() || one && self.try_land(e, false) { self.kill(e); } else if self.off(e, 500.0, 320.0) { self.rest(e); }
    }
    /// At the start of a level: things that walk on far beside the picture are only made when their place comes near
    pub fn unborn(&mut self, e: Id) -> bool { if self.o[e].awake == Some(true) { return false; } if (self.o[e].hx - self.cam.x).abs() < 417.0 { self.o[e].awake = Some(true); return false; } self.rest(e); true }
    /// Taken away; made again when its place comes near once more
    pub fn rest(&mut self, e: Id) { let q = &mut self.o[e]; q.x = q.hx; q.y = q.hy; q.z = q.hz; q.asleep = true; q.hide = true; }
    fn bird_next(&mut self, e: Id, dx: f64, same: bool) {
        let one = self.level == 1; let r = rand(0x8000); let (x, y, z) = self.at(e); let (dir, home) = (self.o[e].dir, x - self.o[e].hx); let above = y - self.p.y / F; let ahead = if dir { -dx } else { dx }; let wall = |g: &Self, x: f64, z: f64| g.flags_at(x, if one { 0.0 } else { y }, z) & 2 != 0;
        if if one { home.abs() > 640.0 } else { home > 640.0 && dx < 0.0 || home < -640.0 && dx > 0.0 } { self.o[e].vy = 0.0; return self.go_on(e, 0x2d, 2); }
        if !one { let n = rand(1024) as f64 / 256.0; self.o[e].vy = if above >= -16.0 { -2.0 } else { 2.0 } - n + if above <= -128.0 { 4.0 } else { 0.0 }; let n = self.o[e].turned; if n.t() { self.o[e].turned = 0.0; if n == 2.0 { return self.go_on(e, 2, 2); } } if wall(self, x + if dir { -64.0 } else { 64.0 }, z) { self.o[e].turned = 2.0; return self.go_on(e, 9, 3); } }
        if !same && r > 0x4000 { let s = if lane_of(z) <= lane_of(self.p.z) { 1.0 } else { -1.0 }; let w = if one || s > 0.0 { 1.0 } else { 64.0 }; if !wall(self, x, z + s) && !wall(self, x + if dir { -w } else { w }, z + s) { return if s > 0.0 { self.go_on(e, 0x2c, 10) } else { self.go_on(e, 0x2b, 9) }; } }
        if ahead > 58.66 { return self.go_on(e, 9, 3); } if r & 6 == 0 { return self.go_on(e, 0x27, 7); } if ahead < -58.66 && ahead > -176.0 && same { return if one && self.dying { self.go_on(e, 0x27, 7) } else { self.go_on(e, 0x22, 5) }; } if r & 8 != 0 { self.go_on(e, 2, 2) } else { self.go_on(e, 0x27, 7) }
    }
    pub fn kill(&mut self, e: Id) { // 1000b340 and 10043e20; 24 pieces, 1000cdd0 and 10043ff0
        let (x, y, z) = self.at(e); if !self.o[e].foe.is_some_and(|f| f.bird) { self.effect(x, y, z - 8.0, 0x27); self.o[e].gone = true; return; } let one = self.level == 1; self.effect(x, y, z - if one { 0.0 } else { 8.0 }, 0x27); if !one { self.sfx(-0x800, e); } self.o[e].hp = 0.0; self.go_on(e, 0x23, 6); let q = &mut self.o[e]; q.vx = q.vx.min(3.0).max(-3.0); if let Some(c) = &mut self.pr.coach { c.score += 1; c.bored = 0.0; }
        for n in 0..24 { let (ty, x, y, z) = self.piece_at(e, if one { 0x10068970 } else { 0x10050f60 } + n * 8); self.shard(ty, x, y, z, false, |q| q.melts = true); } if !one && rand(0x8000) > 0x4000 { let (x, y, z) = self.at(e); self.item(x, y, z, 1); }
    }
    // ---- Thebes: the crossing. A clock (10033720) lets the runners stop and shows it on the signs ----
    pub fn street(&mut self) { if self.level != 5 { return; } if self.halt_for.is_nan() { self.halt_for = 0.0; self.halt = 0; } self.halt_for -= 1.0; if self.halt_for < 0.0 { self.halt ^= 1; self.halt_for = (rand(30) + if self.halt != 0 { 90 } else { 180 }) as f64; } }
    pub fn gravel(&mut self, e: Id) { // effect 0x2c of Thebes (100253d0): stones trickle down where a new block comes to lie
        let w = self.o[e].wait; self.o[e].wait -= 1.0; if !w.t() { self.o[e].gone = true; return; } if rand(6) == 0 { let (x, y, z) = self.at(e); let x = x + rand(160) as f64 - 80.0; let f = 9 + rand(2); let s = (rand(160) + 64) as f64 / 256.0; self.splinter(x, y - 256.0, z, f, s, |_| {}); }
    }
    pub fn sign(&mut self, e: Id) { let h = self.halt as f64; if h != self.o[e].st { self.o[e].st = h; self.set_anim(e, if h.t() { 0 } else { 2 }); self.sfx(0x5148, e); } self.pair_step(e); } // 10033f30
    pub fn runner(&mut self, e: Id) { // actors 0x3f and 0x40 (10035d70); pace rows count from 1 here
        if !self.o[e].noise_n.t() && self.in_picture(e) { self.o[e].noise_n = 1.0; let s = if self.o[e].pace < 8.0 { 0x594a } else { 0x5949 }; self.sfx(s, e); } self.pair_step(e); if self.o[e].st.t() { self.stride3(e); } let q = &mut self.o[e]; let zi = i(q.z); let z = zi as f64; if zi < -48 { let g = (zi * 2 + 224).max(0); q.mix = 1.0; q.glow = (128 - ((128 - g) * (128 - g) >> 7)) as f64; q.dark = (g * g >> 7) as f64; } else { q.mix = N; q.glow = N; q.dark = N; } /* 100310e0 draws it twice */
        if self.halt == 0 && !self.o[e].st.t() { self.o[e].st = 1.0; let n = i(self.o[e].anim); if n > 1 { self.set_anim(e, n - 2); } } let again = |g: &mut Self, to: f64| { let p = rand(14) + 2; let q = &mut g.o[e]; q.z = to; q.x = q.hx; q.pace = p as f64; q.noise_n = 0.0; g.sfx(-0x800, e); p };
        let hx = self.o[e].hx; if self.o[e].near { if zi > 384 { self.o[e].x = hx + 384.0 - z; } if zi > 576 { let p = again(self, -128.0); if p > 5 { self.o[e].st = if p > 9 { 2.0 } else { 3.0 }; } } } else { if zi > 384 { self.o[e].x = hx + z - 384.0; } if zi < -108 { let p = again(self, 576.0); self.o[e].st = if p > 9 { 3.0 } else if p > 5 { 2.0 } else { 1.0 }; } }
        if self.halt != 0 && self.o[e].pace > 11.0 && if self.o[e].near { (-63..=-33).contains(&zi) } else { (81..=127).contains(&zi) } { self.o[e].st = 0.0; } let n = i(self.o[e].anim); if !self.o[e].st.t() && n < 2 { self.set_anim(e, n + 2); } if self.touch(e, 0) { let x = self.o[e].x; self.hurt(2, x, 0); }
    }
    // ---- Thebes: people ----
    /// No ground, or something in the way; z NaN = the middle of its lane, taken before it moves
    pub fn held(&mut self, e: Id, ox: f64, oy: f64, d: f64, mask: i32, z: f64) -> bool { let z = or(z, lane(self.o[e].z)); if self.follow1(e, ox) { let q = &self.o[e]; if self.flags_at(q.x + if q.dir { -d } else { d }, q.y, z) & mask == 0 { return false; } } self.o[e].x = ox; self.o[e].y = oy; true }
    pub fn walker(&mut self, e: Id) { let (ox, oy, _) = self.at(e); let (_, d, mask, n, turn) = walk_of(self.o[e].ty); self.stride(e); self.pair_step(e); if self.held(e, ox, oy, d, mask, N) { if turn { self.o[e].dir = !self.o[e].dir; } self.set_anim(e, n); } let q = &mut self.o[e]; q.flip = q.dir; } // 10034d00, 10034210
    pub fn vendor(&mut self, e: Id) { // 10034000: he throws his goods about when Hercules comes close
        let (x, y, z) = self.at(e); let dx = (self.p.px() - x).abs(); let dz = (self.p.z - z).abs();
        if self.o[e].st == 2.0 { if dx > 128.0 || dz < 90.0 && dz > 16.0 { self.set_anim(e, 9); self.o[e].st = 4.0; } } else if dz < 16.0 { if dx < 48.0 { self.set_anim(e, 4); self.o[e].st = 2.0; if !self.o[e].told.t() { self.o[e].told = 1.0; self.sc.sold += 1; let n = self.sc.sold; for k in 0..8 { let v = self.t.u32(0x1005e9c0 + (k + (n - 1 & 7) as u32 * 8) * 4); self.item(x, y - 32.0, z, v); } } } } else if dz > 90.0 && dx < 96.0 { self.set_anim(e, 4); self.o[e].st = 2.0; }
        if self.pair_step(e) && self.o[e].st == 1.0 && rand(5) == 0 { self.set_anim(e, 1); self.o[e].st = 4.0; } let q = &mut self.o[e]; q.flip = q.dir; // now and then he moves while he waits
    }
    pub fn shaker(&mut self, e: Id) { // 100343e0: his stamping shakes the picture and brings stones down
        let (ox, oy, _) = self.at(e); self.pair_step(e); if self.held(e, ox, oy, 24.0, 7, N) { self.set_anim(e, 3); } let n = self.o[e].frame - 34; let (x, y, z) = self.at(e);
        if self.o[e].st == 4.0 && n > 0 && n < 40 { let k = self.t.u16(0x1005ef88 + n as u32 * 2) * (512 - self.gap([self.p.px(), self.p.py(), self.p.z], [x, y, z])[4] as i32).max(0); if k != 0 { let v = (rand(k * 2) - k) as f64 / 1024.0; self.jolts.push(v); } if rand(10) == 0 { self.stone(x, y, z); } } let q = &mut self.o[e]; q.flip = q.dir;
    }
    pub fn shaker_think(&mut self, e: Id) { // 10034570
        if self.o[e].st == 4.0 { self.o[e].st = 1.0; return self.set_anim(e, 0); } let r = rand(40); let (x, _, z) = self.at(e); let dz = self.p.z - z; let on = self.in_picture(e) && (x - self.cam.x).abs() * 320.0 / (z - self.view().z) < 140.0; if r < if on { 10 } else { 25 } { return; } if r < if on { 15 } else { 38 } { return self.set_anim(e, 16); } if dz > 32.0 { return; } self.set_anim(e, if r < if on { 28 } else { 39 } { 6 } else { 11 }); self.o[e].st = 4.0;
    }
    fn stone(&mut self, x: f64, y: f64, z: f64) { // 10034650
        let s = rand(38); let v = some(0xc00, 512); let x = x + rand(200) as f64 - 100.0; let z = z + rand(200) as f64 - 100.0; let frame = self.t.byte(0x1005ef60 + s as u32); let size = if s > 15 { (rand(512) + 128) as f64 / 256.0 } else { 1.0 }; let g = frac(0x8000, 0x2000); self.object(0x402a, x, y - 300.0, z, |q| { q.mean = true; q.ai = Some(Ai::StoneFall); q.a = 0; q.bank = 0; q.frame = frame; q.kind = s as f64; q.size = size; q.up = true; q.near = true; q.my = Some([0.0, v, 0.0, g]); q.mz = Some([0.0, 15.0, 0.0, 0.0]); });
    }
    pub fn stone_fall(&mut self, e: Id) { // 10034750
        let q = &mut self.o[e]; q.ax = roll8(q.z); q.ay = roll8(q.x); let (size, kind) = (q.size, q.kind); let n = self.bounce(e, true); if n & 1 != 0 { if size > 1.5 || kind < 11.0 { self.sfx(0xd150, e); self.burst_stone(e); self.o[e].gone = true; return; } if self.o[e].mz.is_some_and(|m| m[2] == 0.0) && rand(2) != 0 { self.sfx(if kind < 24.0 { 0xd151 } else { 0xd152 }, e); } if let Some(m) = &mut self.o[e].mz { m[0] = 4.0; m[1] = 15.0; m[2] += 0.5; } }
        let (x, y, z) = self.at(e); if self.touch(e, 0) { self.hurt(1, x, 0); } if z < -64.0 || z > 496.0 || y > 1408.0 || self.off(e, 128.0, N) { self.o[e].gone = true; }
    }
    fn edge(&self, x: f64, y: f64, z: f64) -> bool { let f = self.map_floor(i(x) as f64, i(y) as f64, i(z) as f64); self.flags_at(x, y, z) & 0x100 != 0 && f.down.is_none_or(|d| d > 256.0) && f.up.is_some_and(|u| u < 256.0) } // 10030050
    pub fn burst_stone(&mut self, e: Id) { // 10024980: dust and 8 to 18 splinters, object 0x4028 (10024b60)
        let (ex, ey, z) = self.at(e); self.effect(ex, ey - 32.0, z, 0x27); self.sfx(0xc150, e); let n = rand(11) + 8; for _ in 0..n { let x = ex + rand(64) as f64 - 32.0; let y = ey - rand(48) as f64; let f = 9 + rand(2); let s = (rand(160 - n * 3) - n * 3 + 72) as f64 / 256.0; let set = self.chip(); self.splinter(x, y, z, f, s, set); }
    }
    pub fn splinter(&mut self, x: f64, y: f64, z: f64, frame: i32, size: f64, set: impl FnOnce(&mut Ent)) { let (v, w) = (some(0, 512), some(0, 512)); let dir = rand(2) != 0; let mx = [v, v, frac(0, 0x1000), 0.0]; let my = [0.0, some(0xa00, 512), 0.0, frac(0x4000, 0x2000)]; let mz = [w, w, frac(0, 0x1000), 0.0]; self.object(0x4028, x, y, z, |q| { q.still = true; q.bank = 0; q.a = 0; q.ai = Some(Ai::SplinterFall); q.frame = frame; q.size = size; q.dir = dir; q.up = true; q.near = true; q.knocks = 0.0; q.mx = Some(mx); q.my = Some(my); q.mz = Some(mz); set(q); }); }
    pub fn splinter_fall(&mut self, e: Id) { // 10024b60
        let q = &mut self.o[e]; q.ax = roll8(q.z); q.ay = roll8(q.x); let n = self.bounce(e, true); if n & 2 != 0 { self.o[e].gone = true; return; } if n & 1 != 0 && self.o[e].knocks < (rand(2) + 1) as f64 { let s = 0xc153 + rand(2); self.sfx(s, e); self.o[e].knocks += 1.0; } let q = &self.o[e]; let d = ((i(q.size * 256.0) >> 5) + 5) as f64; let (x, y, z) = (q.x, q.y, q.z); if self.edge(x + if q.dir { -d } else { d }, y, z) { self.o[e].dir = !self.o[e].dir; } if z < -64.0 || y > 1408.0 || self.off(e, 128.0, 400.0) { self.o[e].gone = true; }
    }
    pub fn gloomy(&mut self, e: Id) { // 10034910, with his own rain cloud 0x42 (10034a30)
        let (ox, oy, _) = self.at(e); self.stride(e); self.pair_step(e); let z = self.o[e].z; if self.held(e, ox, oy, 24.0, 7, z) { self.set_anim(e, 12); } let q = &mut self.o[e]; q.flip = q.dir;
        if self.p.z - q.z > 128.0 { if q.noise_n.t() { q.noise_n = 0.0; self.sfx(-0x800, e); } } else if !self.off(e, 80.0, N) { if !self.o[e].noise_n.t() { self.o[e].noise_n = 1.0; self.sfx(0x594f, e); } if self.o[e].drip.t() { self.o[e].drip -= 1.0; } else if self.seen(e, 32.0) { self.sfx(0x514e, e); self.o[e].drip = (90 + rand(120)) as f64; } }
    }
    pub fn shower(&mut self) { // the rain under his cloud: actor 0x35 of Thebes (10034c00, 10034b40, 10034bb0, header 1005ebf0), 96 thin triangles from his feet up to the cloud
        if self.level != 5 { return; } let Some(e) = self.ents.iter().copied().find(|q| self.o[*q].ai == Some(Ai::Gloomy) && (self.o[*q].x - self.cam.x).abs() < 700.0) else { return }; let (x, y, z) = self.at(e); let mut d = std::mem::take(&mut self.sc.drops); let sin = |a: i32| js::sin(a as f64 * std::f64::consts::PI / 512.0);
        let n = if d.is_empty() { d.resize(97, [0.0, -130.0 / 2.25, 0.0]); 96 } else { 4 }; for k in (0..n).rev() { let a = rand(1024); let q = (rand(12) + 8) as f64; d[(k + self.tick * 8).rem_euclid(96) as usize] = [sin(a) * q, 0.0, sin(a - 256) * q]; }
        let px = (0..256).map(|y| { let k = (y - self.tick * 8 & 255) >> 1; let n = (k / 42).min(2); let q = k - n * 42; if q < 4 && self.t.u32(0x1005ebbc + ((n * 4 + q) * 4) as u32) != 0 { 255 } else { 0 } }).collect(); let pic = Rc::new(Pic::new(1, 256, px));
        let mut p = self.r.drops(&d, &Pose { x, y, z, size: 2.25, ..Default::default() }); self.sc.drops = d; let Some(Some(top)) = p.pop() else { return };
        for (n, q) in p.into_iter().enumerate() { let Some(q) = q else { continue }; let pic = pic.clone(); let x = js::round(q[0]); let c = n as i32 * 68 % 128; let x1 = x - (q[2] / 1024.0).trunc() + 2.0; self.r.list.push((q[2] / 2.0, Item::Draw(Box::new(move |r| r.ras.poly(&[[x, q[1]], [x1, q[1]], [x + 9.0, top[1].max(0.0)]], &[[0, c + 128], [0, c + 128], [0, c]], &Tex::Pic(pic), &[], 1, 0, 32, 0, H))))); }
    }
    pub fn stormy(&mut self, e: Id) { // 10033990: lightning strikes him when Hercules is near, then he runs burning
        let (ox, oy, _) = self.at(e); self.pair_step(e); self.stride(e); let (x, y, z) = self.at(e); let dx = x - self.p.px(); let dz = z - self.p.z; let dir = self.o[e].dir; let ahead = if dir { -1.0 } else { 1.0 }; if self.o[e].t.t() { self.o[e].t -= 1.0; }
        let st = self.o[e].st; if st < 2.0 { if !self.o[e].t.t() { if dz.abs() < 32.0 { self.sfx(0x5140, e); } self.o[e].t = (rand(60) + 90) as f64; }
            if !self.o[e].tag.t() { if dx.abs() < 128.0 && dz.abs() < 8.0 { let bolt = self.o.add(Ent { a: 0x100554f0, left: 0.0, ..Default::default() }); self.make(0x4a, x, y - 16.0, z, |q| { q.ai = Some(Ai::Strike); q.bank = 2; q.wait = 6.0; q.bolt = Some(bolt); }); self.sfx(0x4012, e); self.set_anim(e, 7); self.pair_step(e); self.o[e].hp = 160.0; self.o[e].lit = 1.0; } } else if !self.in_picture(e) { self.o[e].tag -= 1.0; }
            let past = if self.o[e].dir { dx < 0.0 } else { dx > 0.0 }; if self.o[e].anim == 0.0 && past { self.set_anim(e, 1); self.o[e].hp += 100.0; } let h = self.o[e].hp; self.o[e].hp -= 1.0; if h < 0.0 { self.set_anim(e, 4); self.o[e].hp = (rand(80) + 50) as f64; } }
        else if st == 3.0 { if !self.follow1(e, ox) && self.o[e].anim < 11.0 || { let (x, y, z) = self.at(e); self.flags_at(x + 16.0 * ahead, y, z) & 7 != 0 } { let q = &mut self.o[e]; q.x = ox; q.y = oy; q.dir = !q.dir; } else { let h = self.o[e].hp; self.o[e].hp -= 1.0; if h < 0.0 { self.set_anim(e, 4); self.o[e].tag = 20.0; } } }
        else if st == 5.0 { if if dir { dx < 0.0 } else { dx > 0.0 } { self.o[e].dir = !dir; } if dz > -32.0 { self.sfx(0x5941, e); self.sfx(0x5942, e); } self.o[e].st = 3.0; self.o[e].lit = 0.0; } let q = &mut self.o[e]; q.flip = q.dir;
        if q.st == 3.0 { let f = match q.fire { Some(f) => f, None => { let f = self.man_fire(); self.o[e].fire = Some(f); f } }; let (x, y, z) = self.at(e); let q = &mut self.o[f]; q.x = x; q.y = y; q.z = z; self.step(f); }
    }
    fn man_fire(&mut self) -> Id { let r = self.d(0x18) + 0x450; let f = self.o.add(Ent { ty: 0x45, a: self.t.u32(r), bank: self.t.byte(r + 12), left: 0.0, frame: 1, mix: 1.0, glow: 160.0, cell: true, ..Default::default() }); self.step(f); f } // 10033cc0; it sheds cinders, script command -31
    pub fn strike(&mut self, e: Id) { // 10033e80: 16 bolts one above the other, list 1005e688; each is one picture behind the one below it
        let w = self.o[e].wait; self.o[e].wait -= 1.0; if !w.t() { self.o[e].gone = true; return; } let Some(b) = self.o[e].bolt else { return }; if w == 6.0 { self.step(b); } self.step(b);
    }
    // ---- Thebes: charging men 0x34 (10034e20, choices 100350a0); a lane mark on the ground sends them into the next lane ----
    pub fn charger(&mut self, e: Id) {
        if self.unborn(e) { return; } let (ox, oy, _) = self.at(e); self.pair_step(e); self.stride3(e); let st = i(self.o[e].st);
        let lane = |g: &mut Self, s: f64| { g.follow1(e, ox); let (x, y, z) = g.at(e); let goal = g.o[e].goal; if if s > 0.0 { z <= goal } else { z >= goal } { return; } if g.flags_at(x, y, z) & if s > 0.0 { 0x10 } else { 0x20 } != 0 { g.o[e].goal += 128.0 * s; return; } let q = &mut g.o[e]; q.z = goal; q.dir = !q.dir; g.set_anim(e, 4); g.o[e].st = 0.0; };
        if st == 1 || st == 11 { lane(self, -1.0); } else if st == 2 || st == 12 { lane(self, 1.0); } else if st == 3 { self.follow1(e, ox); }
        else if !self.follow1(e, ox) { self.o[e].x = ox; self.o[e].y = oy - 8.0; self.settle(e); self.set_anim(e, 7); } else if self.touch(e, 0) { self.o[e].st = 3.0; let x = self.o[e].x; self.hurt(1, x, 0); self.set_anim(e, 22); } else { let n = self.ahead(e, 16.0); if n & 2 != 0 { self.o[e].st = 3.0; self.set_anim(e, 22); } else if n & 4 != 0 { self.o[e].x = ox; self.o[e].y = oy; self.set_anim(e, 7); } }
        let q = &mut self.o[e]; q.flip = q.dir; if (q.x - self.p.x / F).floor().abs() > 4096.0 { self.rest(e); }
    }
    pub fn charger_think(&mut self, e: Id) {
        let (x, y, z) = self.at(e); let dir = self.o[e].dir; let mark = self.flags_at(x, y, z) & if dir { 0x20 } else { 0x10 } != 0; let st = self.o[e].st; if st == 1.0 || st == 2.0 { if mark { self.o[e].st = if dir { 11.0 } else { 12.0 }; return; } self.set_anim(e, 0); self.o[e].st = 0.0; return; }
        self.o[e].st = 0.0; if (x - self.o[e].hx).abs() > 2048.0 { return self.set_anim(e, 7); } if mark { let z = i(z.floor()) & 0x7f80; self.o[e].goal = (z + if dir { -128 } else { 128 }) as f64; self.set_anim(e, if dir { 16 } else { 10 }); self.o[e].st = if dir { 1.0 } else { 2.0 }; }
    }
    pub fn bones_fly(&mut self, e: Id) { // body parts of a beaten skeleton, object 0x402b (10035a30, 10035b20)
        for n in 0..15 { let a = 0x1005ff60 + n * 12; let (ty, x, y, z) = self.piece_at(e, a); if ty != 0x402b { break; } let frame = self.t.s16(a + 8); let own = self.o[e].dir; let dir = match self.t.s16(a + 10) { 105 => own, 153 => !own, n => n != 0 }; let near = rand(2) != 0; let my = self.axis([0x800, 0x200, 0x8000, 0x2000], 0.0); let mz = self.axis([0x80, 0x80, 0x1000, 0x1000], 2.0); let mx = self.axis([0x300, 0x400, 0x1000, 0x4000], 2.0);
            self.object(ty, x, y, z, |q| { q.ai = Some(Ai::Bone); q.still = true; q.a = 0; q.frame = frame; q.dir = dir; q.near = near; q.up = true; q.knocks = 0.0; q.mx = Some(mx); q.my = Some(my); q.mz = Some(mz); }); }
    }
    pub fn bone(&mut self, e: Id) { // 10035b20
        let q = &mut self.o[e]; let top = |q: &Ent| q.my.map_or(0.0, |m| m[0]); q.ang = roll8(q.x) - if q.dir && top(q) >= 1.0 { 8.0 } else { 0.0 }; let n = self.bounce(e, true); if n & 1 != 0 && self.o[e].knocks < (rand(3) + 1) as f64 { let s = self.t.u16(0x1005febc + self.o[e].frame as u32 * 2); self.sfx(s, e); self.o[e].knocks += 1.0; } let (x, y, z) = self.at(e); let x = x + if self.o[e].dir { -8.0 } else { 8.0 }; if self.edge(x, y, z) || self.flags_at(x, y, z) & 1 != 0 { self.o[e].dir = !self.o[e].dir; }
        let q = &mut self.o[e]; if top(q) < 1.0 { if rand(0x800) < 0x100 { q.size = if q.size.t() { q.size } else { 1.0 } - 0.0625; } if q.size < 0.125 { q.gone = true; } } if self.off(e, 64.0, 64.0) || self.o[e].z < -128.0 { self.o[e].gone = true; }
    }
    /// Pictures that go with a thing: dust of the runners (effect 0x2e, 10035fe0), the fire on a struck man (0x45, 10033cf0), the rain cloud (0x42)
    pub fn trappings(&mut self, e: Id, out: &mut Vec<Shown>) {
        fn put(out: &mut Vec<Shown>, e: Ent) { out.push(Shown::New(Box::new(e))); }
        let t = self.t.clone(); let q = &self.o[e]; let (x, y, z, flip, st, ai) = (q.x, q.y, q.z, q.flip, q.st, q.ai);
        let with = |g: &mut Self, ty: i32| { let k = ty & 0x2000 != 0; let x2 = match g.o[e].extra { Some(q) => q, None => { let r = if k { g.d(0x28) + (ty & 0x1ff) as u32 * 8 } else { g.d(0x18) + ty as u32 * 16 }; let q = g.o.add(Ent { a: g.t.u32(r), bank: if k { g.t.u16(r + 6) & 255 } else { g.t.byte(r + 12) }, left: 0.0, ..Default::default() }); g.o[e].extra = Some(q); q } }; let tick = g.tick as f64; if g.o[x2].a != 0 && g.o[e].extra_at != tick { g.o[e].extra_at = tick; g.step(x2); } let q = &g.o[x2]; Ent { x, y, z, ty, bank: q.bank, frame: if q.frame != 0 { q.frame } else { 1 }, flip, mix: 1.0, ..Default::default() } };
        if !q.dark.is_nan() { put(out, Ent { mix: 2.0, glow: q.dark, ..q.clone() }); } if q.dust && st.t() && ai == Some(Ai::Runner) { let q = with(self, 0x202e); put(out, Ent { glow: 32.0, ..q }); } let q = &self.o[e]; if q.cloud == 69.0 && st == 3.0 { if let Some(f) = q.fire { put(out, Ent { x, y, z, flip, ..self.o[f].clone() }); } }
        if q.lit.t() { put(out, Ent { x, y, z: z - 1.0, ty: 0x2001, bank: 20, frame: 37, flip, mix: 1.0, cell: true, ..Default::default() }); } if q.ty == 0x202b && self.level == 5 { put(out, Ent { x, y, z: z + 64.0, ty: 0x2028, bank: 39, frame: 0x18, mix: 0.0, glow: 16.0, cell: true, ..Default::default() }); } // 100360a0, 10036120
        if q.pick >= 21.0 && q.pick <= 23.0 && q.frame != 0 { let q = &mut self.o[e]; q.mix = 1.0; q.glow = 160.0; q.cell = true; let n = if q.disc.is_nan() { q.i } else { i(q.disc) }; put(out, Ent { x, y, z, ty: 0x2007, bank: 2, frame: t.s16(0x100534d0u32.wrapping_add((n * 2) as u32)), ..Default::default() }); } // power items glow in front of a disc, 10012c00, 100131c0
        if self.o[e].cloud == 66.0 { let q = with(self, 0x42); put(out, Ent { glow: 96.0, cell: true, mix: 0.0, frame: 1, flip: false, ..q }); }
        if self.level == 1 { // effects 0x2a, 0x28, 0x2c, 0x2f and 0x32 of Training
            let q = &self.o[e]; match ai {
                Some(Ai::Fish1 | Ai::Fish2) => { let w = self.water(); let up = (1024.0 - y).max(0.0).min(320.0) / 512.0; let s = if q.size.t() { q.size } else { 1.0 } - up; let cut = i(y) as f64 - w; if s > 0.0 { put(out, Ent { x: q.hx, /* 10041320 leaves x alone */ y: y - 1.0, z: z - 4.0, ty: 0x202a, bank: q.bank, frame: q.frame, flip, mix: 1.0, size: s, sy: s + ((self.sine((self.tick + 16) * 16) * 80 >> 16) + 32) as f64 / 256.0, flat: Some([or(q.ax, 0.0) + 255.0, (self.sine(self.tick * 8) * 64 >> 16) as f64]), dip: cut - 1.0, ..Default::default() }); } let q = &mut self.o[e]; q.cut = cut; q.above = true; }
                _ if q.rope => put(out, Ent { x, y, z: z + 4.0, ty: 0x34, bank: 31, frame: 0x7f, sy: 2.0, cut: q.cut, ..Default::default() }), // 1003e9b0, 1003e9d0: he hangs on it
                Some(Ai::Idler) => put(out, Ent { x, y, z, ty: 0x2028, bank: 34, frame: q.frame - 19, ..Default::default() }),
                Some(Ai::Windmill) => { let (ang, glow) = (q.wind.map_or(N, |w| self.o[w].at), q.shine); let q = with(self, 0x202c); put(out, Ent { z: z - 16.0, flip: true, mix: N, ang, glow, ..q }); }
                Some(Ai::LiftGate) if st == 1.0 || st == 2.0 => if let Some(f) = self.map_floor(x - 32.0, (i(y) - 2) as f64, z + 48.0).down { if f <= 256.0 { put(out, Ent { x: x - 32.0, y: y - 2.0 + f, z: z + 48.0, ty: 0x202f, frame: 0x40, size: (576.0 - f) / 256.0, ay: 128.0, glow: 16.0, ..Default::default() }); } }
                Some(Ai::Barrel) if q.dust && (st == 4.0 || st == 5.0) => { let q = with(self, 0x2032); put(out, Ent { mix: 0.0, ..q }); }
                _ => {}
            }
        }
        if let Some(b) = self.o[e].bolt { let f = self.o[b].frame; if f != 0 { for n in 0..32 { put(out, Ent { x, y: y - ((n >> 1) * 16) as f64, z, ty: 0x4001, bank: 2, frame: 5 + (f + 11 - (n >> 1)) % 16, mix: 1.0, glow: 224.0, ..Default::default() }); } } } // every piece twice, 100304f0
    }
}
