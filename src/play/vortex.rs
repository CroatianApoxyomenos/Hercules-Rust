//! Vortex of Souls (level 11): Hades, his fires and the souls round him. Numbers and state logic are those of ENG1.DLL.
use super::*;

// scripts of 32-bit values, facing right and left
const IDLE: [u32; 2] = [0x10069be8, 0x10069ca0]; const TURN: [u32; 2] = [0x10069d58, 0x10069df0]; const LAUGH: [u32; 2] = [0x10069e88, 0x1006a010]; const CAST: [u32; 2] = [0x1006a198, 0x1006a408]; const HURT: [u32; 2] = [0x10069988, 0x10069ab8];
const DROPS: [u32; 3] = [0x10069180, 0x10069220, 0x100692b8]; // item list per difficulty (10044120)
const PATH: u32 = 0x100696e8;
fn clamp(v: f64, a: f64, b: f64) -> f64 { v.min(b).max(a) }
fn r(n: i32) -> f64 { rand(n) as f64 }
fn edge(x: f64, y: f64) -> f64 { if y > 725.0 { clamp(x, 289.0, 993.0) } else if y > 604.0 { clamp(x, 166.0, 1136.0) } else { clamp(x, 95.0, 1186.0) } } // the bowl's width at a height (100447c0)
fn mul(a: f64, b: f64, n: u32) -> f64 { ((a as i64 as i128 * b as i64 as i128) >> n) as f64 } // 10046580, 10046550: 64 bit product, cut
fn far(a: f64, b: f64) -> f64 { let (a, b) = (a.abs(), b.abs()); let m = i(a.min(b)); a.max(b) + (m >> 2) as f64 + (m >> 3) as f64 } // 1002c030
/// A smooth curve through records (x, y, z, ticks), numbers 2 to 20 (10045010); v: place and three differences of each axis
pub struct Path { pub p: [[f64; 4]; 23], pub i: usize, pub left: i32, v: [[f64; 4]; 3] }
pub struct State { pub lord: Id, pub glow: Id, pub won: bool, pub zoom: f64, pub zoom_to: f64, pub rain: i32, pub rain_x: f64, pub gift: i32, pub ball: bool, pub hold: i32, pub clock: i32, pub gone: bool, pub say: i32, pub wait: i32, pub last: usize, pub taunt: i32, pub talk: i32, pub path: Path }
/// One picture further every `ticks` ticks; true when it begins anew
fn reel(e: &mut Ent, ticks: f64, last: i32, first: i32) -> bool { e.left -= 1.0; if e.left > 0.0 { return false; } e.left = ticks; e.frame += 1; if e.frame <= last { return false; } e.frame = first; true }
/// Added to the picture, 0x4000605
fn lit(frame: i32) -> Ent { Ent { mix: 1.0, glow: 128.0, frame, ..Default::default() } }

