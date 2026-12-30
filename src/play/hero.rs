//! Hercules' states, one method per handler of ENG1.DLL's table at 0x10072040 (filled by Player_InitStates 10015090). Addresses are ENG1.DLL's.
use super::*;

/// Scripts of (picture, ticks) pairs; negative pictures are commands
pub const HERO_SCRIPTS: &[(&str, u32)] = &[
    ("idle", 0x10053820), ("breathe", 0x10053830), ("look", 0x10053878), ("wave", 0x100538d0), ("flex", 0x10053930), ("run", 0x10053a20), ("laneIn", 0x10053a90), ("laneOut", 0x10053ac8), ("stop", 0x10053b90),
    ("laneInEnd", 0x10053bb0), ("laneOutEnd", 0x10053bc8), ("turn", 0x10053c00), ("runTurn", 0x10053c18), ("jump", 0x10053cc0), ("runJump", 0x10053d10), ("land", 0x10053da0), ("fall", 0x10053df8), ("grab", 0x10054680),
    ("climb", 0x100546b0), ("carryIdle", 0x10053a10), ("carryRun", 0x10053b00), ("carryStop", 0x10053bf0), ("carryTurnR", 0x10053c40), ("carryTurnL", 0x10053c80), ("lift", 0x100544c0), ("putDown", 0x10054558), ("throw", 0x100545e8),
    ("crouch", 0x100547e8), ("pound", 0x10053e28), ("poundLand", 0x10053e58), ("poundThrough", 0x10053e80), ("swing", 0x10054810), ("swingOn", 0x10054850), ("swingTurn", 0x10054890), ("launch", 0x100548e8), ("sword", 0x10054120),
    ("punch", 0x10053ea0), ("charge", 0x10053f80), ("release", 0x10054018), ("punchEnd", 0x10053f20), ("uppercut", 0x10054078), ("airSword", 0x100541f8), ("airPunch", 0x100540c0), ("sheathe", 0x100541b0), ("lightning", 0x10054260),
    ("shoot", 0x100542a0), ("shootBack", 0x100542c8), ("shootUp", 0x10054318), ("shootSide", 0x10054380), ("rings", 0x100543d0), ("ringsEnd", 0x10054470), ("sheathed", 0x100541d8), ("hurtFront", 0x100546d8), ("hurtPush", 0x10054718),
    ("hurtBack", 0x10054750), ("hurtAir", 0x10054798), ("die", 0x10054930), ("dieStill", 0x100549f0), ("dieOver", 0x10054aa0), ("wait", 0x10054c30), ("win", 0x10054b50),
];
fn script_of(name: &str) -> u32 { HERO_SCRIPTS.iter().find(|s| s.0 == name).map_or(0, |s| s.1) }
/// Number of the state in the original -> name used in this program
fn name_of(n: i32) -> &'static str { match n { 0 => "idle", 1 => "run", 2 | 4 | 5 | 0x13 | 0x17 => "jump", 3 => "stop", 6 => "turn", 7 => "fall", 8 => "land", 9 => "swing", 10 => "enter", 0xb => "crouch", 0xc | 0xe | 0x12 | 0x29 | 0x2a | 0x2e => "attack", 0xd => "ride", 0x10 => "grab", 0x11 => "hurt", 0x14 | 0x2f => "haul", 0x16 => "dead", 0x18 => "pound", 0x19 => "won", 0x1c => "lane", 0x2b..=0x2d => "power", _ => "" } }
fn number_of(s: &str) -> i32 { match s { "idle" => 0, "run" => 1, "stop" => 3, "jump" => 4, "turn" => 6, "fall" => 7, "land" => 8, "swing" => 9, "crouch" => 0xb, "ride" => 0xd, "grab" => 0x10, "hurt" => 0x11, "attack" => 0x2e, "dead" => 0x16, "pound" => 0x18, "won" => 0x19, "lane" => 0x1c, "haul" => 0x14, "power" => 0x2b, "enter" => 10, _ => -1 } }
const HURTS: [i32; 10] = [0, 1, 3, 6, 8, 0xb, 0xc, 0xe, 0x29, 0x2a];
const AIR: [i32; 5] = [2, 4, 5, 7, 0x13];
const SAFE: [i32; 4] = [0x11, 0x16, 0x19, 0x1b];
const A: f64 = std::f64::consts::PI / 512.0;

