//! Hercules in the running levels: what the keys, the ground and those who hit him do to him, and the panel.
use super::*;
const RUN: i64 = 0x10037c38; const SLOW: i64 = 0x10037ca0; const FAST: i64 = 0x10037cd8; const JUMP: i64 = 0x10037e08; const FALL: i64 = 0x10037e48; const DIE: i64 = 0x10037e58; const DIE_BIG: i64 = 0x10037e98; const WIN: i64 = 0x10037ea0; const HURT: i64 = 0x10037f50; const HURT_AIR: i64 = 0x10037f88; const HURT_LOOP: i64 = 0x10037fb8; const POWER: i64 = 0x10037fe8;

impl Run {
    pub(super) fn set_script(&mut self, a: i64) { let p = self.p; put!(self[p], a: a, i: -1, t: -1); self.hero_anim(); }
    fn hero_anim(&mut self) -> bool { // 10018370
        let p = self.p; self[p].t -= 1; if self[p].t >= 0 { return false; }
        for _ in 0..100 {
            self[p].i += 1; let q = self[p].a + self[p].i * 4; let (c, v) = (self.t16(q), self.t16(q + 2)); if c >= 0 { self[p].frame = if c > 0x143 { 0x32 } else { c }; self[p].t = v; return false; }
            match -c { 0x28 => self.snd(v, p), 11 => self.foot(v), 9 | 5 => { if !if c == -9 { self.k.up } else { self.k.down } { self[p].a = q + 4; } self[p].i = -1; } 2 => { self[p].a = q + 4; self[p].i = -1; } 1 => self[p].i = -1, 8 => self.over = 0x21, 0x27 => { let v = self.t16(self[p].a + 6 + self[p].i * 8); self.sfx(v, None); } 7 => self.fade = 1, 6 => self[p].df ^= 16, 4 => { let e = &mut self[p]; e.dx = !e.dx & 255; e.df = e.df & !16 | e.dx & 16; } 3 => return true, _ => {} }
        }
        false
    }
    fn foot(&mut self, v: i64) { match v { 1 => self.foot_step(0x6031, 0x6030, 0x603a, true), 2 => self.foot_step(0x6031, 0x602f, 0x6039, false), 4 => { let p = self.p; let e = &self[p]; if e.inv != 0 || e.hit == 0x10 || e.hit == 0x20 { self.snd(0x6037, p); } } _ => { let p = self.p; self.call(v, p); } } }
    fn foot_step(&mut self, a: i64, b: i64, c: i64, right: bool) { // 100169c0, 10016af0: dry steps, steps in the water, wet steps after it
        let p = self.p; if self.level != 2 { return self.snd(c, p); } let n = if right { 0 } else { 1 };
        if self[p].y > self.deep * F { if right { if self[p].s98 == 0 { self.snd(0x6035, p); self.steps[0] = 0; self[p].s98 = 1; } self.snd(0x6034, p); } else if self[p].u2 == 0 { self[p].u2 = 1; self.steps[1] = 0; } return; }
        if if right { self[p].s98 == 1 } else { self[p].u2 == 1 } { if right { self[p].s98 = 0; } else { self[p].u2 = 0; } self.steps[n] = 3; } let s = self.steps[n]; if s < 1 { return self.snd(c, p); } self.snd(if s == 3 { a } else if s == 2 { b } else { c }, p); self.steps[n] -= 1;
    }
    pub(super) fn hero(&mut self) { // 100174e0
        let p = self.p; let l = self.level; if self.cam.dist <= self.want { self.cam.dist += 4; } if self.want <= self.cam.dist { self.cam.dist -= 4; } let n = self.cam.path;
        (self.main, self.side) = match l { 8 => match n { 1 => (3, 4), 2 => (6, 7), _ => (0, 1) }, 2 => (n.min(7), 999), _ => (match n { 0 => 4, 2 => 1, 3 => 2, 4 => 3, _ => 0 }, 999) };
        if self[p].inv != 0 { self[p].inv -= 1; } else { self[p].ed = 0; } if self[p].path > self.highest { self.highest = self[p].path; self.stat.total += self.coins_of(self.highest); } // 10019c20 counts the coins of the ways he went, not of all
        let c = self.surf(p, 0, 0); self.junction(p, c); self.early(); self.blinking(); match self.state { State::Idle => self.idle(), State::Run => self.running(), State::Jump => self.jumping(), State::Fall => self.falling(), State::Hurt => self.hurting(), State::Dying => self.dying(), State::Power => self.powered(), State::Win => self.winning(), State::Drag => self.dragged() }
        if l == 8 && self.track == self.side { let q = self.map.along(self.side, self[p].x.sh(16)); let e = &self[p]; self.slowed = e.y > 0x1400000 && e.y <= 0x1c00000; if let Some(q) = q { self[p].z = (q.z0 * F).max(self[p].z).min(q.z1 * F); } } if self[p].y > 0x1bfffff { self.slowed = false; } self.gauges(); self.spell();
    }
    fn early(&mut self) { // 100180e0
        let p = self.p; let l = self.level; put!(self[p], px: self[p].x, py: self[p].y, pz: self[p].z); if self.state == State::Dying { return; } let c = self.surf(p, 0, 0); self.special(c); let tr = self.map.along(self.track, self[p].x.sh(16));
        let e = &mut self[p]; if l != 8 && e.x < 0x3000000 { let n = e.path; let even = n != 0 && n % 2 == 0 && if l == 10 { n == 2 } else { n < 7 }; let odd = if l == 10 { n == 1 } else { n % 2 == 1 && n < 7 }; if even && e.z <= 0x200000 { e.z = 0x200000; } if odd && e.z >= -0x200000 { e.z = -0x200000; } } if e.hp > 0 { e.hp -= 1; } if let Some(t) = tr { self.cam.high = 0xe8 - t.low; }
    }
    fn special(&mut self, c: i64) { // 10017ae0: what the ground does to him
        let p = self.p; let l = self.level; let e = &self[p]; let (x, y, z, path) = (e.x, e.y, e.z, e.path);
        match c {
            0x50 => self.track = self.side, 0x51 => self.track = self.main, 0x53 | 0x54 | 0x57 | 0x5b => if l == 8 { l8::order(self, c); }, 0x64 => self.slowed = true, 0x65 => self.slowed = false,
            0x63 | 0x77 => if y > 0x7bffff { self.sink(60, 0x500000); }, 0x75 => if y >= 0x1f40000 && e.u2 == 0 { self.add(0x41, x, y, z, path); self[p].u2 = 1; }, 0x76 => { let first = e.u1 == 0; put!(self[p], vx: 0x70000, mx: 0x70000); if first { self.add(7, x, y, z, path); self[p].u1 = 1; } } _ => {}
        }
        let side = if l == 2 { 0x40000 } else { 0x100000 }; let side = if self[p].z < 0 { -side } else { side }; let q = self.surf(p, if l == 2 { 0x400000 } else { 0x800000 }, side);
        match q { 0x52 | 0x56 => { self.wall_r = true; self.wall_l = false; self[p].hit = if q == 0x52 { 0x20 } else { 0x10 }; self.hit_now(); } 0x55 | 0x5a => if self[p].z > 0 { self.wall_r = true; } else { self.wall_l = true; }, 0x5d => { self.wall_r = true; self.wall_l = false; } 0x5e => { self.wall_l = true; self.wall_r = false; } 0x7a | 0x7b => { self.wall_l = true; self.wall_r = true; } _ => {} }
        if self.surf(p, 0x600000, 0) == 0x73 && self[p].y > 0x1c00000 { self[p].hit = 0x80; self.hit_now(); }
        if l == 8 && self[p].z < 0 { let r = self.surf(p, 0x800000, 0x100000); if r == 0x56 { self.wall_r = true; self.wall_l = false; if self[p].x & 0x7f0000 > 0x200000 { self[p].hit = 0x10; self.hit_now(); } } else if r == 0x5d { self.wall_r = true; self.wall_l = false; } }
    }
    pub(super) fn hit_now(&mut self) { if self.state != State::Hurt { self.strike(); } }
    fn sink(&mut self, ty: i64, dy: i64) { let p = self.p; if self[p].u2 == 0 { let e = self.new_ent(ty); self.thrown = Some(e); self.start(e); put!(self[e], x: self[p].x, y: self[p].y - dy, z: self[p].z); self[p].u2 = 1; } if let Some(e) = self.thrown { self.act(e); } } // a spare actor outside the lists, moved only from here
    fn blinking(&mut self) { // 10019130, table 10038148: flicker while he cannot be hurt
        let p = self.p; if self[p].inv == 0 { if self.gain == 4 { self.gain = 2; } self.blink = 0; let e = &mut self[p]; e.df &= !4; e.br = 0xa0; return; } let e = &mut self[p]; e.df = e.df & !3 | 4; let t = |i: i64| 0x10038148 + i * 4; let v = self.t16(t(self.blink)); self.blink += 1; if v == 0 { self.blink = 0; } self[p].br = self.t16(t(self.blink)) - 0x40; self.blink += 1;
    }
    fn clamp_y(&mut self) { let p = self.p; if self.level == 2 && self[p].y > 0x2000000 { self[p].y = 0x2000000; } }
    fn advance(&mut self) { let p = self.p; let p = &mut self[p]; if p.vx != p.mx { p.vx = if p.mx < p.vx { p.mx.max(p.vx - p.bx) } else { p.mx.min(p.vx + p.ax) }; } p.x += if p.dx != 0 { p.f0 - p.vx } else { p.f0 + p.vx }; } // 10019f30
    fn sidle(&mut self) { self.steer_keys(); self.aside(); }
    fn steer_keys(&mut self) { let p = self.p; let mut v = 0; if self.k.left { if !self.wall_l { v = 0x40000; } self.wall_l = false; } if self.k.right { v = if self.wall_r { 0 } else { -0x40000 }; self.wall_r = false; } put!(self[p], vz: v, mz: v); } // 10018d00
    fn aside(&mut self) { let p = self.p; let p = &mut self[p]; p.z -= if p.dz != 0 { -p.vz } else { p.vz }; } // 1001a070
    fn climb(&mut self) { // 1001a180
        let p = self.p; let dying = self.state == State::Dying; let (cols, map) = (self.map.paths[self.cam.path as usize].layers[0].area.cols, self.map.clone()); let e = &mut self[p];
        if e.dy == 0 { e.vy = e.my.min(e.vy + e.ay); e.y += e.vy; let m = cols * 0x800000; if e.y > m { e.y = m; e.vy = 0x80000; if !dying { self.die(); } /* shortcut: the original falls for ever when he is pushed off the way, remove this to have that back */ return; } if e.x.sh(23) >= map.paths[e.path as usize].rows && !dying { return self.die(); } /* shortcut: past the last row the original reads beyond the map; same upgrade */ }
        else { e.vy -= e.by; if e.vy >= 0 { e.y -= e.vy; } else { e.vy = 0; e.dy = 0; e.my = 0x100000; e.ay = 0x18000; if !dying { self.state = State::Fall; return; } } } self.clamp_y();
    }
    fn run_start(&mut self) { let p = self.p; self.state = State::Run; self.set_script(RUN); put!(self[p], f0: 0, f4: 0, vx: 0xc0000, mx: 0xa0000, ax: 0x60000, bx: 0x6000, vy: 0, my: 0, vz: 0, mz: 0, az: 0, u1: 0); self.air = false; } // 10018690
    fn slow_start(&mut self) { let p = self.p; self.state = State::Drag; self.set_script(SLOW); put!(self[p], f0: 0, f4: 0, vx: 0x10000, mx: 0x10000, vy: 0, my: 0, vz: 0, mz: 0, az: 0, u1: 0); self.air = false; } // 10018bc0
    pub(super) fn fall_start(&mut self) { let p = self.p; self.state = State::Fall; self.set_script(FALL); put!(self[p], vy: 0x40000, my: 0x100000, ay: 0x6000, by: 0xa000, dy: 0); self.air = true; } // 10018f70
    fn jump(&mut self) -> bool { // 10018dc0, 10018de0
        if !self.k.jump_now { return false; } let p = self.p; self.state = State::Jump; self.set_script(if self.power { POWER } else { JUMP }); put!(self[p], dy: 255, vy: 0xba000, ay: 0x6000, by: 0xa000, my: 0x100000); self.leave(p); self.air = true; true
    }
    fn idle(&mut self) { let p = self.p; if !self.walk_on(p) { return self.fall_start(); } if self.walk { return self.slow_start(); } if self.k.up || self.k.down { self.run_start(); self[p].dx = if self.k.up { 0 } else { 255 }; return; } self.hero_anim(); } // 10018600
    fn running(&mut self) { // 10018950
        let p = self.p; let l = self.level; if self.walk { return self.slow_start(); } self.clamp_y(); if self.stat.health < 1 { return self.die(); } if self[p].y > 0x2000000 { self[p].y = 0x2000000; } let (x, path) = (self[p].x, self[p].path);
        let last = if l == 2 { x >= 0x39800000 && path >= 7 } else if l == 8 { x >= 0x74800000 && path == 2 } else { x >= 0x71000000 && path >= 3 }; if !last && self.jump() { return; } put!(self[p], a: RUN, mx: 0xa0000); /* 10040614, which the original asks first, is always 0 */
        if self.power { self.state = State::Power; self.set_script(POWER); put!(self[p], f0: 0, f4: 0, mx: 0x280000, ax: 0x6000, bx: 0x6000, vx: 0xc0000, vy: 0, my: 0, vz: 0, mz: 0, az: 0, u0: 8); return; }
        self.want = 0x140; if self.k.up { put!(self[p], mx: 0x100000, a: FAST); self.want = 0x168; } if self.k.down { put!(self[p], mx: -0x40000, a: SLOW); self.want = 0xf0; if self.cam.dist < 0xf1 { self[p].mx = 0x50000; } } if l == 2 && self[p].y > 0x1e10000 { self[p].mx >>= 1; } if self.slowed { self[p].mx = 0x50000; }
        self.advance(); self.sidle(); if !self.walk_on(p) { self.fall_start(); } self.hero_anim();
    }
    fn powered(&mut self) { // 10018880
        let p = self.p; put!(self[p], mx: 0x180000, ax: 0x60000); self.clamp_y(); let e = &mut self[p]; if e.frame == 0x4a { if e.hp < 1 { e.i = 0xd; } else { e.i = e.u0; e.u0 = 8; } } if e.frame == 0x4b || e.hp < 1 { self.power = false; self.face = 2; return self.run_start(); } if self.jump() { return; } self.advance(); self.aside(); if !self.walk_on(p) { self.fall_start(); } self.steer_keys(); self.hero_anim();
    }
    fn dragged(&mut self) { let p = self.p; self[p].mx = if self.level == 8 { 0x50000 } else { 0x10000 }; self.advance(); if !self.walk_on(p) { self.fall_start(); } self.hero_anim(); } // 10018c90
    fn brake(&mut self) { if !self.walk && self.k.down { let p = self.p; self[p].mx = -0x60000; self.want = 0xf0; if self.cam.dist < 0xf1 { self[p].mx = 0x50000; } } }
    fn jumping(&mut self) { let p = self.p; self[p].mx -= 0x100; self.hero_anim(); self.brake(); self.advance(); self.sidle(); if !self.k.jump { self[p].vy = (self[p].vy - 0x10000).max(0); } self.climb(); self.lift(p); } // 10018eb0
    fn falling(&mut self) { let p = self.p; self.brake(); self.advance(); self.sidle(); self.climb(); if !self.land(p) { self.hero_anim(); return; } if self.land_once { self.snd(0x6037, p); } self.land_once = true; if self.level == 2 && self[p].y > self.deep * F { self.snd(0x6036, p); } self.run_start(); } // 10019030
    pub(super) fn strike(&mut self) { // 10019200; p.hit says what hit him
        let p = self.p; let h = self[p].hit; if self.power && [0x22, 0x26, 0x36, 0x32].contains(&h) { return; } self.lane = (self[p].z.sh(16) - (self[p].z.sh(16) & 0x7f) + 0x40) * F; self.power = false; self[p].hp = 0; self.meter = 0; if self[p].inv == 0 { self.face = 2; } self.sounds.push(Sfx { id: -0x2c, at: Some(Who::Thing(p)), from: None }); if self.state == State::Dying || self[p].x & 0x7f0000 <= 0x3fffff && h == 1 { return; }
        if self[p].inv == 0 { self.harm(h); if self.stat.health < 1 { return self.die(); } self[p].inv = 0x40; } else if h == 4 || h == 0x30 { return; } self.state = State::Hurt; self.set_script(if h == 0x80 || !self.air { HURT } else { HURT_AIR });
    }
    fn harm(&mut self, h: i64) { // 10019410, damage table 100380a0 (rows: difficulty)
        if h != 0x10 && h != 0x20 { let p = self.p; self.snd(if self.air { 0x602d } else { 0x602e }, p); } let d = |i: i64| self.t16(0x100380a0 + self.difficulty * 0x20 + i * 4);
        let n = match h { 0x21 | 0x26 | 0x29 | 0x2b | 0x2c | 0x2d | 0x80 => d(1), 4 | 0x22 | 0x23 | 0x24 | 0x25 | 0x27 | 0x34 | 0x35 => d(0), 0x40 => d(1) + d(0), 0x2a => 2 * d(1) + d(0), 0x22..=0x36 => d(2), 0x100 => d(4), 2 | 0x200 | 0x400 | 0x800 => d(3), _ => 0 }; self.stat.health -= n as i32;
    }
    fn hurting(&mut self) { // 100195d0: pushed aside, away from whoever hit him
        let p = self.p; let h = self[p].hit; let q = self[p].foe.map_or(0, |q| self[q].z); self.walk_on(p); self.clamp_y(); if self[p].inv != 0 && self.gain == 4 || h == 0x10 || h == 0x20 { self[p].a = HURT_LOOP; } let pz = self[p].z; let lane = self.lane;
        let mut side = |z: bool, dx: i64, dz: i64| { let e = &mut self[p]; e.df = if z { e.df | 16 } else { e.df & !16 }; e.x -= dx; e.z += if z { dz } else { -dz }; };
        match h {
            4 | 0x23 | 0x24 | 0x28 | 0x2e | 0x2f | 0x30 | 0x32 | 0x33 | 0x34 | 0x40 => { self[p].mx = 0x80000; self.advance(); } 0x20 | 0x80 => side(h == 0x20 || pz >= lane, F, 2 * F), 0x10 => side(false, F, 2 * F), 2 | 0x25 | 0x31 | 0x36 | 0x100 | 0x200 => side(q < 0, F, 3 * F), 8 => side(q < 0, 0, 3 * F),
            0x35 => if q >= pz { side(false, F, 3 * F) } else { side(true, F, 0x38000) }, 0x2d => side(q < 0, F, 0), 0x29 | 0x2b => side(q < 0, F, F), 0x21 | 0x22 | 0x26 | 0x27 | 0x2a | 0x2c | 0x400 | 0x800 => self[p].x -= F, _ => {}
        }
        if self[p].y > 0x2000000 { self[p].y = 0x2000000; } if !self.walk_on(p) { put!(self[p], vy: 0x40000, my: 0x80000, ay: 0x28000, dy: 0); self.climb(); } if self.hero_anim() { self.run_start(); } // he stays mirrored until something else turns him
    }
    pub(super) fn die(&mut self) { // 10019a30
        if self.slowed { return; } let p = self.p; self.land_once = false; self.power = false; self.gain = 2; put!(self[p], inv: 0, hp: 0, dead: true); self.letter_show = 0; self.speech = -1; if self.stat.lives != 0 && !self.stat.endless { self.stat.lives -= 1; } put!(self[p], mx: 0, my: 0, mz: 0); self.leave(p); self.checkpoint = self.reached; self.state = State::Dying; self.set_script(DIE); if self[p].s126 != 0 { self[p].sc = 0x200; self.set_script(DIE_BIG); }
    }
    fn dying(&mut self) { let p = self.p; self.climb(); if self[p].i > 10 { self.fade = 1; } if self[p].u2 == 0 && self[p].u1 == 0 { self.snap(p); } if self.hero_anim() { self.over = if self.stat.lives != 0 { 0x21 } else { 0x22 }; } } // 10019b70
    pub(super) fn finish(&mut self) { if self.state == State::Win { return; } let p = self.p; self.state = State::Win; self.set_script(WIN); self.checkpoint = self.reached; put!(self[p], mx: 0, my: 0, mz: 0); } // 10019c20
    fn winning(&mut self) { if self[self.p].i > 0x1e { self.fade = 1; } if self.hero_anim() { self.over = 0x31; } } // 10019cd0
    pub(super) fn end(&mut self) { let c = std::mem::take(&mut self.over); let s = &mut self.stat; if c == 0x31 { s.over = Over::Complete; return; } if !s.endless { s.deaths += 1; } if c == 0x22 { s.over = Over::Lost; } else { self.reset(); self.born = true; } } // 10019a30: with the cheat neither the life nor the death counts