impl Play {
    // ---- 10044120 with VORTEX_actor40_init; also after every lost life, as the whole level is reset ----
    pub fn vortex_start(&mut self) {
        let dir = rand(2) != 0; let z = 128.0; let p = &mut self.p; p.x = 309.0 * F; p.y = 544.0 * F; p.z = z; self.reached = ""; self.saved = false; self.fx.clear(); self.ents.clear();
        self.boss = Some(Boss { fade: true, ..Default::default() }); self.ar_.drops = arena::Drops { at: 0, list: DROPS.get(self.difficulty as usize).copied().unwrap_or(0), num: 1, den: 1 };
        let path = self.route(PATH); let lord = self.fire(Ai::Lord, 373.0, 544.0, z, Ent { ty: 0, dir, hp: 200.0, guard: 0.0, frame: 0x86, ..Default::default() }); if let Some(b) = &mut self.boss { b.foe = Some(lord); } let glow = self.fire(Ai::Still, 0.0, 0.0, z, Ent { ty: 0, ..lit(0) });
        let taunt = self.vt.as_ref().map_or(0, |v| v.taunt); /* 1007029c outlasts a life */ self.vt = Some(Box::new(State { lord, glow, won: false, zoom: 0.0, zoom_to: 0.0, rain: 0, rain_x: 309.0, gift: 0, ball: false, hold: 0, clock: 0, gone: false, say: 0, wait: 0, last: 0, taunt, talk: 0, path })); self.lord_act(lord, IDLE, 0.0);
        self.flash(Ai::Aura, 373.0, 544.0, z, Ent { frame: 0x9c, ..Default::default() }); for _ in 0..30 { let e = self.flash(Ai::Ghost, 0.0, 0.0, z, lit(0)); self.soul(e, true); } self.sfx(0x2c0, NOWHERE); [self.cam.x, self.cam.y] = self.cam_at; self.follow(); // Level_Reset 1001f320
    }
    /// Everything here is moved by vortex_tick, not by play_world. Type 0 = actor, 0x2000 = effect (`flash`)
    fn fire(&mut self, run: Ai, x: f64, y: f64, z: f64, o: Ent) -> Id { let e = self.o.add(Ent { x, y, z, run_ai: Some(run), ai: Some(Ai::Still), bank: 80, left: 0.0, size: 1.0, temp: true, ..o }); self.ents.push(e); e }
    fn flash(&mut self, run: Ai, x: f64, y: f64, z: f64, o: Ent) -> Id { self.fire(run, x, y, z, Ent { ty: 0x2000, ..o }) }
    #[inline] fn v(&mut self) -> &mut State { self.vt.as_mut().expect("only called in the vortex") }
    pub fn vortex_tick(&mut self) { // 10044240, then the handlers
        let Some(v) = &mut self.vt else { return }; let s = &mut self.stat; let dead = self.p.state == "dead" || s.health <= 0; let won = v.won; if won && s.health < 11 { s.health = 10; } // 10015780: he cannot die any more
        self.vortex_talk(dead && !won); self.vortex_zoom(); self.v().clock -= 1; if rand(150) == 0 { let n = rand(4); self.sfx(0x2cc + n, NOWHERE); } if won && self.v().clock < 1 { self.reached = "yes"; }
        for actors in [true, false] { let mut n = 0; while n < self.ents.len() { let e = self.ents[n]; n += 1; let q = &self.o[e]; let Some(run) = q.run_ai else { continue }; if (q.ty == 0) != actors || q.gone { continue; } // 10020300: level, actors, effects; what is made in this tick already moves
            match run { Ai::Lord => { let d = dead && !self.v().won; self.lord(e, d); } Ai::Ember => self.ember(e), Ai::Ball => self.ball(e), Ai::Flame => self.flame(e), Ai::Trail => self.trail(e), Ai::Aura => self.aura(e), Ai::Spark1 => self.spark1(e), Ai::Ghost => self.ghost(e), _ => {} } } }
    }
    fn vortex_talk(&mut self, dead: bool) {
        let v = self.v(); if v.talk > 0 { v.talk -= 1; return; } if v.say == 0 { v.say = 1; return; } if v.say > 1 { return; }
        if dead { let n = if rand(2) != 0 { 0x74 } else { 0x6f }; self.lord_say(n); self.v().say += 1; } else if v.won { let n = if rand(2) != 0 { 0x6d } else { 0x42 }; self.lord_say(n); self.v().say += 1; }
        else { v.wait -= 1; if v.wait < 1 { v.wait = 120 + rand(240); let mut n = rand(4) as usize; if n == v.last { n = if n > 0 { n - 1 } else { 3 }; } v.last = n; self.lord_say([0x41, 0x6c, 0x40, 0x6e][n]); } }
    }
    fn lord_say(&mut self, id: i32) { if self.v().talk > 0 { return; } let Ok(u) = self.ar.sound(id + 1000) else { return }; self.speech = id + 1000; self.v().talk = (u.pcm.len() as f64 / u.rate as f64 / 0.033).ceil() as i32 + if id > 0x6b { 13 } else { 0 }; } // one speech at a time, 00401dd0; audio holds as long
    fn vortex_zoom(&mut self) { // the camera steps back while Hades is outside the picture (10044240, 10026730, 1002fb70)
        let l = self.v().lord; let (hx, hy, cx, cy) = (self.p.px(), self.p.py(), self.cam.x - 96.0, self.cam.y - 60.0); let (dx, dy) = (self.o[l].x.floor() - hx, self.o[l].y.floor() - hy);
        let room = (cx - hx + 320.0).min(hx - cx).min(hy - cy).min(cy - hy + 240.0); let need = [[-22.0, -80.0], [22.0, -80.0], [22.0, 0.0], [-22.0, 0.0]].iter().map(|[a, b]| (i(far((dx + a) * F, (dy + b) * F)) >> 16) as f64).fold(f64::NEG_INFINITY, f64::max);
        let mut z = if room < need { ((room - need) * 2.0).max(-256.0) } else { 0.0 }; if cx + z < 64.0 { z = 64.0 - cx; } if cx - z > 1024.0 { z = cx - 1024.0; }
        let v = self.v(); let d = v.zoom_to - z; let n = i(d); if d.abs() > 16.0 { v.zoom_to -= (n >> 3) as f64; } else if d > 0.0 { v.zoom_to -= ((n >> 1) + (n & 1)) as f64; } else if d < 0.0 { v.zoom_to += ((n & 1) - (n >> 1)) as f64; }
    }
    /// Step in depth of 1002fb70, called by follow
    pub fn deepen(&mut self) -> f64 { let Some(v) = &mut self.vt else { return 0.0 }; let g = (v.zoom_to - v.zoom) * 2.0; let mut n = 0; while n < 20 && (self.t.u16(0x1005e0a8 + n * 2) as f64) < g.abs() { n += 1; } let n = n as f64; v.zoom += if g < 1.0 { -n } else { n }; n }