impl Play {
    pub fn go(&mut self, n: i32, script: &'static str) { self.p.n = n; self.p.state = name_of(n); self.play(script); }
    pub fn play(&mut self, name: &'static str) { let p = &mut self.p; p.anim = name; p.a = script_of(name); p.i = -1; p.wait_ = 0; p.done = false; self.animate(); }
    pub fn script(&mut self, name: &'static str) { let p = &mut self.p; p.anim = name; p.a = script_of(name); p.i = -1; p.wait_ = 0; }
    /// The rest of 10015090: Hercules stands beside the start or the checkpoint and is on the ground within two ticks; the camera begins above him
    pub fn begin(&mut self) {
        let t = self.t.clone(); let a = t.u32(0x1005a690 + self.level as u32 * 0x18 + 12) + self.checkpoint as u32 * 24; let (x, y) = (t.u16(a) as f64, t.u16(a + 2) as f64); let ring = self.r.ring; let full = self.stat.full; let ammo = |n: usize| if full.is_some_and(|f| f[n]) && !(ring && n < 4) { 255 } else { 0 }; // the arenas have no powers, not even by the cheat
        self.tick = -1; /* 0 in the first picture of every life */ self.push5 = 0.0; self.jolts.clear(); self.word = None; self.boss = None; if self.flock == "on" { self.flock = ""; } /* 10011fc0: a fight that was not won starts again */ self.lift = if self.level == 1 { 62.0 } else { 0.0 }; self.fresh = true; self.life_start = 5; self.reset_places();
        if !ring { for e in &self.ents { let e = &mut self.o[*e]; if e.hx.is_nan() { continue; } if e.ball.is_none() { e.awake = Some(false); } else if e.looks != 0 { e.gone = true; e.maker = false; } } }
        let s = &mut self.stat; s.shown = 0; s.icon_lives = None; s.gained = 0; s.roll = 0; s.chime = 0; s.charge = 0; s.health = 128; s.ammo = [0, ammo(1), ammo(2), ammo(3), ammo(4)]; s.reload = [0; 5];
        let p = &mut self.p; p.on = None; p.swoosh_left = false; p.full = false; p.x = (x - 32.0) * F; p.y = (y + 64.0) * F; p.z = t.byte(a + 4) as f64 * 128.0; p.vx = 0.0; p.vy = 0.0; p.max = 0.0; p.acc = 0.0; p.dec = 0.0; p.vmax = 0.0; p.pull = 0.0; p.brake = 0.0; p.up = false; p.air = 2.0; p.leap = 0; p.left = false; p.atk = 0; p.spent = 0; p.swoosh = 0; p.swoosh_for = 0; p.rest = 0; p.power = 0; p.weapon = 0; p.pose = 0; p.roll = 0; p.sheath = 0; p.ready = false; p.free = true; p.no_crouch = 0; p.steps = 0; p.launched = false;
        self.invuln = 0; self.hit = Hit::default(); self.carry = None; self.bolt = None; self.rings = None; self.trails.clear(); self.reached = ""; self.dying = false; self.shock = 0; self.home = [self.p.x, self.p.y, self.p.z];
        self.cam = Cam { x: if ring { x } else { x.max(160.0) }, y, z: f64::NAN }; self.cam_at = [x, y]; self.play("idle"); self.p.rest = 2; self.p.n = 10; self.p.state = "enter"; self.home = [self.p.x, self.p.y, self.p.z]; self.tick10(); // 10015090 runs the state once itself
        self.stiff = false; self.follow(); // Level_Reset 1001f320
    }
    // ---- walls, ground ----
    pub fn solid7(&mut self, dx: f64, dy: f64) -> bool { let (x, y) = ((i(self.p.x + dx * F) >> 16) as f64, self.p.py() + dy); self.met = self.ball_at(x, y); self.flags(x, y) & 1 != 0 }
    /// 10019820 and 10019900 from a stand (36 dots), 100197b0 and 10019890 in a run (28 dots); 28 more with a load
    fn clear(&mut self, left: bool, far: f64) -> bool { let d = if self.carry.is_some() { 28.0 } else { 0.0 } + far; let wall = self.solid7(if left { -d } else { d }, if left { -1.0 } else { -8.0 }); if wall && self.met.is_some() && self.carry.is_none() { self.push = self.met; } !wall }
    pub fn walk_on(&mut self) -> bool { // Entity_FollowGround 10029c20
        let h = self.home; let d = (i(self.p.x - h[0]) >> 16).abs(); let reach = (if d < 4 { d + 4 } else { d + 2 }) as f64 + (self.p.z - h[2]).abs(); let x = self.p.x / F; let mut y = self.p.py();
        if let Some(on) = self.p.on { let top = if self.o[on].gone { None } else { self.top_of(on, x) }; if let Some(t) = top { self.p.y = (t * F).floor(); return true; } self.p.on = None; } // what he stands on takes him along, up and down
        let o = self.deck_at(x, self.p.y / F, self.p.z); match (o.up, o.down) { (Some(u), _) if u <= reach => y -= u, (_, Some(d)) if d <= reach => { self.p.y = (y + d) * F; self.p.on = o.on; return true; } _ => {} }
        let f = self.map_floor(self.p.px(), y, self.p.z); if let Some(u) = f.up { if u <= reach { self.p.y = (y - u) * F; return true; } } self.p.y += (y - self.p.py()) * F; if let Some(d) = f.down { if d <= reach { self.p.y += d * F; return true; } } false
    }
    fn step_up(&mut self) { let f = self.map_floor(self.p.px(), self.p.py(), self.p.z); if let Some(u) = f.up { if u <= ((i(self.p.x - self.home[0]) >> 16).abs().max(4) + 8) as f64 { self.p.y = (self.p.py() - u) * F; } } } // 10029da0
    pub fn lands(&mut self) -> bool { // Entity_TryLand 10029e20
        let h = self.home; let o = self.deck_at(self.p.x / F, self.p.y / F, self.p.z); let f = self.map_floor(self.p.px(), self.p.py(), self.p.z); let near = ((i(self.p.x - h[0]) >> 16).abs() + (i(self.p.y - h[1]) >> 16).abs()) as f64; let moved = near + (self.p.z - h[2]).abs(); let p = &mut self.p; p.on = None;
        if let Some(l) = o.land { if l <= near + 2.0 { p.y -= l * F; p.on = o.over; return true; } } if f.down == Some(0.0) { return true; } if let Some(u) = f.up { if u <= moved * 2.0 + 16.0 { p.y -= u * F; return true; } } false
    }
    fn drive(&mut self) { // Player_ApplyRunSpeed 10019a10, limits 10019c30
        let p = &mut self.p; if p.vx != p.max { if p.max < p.vx { p.vx = p.max.max(p.vx - p.dec); } else { p.vx = p.max.min(p.vx + p.acc); } } p.x += if p.left { -p.vx } else { p.vx }; if self.r.ring { return; } let w = self.map.areas[0].w as f64 * 64.0 * F; p.x = p.x.max(64.0 * F); if p.x > w - 64.0 * F { p.x = w - 64.0; } // the last column's far edge, as in the original
    }
    fn bar(&self, dy: f64) -> Option<Id> { if !matches!(self.level, 1 | 3 | 5) { return None; } let px = self.p.px(); let me = self.body(0); self.ents.iter().copied().find(|e| { let e = &self.o[*e]; e.grip && (e.x - px).abs() < 200.0 && within(me, e.x, e.y + dy, e.z) }) } // Player_BarTouch 10019970
    pub fn vertical(&mut self) { // Player_ApplyVertical 10019d70
        let h = self.map.areas[0].h as f64 * 64.0 * F;
        if self.p.up { self.step_up(); self.p.vy -= self.p.brake; if self.p.vy < 0.0 { let p = &mut self.p; p.vy = 0.0; p.up = false; p.vmax = 851968.0; p.pull = 24576.0; if p.n != 0x16 { if p.n != 4 || !self.keys.down { p.n = 7; p.state = "fall"; return; } self.go(0x18, "pound"); let p = &mut self.p; p.pull = 65536.0; p.vmax = 2097152.0; p.swoosh = 0; } } else if self.bar(16.0).is_none() { self.p.y = (self.p.y - self.p.vy).max(64.0 * F); } return; }
        let p = &mut self.p; p.vy = p.vmax.min(p.vy + p.pull); p.y += p.vy; if p.y <= h { p.y = p.y.max(64.0 * F); return; } if p.n != 0x16 { self.spring(0x17, "jump"); self.p.air = 262144.0; self.p.acc = 32768.0; } self.p.y = h; self.p.vy = 524288.0; // below the map he springs up again, 100170c0
    }
    // ---- entering a state ----
    fn to_idle(&mut self) { if !self.reached.is_empty() { return self.to_win(); } if !self.dying { self.go(0, "idle"); self.p.rest = 2; return; } if self.carry.is_some() { self.go(0x2f, "putDown"); } else { self.to_death(); } } // 10016790
    fn to_run(&mut self) { let c = self.carry.is_some(); self.go(1, if c { "carryRun" } else { "run" }); let p = &mut self.p; p.max = if c { 262144.0 } else { 524288.0 }; p.acc = if c { 8192.0 } else { 32768.0 }; p.vx = if c { 131072.0 } else { 262144.0 }; p.vy = 0.0; p.vmax = 0.0; } // 10016a60
    fn to_stop(&mut self) { if self.carry.is_some() { self.go(3, "carryStop"); } else if self.p.vx < 262144.0 { self.to_idle(); } else { self.go(3, "stop"); } let p = &mut self.p; p.steps = 0; p.max = 0.0; p.vx = 0.0; p.acc = 0.0; p.vy = 0.0; p.vmax = 0.0; } // 10016c40
    fn to_turn(&mut self) { self.go(6, if self.carry.is_some() { if self.p.left { "carryTurnL" } else { "carryTurnR" } } else if self.p.n == 1 { "runTurn" } else { "turn" }); } // 10016e70
    pub fn to_fall(&mut self) { self.go(7, "fall"); let p = &mut self.p; p.air = p.max; p.max = 262144.0; p.dec = 32768.0; p.acc = 8192.0; p.vy = 262144.0; p.vmax = 851968.0; p.pull = 32768.0; p.up = false; p.leap = 7; } // 10017340
    pub fn spring(&mut self, n: i32, script: &'static str) { self.go(n, script); let p = &mut self.p; if n != 0x17 { p.leap = n; } if n != 4 { p.on = None; } p.up = true; p.vy = 917504.0; p.pull = 28672.0; p.brake = 57344.0; p.vmax = 851968.0; p.max = 0.0; p.ready = false; p.swoosh = 0; p.atk = 0; p.spent = 0; } // 10017130
    fn try_jump(&mut self) -> bool { if !self.keys.jump_pressed || self.carry.is_some() { return false; } if self.p.n == 1 { self.spring(2, "runJump"); self.p.air = self.p.vx; } else { self.spring(4, "jump"); self.p.air = 262144.0; self.p.acc = 32768.0; } true } // 10016fa0, 10016fd0
    fn to_land(&mut self) { self.go(8, "land"); let p = &mut self.p; p.leap = 0; p.vx = 0.0; p.air = 0.0; p.acc = 0.0; p.y = p.py() * F; let w = self.water(); if w != 0.0 && self.p.py() > w { self.sfx(0x4276, HERO); } self.p.swoosh = 0; } // 100176e0
    fn to_win(&mut self) { if self.reached == "exit" { self.go(0x19, "win"); /* the pictures came with the exit, both are in bank 5 */ } else { self.go(0x19, "wait"); self.p.load = 7; } /* bank 5 is 35 sectors and 00403f00 reads five a tick */ self.carry = None; } // 10019160
    fn to_death(&mut self) { // 10018f60: he falls to the side that has room
        if !self.stat.endless { self.stat.lives = (self.stat.lives - 1).max(0); } self.speech = -1; self.walk_on(); let (x, y, z) = (self.p.px(), self.p.py(), self.p.z); let shut = |d: f64| { let mut n = 0; for k in [16.0, 32.0, 48.0, 64.0] { if self.flags(x + d * k, y - 2.0) & 1 != 0 { n += 1; } if self.floor(x + d * k, y, z).down != Some(0.0) { n += 1; } } n }; let right = shut(1.0); let mut left = shut(-1.0);
        if left != 0 && right != 0 { self.go(0x16, "dieStill"); return; } if left == 0 && right == 0 && rand(100) < 50 { left = 1; } let l = self.p.left; self.go(0x16, if if left != 0 { !l } else { l } { "dieOver" } else { "die" });
    }
    fn try_run(&mut self) -> bool { // 10016990
        let k = self.keys; if k.left { if !self.p.left { self.to_turn(); return true; } if !self.clear(true, 36.0) { return false; } self.to_run(); return true; } if !k.right { return false; } if self.p.left { self.to_turn(); return true; } if !self.clear(false, 36.0) { return false; } self.to_run(); true
    }
    fn try_turn(&mut self) -> bool { if !if self.p.left { self.keys.right } else { self.keys.left } { return false; } self.to_turn(); true } // 10016e30
    fn try_lane(&mut self) -> bool { let k = self.keys; let Some(d) = self.depth else { return false }; if !(k.up && self.p.z < d[1]) && !(k.down && d[0] < self.p.z) { return false; } let p = &mut self.p; p.vx = 0.0; p.max = 0.0; p.vy = 0.0; p.vmax = 0.0; p.deep = k.up; self.go(0x1c, if k.up { "laneIn" } else { "laneOut" }); self.p.pace = self.t.s16(0x10055240 + self.level as u32 * 4 + if self.p.deep { 0 } else { 2 }) as f64; true } // 10017d00, 10017d60
    fn try_crouch(&mut self) -> bool { if !self.keys.down || self.p.no_crouch != 0 { return false; } self.go(0xb, "crouch"); true }
    fn try_punch(&mut self) -> bool { if self.keys.punch { self.go(0x29, "punch"); } else if self.keys.charge { self.go(0x2a, "charge"); } else { return false; } self.p.vx = 0.0; true } // 10017ba0
    fn try_sword(&mut self) -> bool { if !self.keys.sword { return false; } if self.p.weapon > 0 && self.p.weapon < 4 { self.start_power(); return true; } if self.p.sheath != 0 { return false; } self.go(0xc, "sword"); self.p.sheath = 1; self.p.vx = 0.0; true } // 10017ff0
    fn start_power(&mut self) { let p = &mut self.p; let n = p.weapon; p.vx = 0.0; p.aim = 0; p.blink_wait = 0; p.wobble = 0; p.slot = 0xd9; self.go(0x2a + n, ["", "lightning", "shoot", "rings"][n as usize]); if self.p.left { self.p.aim = if n == 1 { 19 } else { 5 }; } }
    fn try_lift(&mut self) -> bool { let Some(b) = self.push else { return false }; if self.carry.is_some() { return false; } self.o[b].ball = Some(Ball::Held); self.carry = Some(b); self.p.pose = 0; self.p.roll = 0; self.go(0x14, "lift"); true } // 10018b10
    fn try_put(&mut self) -> bool { let k = self.keys; if !k.sword || k.up && self.o[self.carry.unwrap()].tall.t() { return false; } self.go(0x2f, if k.up { "throw" } else { "putDown" }); true } // 10018bb0: the tall stone cannot be thrown
    fn try_ledge(&mut self) -> bool { // 100188a0, 10018900
        let (x, y, l) = (self.p.px(), self.p.py(), self.p.left); if self.p.n == 0x13 || self.flags(x + if l { -36.0 } else { 36.0 }, y - 48.0) & 0x3000 == 0 { return false; } let p = &mut self.p; p.x = ((x as i32 & !63) + if l { 24 } else { 40 }) as f64 * F; p.y = (((y as i32 - 8) & !63) + 24) as f64 * F; p.swoosh = 0; p.vx = 0.0; p.vy = 0.0; p.max = 0.0; p.vmax = 0.0; p.pull = 0.0; p.brake = 0.0; p.ready = false; p.sheath = 0; self.go(0x10, "grab"); true
    }
    fn try_bar(&mut self) -> bool { // 10017810: the third box, his hands, touches a point to swing from
        let Some(h) = self.body(2) else { return false }; let Some(g) = self.ents.iter().copied().find(|e| { let e = &self.o[*e]; e.grip && within(Some(h), e.x, e.y, e.z) }) else { return false }; let (x, y, _) = self.at(g); self.p.x = x * F; self.p.y = (y + 48.0) * F; self.p.n = 9; self.p.state = "swing"; self.script("swing"); self.p.frame = 0x126; self.p.wait_ = 1; true
    }
    fn try_air(&mut self) { if !self.p.ready { return; } if self.keys.sword && self.p.sheath == 0 { self.script("airSword"); self.p.sheath = 1; self.p.ready = false; } else if self.keys.punch { self.script("airPunch"); self.p.ready = false; } } // 10017290
    fn air_control(&mut self) { // 100174e0
        let k = self.keys; let p = &mut self.p; p.max = 0.0; if p.n == 0x13 { p.vx = 196608.0; p.max = 196608.0; } else if k.left || k.right { p.max = p.air; }
        if if p.left { k.right } else { k.left } { if p.leap != 5 { p.left = !p.left; } else if p.vx >= 49152.0 { p.max = 16384.0; p.dec = 20480.0; } else { p.acc = 24576.0; p.left = !p.left; } } self.drive(); if self.p.n == 0x13 { return; }
        let (x, y) = (self.p.px(), self.p.py()); let d = if self.p.left { -28.0 } else { 28.0 }; for h in [32.0, 16.0, 0.0] { if self.flags(x + d, y - h) & 1 != 0 { self.p.x = self.home[0]; break; } } if self.squeeze() { return; } if let Some(b) = self.bar(0.0) { let bx = self.o[b].x; self.p.x += if self.p.x < bx * F { -131072.0 } else { 131072.0 }; }
    }
    fn squeeze(&mut self) -> bool { let y = self.p.py() - 1.0; let at = |d: f64| (i(self.p.x + d * F) >> 16) as f64; let (l, r) = (self.flags(at(-28.0), y) & 1 != 0, self.flags(at(28.0), y) & 1 != 0); if l && r { return true; } if l { self.p.x += 131072.0; } if r { self.p.x -= 131072.0; } false }
    // ---- the states ----
    fn tick0(&mut self) { // 10016840
        if !self.reached.is_empty() { return self.to_win(); } if self.dying { return if self.carry.is_some() { self.go(0x2f, "putDown") } else { self.to_death() }; } if self.p.anim != "flex" { self.p.swoosh = 0; } self.push = None; self.p.atk = 0; self.p.spent = 0; if !self.walk_on() { return self.to_fall(); }
        if if self.carry.is_some() { self.try_put() } else { self.try_sword() || self.try_punch() || self.try_lane() || self.try_crouch() } { return; } if self.depth.is_some() && i(self.p.z) & 127 != 0 { self.animate(); return; } if self.try_jump() || self.try_run() || self.try_lift() { return; } self.animate();
    }
    fn tick1(&mut self) { // 10016b40
        let k = self.keys; if !self.reached.is_empty() || self.dying { return self.to_stop(); } if self.carry.is_none() && (self.try_sword() || self.try_punch() || self.try_jump()) { return; } self.animate(); let l = self.p.left;
        if !if l { k.left } else { k.right } { return if if l { k.right } else { k.left } { self.to_turn() } else { self.to_stop() }; } self.drive(); if !self.walk_on() { return self.to_fall(); } if !self.clear(self.p.left, 28.0) { self.p.x = self.home[0]; self.to_stop(); self.walk_on(); }
    }
    fn tick3(&mut self) { // 10016da0
        self.walk_on(); if self.carry.is_none() && self.reached.is_empty() && !self.dying { if self.try_sword() || self.try_punch() { return; } let [lo, hi] = self.depth.unwrap_or([self.p.z; 2]); if (self.p.z == lo || self.p.z == hi) && (self.try_jump() || self.try_run()) { return; } if self.try_lane() || self.try_crouch() { return; } } if self.animate() { self.to_idle(); }
    }
    fn tick6(&mut self) { if self.carry.is_none() && self.reached.is_empty() && !self.dying && (self.try_lane() || self.try_crouch() || self.try_jump()) { return; } self.walk_on(); if self.animate() { self.to_idle(); } } // 10016f40
    fn tick4(&mut self) { // 100171b0
        self.air_control(); if !self.dying { if self.try_bar() || self.try_ledge() { return; } self.try_air(); if (self.p.n == 4 || self.p.n == 2) && !self.keys.jump { self.p.vy = (self.p.vy - 49152.0).max(0.0); } } self.step_up(); if self.p.frame != 0x1c7 && self.p.frame != 0x1c8 { self.vertical(); } if self.p.frame == 0x1c9 { self.p.on = None; } self.animate();
    }
    fn tick7(&mut self) { // 10017400
        self.vertical(); if !self.dying { if self.p.leap != 0x12 && (self.try_ledge() || self.try_bar()) { return; } self.try_air(); if let Some(e) = self.ents.iter().copied().find(|e| self.o[*e].ride == 1.0) { let (x, y) = (self.p.px(), self.p.py()); if let Some(h) = self.boxn(e, 2) { if x >= h[0] && x <= h[3] && y >= h[1] && y <= h[4] { self.o[e].ride = 2.0; self.p.n = 0xd; self.p.state = "ride"; return; } } } /* onto Nessus' back */ } if self.lands() { return self.to_land(); } self.air_control(); self.animate();
    }
    fn tick8(&mut self) { if self.reached.is_empty() && !self.dying && (self.try_sword() || self.try_punch() || self.try_jump() || self.try_run() || self.try_lane() || self.try_crouch() || self.try_turn()) { return; } self.walk_on(); if self.animate() { self.to_idle(); } } // 100177a0
    fn tick9(&mut self) { if let Some(c) = &mut self.pr.coach { c.bored = 0.0; } if !self.animate() { return; } self.go(5, "launch"); let d = self.dying; let p = &mut self.p; p.leap = 5; p.up = true; p.vy = 983040.0; p.pull = 28672.0; p.brake = 57344.0; p.vmax = 851968.0; p.ready = false; if d { p.max = 32768.0; p.vx = 32768.0; p.acc = 4096.0; } else { p.max = 262144.0; p.vx = 262144.0; p.acc = 16384.0; } p.air = p.vx; } // 100178f0
    fn tick10(&mut self) { self.p.air -= 1.0; if !self.p.air.t() { self.to_idle(); } self.animate(); let f = self.map_floor(self.p.px(), self.p.py(), self.p.z); match (f.down, f.up) { (Some(d), _) if d < 320.0 => self.p.y += d * F, (_, Some(u)) if u < 256.0 => self.p.y -= u * F, _ => {} } } // 10019440, Entity_SnapToFloor 1002a290
    fn face(&mut self) { let p = &mut self.p; if if p.left { self.keys.right } else { self.keys.left } { p.left = !p.left; p.swoosh_left = p.left; } } // 10017ae0
    fn tick11(&mut self) { if !self.walk_on() { return self.to_fall(); } if self.try_jump() { return; } self.face(); if !self.keys.down && self.try_run() { return; } if self.animate() { self.to_idle(); } } // 10017a90
    fn tick12(&mut self) { if !self.walk_on() { return self.to_fall(); } if self.p.anim == "sheathe" && self.try_sword() || self.try_jump() { return; } self.face(); if self.animate() { self.to_idle(); self.p.sheath = 0; } } // 10018240
    fn tick13(&mut self) { self.p.frame = 0; if let Some(e) = self.ents.iter().copied().find(|e| self.o[*e].ai == Some(Ai::Nessus)) { let (x, y, _) = self.at(e); self.p.x = i(x * F) as f64; self.p.y = i(y * F) as f64; } } // 10019260: on Nessus' back, where that was in the tick before
    fn tick14(&mut self) { if !self.walk_on() { return self.to_fall(); } if !self.try_jump() && self.animate() { self.to_idle(); } } // 10017cd0
    fn tick16(&mut self) { if !self.animate() { return; } self.go(0x13, "climb"); let p = &mut self.p; p.leap = 0x13; p.up = true; p.vy = 786432.0; p.pull = 16384.0; p.brake = 65536.0; p.vmax = 983040.0; p.max = 262144.0; p.vx = 262144.0; p.air = 262144.0; p.acc = 32768.0; p.sheath = 0; p.on = None; } // 10018a10
    fn tick17(&mut self) { self.p.rest = 3; if !self.walk_on() { return self.to_fall(); } if self.p.free && (self.try_sword() || self.try_punch() || self.try_jump() || self.try_run() || self.try_lane() || self.try_crouch() || self.try_turn()) { return; } if self.animate() { self.to_idle(); } } // 10018ed0
    fn tick18(&mut self) { self.p.no_crouch = 50; self.walk_on(); if !self.animate() { return; } if self.p.anim != "poundThrough" { return self.to_idle(); } self.to_fall(); self.p.leap = 0x12; } // 100193f0
    fn tick24(&mut self) { // 10019290
        self.vertical(); if !self.lands() { self.animate(); self.squeeze(); return; } if self.dying { return self.to_land(); } let through = self.p.on.is_some_and(|e| self.o[e].slab == 2.0); self.go(0x12, if through { "poundThrough" } else { "poundLand" }); let p = &mut self.p; p.leap = 0; p.vx = 0.0; p.air = 0.0; p.acc = 0.0; self.pounded = true; self.shake = 8.0;
    }
    fn tick25(&mut self) { if self.p.anim == "wait" { self.p.load -= 1; if self.p.load < 1 { self.go(0x19, "win"); } else { self.animate(); } return; } if self.animate() { self.stat.over = Over::Complete; } } // 100191e0
    fn tick28(&mut self) { // 10017eb0
        let k = self.keys; self.p.no_crouch = 50; self.stiff = true; let p = &mut self.p; if if p.deep { k.down } else { k.up } { p.deep = !p.deep; p.anim = if p.deep { "laneIn" } else { "laneOut" }; p.a = script_of(p.anim); } p.z += if p.deep { p.pace } else { -p.pace }; // +0xf4: the pace of the start, also after turning round
        let [lo, hi] = self.depth.unwrap_or([self.home[2]; 2]); if self.p.z < lo || self.p.z > hi { self.p.z = if self.p.z < lo { lo } else { hi }; if !self.walk_on() { return self.to_fall(); } return self.lane_end(); }
        if !k.up && !k.down { let d = (i(self.home[2]) & 127) - (i(self.p.z) & 127); if if self.p.deep { d >= 0 } else { d <= 0 } { self.walk_on(); self.p.z = ((i(self.p.z) & 0x7f80) + if self.p.deep { 0 } else { 128 }) as f64; return self.lane_end(); } } if !self.walk_on() { return self.to_fall(); } self.animate();
    }
    fn lane_end(&mut self) { self.go(3, if self.p.deep { "laneInEnd" } else { "laneOutEnd" }); self.p.vx = 0.0; self.p.max = 0.0; self.p.acc = 0.0; self.stiff = false; }
    fn tick41(&mut self) { if !self.walk_on() { return self.to_fall(); } if self.try_jump() { return; } self.face(); if self.animate() { self.to_idle(); } } // 10017c30
    fn tick42(&mut self) { if self.p.atk & 2 != 0 && self.p.power != 0 { self.p.power = (self.p.power - 60).max(0); } if !self.walk_on() { return self.to_fall(); } if !self.try_jump() && self.animate() { self.to_idle(); } } // 10017c70
    fn sheathed(&mut self) { self.bolt = None; self.go(0x2e, "sheathed"); }
    fn tick43(&mut self) { if !self.walk_on() { self.bolt = None; return self.to_fall(); } if self.try_jump() { self.bolt = None; return; } if self.bolt.is_some() && self.beam() { return self.sheathed(); } if self.animate() { self.sheathed(); } } // 100182c0
    fn tick44(&mut self) { // 10018550
        if !self.walk_on() { return self.to_fall(); } if self.try_jump() { return; } if self.t.s16(self.p.a.wrapping_add((self.p.i * 4) as u32)) == -28 && self.aimed(powers::SHOT) { let s = match self.t.s16((powers::SHOT as i32 + self.p.aim * 10 + 2) as u32) { 0xeb => "shootUp", 0xf5 => "shootSide", 0xfa => "shootBack", _ => self.p.anim }; self.script(s); } if self.animate() { self.sheathed(); }
    }
    fn tick45(&mut self) { if !self.walk_on() { return self.to_fall(); } if self.try_jump() { return; } if self.rings.is_some() && self.pay(1) { self.rings = None; self.p.n = 0x2e; self.p.state = "attack"; return self.script("ringsEnd"); } if self.animate() { self.to_idle(); } } // 10018770
    fn tick46(&mut self) { if self.p.weapon == 0 && self.p.ready && self.try_sword() { return; } if self.try_jump() || self.try_run() || self.try_punch() || self.try_crouch() { return; } if !self.walk_on() { return self.to_fall(); } if self.animate() { self.to_idle(); } } // 10018830
    fn tick47(&mut self) { if !self.animate() { return; } if let Some(b) = self.carry { self.let_go(b); self.carry = None; } self.to_idle(); } // 10018c30
    fn state(&mut self) {
        match self.p.n { 0 => self.tick0(), 1 => self.tick1(), 3 => self.tick3(), 2 | 4 | 5 | 19 | 23 => self.tick4(), 6 => self.tick6(), 7 => self.tick7(), 8 => self.tick8(), 9 => self.tick9(), 10 => self.tick10(), 11 => self.tick11(), 12 => self.tick12(), 13 => self.tick13(), 14 => self.tick14(), 16 => self.tick16(), 17 => self.tick17(), 18 => self.tick18(), 20 => if self.animate() { self.to_idle(); }, 22 => { self.walk_on(); if self.animate() { self.respawn(); } } // 10019140
            24 => self.tick24(), 25 => self.tick25(), 28 => self.tick28(), 41 => self.tick41(), 42 => self.tick42(), 43 => self.tick43(), 44 => self.tick44(), 45 => self.tick45(), 46 => self.tick46(), 47 => self.tick47(), _ => {} }
    }
    /// Player_Animate 10015d00. True when the script has ended
    pub fn animate(&mut self) -> bool {
        self.p.done = false; self.p.wait_ -= 1; if self.p.wait_ >= 0 { return false; } let (t, k) = (self.t.clone(), self.keys); let water = self.water();
        for _ in 0..200 {
            self.p.i += 1; let a = self.p.a.wrapping_add((self.p.i * 4) as u32); let (c, v) = (t.s16(a), t.s16(a + 2)); let p = &mut self.p; if c >= 0 { p.frame = c; p.wait_ = v; return false; }
            let skip = |p: &mut Player| { p.a = p.a.wrapping_add(((p.i + 1) * 4) as u32); p.i = -1; };
            match c {
                -52 => if water != 0.0 { if p.py() > water { p.steps = 3; self.sfx(v, HERO); } else if p.steps != 0 { p.steps -= 1; let s = [0x4020, 0x401f, 0x401e][p.steps as usize]; self.sfx(s, HERO); } }, // wet feet go on sounding for three steps
                -50 => p.roll = p.roll + if p.anim == "carryTurnR" { 16 } else { -16 } & 1023, -49 => p.pose = v,
                -48 => if !self.dying && !if p.left { k.left } else { k.right } { self.script("swingOn"); }, -47 => if if p.left { k.right } else { k.left && !self.dying } { self.script("swingTurn"); },
                -46 => p.swoosh = 0, -45 => { p.swoosh = if (v == 0x1df || v == 0x1e0) && water != 0.0 && water - 8.0 < p.py() { 0 } else { v }; p.swoosh_for = 5; p.glint = false; p.swoosh_left = p.left; } -23 => { p.swoosh = v; p.swoosh_for = 2; p.glint = true; p.swoosh_left = p.left; }
                -44 => p.free = true, -43 => { p.atk &= !v; p.spent &= !v; } -42 => p.atk |= v,
                -41 => self.rings = None, -40 => self.rings_on(), -39 => if !k.sword || p.weapon != 2 { self.change(0x2e, "sheathed"); },
                -37 => p.ready = false, -36 => p.ready = true, -35 => if !k.punch { if k.left || k.right { self.to_idle(); } else { self.change(0x29, "punchEnd"); } },
                -34 => if k.down { self.change(0xb, "crouch"); } else { self.to_idle(); }, -33 => if k.punch { p.n = 0xe; p.state = "attack"; self.script("uppercut"); } else if !k.down { skip(p); } else { p.i = -1; },
                -32 => if !k.sword { p.n = 0x2e; p.state = "attack"; self.script("ringsEnd"); }, -31 => if !k.sword { p.swoosh = 0; p.ready = false; p.n = 0x2e; p.state = "attack"; self.script("sheathe"); },
                -30 => if !k.charge || self.dying { self.script("release"); self.sfx(-0x15, HERO); } else { p.power += 16; if p.power > 255 { p.power = 255; if !p.full { p.full = true; self.sfx(0x4029, HERO); } } },
                -29 => if p.n != 0xd { self.sfx(v, HERO); }, -28 => { p.frame = p.slot; p.wait_ = v; return false; } -27 => if k.sword { p.i = -1; } else { skip(p); }, -26 => self.bolt = None, -25 => self.bolt_on(),
                -24 => p.x += if p.left { 16.0 } else { -16.0 } * F, -17 => if v == 0x4005 { self.shoot(); } else if v & 0x7000 == 0x2000 { let (x, y, z) = (p.px(), p.py(), p.z); self.effect(x, y, z, v & 0xfff); }, -13 => p.bank = v & 255,
                -14 => if v & 8 != 0 { let (x, y) = ((i(self.home[0]) >> 16) as f64, (i(self.home[1]) >> 16) as f64); let z = p.z; let d = self.floor(x, y - 2.0, z).down.unwrap_or(0.0); self.p.stay = Some([x, y + d]); }, -15 => if v & 8 != 0 { p.stay = None; }, // on a ledge the shadow stays where he was
                -12 => if k.up { p.i = -1; } else { skip(p); }, -11 | -9 | -3 => { p.done = true; if c != -3 { p.i -= 1; } return true; } -10 => self.fade = 1,
                -8 => { if p.anim != "breathe" { p.rest = 2; } self.script("idle"); } -7 => { let s = self.pick_idle(); self.script(s); } -5 => if k.down { p.i = -1; } else { skip(p); }, -4 => { p.left = !p.left; p.swoosh_left = p.left; } -2 => skip(p), -1 => p.i = -1, _ => {}
            }
        }
        false
    }
    fn change(&mut self, n: i32, s: &'static str) { self.p.n = n; self.p.state = name_of(n); self.script(s); self.animate(); }
    fn pick_idle(&mut self) -> &'static str { if self.carry.is_some() { return "carryIdle"; } let mut n = 10; if self.p.rest != 0 { self.p.rest -= 1; } else { n = if self.flags(self.p.px() + if self.p.left { -56.0 } else { 56.0 }, self.p.py() - 1.0) & 1 != 0 { 2 } else { 0 } + rand(20); } ["wave", "flex", "look"].get(n as usize).copied().unwrap_or("breathe") }
    // ---- Player_Update 10015780 ----
    pub fn hero_update(&mut self, k: Keys) {
        if self.level == 9 { return self.titans_tick(&k); } if self.stat.over != Over::No { return; } self.follow(); /* first of all, 10020300: the camera is one tick behind him */ let mut k = k; if self.dying || !self.reached.is_empty() { k.down = false; k.jump = false; k.jump_pressed = false; k.punch = false; k.charge = false; k.sword = false; k.punch_pressed = false; k.charge_pressed = false; k.sword_pressed = false; } self.keys = k; self.last_py = self.p.y;
        let p = &mut self.p; if name_of(p.n) != p.state { p.n = number_of(p.state); if p.n == 7 || p.n == 4 { p.air = if p.max.t() { p.max } else { 262144.0 }; p.vmax = 851968.0; p.pull = 32768.0; p.brake = 57344.0; p.up = p.n == 4; p.leap = p.n; p.dec = 32768.0; if !p.acc.t() { p.acc = 32768.0; } } } // something else has moved him
        self.harpy_arena(); /* things with flag 1 come before him */ self.list_solids(); // 100258e0 lists them before he moves; the things move after him and the level (10020300)
        let p = &mut self.p; p.swoosh_for -= 1; if p.swoosh_for < 0 { p.swoosh = 0; p.swoosh_for = 0; } self.open = self.invuln == 0 && p.weapon != 4; if self.invuln != 0 { self.invuln -= 1; if self.invuln < 34 { self.invuln = 0; } } // the blinking of 100552d0 lasts 26 ticks
        let (x, y, z) = (self.p.px(), self.p.py(), self.p.z); let f = self.flags(x, y); if self.level == 5 && self.flock != "gone" && self.attr(x, y, z) == 25 { self.p.x = self.p.x.min(10750.0 * F); } /* 100117b0 */ self.depth = if f & 0x30 != 0 { Some(self.corridor()) } else { None };
        let w = self.p.weapon as usize; self.stat.reload[w] -= 1; if self.stat.reload[w] < 0 { self.stat.reload[w] = self.t.s16(0x10055320 + w as u32 * 2); } if w == 4 { self.invuln = 0; if self.stat.reload[4] == 0 { self.pay(1); } } self.choose_power();
        if self.shake.t() { self.shock = 1; self.shake = 0.0; } self.push5 = 0.0; if self.shock != 0 { self.shock += 1; self.push5 = self.t.s32(0x100551e8 + self.shock as u32 * 4) as f64 / F; if self.push5 == 0.0 { self.shock = 0; } }
        let p = &mut self.p; if p.sheath != 0 && !k.sword { p.sheath = 0; } if p.no_crouch != 0 { p.no_crouch = if k.down { p.no_crouch - 1 } else { 0 }; } if p.full && p.power < 129 { p.full = false; } if p.power != 0 && p.n != 0x2a { p.power = 0; } self.stat.charge = powers::fill(self.stat.charge, p.power); p.spent = 0; // walls and statues ask for the bar, which is behind the power by a few ticks
        if self.stat.health <= 0 { self.dying = true; } if self.saved { self.dying = false; self.stat.health = self.stat.health.max(10); } if !self.dying { self.take_hit(); } self.hit = Hit::default(); self.home = [self.p.x, self.p.y, self.p.z]; let deaths = self.stat.deaths; self.state(); self.last_x = self.home[0]; if self.stat.over != Over::No || self.stat.deaths != deaths { return; } // a new life begins with the next tick
        self.name_tick(); if self.r.ring { self.arena_tick(); } if self.vt.is_some() { self.vortex_tick(); } self.play_world(); self.ease_view(); self.mark(); for _ in 0..2 { if let Some(b) = self.boss.as_mut().filter(|b| !b.bar.is_empty()) { b.shown += js::sign(b.goal - b.shown); } let s = &mut self.stat; s.shown += (s.health - s.shown).signum(); } let s = &mut self.stat; for _ in 0..3 { s.shown_max += (s.max - s.shown_max).signum(); }
    }
    fn corridor(&self) -> [f64; 2] { let z = self.p.z; let f = self.flags(self.p.px(), self.p.py()); let (mut lo, mut hi) = (z, z); let mut add = |a: i32| { let a = a as f64; lo = lo.min(a); hi = hi.max(a + 128.0); }; if f & 0x10 != 0 { add(i(z) & 0x7f80); } if f & 0x20 != 0 { add(i(z - 64.0) & 0x7f80); } [lo, hi] } // Surface_Apply 1002ff50
    /// 100266a0: the strongest of a tick counts; true if he can be hurt now. x: where it comes from, src: type of the thing where that matters, else 0
    pub fn hurt(&mut self, cls: i32, x: f64, src: i32) -> bool { if self.hit.c <= cls + 1 { self.hit = Hit { c: cls + 1, x, src }; } self.open }
    fn take_hit(&mut self) { // 10018c50
        let h = self.hit; if SAFE.contains(&self.p.n) { return; } let mut c = h.c; let back = c & 0x20 != 0 || h.src == 0x66 || h.src == 0x67; let mut still = c & 0x10 != 0; c &= !0x10; if c < 2 { still = true; } if c == 0 || self.invuln != 0 || self.p.weapon == 4 { return; }
        if HURTS.contains(&self.p.n) { if !still && self.carry.is_none() { self.p.free = false; let front = (h.x < self.p.x / F) == self.p.left; let s = if !front { "hurtBack" } else if back && self.room_behind() { "hurtPush" } else { "hurtFront" }; self.go(0x11, s); self.p.power = 0; self.p.swoosh = 0; } } else if AIR.contains(&self.p.n) { self.script("hurtAir"); self.p.ready = false; self.p.swoosh = 0; }
        let d = self.t.s16(0x10055348 + ((c - 1 & 7) + (self.difficulty & 3) * 8) as u32 * 4); self.stat.health = (self.stat.health - d).max(0); self.invuln = 60; if still { self.p.vx = 0.0; } if self.stat.health == 0 { self.dying = true; }
    }
    fn room_behind(&self) -> bool { let (x, y) = (self.p.px() + if self.p.left { 28.0 } else { -28.0 }, self.p.py()); if [32.0, 16.0, 0.0].iter().any(|d| self.flags(x, y - d) & 1 != 0) { return false; } let f = self.map_floor(x, y, self.p.z); f.down == Some(0.0) && f.up == Some(0.0) } // 100196f0, 1002a010: exactly on the ground, so never on a slab or a block
    pub fn respawn(&mut self) { // Level_Reset 1001f320 without loading: what was beaten or taken stays away, everything else starts again
        let s = &mut self.stat; s.deaths += 1; /* 10018f60 counts it with the no-life-lost cheat too */ if s.lives <= 0 { s.lives = 0; s.over = Over::Lost; return; } if let Some(b) = self.carry { self.o[b].ball = Some(Ball::Rest); self.drop(b); self.carry = None; } if self.arena { self.arena = false; self.focus = None; self.cam_min = 0.0; let o = &self.o; self.ents.retain(|e| o[*e].ai != Some(Ai::Nessus)); } self.renew_all(); self.begin(); if self.r.ring { self.arena_start(); } if self.level == 11 { self.vortex_start(); }
    }
    fn renew_all(&mut self) { // records with flag 0x200 come back even when they were used up: health and powers, and the statues of Thebes
        self.fx.clear(); let o = &self.o; self.ents.retain(|e| !o[*e].temp); /* Entities_ClearPlaced */ self.halt_for = f64::NAN; /* 10033700 */
        for e in self.ents.clone() { let q = &mut self.o[e];
            if !q.check.is_nan() { q.anew = true; } else if q.gone && q.of.is_none() && (0x2013..=0x2017).contains(&q.ty) { q.gone = false; } else if q.gone && self.level == 5 && q.ty == 0x49 { let o = &self.o; self.ents.retain(|q| o[*q].of != Some(e)); let k = self.kids(e); self.ents.extend(k); let kids = self.o[e].kids.clone(); if let Some(b) = &mut self.o[e].base { Rc::make_mut(b).kids = kids; } self.revive(e); }
            else if !q.gone && !q.temp && q.of.is_none() && q.ty & 0x7000 == 0 && !q.hx.is_nan() && q.ball.is_none() && q.slab.is_nan() { let tub = q.tub; if q.ai == Some(Ai::Barrel) && q.st > 8.0 { q.gone = true; } let again = !(q.ai == Some(Ai::Barrel) && q.st > 8.0) && (q.foe.is_some_and(|f| f.bird) || !q.st.is_nan() && q.ai.is_some() || q.rock.t()) && !(q.ai == Some(Ai::Skeleton) && q.hp <= 0.0) && !(q.ai == Some(Ai::Minotaur) && q.st == 9.0); if let Some(t) = tub { self.o[t].gone = true; } if again { self.revive(e); } } }
    } // the bones of a skeleton stay, flag 0x80, and so does the beaten Minotaur, 10024270
    // ---- the load on his shoulders: table 10052c08, row = the pose his script asks for ----
    pub fn haul(&mut self) {
        let b = self.carry.unwrap(); let t = self.t.clone(); let p = &self.p; let at = p.pose * 10; let row = |a: i32, k: i32| t.s16((a + at + k) as u32) as f64; let (tall, crate_) = (self.o[b].tall, self.o[b].crate_); let own = if tall.t() { 0x10052e70 } else if crate_ { 0x100530d8 } else { 0x10052c08 }; let side = if p.left { -1.0 } else { 1.0 };
        if p.anim == "putDown" && p.pose == 47 || p.anim == "throw" && p.pose == 48 { self.let_go(b); self.carry = None; return; } if p.pose <= 0 { return; } let (left, x, y, roll) = (p.left, p.x, p.y, p.roll); let q = &mut self.o[b]; if tall.t() { q.dir = left; } let was = q.x; q.x = x / F + side * row(own, 0) - if left { 1.0 / F } else { 0.0 }; /* ~ and not - turns it round, 10013e6e */ q.y = y / F + row(if tall.t() { own } else { 0x10052c08 }, 2) - if tall.t() { tall } else { 32.0 };
        q.ax = row(own, 4); q.ay = side * row(own, 6) + if tall.t() { roll >> 1 } else { roll } as f64; q.turn = if tall.t() { side } else { 1.0 } * row(own, 8) * A; if self.blocked7(b) { self.o[b].x = was; } // its depth stays the one it lay at
    }
    fn blocked7(&self, b: Id) -> bool { let q = &self.o[b]; self.kind_of(self.attr((i(q.x) + if q.dir { -32 } else { 32 }) as f64, i(q.y) as f64, q.z)) & 7 != 0 } // 10014d80: the map alone
    fn let_go(&mut self, b: Id) { // states 2 and 4 of the boulder 10013d70 and of the block 100142d0; the tall stone cannot be thrown, 10018bb0
        if self.o[b].gone { return; } let (left, throw) = (self.p.left, self.p.anim == "throw"); let q = &mut self.o[b]; q.dir = left; q.up = true; q.near = !throw; q.heard = false; if q.near { q.ball = Some(Ball::Roll); q.mx = Some([4.0, 4.0, 0.0, 0.0625]); q.my = Some([1.0, 1.0, 0.0, 0.375]); q.mz = None; self.roll(b); return; } let (v, w) = if q.crate_ { (12.0, 4.0) } else { (8.0, 8.0) }; q.ball = Some(Ball::Thrown); q.mx = Some([0.0, 0.0, 0.0, 0.1875]); q.my = Some([v, v, 0.0, 0.375]); q.mz = Some([w, w, 0.0, 0.0]); self.hurl(b);
    }
    pub fn fall_on(&mut self, b: Id) -> i32 { self.mover = Some(b); let n = self.bounce(b, false); self.mover = None; n }
    pub fn roll(&mut self, b: Id) { // two steps a tick
        let x = self.o[b].x; let tall = self.o[b].tall; let r = if tall.t() { tall } else { 32.0 }; let back = |v: f64, n: f64| if v < 0.0 { (v + n).min(0.0) } else if v > 127.0 + n { 0.0 } else { (v - n).max(0.0) }; if tall.t() { self.o[b].dir = self.p.left; } /* 10014850 */ self.o[b].y += r; let mut n = self.fall_on(b); if n & 1 != 0 && !self.o[b].heard { self.o[b].heard = true; let s = if self.o[b].crate_ { 0x4151 } else { 0x404c }; self.sfx(s, b); } n = self.fall_on(b);
        let q = &mut self.o[b]; q.y -= r; if n & 2 != 0 { q.ball = Some(Ball::Rest); } else if !q.up { if let Some(m) = &mut q.my { m[1] = 10.0; m[2] = 4.0; m[3] = 0.0; } } if self.blocked7(b) { self.o[b].x = x; } let q = &mut self.o[b]; if q.crate_ && !tall.t() { q.ay = back(or(q.ay, 0.0), 6.0); } else { q.turn = back(js::round(or(q.turn, 0.0) / A), 2.0) * A; }
    }
    pub fn hurl(&mut self, b: Id) { // into the screen; the block flies on until it is over the street
        let q = &mut self.o[b]; q.y += 32.0; if q.crate_ && q.x < 5472.0 { q.x += 2.0; } let n = self.fall_on(b); let q = &mut self.o[b]; if if q.crate_ { n != 0 || q.z >= 192.0 && q.y >= 1088.0 } else { n & 2 != 0 || q.z > 1024.0 } { return self.smash(b); } q.y -= 32.0; if !q.up { if let Some(m) = &mut q.my { m[1] = 10.0; m[2] = 4.0; m[3] = 0.0; } }
    }
}