    // ---- values of the panel ----
    pub(super) fn counters(&mut self) { let s = &mut self.stat; let to = |v: i32, w: i32, n: i32| if v < w { w.min(v + n) } else { w.max(v - n) }; s.shown = to(s.shown, s.health, 2); s.shown_max = to(s.shown_max, s.max, 3); }
    fn gauges(&mut self) { // 10017210: the little faces turn over when something happens
        if self.life_got && self.life_t > 10 { self.life_t = 10; } self.life_t -= 1; if self.life_t == 0 { if !self.life_got && self.life_to != 0x7d { self.life_to = 0x7d; self.life_up = false; } else { self.stat.lives = self.stat.lives.min(9); self.life_up = true; self.life_to = self.t16(0x10038068 + self.stat.lives as i64 * 2); self.life_got = false; } self.life_t = 0x7f; }
        if self.gain == 1 { self.face_to = 0x95; self.gain = 4; } if self.gain == 2 { self.face_to = 0xb9; self.gain = 3; } if self.face == 1 { self.face_to = 0xa1; self.face = 0; } if self.face == 2 { self.face_to = 0xb9; self.face = 0; }
        self.odd = !self.odd; if self.odd && self.life_v != self.life_to { if !self.life_up { self.life_v -= 1; if self.life_v % 12 == 0 { self.life_v = self.life_to + 6; } } else { self.life_v += 1; if self.life_v % 12 == 0 { self.life_v = self.life_to - 5; } } } if self.face_v != self.face_to { let was = self.face_t; self.face_t -= 1; if was < 0 { self.face_t = 0; self.face_v += 1; if self.face_v % 12 == 0 { self.face_v = self.face_to - 5; } } }
        let p = self.p; if !self.power { self[p].hp = 0; } self.meter = 0; if self.gain == 4 || self.state == State::Dying { self.meter = self[p].inv * 0x14666 >> 16; } if self.power { self.meter = self[p].hp * 0x2f711 >> 16; }
    }
    fn spell(&mut self) { // 10016f30, 10017090: the letters of HERCULES slide in when one is found
        let l = self.letters.clone(); match self.letter_show {
            0 => { for e in l { self[e].y = 0; } return; }
            1 => { self.letter_show = 2; self.letter_t = 0x8c; for (i, &e) in l.iter().enumerate() { let i = i as i64; put!(self[e], y: 0, st: i * 4, lerp: 0x320000); if i == self.letter_n { self[e].a = self.t32(0x10038080 + i * 4); } else { self[e].frame = self.t16(0x10038120 + i * 4); } } }
            2 => { self.letter_t -= 1; if self.letter_t < 1 { self.letter_show = 3; } } 3 => { self.letter_show = 4; self.letter_t = 100; for (i, &e) in l.iter().enumerate() { put!(self[e], st: i as i64 * 4, lerp: 0); } } _ => { self.letter_t -= 1; if self.letter_t < 1 { self.letter_show = 0; } }
        }
        for (i, &e) in l.iter().enumerate() { let q = &mut self[e]; if q.st == 0 { if q.y < q.lerp { q.y = q.lerp.min(q.y + 0x80000); } else if q.y > q.lerp { q.y = q.lerp.max(q.y - 0x80000); } } else { q.st -= 1; if q.st == 0 { self.snd(0x600d, e); } } if i as i64 == self.letter_n && self[e].a != 0 { self.pairs(e); } self[e].df = if self.stat.letters & 1 << i != 0 { self[e].df & !7 } else { self[e].df | 7 }; }
    }
    pub(super) fn hud(&self, px: &mut [u8]) { // 100250f0 on the picture STPANEL2.DAT; later calls lie underneath
        let s = &self.stat; let mut l: Vec<[i64; 6]> = vec![]; let max = (s.shown_max as i64 * 0x86 >> 8).min(255).max(28); let now = (s.shown as i64 * 0x86 >> 8).min(max - 1).max(0); let icon = |v: i64, x: i64| { let b = |k: i64| self.t.byte((0x100396e8 + v * 2 + k) as u32) as i64; [x, 0xbb, b(0) * 24, b(1) * 24 + 56, 24, 24] };
        if self.meter != 0 { let a = -((self.meter + 8) * 18 >> 8); let v = a + 18; l.push([0x117, a + 0xcb, 200, v, 24, 18 - v]); } l.extend([[0xec, 0xb8, 0x88, 0, 0x40, 0x1f], [max + 0x41, 199, 200, 0x50, 0x24, 0x10], [0x10, 0xb8, 0, 0, 0x50, 0x25], [0x60, 0xd4, 0xc0, 0x20, 0x10, 5], icon(self.face_v, 0x2b), icon(self.life_v, 0x103)]);
        let mut x = 0; while x < max - 12 { l.push([0x5c + x, 0xca, 0x18, 0x28, (max - 12 - x).min(64), 13]); x += 64; } x = 0; while x < now { l.push([0x52 + x, 0xcd, 0, 0x28, (now - x).min(24), 6]); x += 24; } x = now; while x < max { let u = x % 24; let w = (24 - u).min(max - x); l.push([0x52 + x, 0xcd, u, 0x30, w, 6]); x += w; }
        l.reverse(); let small: Vec<_> = l.iter().map(|r| r.map(|v| v as i32)).collect(); crate::hd::parts(&self.panel, &self.pal.rgb, &small, crate::hd::SOLID); for [x, y, u, v, w, h] in l { for j in 0..h { for i in 0..w { let c = self.panel.or0(((v + j) * 256 + u + i) as usize); if c != 0 && x + i < 320 && y + j < 240 { if let Some(q) = px.get_mut(((y + j) * 320 + x + i) as usize) { *q = c; } } } } }
    }
}