    // ---- Hades: 100447c0 ----
    fn lord_act(&mut self, e: Id, a: [u32; 2], next: f64) { let e = &mut self.o[e]; e.at = a[e.dir as usize] as f64; e.next = next; e.st = 1.0; e.left = 0.0; }
    fn lord(&mut self, e: Id, dead: bool) {
        let t = self.t.clone(); let (dx, dy) = ((self.o[e].x - self.p.x / F).floor(), (self.o[e].y - self.p.y / F).floor()); let side = dx >= 0.0; let mut bright = false; let glow = self.v().glow;
        for _ in 0..200 {
            let q = &mut self.o[e]; if q.st == 2.0 { q.st = 0.0; q.dir = !q.dir; }
            else if q.st == 0.0 {
                if q.dir != side { self.lord_act(e, TURN, 2.0); }
                else if dx * dx + dy * dy < 147457.0 && !self.v().won { let cast = rand(2) != 0 && !self.v().ball; self.lord_act(e, if cast { CAST } else { IDLE }, 0.0); if cast { self.v().hold = -1; } }
                else { let a = if rand(2) != 0 { LAUGH } else { IDLE }; self.lord_act(e, a, 0.0); }
            } else {
                q.left -= 1.0; if q.left > 0.0 { break; } let a = q.at as u32; let (c, v) = (t.s32(a), t.s32(a.wrapping_add(4))); q.at += 4.0;
                match c { 0 => q.st = q.next, -1 => { q.at += 4.0; self.sfx(v, e); } -2 => { q.at += 4.0; bright = true; self.o[glow].frame = v; }
                    -3 => { self.cast(e); self.v().hold = 1; } -4 => q.at += 4.0, // -4 changes the PlayStation palette; DrawOTag of the PC version takes nothing but the fog level from it (0040d420)
                    _ => { q.frame = c; q.left = v as f64; q.at += 4.0; q.lit = bright as i32 as f64; break; } }
            }
        }
        if self.v().hold >= 0 { let at = loop { if let Some(at) = self.v().path.along() { break at; } let path = self.route(PATH); let v = self.v(); v.path = path; v.gone = v.won; }; let v = self.v(); if !v.gone { let won = v.won; let [x, y, z] = at.map(f64::floor); let q = &mut self.o[e]; q.y = y; q.x = edge(x, y); if won { q.z = z; } } }
        let (x, y, z) = self.at(e); let dim = !self.o[e].lit.t(); let g = &mut self.o[glow]; g.x = x; g.y = y; g.z = z; if dim { g.frame = 0; }
        let (px, pz) = (self.p.px(), self.p.z); let v = self.v(); v.rain -= 1; if v.rain < 1 { v.rain = 15 + rand(90); self.rain_drop(); self.v().rain_x = px; }
        let v = self.v(); v.gift -= 1; if v.gift < 1 { v.gift = 240 + rand(240); let left = rand(2) == 0; let n = 11 + rand(4); self.item(if left { 1190.0 } else { 86.0 }, 96.0, pz, (n | if left { 0x40 } else { 0x20 }) as u32); }
        let q = &mut self.o[e]; if q.guard.t() { q.guard -= 1.0; } let open = !q.guard.t(); if open && !dead && !self.v().won { self.lord_hit(e); }
        if self.v().won { let (x, y, z) = self.at(e); let sx = x + r(64) - 32.0; let sy = y + r(64) - 32.0; self.flash(Ai::Spark1, sx, sy, z, lit(0x2ad)); if self.v().clock & 7 == 0 { self.flash(Ai::Aura, x, y, z, Ent { rise: true, ..lit(0x9c) }); } }
    }
    fn lord_hit(&mut self, e: Id) {
        let q = self.box0(e); let shot = self.power_hit(q, false); if !shot && !overlap(self.body(1), q) { return; } let n = if shot { 2 } else { self.blow(q, false) }; if !shot && n == 0 { let s = self.p.spent; self.blow_sound(s, 0x10); } // 10019b40, 1001ab50. A blow counts once, but goes on throwing him back
        if n != 0 { let q = &mut self.o[e]; q.hp -= n as f64; let hp = q.hp; let d = 256 / (200 / n); if let Some(b) = &mut self.boss { b.health = if hp < 1.0 { 0.0 } else { (b.health - d as f64).max(1.0) }; } }
        self.lord_act(e, HURT, 0.0); self.v().hold = 0; self.o[e].guard = 8.0; let item = self.next_drop(); if item != 0 { let (x, y, _) = self.at(e); let z = self.p.z; self.item(x, y, z, (item | 0x200 | if x > 640.0 { 0x40 } else { 0x20 }) as u32); }
        if self.o[e].hp < 1.0 { self.o[e].hp = 1.0; let path = self.spiral(e); self.saved = true; let v = self.v(); v.clock = 300; v.won = true; v.path = path; }
    }
    // ---- his path ----
    fn route(&self, a: u32) -> Path { let mut p = [[0.0; 4]; 23]; for n in 2..22 { p[n] = std::array::from_fn(|k| self.t.s32(a + n as u32 * 16 + k as u32 * 4) as f64 / if k < 3 { F } else { 1.0 }); } p[1] = p[2]; p[22] = p[21]; Path { p, i: 2, left: 0, v: [[0.0; 4]; 3] } }
    fn spiral(&self, e: Id) -> Path { // 10045780: beaten, he is whirled round Hercules and upwards
        let (x0, y0, z) = (self.p.px(), self.p.py(), self.p.z); let q = &self.o[e]; let (dx, dy) = (q.x.floor(), q.y.floor()); let mut p = [[0.0; 4]; 23]; p[2] = [dx, dy, q.z, ((i(far(dx - x0, dy - y0)) >> 4) as f64).max(2.0)]; p[3] = [x0, y0, z, 16.0]; let (mut x, mut y, mut w, mut s, mut up) = (x0, y0, 128.0, 1.0, -16.0);
        for n in 4..21 { p[n] = [edge(x, y), y, z, 16.0]; x = s * w + x0; y += up; w += 32.0; s = -s; up -= 8.0; } p[21] = [512.0, 128.0, 0.0, 16.0]; p[1] = p[2]; p[22] = p[21]; Path { p, i: 2, left: 0, v: [[0.0; 4]; 3] } // the last y is a depth in the original too
    }
    // ---- fires ----
    fn singe(&mut self, e: Id, cls: i32) -> bool { // 10045bf0: one touch in eight hurts, and then Hades mocks
        if !overlap(self.body(0), self.box0(e)) || rand(8) != 0 { return false; } let x = self.o[e].x; if !self.hurt(cls, x, 0) { return false; }
        let v = self.v(); let mut n = rand(5); if n == v.taunt { n -= 1; if n < 0 { n = 4; } } v.taunt = n; let lord = v.lord; if n < 4 { self.lord_say([0x70, 0x71, 0x73, 0x75][n as usize]); } else { self.sfx(0x4acb, lord); } true
    }
    fn rain_drop(&mut self) { // falls where Hercules stood at the drop before, but always on solid ground
        let x = self.v().rain_x; let l: [[f64; 2]; 6] = std::array::from_fn(|k| [self.t.s32(0x10069358 + k as u32 * 4) as f64, self.t.s32(0x10069370 + k as u32 * 4) as f64]); let (mut best, mut d) = (l[0], 1e9);
        for q in l { let m = (x - q[0]).abs().min((x - q[1]).abs()); if m < d { d = m; best = q; } } let z = self.p.z; self.fire(Ai::Ember, clamp(x, best[0], best[1]), 64.0, z, Ent { ty: 0, vy: 0.0, ..lit(0x188) });
    }
    fn ember(&mut self, e: Id) { // actor 41
        let v = self.v(); let (mut end, lord) = (v.won, v.lord); if !self.o[e].heard && self.o[e].left.t() && self.in_picture(e) { self.o[e].heard = true; self.sounds.push(Sfx { id: 0xcac1, at: e.into(), from: lord.into() }); } // heard once its picture is on the screen
        reel(&mut self.o[e], 1.0, 0x18f, 0x188);
        if !self.o[e].landed { let (x, y, z) = self.at(e); let f = self.floor(x, y, z).down; let q = &mut self.o[e]; match f { Some(f) if !(q.vy < f) => { q.y += f; q.landed = true; let y = q.y; let q = self.flash(Ai::Flame, x, y, z, Ent { loops: 3.0, ..lit(0x183) }); let n = rand(4); if n < 3 { self.sounds.push(Sfx { id: 0x4ac2 + n, at: q.into(), from: lord.into() }); } } _ => { q.y += q.vy; q.vy = (q.vy + 1.0).min(8.0); } } }
        else { let q = &mut self.o[e]; q.size -= 24.0 / 256.0; if q.size < 25.0 / 256.0 { end = true; } }
        self.singe(e, 0x12); if end { self.o[e].gone = true; }
    }
    fn flame(&mut self, e: Id) { // effect 42: flares up, burns three rounds, dies down
        let mut end = self.v().won; let q = &mut self.o[e]; q.left -= 1.0; if q.left < 1.0 { q.left = 3.0; q.frame += 1; let f = q.frame; if !q.st.t() { if f > 0x187 { q.frame = 0x174; q.st = 1.0; } } else if q.st == 1.0 { if f > 0x17d { q.loops -= 1.0; if q.loops != 0.0 { q.frame = 0x174; } else { q.st = 2.0; } } } else if f > 0x182 { end = true; } }
        self.singe(e, 0x11); if end { self.o[e].gone = true; }
    }
    fn cast(&mut self, e: Id) { self.v().ball = true; let (x, y, z) = self.at(e); let d = self.o[e].dir; let q = self.fire(Ai::Ball, x + if d { -120.0 } else { 120.0 }, y - 16.0, z, Ent { ty: 0, way: if d { 512.0 } else { 0.0 }, turn1: 1.0, speed: 16.0, life: 240.0, back: d as i32 as f64, ang: 0.0, ..lit(0x1d0) }); self.sounds.push(Sfx { id: 0x4ac9, at: q.into(), from: e.into() }); } // 100075e3: the sound starts at Hades and moves over to the ball
    fn ball(&mut self, e: Id) { // actor 42: steers towards Hercules, a little sharper every tick
        let v = self.v(); let (mut end, odd) = (v.won, v.clock & 1 != 0); let (x, y, z) = self.at(e); if odd { self.flash(Ai::Trail, x, y, z, lit(0x1c8)); } reel(&mut self.o[e], 2.0, 0x1d3, 0x1d0);
        let away = self.aim((x - self.p.x / F).floor(), (y - self.p.y / F).floor()); let q = &mut self.o[e]; let d = ((i(q.way - away + 512.0) & 1023) - 512) as f64; q.way += clamp(d, -q.turn1, q.turn1); if q.turn1 < 32.0 { q.turn1 += 1.0; } let way = i(q.way); let (c, s) = (self.sin(way + 256), self.sin(way));
        let q = &mut self.o[e]; q.x += c * q.speed; q.y += s * q.speed; if !odd && q.speed > 10.0 { q.speed -= 1.0; } q.ang += if q.back.t() { -128.0 } else { 128.0 }; let (x, y, z) = (q.x, q.y, q.z);
        if self.floor(i(x) as f64, (i(y) - 40) as f64, z).down.is_none() || self.flags_at(x, y, z) & 1 != 0 { end = true; } let q = &mut self.o[e]; q.life -= 1.0; if q.life == 0.0 { end = true; } if self.singe(e, 3) { end = true; }
        if end { if self.o[e].life.t() { self.sfx(0xc2ca, e); } self.o[e].gone = true; self.v().ball = false; }
    }
    fn aim(&self, x: f64, y: f64) -> f64 { let (a, b) = (x.abs(), y.abs()); let t = |m: f64, n: f64| self.t.s16(0x10068d78 + (i(m * 512.0 / n) * 2) as u32) as f64; let mut v = if a == b { if a != 0.0 { 128.0 } else { 0.0 } } else if b < a { t(b, a) } else { 256.0 - t(a, b) }; if x < 0.0 { v = 512.0 - v; } if y < 0.0 { 1024.0 - v } else { v } } // 10046110
    fn trail(&mut self, e: Id) { let won = self.v().won; let q = &mut self.o[e]; if reel(q, 2.0, 0x1cf, 0x1cf) || won { q.gone = true; } } // effect 44
    fn aura(&mut self, e: Id) { let l = self.v().lord; let (x, y, z) = self.at(l); let q = &mut self.o[e]; reel(q, 3.0, 0xb1, 0x9c); if !q.rise { q.x = x; q.y = y; q.z = z; } else { q.y -= 1.0; q.size -= 6.0 / 256.0; if q.size < 9.0 / 256.0 { q.gone = true; } } } // effect 41
    fn spark1(&mut self, e: Id) { let q = &mut self.o[e]; reel(q, 3.0, 0x2b9, 0x2ad); q.y += 2.0; q.size -= 6.0 / 256.0; if q.size < 9.0 / 256.0 { q.gone = true; } } // effect 45
    // ---- souls: effect 43. Six moves from 10069388: first frame, end, rounds, moves that may follow ----
    fn soul(&mut self, e: Id, first: bool) { let pz = self.p.z; let q = &mut self.o[e]; q.frame = 0x1c7; q.left = 0.0; q.moves = 0; q.rounds = 1.0; q.x = 64.0 + r(0x4c0); q.y = 208.0 + r(0x2b0); q.z = pz + if rand(2) != 0 { -24.0 - r(128) } else { 24.0 + r(256) }; q.flip = rand(2) != 0; q.pace = 2.0 + r(8); q.down = false; q.glow = if first { (rand(0x60) & 0xfe) as f64 } else { 0.0 }; }
    fn ghost(&mut self, e: Id) {
        let q = &mut self.o[e]; if !q.down { q.glow += 1.0; if q.glow == 96.0 { q.down = true; } } else { q.glow -= 1.0; if q.glow == 0.0 { if self.v().won { self.o[e].gone = true; return; } self.soul(e, false); } }
        let t = self.t.clone(); let g = |m: i32, k: u32| t.s32(0x10069388 + m as u32 * 16 + k * 4);
        let q = &mut self.o[e]; q.left -= 1.0; if q.left < 1.0 { q.left = 3.0; q.frame += 1; if q.frame >= g(q.moves, 1) { let old = q.moves; q.rounds -= 1.0; if q.rounds == 0.0 { let mut n = rand(6); while g(old, 3) >> n & 1 == 0 { n = (n + 5) % 6; } q.moves = n; let k = g(n, 2); q.rounds = if k != 0 { k as f64 } else { 2.0 + r(16) }; if old == 0 { q.flip = !q.flip; } if old == 5 { self.soul(e, false); } } let q = &mut self.o[e]; q.frame = g(q.moves, 0); } }
        let q = &mut self.o[e]; if q.moves == 1 { q.x += if q.flip { -q.pace } else { q.pace }; } else if q.moves > 3 { q.y -= q.pace; }
    }
}
impl Path {
    /// None at the end
    fn along(&mut self) -> Option<P3> {
        if self.left != 0 { self.left -= 1; for v in &mut self.v { for n in 0..3 { v[n] += v[n + 1]; } } } // steps of differences, whose lost bits add up as in the original
        else {
            if self.i > 20 { return None; } let k = self.i; self.i += 1; self.left = self.p[k][3] as i32; let h = (1073741824.0 / (self.left + 1) as f64).floor(); let h2 = mul(h, h, 30); let h3 = mul(h2, h, 30); let p = &self.p;
            self.v = std::array::from_fn(|j| { let [a, b, c, d] = [k - 1, k, k + 1, k + 2].map(|n| p[n][j] * F); let m = |v: f64, k: f64| mul(v, k * F, 16); let aa = m(b, 1.5) + m(d, 0.5) + m(c, -1.5) + m(a, -0.5); let bb = m(d, -0.5) + m(b, -2.5) + m(c, 2.0) + a; let d3 = mul(m(aa, 6.0), h3, 30); [b, mul(m(c, 0.5) + m(a, -0.5), h, 30) + mul(bb, h2, 30) + mul(aa, h3, 30), mul(m(bb, 2.0), h2, 30) + d3, d3] });
        }
        Some(std::array::from_fn(|j| self.v[j][0] / F))
    }
}
