//! Ground enemies, bosses, breakable slabs and walls, passers-by. State numbers and distances are those of ENG1.DLL.
use super::*;

/// people: ticks until the next one; turns: column where the next harpy comes down; rammed: Nessus has just hit a wall; there: the camera of his arena has arrived
#[derive(Default)]
pub struct State { pub people: i32, pub turns: i32, pub rammed: Option<Id>, pub cry: i32, pub rock_gifts: i32, pub there: bool }
#[inline] pub fn lane_of(z: f64) -> i32 { i(z + 64.0) >> 7 }
#[inline] pub fn way(v: f64) -> f64 { v.floor().abs() }
#[inline] pub fn lane(z: f64) -> f64 { (i(z + 64.0) & !127) as f64 }
fn slab_of(l: i32) -> i32 { match l { 1 => 0x40, 3 => 0x4f, 5 => 0x46, _ => -1 } } // floor slabs that a ground pound breaks
fn light(e: &Ent) -> bool { matches!(e.ai, Some(Ai::Citizen | Ai::Harpy)) } // flag 0x80000 (10010540, 10011c47): the map alone carries them
fn ai_of(l: i32, id: i32) -> Option<Ai> {
    use Ai::*; Some(match (l, id) { (3 | 5, 0x26 | 0x27) => Thug, (3, 0x29) => Centaur, (3, 0x46) => Griffon, (3, 0x47) => Hopper, (5, 0x38) => Harpy, (5, 0x47) => Guard, (5, 0x39..=0x3b) => Citizen, (5, 0x37) => Minotaur, (5, 0x3e) => Skeleton, _ => return None })
}

impl Play {
    pub fn foe_start(&mut self, e: Id, id: i32) {
        if self.scene_start(e, id) { return; } if (self.level == 1 || self.level == 5 && id == 0x49) && self.train_start(e, id) { return; }
        let t = self.t.clone(); let r = self.d(0x18) + id as u32 * 16; let water = self.water();
        if id == slab_of(self.level) { let mut a = t.u32(r) + 2; let q = &mut self.o[e]; q.stages.clear(); q.noise = [0; 8]; loop { let v = t.s16(a); if v == 0 { break; } if v > 0 { q.stages.push(v); } else if v < -0x26 { a += 2; if v == -40 { if let Some(n) = q.noise.get_mut(q.stages.len()) { *n = t.u16(a); } } } a += 2; } q.slab = 0.0; q.frame = q.stages.first().copied().unwrap_or(0); return; }
        if id == 0x25 { return self.goat_start(e); }
        if self.level == 3 && (id == 0x4c || id == 0x4e) { self.o[e].rock = 50.0; if id == 0x4e { self.settle(e); self.o[e].y -= 64.0; } else { self.o[e].y = water - 32.0; } let q = &mut self.o[e]; q.solid = 3.0; q.deck = true; q.frame = t.u16(t.u32(r) + 2); return; }
        let Some(ai) = ai_of(self.level, id) else { return }; let tick = self.tick as f64;
        let q = &mut self.o[e]; q.ai = Some(ai); q.st = 0.0; q.pace = 0.0; q.dir = false; q.run = 0.0; q.vy = 0.0; q.g = 0.0; self.settle(e);
        match ai {
            Ai::Thug => { let dir = rand(2) != 0; let q = &mut self.o[e]; q.born = tick; q.archer = id == 0x27; q.dir = dir; q.pace = 3.0; self.set_anim(e, 0); }
            Ai::Skeleton => { let q = &mut self.o[e]; q.born = tick; q.safe = 60.0; self.set_anim(e, 34); }
            Ai::Centaur | Ai::Griffon | Ai::Hopper => { let q = &mut self.o[e]; if ai == Ai::Hopper { q.y -= 1.0; } /* 1000ddd0 */ q.dir = true; q.flip = true; q.st = 1.0; self.set_anim(e, 0); if ai == Ai::Griffon { self.griffon_next(e); } else if ai == Ai::Hopper { self.hopper_next(e); } }
            Ai::Minotaur => { let q = &mut self.o[e]; q.dir = true; q.seq = -1.0; q.aim = 0.0; q.quake = 0.0; self.set_anim(e, 0); self.pair_step(e); }
            Ai::Harpy => self.harpy_idle(e), Ai::Guard => { let q = &mut self.o[e]; q.dir = true; q.flip = true; self.set_anim(e, 0); } _ => {}
        }
    }
    pub fn settle(&mut self, e: Id) { let (x, y, z) = self.at(e); let f = self.map_floor(i(x) as f64, i(y) as f64, i(z) as f64); match (f.down, f.up) { (Some(d), _) if d < 320.0 => self.o[e].y += d, (_, Some(u)) if u < 256.0 => self.o[e].y -= u, _ => {} } } // 1002a290: the ground below comes first, and the map alone counts
    pub fn follow1(&mut self, e: Id, ox: f64) -> bool { // Entity_FollowGround 10029c20
        let q = &self.o[e]; let (x, y, z) = (q.x, q.y, q.z); let d = way(x - ox); let reach = if d < 4.0 { d + 4.0 } else { d + 2.0 } + q.was.map_or(0.0, |w| way(z - w[2]));
        if !light(q) { let o = self.deck_at(x, y, z); match (o.up, o.down) { (Some(u), _) if u <= reach => self.o[e].y -= u, (_, Some(d)) if d <= reach => { self.o[e].y = y.floor() + d; return true; } _ => {} } }
        let y = self.o[e].y; let f = self.map_floor(x.floor(), y.floor(), z.floor()); if let Some(u) = f.up { if u <= reach { self.o[e].y = y.floor() - u; return true; } } if let Some(d) = f.down { if d <= reach { self.o[e].y += d; return true; } } false
    }
    /// 10029e20: how far below the ground he may be follows from the way of this tick; 10029f50 is stricter and knows the map alone
    pub fn try_land(&mut self, e: Id, map_only: bool) -> bool {
        let q = &self.o[e]; let (x, y, z) = (q.x, q.y, q.z); let w = q.was.unwrap_or([x, y - or(q.vy, 0.0), z]); let (dx, dy) = (way(x - w[0]), way(y - w[1])); let all = dx + dy + way(z - w[2]); let (ix, iy) = (i(x) as f64, i(y) as f64); // whole px are taken off, the fraction stays
        if !map_only && !light(q) { if let Some(l) = self.deck_at(x, y, z).land { if l <= dy + dx + 2.0 { self.o[e].y -= l; return true; } } }
        let f = self.map_floor(ix, iy, z); if f.down == Some(0.0) { return true; } if let Some(u) = f.up { if u <= if map_only { all + 8.0 } else { all * 2.0 + 16.0 } { self.o[e].y -= u; return true; } } false
    }
    pub fn ahead(&self, e: Id, d: f64) -> i32 { let q = &self.o[e]; self.flags_at(q.x + if q.dir { -d } else { d }, q.y, q.z) }
    fn advance(&mut self, e: Id) { let q = &mut self.o[e]; if q.on { q.x += if q.dir { -q.pace } else { q.pace }; } }
    /// A point asked against boxes, 1002a810
    pub fn dot(&self, e: Id) -> Option<Box6> { let (x, y, z) = self.at(e); let (x, y, z) = (x.floor(), y.floor(), z.floor()); Some([x, y, z, x, y, z]) }
    /// 10026cd0, 10026d50, flag 0x800000: only heads, pop-up targets and the Minotaur ask for it, and it flies on
    pub fn thrown_at(&self, e: Id) -> Option<Id> { let b = self.box0(e); self.ents.iter().copied().find(|q| { let o = &self.o[*q]; !o.gone && ((o.ball == Some(Ball::Thrown) || o.ball == Some(Ball::Roll) && !o.tall.t()) && overlap(self.box0(*q), b) || o.ty == 0x403d && overlap(self.dot(*q), b)) }) }
    /// sub_10026de0 + sub_10019b40: hit points taken by Hercules' blow this tick; a power takes `shot` (usually 100). sword: the other sound of the sword
    pub fn struck(&mut self, e: Id, sword: bool, shot: f64) -> f64 { let b = self.box0(e); if self.power_hit(b, false) { return shot; } let b = self.box0(e); self.blow(b, sword) as f64 }
    /// 10026de0 answers 0x80 for a blow that is used up too: many callers then start the safe time all the same
    pub fn grazed(&self, e: Id) -> bool { overlap(self.body(1), self.box0(e)) }
    /// 1001ab50, and 1001aba0 with 0x27a for the sword; usually 0x10
    pub fn blow_sound(&mut self, n: i32, sword: i32) { let s = if n & 0x18 != 0 { sword } else if rand(2) != 0 { 0x24 } else { 0x25 }; self.sfx(s, NOWHERE); }
    /// 10019b40: a blow lands once, then its bit is used up; fewer points on the harder levels
    pub fn blow(&mut self, b: Option<Box6>, sword: bool) -> i32 {
        let atk = self.p.atk; let d = self.difficulty.min(2); let Some(n) = [2, 1, 4, 8, 16, 64].into_iter().find(|n| atk & n != 0) else { return 0 }; if !overlap(self.body(1), b) { return 0; } self.p.atk &= !n; self.p.spent |= n; self.blow_sound(n, if sword { 0x27a } else { 0x10 });
        if n == 2 { (5 - d).max((15 - d * 3).min(self.p.power)) } else { 5 - d }
    }
    /// Box numbers as in the original: 0 and 1 are both the first
    pub fn touch(&self, e: Id, n: usize) -> bool { overlap(self.body(0), self.boxn(e, n.saturating_sub(1))) }
    fn hit_by(&mut self, cls: i32, e: Id, src: i32) { let x = self.o[e].x; self.hurt(cls, x, src); }
    /// Everybody linked to the marker 0x24 of Thebes, in the order they were made; Forest has no marker, so nobody counts there
    fn pack(&self) -> Vec<Id> { if self.level != 5 { return vec![]; } let mut l: Vec<Id> = self.ents.iter().copied().filter(|o| { let o = &self.o[*o]; matches!(o.ai, Some(Ai::Thug | Ai::Skeleton)) && !o.gone && !o.asleep && (o.x - self.cam.x).abs() < 541.0 }).collect(); l.sort_by_key(|e| i(self.o[*e].born)); l }
    pub fn attackers(&self) -> i32 { let l = self.pack(); l.iter().take(l.len().saturating_sub(1)).filter(|o| self.o[**o].st == 4.0).count() as i32 } // 100015e0: the last of the chain is left out
    pub fn think(&mut self, e: Id) { match self.o[e].ai { Some(Ai::Thug) => if self.o[e].archer { self.archer_think(e) } else { self.thug_think(e) }, Some(Ai::Goat) => self.goat_think(e), Some(Ai::Skeleton) => self.skeleton_think(e), Some(Ai::Minotaur) => self.minotaur_think(e), Some(Ai::Harpy) => self.harpy_think(e), Some(Ai::Phil) => self.phil_think(e), Some(Ai::Barrel) => self.barrel_think(e), Some(Ai::Charger) => self.charger_think(e), Some(Ai::Shaker) => self.shaker_think(e), _ => {} } }

    // ---- thugs: actors 0x26 and 0x27 (100010f0, 100013c0, decisions 100015e0) ----
    pub fn thug(&mut self, e: Id) {
        let (ox, oy, _) = self.at(e); self.pair_step(e); if self.o[e].st > 8.0 { return; } self.advance(e);
        if !self.o[e].safe.t() { let d = if self.o[e].st == 8.0 && self.power_hit(self.box0(e), true) { 100.0 } else { self.struck(e, false, 100.0) }; if d.t() { if self.o[e].st < 8.0 { self.o[e].hp -= d; self.set_anim(e, 15); } else if d < 100.0 { self.set_anim(e, 19); } } if d.t() || self.grazed(e) { self.o[e].safe = 5.0; } }
        if self.o[e].st == 8.0 { return; } if self.o[e].hp <= 0.0 { return self.set_anim(e, 18); }
        if !self.follow1(e, ox) || self.ahead(e, 48.0) & 0xc2 != 0 { self.o[e].x = ox; self.o[e].y = oy; self.set_anim(e, 1); }
        if self.o[e].st == 2.0 { if self.touch(e, 0) { self.set_anim(e, 6); } } else if self.touch(e, 2) { let c = if self.o[e].anim == 12.0 && !self.o[e].archer { 0x23 } else { 3 }; self.hit_by(c, e, 0); }
        let q = &mut self.o[e]; q.flip = q.dir;
    }
    fn thug_think(&mut self, e: Id) { if let Some(n) = self.thug_choice(e) { self.set_anim(e, n); } }
    fn thug_choice(&self, e: Id) -> Option<i32> {
        let q = &self.o[e]; if q.st > 2.0 { return None; } let dx = (q.x - self.p.x / F).floor(); let a = dx.abs(); let n = if (q.z - self.p.z).abs() > 16.0 { 99 } else if self.dying { 999 } else { self.attackers() }; let back = self.ahead(e, -48.0) & 0xc2 != 0;
        Some(if a > 64.0 && rand(9) == 0 { 0 } else if dx < 86.0 && back { if rand(2) != 0 { 9 } else { 12 } }
        else if if dx < 0.0 { q.dir } else { !q.dir } { if a < 20.0 { 22 } else { 1 } } else { return Some(self.thug_blow(e, a, n)); })
    }
    fn thug_blow(&self, e: Id, a: f64, n: i32) -> i32 { // `go` without a return: what is chosen first is overridden by what comes later
        if n < 3 { if a < 16.0 { return 22; } if a < 34.0 { return 27; } }
        if a < 44.0 { if rand(3) == 0 { return 27; } if n < 4 { return if rand(3) != 0 { 9 } else { 22 }; } return 22; }
        let anim = self.o[e].anim; if a > 85.0 { return if n < 3 && (anim == 4.0 || anim == 5.0) { 5 } else { 4 }; } // from three attackers on, animation 22 is already set by then
        if n < 2 { if a > 50.0 && rand(6) == 0 { return 30; } if rand(8) == 0 { return 22; } return if rand(6) != 0 { 12 } else { 0 }; }
        if rand(6) == 0 { return 30; } if rand(8) != 0 { 0 } else { 22 }
    }
    // ---- skeletons: actor 0x3e (100352f0, decisions 10035590) ----
    pub fn skeleton(&mut self, e: Id) {
        let (ox, oy, _) = self.at(e); if self.o[e].noise_n.t() { self.o[e].noise_n -= 1.0; } self.pair_step(e); if self.o[e].hp <= 0.0 { return; } self.advance(e);
        if !self.o[e].safe.t() { let d = self.struck(e, true, 100.0); if d.t() { self.o[e].hp -= d; self.set_anim(e, 18); } if d.t() || self.grazed(e) { self.o[e].safe = 40.0; } }
        let (x, y, z) = self.at(e); if self.o[e].hp <= 0.0 { self.set_anim(e, 21); self.effect(x, y - 32.0, z, 0x27); return; }
        if self.o[e].st > 1.0 && (!self.follow1(e, ox) || { let (x, y, z) = self.at(e); self.flags_at(x, y, z) & 2 != 0 }) { self.o[e].x = ox; self.o[e].y = oy; self.set_anim(e, 1); }
        if self.o[e].st == 3.0 && self.touch(e, 0) { self.set_anim(e, 6); }
        if self.touch(e, 3) || self.touch(e, 2) { self.hit_by(3, e, 0); if !self.o[e].noise_n.t() { self.sfx(0x51dd, e); self.o[e].noise_n = 20.0; } }
        let q = &mut self.o[e]; q.flip = q.dir;
    }
    fn skeleton_think(&mut self, e: Id) {
        let q = &self.o[e]; let (x, y, z, st, dir, anim) = (q.x, q.y, q.z, q.st, q.dir, q.anim); if st == 8.0 { let n = i(q.tag) & 63; if n != 0 { self.item(x, y - 32.0, z, (n - 1) as u32); } return self.bones_fly(e); }
        let dx = (x - self.p.x / F).floor(); let a = dx.abs(); let kin = self.pack(); let n = if self.dying { 999 } else { kin.iter().filter(|o| self.o[**o].st == 4.0).count() as i32 };
        if st == 0.0 { let up = kin.iter().filter(|o| self.o[**o].st > 0.0 && self.o[**o].st < 10.0).count() as i32; if (z - self.p.z).abs() > 16.0 || (y - self.p.py()).abs() > 16.0 || a < 32.0 || up != 0 && rand(3) + 2 <= up || a > 256.0 { return; } if !self.off(e, 32.0, 32.0) { self.set_anim(e, 31); } else if up == 0 { self.set_anim(e, 0); } return; } // the first one stands already when he comes near it outside the picture
        if st > 3.0 { return; } let c = (|| { if a > 64.0 && rand(9) == 0 { return 0; } if if dx < 0.0 { dir } else { !dir } { return if a < 20.0 { 25 } else { 1 }; }
            if n < 3 { if a < 16.0 { return 25; } if a < 34.0 { return 28; } }
            if a < 44.0 { if n > 4 { return if rand(5) != 0 { 25 } else { 28 }; } if rand(5) == 0 { return 25; } return if rand(2) != 0 { 9 } else { 12 }; }
            if a > 85.0 { return if anim == 4.0 || anim == 5.0 { 5 } else { 4 }; } if n > 1 { if rand(6) == 0 { return 28; } return if rand(8) != 0 { 0 } else { 25 }; }
            if a > 60.0 && rand(4) == 0 { return 15; } if rand(10) == 0 { return 25; } if rand(8) != 0 { 12 } else { 28 } })(); self.set_anim(e, c);
    }
    // ---- shared by centaur, griffons and Nessus ----
    fn set_st(&mut self, e: Id, st: i32, n: i32) -> bool { self.o[e].st = st as f64; self.set_anim(e, n); self.pair_step(e) }
    fn charge(&mut self, e: Id) -> bool { let q = &mut self.o[e]; let x = q.x; q.x += if q.dir { -q.run } else { q.run }; let (dir, y, z) = (q.dir, q.y, q.z); if let Some(b) = self.box0(e) { if self.flags_at(if dir { b[0] } else { b[3] }, y, z) & 2 != 0 { self.o[e].x = x; return false; } } true }
    fn fall(&mut self, e: Id) { if self.o[e].vy < 0.0 || !self.try_land(e, false) { let q = &mut self.o[e]; q.vy += q.g; q.y += q.vy; } else { self.o[e].vy = 0.0; } }
    fn leaves(&self, e: Id) -> bool { let q = &self.o[e]; let home = q.x - q.hx; self.stat.health <= 0 || home < -320.0 && q.dir || home > 320.0 && !q.dir }
    // ---- centaur: actor 0x29 (100092c0) ----
    fn centaur_strike(&mut self, e: Id) { if rand(2) != 0 { self.o[e].st = 23.0; self.set_anim(e, 16); } else { self.set_st(e, 0x16, 6); } }
    pub fn centaur(&mut self, e: Id) {
        let ox = self.o[e].x; let hx = self.p.x / F; let dx = ox - hx; let a = dx.abs(); let near = lane_of(self.o[e].z) == lane_of(self.p.z) && a < 240.0; let st = i(self.o[e].st); let dir = self.o[e].dir;
        if st == 1 {
            if self.leaves(e) { self.set_st(e, 0x47, 1); self.pair_step(e); } else { self.settle(e); if !near { self.set_st(e, 11, 3); } else if if dx < 0.0 { dir } else { !dir } { self.set_st(e, 9, 1); } else if a < 105.0 { self.set_st(e, 0x15, 4); } else { self.o[e].run = 3.0; self.set_st(e, 10, 2); } }
        } else if st == 10 { self.charge(e); self.settle(e); if (self.o[e].x - hx).abs() < 105.0 { self.sfx(-0x800, e); self.centaur_strike(e); } if self.pair_step(e) { self.o[e].st = 1.0; } else if self.o[e].i > 0x13 { self.o[e].run /= 2.0; } }
        else {
            let done = self.pair_step(e); let anim = self.o[e].anim; let st = i(self.o[e].st); let rest = |g: &mut Self| { g.o[e].st = 1.0; g.set_anim(e, 0); };
            if st == 9 { if done { rest(self); let q = &mut self.o[e]; q.flip = q.dir; } } else if st == 11 { if done { if near { self.set_st(e, 1, 0); } else { self.set_st(e, 9, 1); } } } else if st == 0x15 { self.centaur_strike(e); }
            else if st == 0x16 && anim != 6.0 || st == 0x17 && anim != 16.0 { rest(self); } else if st == 0x24 && done { self.set_st(e, 1, 0); } else if st == 0x47 && done { self.o[e].run = 3.0; self.set_st(e, 10, 2); }
        }
        let st = i(self.o[e].st); if st == 0x23 { return self.lies(e, 199.0); } if st != 0x24 {
            if self.touch(e, 2) { self.hit_by(4, e, if st == 0x16 { 0x67 } else { 0x66 }); } else if self.touch(e, 0) { self.o[e].x = ox; self.hit_by(0x22, e, 0); }
            else { let d = self.struck(e, false, 2.0); if d.t() { let n = self.p.spent; self.blow_sound(n, 0x10); /* once more, 100091f0 */ self.sfx(-0x800, e); self.o[e].hp -= d; if self.o[e].hp <= 0.0 { self.set_st(e, 0x23, 11); self.spoils(e, 0x1e002042); } else { self.set_st(e, 0x24, 9); } let s = if self.o[e].hp <= 0.0 { 0x60e0 } else { 0x60df }; self.sfx(s, e); } }
        }
        self.follow1(e, ox);
    }
    fn lies(&mut self, e: Id, n: f64) { if self.o[e].left > 98.0 { self.o[e].left = n; } } // a beaten one keeps its last picture until it is taken away
    fn spoils(&mut self, e: Id, last: u32) { for n in [0xa002041, 0x14002021, last] { let (x, y, z) = self.at(e); self.item(x, y, z, n); } }
    // ---- griffon: actor 0x46 (1000d7d0, decisions 1000d560) ----
    fn griffon_next(&mut self, e: Id) {
        self.settle(e); let q = &self.o[e]; let dir = q.dir; let dx = q.x - self.p.x / F; let a = dx.abs(); let other = lane_of(q.z) != lane_of(self.p.z); if self.leaves(e) { self.set_st(e, 0x47, 1); self.pair_step(e); return; }
        if a > 180.0 || other { if rand(2) != 0 { self.set_st(e, 0x40, 9); } else { self.set_st(e, 11, 6); } return; }
        if if dx < 0.0 { dir } else { dx > 0.0 && !dir } { self.set_st(e, 9, 1); return; } if a > 150.0 { self.o[e].run = 5.0; self.set_st(e, 10, 2); return; }
        if a > 60.0 { self.sfx(0x68e1, e); self.set_st(e, 0x3f, 3); return; } self.set_st(e, 0x3a, 5);
    }
    pub fn griffon(&mut self, e: Id) {
        match i(self.o[e].st) {
            10 => { self.charge(e); self.settle(e); if self.pair_step(e) { self.griffon_next(e); } }
            0x23 => { self.fall(e); self.pair_step(e); return self.lies(e, 199.0); } 0x24 => { self.fall(e); if !self.pair_step(e) { return; } self.griffon_next(e); }
            0x3b => { self.leap(e); if self.pair_step(e) { self.griffon_next(e); } }
            _ => if self.pair_step(e) { match i(self.o[e].st) { 0x3f => { let s = if rand(2) != 0 { 0x68e3 } else { 0x68e2 }; self.sfx(s, e); self.o[e].vy = -5.5; self.o[e].g = 0.53125; self.set_st(e, 0x3b, 4); } 0x47 => { self.o[e].run = 5.0; self.set_st(e, 10, 2); } _ => self.griffon_next(e) } }
        }
        self.clash(e, 7, 8);
    }
    fn leap(&mut self, e: Id) { self.charge(e); if self.o[e].vy <= 0.0 || !self.try_land(e, false) { let q = &mut self.o[e]; if q.run.t() { q.vy += q.g; q.y += q.vy; } } else { self.o[e].vy = 0.0; } }
    fn clash(&mut self, e: Id, dead: i32, hit: i32) {
        if self.touch(e, 2) { return self.hit_by(4, e, 0); } let d = self.struck(e, false, 2.0);
        if d.t() { self.o[e].hp -= if dead == 6 { 100.0 } else { d }; let over = self.o[e].hp <= 0.0; self.sfx(-0x800, e); self.sfx(if over { 0xe0e7 } else { 0xe0e6 }, e); if over { if dead == 7 { self.set_st(e, 0x23, dead); } else { self.o[e].st = 35.0; self.set_anim(e, dead); } /* 1000dcb0 waits a tick */ if dead == 7 { self.spoils(e, 0x1e002041); } else { let (x, y, z) = self.at(e); self.item(x, y, z, 1); } } else { self.set_st(e, 0x24, hit); } }
        else if self.touch(e, 1) { self.hit_by(0x22, e, 0); }
    }
    // ---- small griffon: actor 0x47 (1000de50) ----
    fn hopper_next(&mut self, e: Id) { if (self.o[e].x - self.p.x / F).abs() > 180.0 || lane_of(self.o[e].z) != lane_of(self.p.z) { self.set_st(e, 11, 5); return; } let q = &mut self.o[e]; q.run = 0.0; q.vy = -5.5; q.g = 0.53125; let s = if rand(2) != 0 { 0x68e2 } else { 0x68e3 }; self.sfx(s, e); self.set_st(e, 0x3b, 3); }
    pub fn hopper(&mut self, e: Id) { let st = self.o[e].st; if st == 35.0 { self.fall(e); self.pair_step(e); return self.lies(e, 111.0); } if st == 59.0 { self.leap(e); if self.pair_step(e) { self.set_st(e, 9, 1); } } else if self.pair_step(e) { self.hopper_next(e); } self.clash(e, 6, 6); }
    // ---- Minotaur: actor 0x37 (10024320, decisions 100244d0). Ground pounds bring columns down on him; his defeat opens the stairs ----
    pub fn minotaur(&mut self, e: Id) {
        let px = self.p.x / F; if self.o[e].st < 7.0 && self.boss.is_none() && px > 5392.0 && px < 6016.0 && self.p.y / F > 1088.0 { self.boss = Some(Boss { foe: Some(e), ..Default::default() }); }
        self.pair_step(e); if self.o[e].st == 8.0 { self.o[e].z -= 4.0; } let was = self.o[e].was.unwrap(); if !self.follow1(e, was[0]) { let q = &mut self.o[e]; [q.x, q.y, q.z] = was; } let q = &mut self.o[e]; q.flip = q.dir; let (y, z) = (q.y, q.z); // beaten he goes down the stairs
        let fight = self.boss.as_ref().is_some_and(|b| b.bar != "gone");
        if fight && self.pounded { self.o[e].quake -= 1.0; if self.o[e].quake < 0.0 {
            let v = [2 + rand(2), 3 + rand(3), 999]; self.o[e].quake = v.get(self.difficulty as usize).copied().unwrap_or(999) as f64; let frame = self.t.u16(0x100601ac + rand(8) as u32 * 2); let m = (rand(512) + 0xc00) as f64 / 256.0; let g = (0x8000 + rand(0x2000)) as f64 / F;
            self.object(0x4029, px, y - 256.0, z, |q| { q.still = true; q.mean = true; q.bank = 0; q.a = 0; q.frame = frame; q.column = 0.0; q.roll = 0.0; q.dir = false; q.up = true; q.near = true; q.my = Some([0.0, m, 0.0, g]); q.mz = Some([0.0, 15.0, 0.0, 0.0]); q.foe0 = Some(e); }); } }
        if fight && self.pounded { let n = 10 + rand(7); for _ in 0..n { let x = px + (rand(128) - 64) as f64; let frame = self.t.byte(0x1005ef60 + 11 + rand(27) as u32); let size = (rand(160 - n * 3) - n * 3 + 64) as f64 / 256.0; self.splinter(x, y - 256.0, z, frame, size, |_| {}); } } // 10024c60
        if self.o[e].st < 7.0 && self.boss.as_ref().is_some_and(|b| b.foe == Some(e)) && self.thrown_at(e).is_some() { return self.mino_hit(e, 1); } // a block thrown from the street
        if self.touch(e, 0) { self.hit_by(3, e, 0); } let b = self.box0(e); self.break_load(b);
    }
    /// The block of the spawner, unless Hercules has it on his shoulder (1007201c)
    fn break_load(&mut self, b: Option<Box6>) { if self.carry.is_some() || self.p.n == 0x2f { return; } let q = self.ents.iter().copied().find(|q| { let o = &self.o[*q]; o.crate_ && !o.tall.t() && !o.gone && o.looks != 0 && overlap(self.box0(*q), b) }); if let Some(q) = q { self.smash(q); } }
    fn minotaur_think(&mut self, e: Id) {
        let px = self.p.x / F; let t = self.t.clone(); let q = &mut self.o[e];
        if q.st == 0.0 {
            if if px < q.x { !q.dir } else { q.dir } { return self.set_anim(e, 20); } let at = |n: f64, k: u32| t.s16((0x1005a060 + k).wrapping_add((i(n) * 2) as u32)); q.seq += 1.0; let mut v = at(q.seq, 0); if v == 0 { q.seq = at(q.seq, 2) as f64; v = at(q.seq, 0); }
            if v == 6 { let (x, y, z) = (q.x, q.y, q.z); self.set_anim(e, 15); let g = (0x3000 + rand(0x2000)) as f64 / F; let d = (0x3000 + rand(0x2000)) as f64 / F; let v = (rand(512) + 0xa80) as f64 / 256.0; self.make_fx(Ent { x, y: y - 120.0, z, frame: 24, boulder: "held", temp: true, ty: 0x41, foe0: Some(e), near: true, g, my: Some([16.0, 16.0, d, 0.0]), mz: Some([v, v, 0.25, 0.0]), ..Default::default() }); let q = &mut self.o[e]; q.seq += 1.0; q.aim = at(q.seq, 0) as f64; } else { self.set_anim(e, if v == 2 { 1 } else if v == 3 { 2 } else { 0 }); }
        } else if q.st == 2.0 { q.dir = px < q.x; if q.aim.t() { q.aim -= 1.0; return; } let (x, y, z) = self.at(e); let g = self.gap([x, y, z], [px, self.p.y / F, 0.0]); let v = self.sine(self.slope(g[0], g[1]) as i32 + 256) as f64 * 32.0 / F; self.o[e].thrown = v; self.set_anim(e, if g[0] < 80.0 { 23 } else { 17 }); }
    }
    fn mino_hit(&mut self, e: Id, n: i32) { let all = self.difficulty * 2 + 6; let one = 256 / all; let h = or(self.o[e].hits, all as f64) - n as f64; self.o[e].hits = h; self.hit_boss(if h < 1.0 { 300 } else { one * n + if n == 2 { 3 } else { 1 } }); }
    fn hit_boss(&mut self, n: i32) { let Some(b) = &mut self.boss else { return }; let e = b.foe.unwrap(); let soon = b.bar != "on"; if !soon { b.health = (b.health - n as f64).max(0.0); } if soon || b.health <= 0.0 { /* while the bar slides in it stands at 0 (10012040 states 2, 3): beaten at once, and then it stays full */ b.over = 60.0; self.set_anim(e, 29); self.o[e].st = 7.0; self.gate = vec![(11, 0x10), (12, 0x20)]; } else { self.set_anim(e, 26); } }
    fn boulder_bursts(&mut self, e: Id) { self.burst_stone(e); self.o[e].gone = true; }
    pub fn missile(&mut self, e: Id) { // the thrown rock (10024780) and the falling column (10024f50)
        let m = self.o[e].foe0.unwrap(); let b0 = self.box0(e);
        if !self.o[e].boulder.is_empty() {
            if self.o[e].boulder == "thrown" { let q = &mut self.o[e]; q.ax = or(q.ax, 0.0) + 64.0; if self.bounce(e, true) & 1 != 0 { self.jolts.push(-64.0); return self.boulder_bursts(e); } }
            else { let (st, gone, x, y, flip, dir, v) = { let m = &self.o[m]; (m.st, m.gone, m.x, m.y, m.flip, m.dir, m.thrown) }; if st >= 7.0 || gone { return self.boulder_bursts(e); } let f = self.frame_of(self.o[m].bank, self.o[m].frame); let q = &mut self.o[e]; match f { Some(f) if st == 2.0 || st == 4.0 || st == 5.0 => { q.x = x + if flip { -f.ox } else { f.ox } as f64; q.y = y + f.oy as f64; q.dir = dir; } _ => if st == 6.0 { q.mx = Some([v, v, q.g, 0.0]); if let Some(z) = &mut q.mz { z[1] += v / 6.0; z[0] = z[1]; } q.boulder = "thrown"; self.o[m].st = 0.0; } } }
            let b = self.box0(e); if b.is_none() { return; } if overlap(self.body(1), b) { /* any picture with a blow, 1006fec4 */ self.boulder_bursts(e); self.fo.rock_gifts += 1; let n = self.fo.rock_gifts; let (x, y, z) = self.at(e); self.item(x, y, z, if n < 4 { n + 1 } else { 1 } as u32); } if self.touch(e, 0) { self.hit_by(3, e, 0); } if self.off(e, 256.0, 256.0) { self.o[e].gone = true; } return;
        }
        let q = &mut self.o[e]; q.ax = or(q.ax, 0.0) + q.roll; let ms = self.o[m].st; if !self.o[e].used && ms != 7.0 && ms != 8.0 && b0.is_some() && overlap(b0, self.box0(m)) { self.o[e].used = true; self.mino_hit(m, 2); }
        self.o[e].y += 24.0; if self.bounce(e, true) & 1 != 0 { let k = self.o[e].mz.map_or(9.0, |m| m[2]); if let Some(n) = [0.0, 0.25, 0.5].iter().position(|v| *v == k) { self.sfx(0x4150 + n as i32, e); } let q = &mut self.o[e]; if let Some(m) = &mut q.mz { m[0] += 2.0; m[2] += 0.25; } q.roll += 32.0; } self.o[e].y -= 24.0; if self.touch(e, 0) { self.hit_by(3, e, 0); }
        let b = self.box0(e); self.break_load(b); let z = self.o[e].z; if z < -128.0 || z > 496.0 || self.off(e, 128.0, f64::NAN) { self.o[e].gone = true; }
    }
    // ---- harpies: actor 0x38 (100105a0, decisions 10011450), their arena 0x3d and the people running through it, 0x3c ----
    pub fn harpy_arena(&mut self) { // 10011ac0, 100119a0 and the barrier surface 25 (100117b0)
        let (x, y) = (self.p.x / F, self.p.y / F); if self.level != 5 { return; } self.crowd(); if self.flock == "gone" { return; } let all: Vec<Id> = self.ents.iter().copied().filter(|e| self.o[*e].ai == Some(Ai::Harpy) && !self.o[*e].gone).collect();
        if self.flock.is_empty() { if x > 8960.0 && x < 10752.0 && y > 1024.0 { self.flock = "on"; match &mut self.boss { Some(b) if b.bar == "on" => b.foe = None, b => *b = Some(Boss::default()) } } }
        else if self.boss.as_ref().is_some_and(|b| b.health <= 0.0) { self.flock = "gone"; self.boss.as_mut().unwrap().over = 60.0; for e in all { let q = &mut self.o[e]; if q.st == 15.0 { q.gone = true; } else if q.st < 12.0 { let to = [q.hx, 128.0, q.hz]; self.fly3(e, to, [[15.0, 0.6875, 0.625], [2.0, 0.375, 0.25], [15.0, 0.6875, 0.625]]); self.o[e].st = 12.0; self.set_anim(e, 9); } } }
        else if all.iter().filter(|e| self.o[**e].awake == Some(true) && self.o[**e].st < 14.0).count() < 3 { for e in all { let q = &mut self.o[e]; if q.st == 15.0 { q.shy = true; /* flag 0x200 is gone for good */ q.hp = 3.0; q.safe = 0.0; self.harpy_home(e); } } }
    }
    fn crowd(&mut self) { // 100119a0
        if self.checkpoint != 3 { return; } self.fo.people -= 1; if self.fo.people >= -1 { return; } let t = self.t.clone();
        let n = self.ents.iter().filter(|e| self.o[**e].ai == Some(Ai::Citizen) && !self.o[**e].gone).count(); self.fo.people = if n > 10 { rand(20) + 20 } else { rand(if n < 6 { 10 } else { 20 }) }; if n > 19 { return; }
        let a = 0x10052100 + rand(12) as u32 * 8; let id = t.u16(a + 6); let r = self.d(0x18) + id as u32 * 16; let z = t.u16(a + 4); let z = if z != 0 { z + rand(48) } else { -rand(24) } as f64; let x = t.u16(a) as f64; let left = x >= 9472.0;
        let cry = 0x5800 | if id == 57 { 0x146 } else { 0x144 } + rand(2); let pace = if id == 57 { 3 + rand(4) } else if id == 58 { 2 + rand(2) } else { 3 + rand(2) } as f64;
        let e = self.o.add(Ent { x, y: t.u16(a + 2) as f64, z, ty: id, list: t.u32(r + 4), bank: t.byte(r + 12), pairs: true, foe: Some(Foe { hurt: 0, hp: f64::NAN, bird: false, fish: false }), ai: Some(Ai::Citizen), st: 0.0, on: true, vy: 0.0, i: -1, left: 0.0, temp: true, far: true, dir: left, flip: left, cry: cry as f64, pace, ..Default::default() }); self.settle(e); self.set_anim(e, 0); self.fx.push(e);
    }
    /// 1002b9a0: speed up towards the goal, brake past it, turn round at rest. For each axis: limit, speeding up, braking
    fn fly3(&mut self, e: Id, to: [f64; 3], ax: [[f64; 3]; 3]) { let q = &mut self.o[e]; q.to3 = to; q.fly = ax.map(|a| [0.0, a[0], a[1], a[2]]); q.neg = [true; 3]; }
    fn chase(&mut self, e: Id) -> bool {
        let q = &mut self.o[e]; let mut braking = false; let at = [q.x, q.y, q.z]; let top = q.fly[0][1]; q.neg[0] = q.dir;
        for n in 0..3 { let (a, neg) = (&mut q.fly[n], &mut q.neg[n]); if if *neg { q.to3[n] <= at[n] } else { at[n] <= q.to3[n] } { a[0] += a[2]; } else { a[0] -= a[3]; if n == 0 { braking = true; } } if a[0] < 0.0 { a[0] = 0.0; *neg = !*neg; if n == 0 { q.dir = *neg; } } if a[0] > top { a[0] = a[1]; } }
        let d: [f64; 3] = std::array::from_fn(|n| if q.neg[n] { -q.fly[n][0] } else { q.fly[n][0] }); q.x += d[0]; q.y += d[1]; q.z += d[2]; braking && q.fly[0][0] < 6.0
    }
    fn gone_from(&self, e: Id) -> f64 { let (x, y, z) = self.at(e); self.gap([x, y, z], self.o[e].to3)[4] } // 1002ad70
    fn drift(&mut self, e: Id) { let q = &mut self.o[e]; let a = 0x100527d0u32.wrapping_add(((i(q.pace) - 1) * 4) as u32); let vx = self.t.s16(a) as f64; if !q.on { return; } q.x += if q.dir { -vx } else { vx }; q.y += self.t.s16(a + 2) as f64; }
    fn let_free(&mut self, e: Id) { if let Some(p) = self.o[e].prey.take() { self.o[p].held_id = None; } }
    fn harpy_idle(&mut self, e: Id) { let pace = 4 + rand(3); let q = &mut self.o[e]; q.vy = 0.0; q.pace = pace as f64; q.dir = false; q.st = 1.0; self.set_anim(e, 0); } // 100107c0
    fn harpy_home(&mut self, e: Id) { let q = &mut self.o[e]; q.dir = true; q.wait = 40.0; q.st = 4.0; let to = [q.hx, q.hy, q.hz]; self.fly3(e, to, [[15.0, 0.5, 0.9375], [8.0, 0.375, 0.9375], [15.0, 0.5, 0.625]]); self.set_anim(e, 13); } // 10010a40
    fn harpy_up(&mut self, e: Id) { let n = self.fo.turns; self.fo.turns = n + 1 & 31; let q = &mut self.o[e]; q.dir = true; q.wait = 40.0; q.st = 7.0; let to = [q.hx + rand(128) as f64 - 64.0, 848.0, self.t.u16(0x10052790 + n as u32 * 2) as f64]; self.fly3(e, to, [[15.0, 0.5, 0.9375], [8.0, 0.375, 0.9375], [15.0, 0.5, 0.625]]); self.set_anim(e, 13); } // 10010cc0
    fn harpy_off(&mut self, e: Id) { self.o[e].st = 2.0; self.o[e].pace = 1.0; self.let_free(e); self.set_anim(e, 41); } // 100108b0
    pub fn harpy(&mut self, e: Id) {
        let px = self.p.px(); let (ox, oy, _) = self.at(e); if self.o[e].awake != Some(true) { if (self.o[e].hx - self.cam.x).abs() > 416.0 { return; } self.o[e].awake = Some(true); self.o[e].on = true; } let st = i(self.o[e].st); // made when its place comes near
        if st == 15 { self.pair_step(e); self.o[e].y = 384.0; if self.flock == "gone" { self.o[e].gone = true; } return; } if st == 14 { self.pair_step(e); return; }
        if st >= 12 { self.pair_step(e); if self.chase(e) && self.o[e].st == 12.0 { self.set_anim(e, 46); /* 100113c0 leaves the mirror flag as it is */ } if self.o[e].y < 144.0 || self.off(e, 64.0, 64.0) { self.let_free(e); self.o[e].gone = true; } return; }
        let (x, y, z) = self.at(e); if (st == 5 || st == 9 || st == 11) && self.map_floor(i(x) as f64, i(y) as f64, z).down.is_none() { self.harpy_up(e); } self.pair_step(e); // no ground below: up again, and the rest of the state still runs once
        match st {
            1 => { self.drift(e); if self.held(e, ox, oy, 16.0, 2, f64::NAN) { self.set_anim(e, 2); } } 2 => self.drift(e),
            3 | 6 => { let b = self.chase(e); self.o[e].brake = b; if self.o[e].st == 3.0 && b { self.set_anim(e, 10); } let q = &mut self.o[e]; if q.wait.t() { q.wait -= 1.0; } }
            4 => { self.chase(e); if self.gone_from(e) < 8.0 { self.let_free(e); self.o[e].st = 5.0; self.set_anim(e, 17); } }
            5 => { self.drift(e); let q = &mut self.o[e]; q.x += js::sign((q.to3[0] - q.x).trunc()); q.z += js::sign((q.to3[2] - q.z).trunc()); if self.try_land(e, false) { let q = &mut self.o[e]; q.x = q.to3[0]; q.z = q.to3[2]; self.harpy_idle(e); } }
            7 => { self.chase(e); if self.gone_from(e) < 32.0 { let q = &mut self.o[e]; q.st = 8.0; q.prey = None; q.wait = 0.0; q.count = 0.0; self.set_anim(e, 21); } }
            8 => 'b: {
                let q = &mut self.o[e]; q.z += js::sign((q.to3[2] - q.z).trunc()); if q.wait.t() { q.wait -= 1.0; break 'b; } let (x, y, ez) = (q.x, q.y, q.z); let lane = |z: f64| (ez <= 64.0 || z >= 0.0) && (ez >= 64.0 || z <= 128.0); let dy = ((self.p.py() - y) / 16.0).floor();
                if lane(self.p.z) && (px - x).abs() < 97.0 { q.sx = if dy.t() { ((px - x) / dy).trunc() } else { 0.0 }; q.st = 11.0; q.vy = 16.0; self.set_anim(e, 44); break 'b; }
                let m = self.ents.iter().copied().find(|q| { let q = &self.o[*q]; q.ai == Some(Ai::Citizen) && !q.gone && q.held_id.is_none() && lane(q.z) && (q.x - x).abs() < 97.0 }); if let Some(m) = m { let (mx, my, _) = self.at(m); let n = ((my - y) / 8.0).floor(); let q = &mut self.o[e]; q.sx = if n.t() { ((mx - x) / n).trunc() } else { 0.0 }; q.prey = Some(m); q.st = 9.0; q.vy = 8.0; self.o[m].held_id = Some(e); self.set_anim(e, 24); break 'b; }
                self.o[e].count += 1.0; if self.o[e].count > 90.0 { self.harpy_up(e); }
            }
            9 => { let Some(m) = self.o[e].prey else { return }; let (mx, _, mz) = self.at(m); let q = &mut self.o[e]; q.y += 8.0; q.x += q.sx; let d = (q.x - mx).floor(); if d.abs() < 8.0 { q.x = mx; q.z = mz; } if d.t() { q.dir = d > 0.0; }
                if !self.o[m].gone && overlap(self.box0(e), self.box0(m)) { let w = rand(60) + 30; let q = &mut self.o[e]; q.y -= 8.0; q.st = 10.0; q.pace = 1.0; q.wait = w as f64; self.set_anim(e, 8); self.o[m].st = 1.0; self.set_anim(m, 5); let c = i(self.o[m].cry); self.sfx(c, m); } if self.try_land(e, false) { self.harpy_off(e); } }
            10 => { self.drift(e); if self.o[e].wait.t() { self.o[e].wait -= 1.0; } else { self.harpy_home(e); } }
            11 => { let q = &mut self.o[e]; q.y += 16.0; q.x += q.sx; q.dir = q.x < px; if overlap(self.body(0), self.box0(e)) { self.hit_by(3, e, 0); self.harpy_up(e); } if self.try_land(e, false) { self.harpy_idle(e); } }
            _ => {}
        }
        let q = &mut self.o[e]; if ![2, 4, 5, 7, 10].contains(&st) && (st != 3 || q.st == 3.0) && q.st != 6.0 { q.flip = q.dir; } /* on her way up she keeps looking the way she flew off, 100109e0 */ q.z = q.z.min(767.0).max(-128.0);
        if !q.safe.t() { let d = self.struck(e, true, 100.0); if !d.t() && self.grazed(e) { let n = self.p.atk | self.p.spent; self.blow_sound(n, 0x27a); self.o[e].safe = 20.0; } if d.t() { self.o[e].hp -= d; self.o[e].safe = 20.0; if self.o[e].hp <= 0.0 { self.let_free(e); self.o[e].st = 14.0; self.set_anim(e, 36); let (tick, one) = (self.tick as f64, (256 / (self.difficulty * 6 + 7)) as f64); if let Some(b) = &mut self.boss { if b.cut_at != tick { b.cut_at = tick; b.health = (b.health - one - 1.0).max(0.0); } } /* 10072184 is set, not added: two in one tick count once */ } } }
    }
    fn harpy_think(&mut self, e: Id) { // 10011450
        let st = self.o[e].st; let (x, y, z) = self.at(e); let dir = self.o[e].dir; if st == 2.0 { self.o[e].st = 3.0; self.o[e].wait = 10.0; self.fly3(e, [x + if dir { 384.0 } else { -384.0 }, y - 48.0, z - 256.0], [[15.0, 0.6875, 0.625], [8.0, 0.375, 0.625], [15.0, 0.6875, 0.625]]); return self.set_anim(e, 9); }
        if st == 3.0 { if !self.o[e].wait.t() && rand(2) == 0 { self.harpy_up(e); } return; } if st != 1.0 { return; }
        if z >= 256.0 { let n = rand(7); if n == 1 { self.set_anim(e, 33); } if n == 2 { self.set_anim(e, 2); } if n >= 4 { self.harpy_off(e); } return; }
        let dx = x - self.p.px(); let a = dx.abs(); if (z - self.p.z).abs() > 15.0 { let n = rand(14); if n < 2 { self.set_anim(e, 2); } if n < 4 { self.set_anim(e, 33); } if n >= 7 { self.harpy_off(e); } return; }
        if a > 64.0 { if if dx < 0.0 { dir } else { !dir } { self.set_anim(e, 2); } else if dx > 80.0 && rand(4) == 0 { self.harpy_off(e); } return; }
        if rand(10) != 0 { self.set_anim(e, if a < 41.0 { 2 } else { 5 }); } else { self.harpy_off(e); }
    }
    pub fn guard(&mut self, e: Id) { // actor 0x47 (10011690): blocks the way out of the arena until the flock is beaten
        let (px, py) = (self.p.x / F, self.p.y / F); if self.o[e].away { self.o[e].cast = 0.0; self.chase(e); if self.o[e].y < 144.0 || self.off(e, 64.0, 64.0) { self.o[e].gone = true; } self.pair_step(e); return; }
        self.o[e].y = 928.0; let near = (self.o[e].x - px).floor().abs() < 512.0; if near && py < 928.0 { if !self.o[e].up { self.o[e].up = true; self.set_anim(e, 4); } self.o[e].y = py; } else if self.o[e].up { self.o[e].up = false; self.set_anim(e, 0); } let q = &mut self.o[e]; q.cast = if q.up { 9.0 } else { 0.0 }; let z = q.z; if self.flock == "gone" && near { self.o[e].away = true; self.set_anim(e, 5); self.fly3(e, [8864.0, 128.0, z], [[20.0, 0.6875, 0.25], [1.0, 0.125, 0.125], [0.0; 3]]); } if self.touch(e, 0) { self.hit_by(3, e, 0); } self.pair_step(e);
    }
    pub fn citizen(&mut self, e: Id) { // 10011df0
        let (ox, oy, _) = self.at(e); self.pair_step(e); let st = self.o[e].st;
        if st == 0.0 { self.advance(e); if self.held(e, ox, oy, 16.0, 4, f64::NAN) { self.set_anim(e, 2); } }
        else if st == 1.0 { match self.o[e].held_id {
            None => { let q = &mut self.o[e]; q.st = 2.0; q.vy = -0.375; /* the first tick only turns him downwards, 1002bc50 */ self.set_anim(e, 8); let q = &mut self.o[e]; q.z = lane(q.z); if q.z == 0.0 { q.y = q.y.min(1118.0); } if q.z == 128.0 { q.y = q.y.min(990.0); } let c = i(q.cry) + 1 & 0xfffe; self.sfx(c, e); }
            Some(h) => { let [x, y] = self.spot(e); let (hx, hy, hz) = self.at(h); let q = &mut self.o[e]; q.x += hx + x - 2.0 * q.x; q.y += hy - y; q.z = hz; } } } // he hangs by the mark of his own picture
        else if st == 2.0 { let q = &mut self.o[e]; q.vy = (q.vy + 0.375).min(6.0); q.y += q.vy; if self.try_land(e, false) { let q = &mut self.o[e]; q.z = lane(q.z); q.st = 3.0; self.set_anim(e, 10); } }
        let q = &mut self.o[e]; q.flip = q.dir; if if q.z < 127.0 { q.x < 8864.0 || q.x > 10864.0 } else { q.x < 9232.0 || q.x > 10480.0 } { q.gone = true; }
    }
    // ---- Nessus: actor 0x2f (1000bc50). Lure him into a wall, drop onto his back while he is dazed, finish with a full power punch ----
    pub fn nessus_arena(&mut self) { // actors 9 and 0x53
        if self.level != 3 { return; } if let Some(r) = self.fo.rammed.take() { if ![2, 4, 7, 9, 0x10, 0x13, 0x16, 0x17, 0x19, 0x1b].contains(&self.p.n) { self.hit_by(0x22, r, 0); } }
        if !self.arena && self.p.x / F > 18456.0 && self.p.y / F > 549.0 { self.arena = true; self.fo.cry = 61; self.checkpoint = 5; self.focus = Some([0.0, -24.0]); self.fo.there = false; let list = self.t.u32(self.d(0x18) + 0x2f * 16 + 4); let x = self.p.px() + 320.0; let e = self.o.add(Ent { x, y: 631.0, z: 512.0, hx: x, hy: 631.0, hz: 512.0, ty: 0x2f, foe: Some(Foe { hurt: 0, hp: f64::NAN, bird: false, fish: false }), ai: Some(Ai::Nessus), list, bank: 68, pairs: true, left: 0.0, i: -1, st: 55.0, cnt: 2.0, dir: true, flip: true, hp: 1.0, run: 0.0, vy: 0.0, kick: 0.0, ..Default::default() }); self.set_anim(e, 0); self.pair_step(e); self.fx.push(e); self.boss = Some(Boss { foe: Some(e), ..Default::default() }); }
        if self.fo.cry != 0 { self.fo.cry -= 1; if self.fo.cry == 0 { self.sfx(0x100, NOWHERE); } } // his laugh, 60 ticks after he came: 1000c7e0
        if self.arena { if self.cam.x < 18536.0 { self.cam_min = self.cam.x; } let to = ((768.0 - self.p.y / F) / 2.0).floor(); if let Some(f) = &mut self.focus { if self.fo.there { f[0] = to; } else if f[0] < to { f[0] += 2.0; } else { self.fo.there = true; } } } // 10014e10: the camera does not go back, and looks lower
    }
    fn nessus_swing(&mut self, e: Id) { if self.o[e].kick.t() { self.set_st(e, 0x46, 5); } else { self.set_st(e, 0x16, 10); } self.o[e].cnt = (rand(3) + 1 + self.difficulty) as f64; }
    fn nessus_wall(&self, e: Id) -> bool { self.ahead(e, 64.0) & 2 != 0 }
    pub fn nessus(&mut self, e: Id) {
        let dx = self.o[e].x - self.p.x / F; let a = dx.abs(); let kick = |q: &mut Ent| q.kick = (i(q.kick) ^ 1) as f64;
        match i(self.o[e].st) {
            0x37 => { let (x, y, z) = self.at(e); if let Some(d) = self.floor(x - 128.0, y, z).down { self.o[e].y += d; } self.pair_step(e); let c = self.o[e].cnt; self.o[e].cnt -= 1.0; if c <= 0.0 { self.set_st(e, 1, 0); } }
            1 => if self.stat.health <= 0 { self.o[e].run = -3.0; self.o[e].st = 68.0; self.set_anim(e, 11); } else { let turn = if dx < 0.0 { self.o[e].dir } else { !self.o[e].dir }; if turn { self.set_st(e, 9, 1); } else if a >= 80.0 { self.o[e].run = 6.0; self.set_st(e, 10, 2); } else { self.nessus_swing(e); } if dx >= 0.0 || !turn && a < 80.0 { self.pair_step(e); } /* 1000be9d: most ways take two steps in this tick */ }
            9 => if self.pair_step(e) { self.set_st(e, 1, 0); let q = &mut self.o[e]; q.flip = q.dir; }
            10 => if self.charge(e) && a >= 80.0 { if self.pair_step(e) { self.set_st(e, 1, 0); } } else { self.nessus_swing(e); }
            0x16 | 0x46 => if self.pair_step(e) { if !self.nessus_wall(e) { self.set_st(e, 1, 0); } else { let q = &mut self.o[e]; if if dx < 0.0 { q.dir } else { !q.dir } { q.cnt = 0.0; } let c = q.cnt; q.cnt -= 1.0; if c < 1.0 { q.run = -3.0; self.set_st(e, 0x44, 11); } else { self.pair_step(e); } } }
            0x44 => { self.charge(e); if self.pair_step(e) { self.set_st(e, 0x45, 9); self.o[e].ride = 1.0; } }
            0x45 => if self.o[e].ride == 2.0 { self.o[e].ride = 0.0; self.set_st(e, 0x41, 6); } else if self.pair_step(e) { self.set_st(e, 1, 0); kick(&mut self.o[e]); }
            0x41 => { self.o[e].x += 2.0; if self.tick & 1 != 0 { if let Some(b) = &mut self.boss { b.health = (b.health - 1.0).max(0.0); } } if self.pair_step(e) { self.set_st(e, 0x42, 7); kick(&mut self.o[e]); } }
            0x42 => { let q = &self.o[e]; if q.i == 7 && self.p.state == "ride" { let (x, y, dir) = (q.x, q.y, q.dir); self.p.y = (y - 60.0) * F; self.p.left = !dir; self.p.x = (x + if dir { 68.0 } else { -68.0 }) * F; self.to_fall(); self.p.vx = if dir { -8.0 } else { 8.0 } * F; } if self.pair_step(e) { self.set_st(e, 0x47, 1); } }
            0x47 => if self.pair_step(e) { let q = &mut self.o[e]; q.flip = q.dir; if self.boss.as_ref().is_some_and(|b| b.health < 1.0) { self.sfx(0x610f, e); self.set_st(e, 0x43, 8); self.o[e].cnt = 10.0; } else { self.o[e].st = 1.0; self.set_anim(e, 0); } }
            0x43 => {
                self.pair_step(e); let full = self.p.atk != 0 && self.p.anim == "release" && self.stat.charge > 0x64;
                if full && overlap(self.body(1), self.box0(e)) { self.set_st(e, 0x23, 4); self.sounds.push(Sfx { id: -0x10f, at: NOWHERE, from: None }); let (x, y, _) = self.at(e); let z = self.p.z - 20.0; self.make(0x54, x, y, z, |q| { q.ai = Some(Ai::Blaze); q.flip = true; q.mix = 1.0; }); }
                else if !full { let c = self.o[e].cnt; self.o[e].cnt -= 1.0; if c < 0.0 { self.o[e].cnt = (rand(30) + 30) as f64; self.sfx(0x110, e); } } if self.o[e].st == 67.0 { self.struck(e, false, 100.0); } return;
            }
            0x23 => { if self.o[e].i == 10 { self.o[e].z = self.p.z - 16.0; } if self.pair_step(e) { self.reached = "yes"; if let Some(b) = &mut self.boss { b.over = 30.0; } self.set_st(e, 0x25, 12); } return; }
            0x25 => { self.pair_step(e); return; } _ => {}
        }
        if self.p.state == "ride" { return; }
        if self.touch(e, 2) { self.hit_by(5, e, 0); } else if self.tick & 3 == 0 { if let Some(b) = self.boxn(e, 1) { if self.nessus_wall(e) { let (x, y, z) = self.at(e); self.effect(x - 32.0, y - b[1] / 8.0, z - 16.0, 0x27); self.shake = 6.0; self.sfx(0x24, NOWHERE); self.fo.rammed = Some(e); /* 10072178: actor 9 hurts him in the next tick */ } } }
        self.struck(e, false, 100.0); // blows only make a sound
    }
    // ---- slabs: walking surface 32 above the anchor (actor 0x46 and like, 1000fa00) and rock walls of Forest (1000a010, 1000a490) ----
    pub fn slab_hit(&mut self) { // 1000fa00: Hercules has landed on it from a ground pound, less than 64 from its middle
        for s in self.ents.clone() { let q = &mut self.o[s]; if q.slab.is_nan() { continue; } q.top = q.slab; /* its surface follows the picture a tick later */ if q.slab == 3.0 && !q.gone { q.rest -= 1.0; let mut go = q.rest < 0.0; if !go { let (x, y, z) = self.at(s); go = self.spot_at(x, y, z).is_some_and(|p| p[1] < -16.0); } if go { let n = self.o[s].noise[4]; self.sfx(n, s); self.o[s].gone = true; } } } // what is left of it goes 31 ticks later, or when it is above the picture
        let Some(s) = self.p.on.filter(|_| self.pounded) else { return }; { let q = &mut self.o[s]; if !(q.slab < 3.0) || q.gone || (q.x - self.p.x / F).floor().abs() >= 64.0 { return; } q.slab += 1.0; let n = i(q.slab) as usize; q.frame = q.stages[n.min(q.stages.len() - 1)]; let v = q.noise[n]; if v != 0 { self.sfx(v, s); } }
        let (px, py, pz) = (self.p.px(), self.p.py(), self.p.z); self.effect(px, py, pz, 0x27); let x = px + rand(64) as f64 - 32.0; let y = py - rand(32) as f64; let w = (rand(10) + 5) as f64; self.late(x, y, pz - 16.0, w); self.crumbs(s, 32, false); if self.o[s].slab < 3.0 { return; } self.o[s].rest = 30.0; self.crumbs(s, 48, true);
        for e in self.o[s].parts.clone() { let q = &mut self.o[e]; let w = i(q.word); if q.ty == 0x4023 {
            q.ai = Some(Ai::SlabPiece); q.a = 0; match w & 3 { 0 => { q.dir = true; q.near = false; q.sx = 2.0; q.sz = 8.0; q.my = Some([0.0, 1152.0, 8192.0, 4096.0]); } 1 => { q.sx = 6.0; q.sz = 0.0; q.my = Some([0.0, 1536.0, 8192.0, 8192.0]); } 2 => { q.dir = false; q.sx = 0.0; q.sz = -12.0; q.my = Some([0.0, 1024.0, 4096.0, 4096.0]); } _ => {} } q.mx = if w == 1 { None } else { Some([0.0, 2.0, 0.0625, 0.0]) }; self.fx.push(e);
        } else if q.ty == 0x2027 { let (x, y, z) = (q.x, q.y, q.z); self.late(x, y, z, w as f64); } }
        for e in self.fx.clone() { let q = &mut self.o[e]; if q.ai == Some(Ai::SlabPiece) { if let Some([_, m, g, r]) = q.my { let v = some(m as i32, 512); q.my = Some([v / 4.0, v, (g + rand(r as i32) as f64) / F, 0.0]); } q.up = false; } }
    }
}
