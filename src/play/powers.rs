//! Hercules' collected powers, the turning icons and gauges of the status panel, and the bar of a boss. Addresses are ENG1.DLL's.
use super::*;

const AIM: u32 = 0x10054c78; // direction keys (up 1, right 2, down 4, left 8) -> aim, 0 = right .. 16/24 = up .. 40 = left
pub const BOLT: u32 = 0x10054c98; // aim positions: aim, frame of Hercules, x, y, angle
pub const SHOT: u32 = 0x10054d60;
#[derive(Clone, Copy)]
pub struct Seg { pub x: i32, pub y: i32, pub fx: i32, pub fy: i32, pub a: i32, pub frame: i32, pub bx: Box6 }
/// Lightning: `reel` is the animation it takes its pictures from
#[derive(Clone)]
pub struct Bolt { pub x: i32, pub y: i32, pub a: i32, pub bend: [i32; 20], pub max: usize, pub n: usize, pub seg: Vec<Seg>, pub was: i32, pub reel: Id }
#[derive(Clone)]
pub struct Trail { pub frame: i32, pub seg: Vec<[i32; 3]> }
/// Both bars of the panel, 10012040
pub fn fill(now: i32, to: i32) -> i32 { let (a, b) = ((to + 7 >> 4).min(16), (now + 7 >> 4).min(16)); if a < b { (now - 16).max(0) } else if a > b { (now + 16).min(255) } else { now } }

impl Play {
    pub fn sine(&self, a: i32) -> i32 { self.t.s16(0x1005a848 + ((a & 1023) * 2) as u32) }
    #[inline] fn aim_at(&self, table: u32, n: i32) -> i32 { self.t.s16((table as i32 + self.p.aim * 10 + n) as u32) }
    /// Turns one step towards the direction held, 100182c0 and 10018550; true = already there
    pub fn aimed(&mut self, table: u32) -> bool {
        let k = &self.keys; let bits = k.up as u32 + k.right as u32 * 2 + k.down as u32 * 4 + k.left as u32 * 8; let mut goal = if bits != 0 { self.t.s16(AIM + bits * 2) } else { 200 }; let l = self.p.left; if goal == 200 { goal = if l { 40 } else { 0 }; } if goal == 100 { goal = if l { 24 } else { 16 }; }
        let now = self.aim_at(table, 0); let there = now == goal; let p = &mut self.p; if !there { p.aim += if now < goal { 1 } else { -1 }; } p.blink_wait -= 1; if p.blink_wait < 0 { p.blink_wait = 1; p.wobble = (p.wobble + 1) % 5; } let at = self.aim_at(table, 0); self.p.slot = self.aim_at(table, 2) + self.p.wobble; self.p.left = at >= 0x15; there
    }
    /// 100182c0: follows the keys and costs one a tick; true = it is used up
    pub fn beam(&mut self) -> bool { if self.pay(1) { return true; } self.aimed(BOLT); let (x, y, a) = (self.p.px() as i32 + self.aim_at(BOLT, 4), self.p.py() as i32 + self.aim_at(BOLT, 6), self.aim_at(BOLT, 8)); let b = self.bolt.as_mut().unwrap(); b.x = x; b.y = y; b.a = a; false }
    pub fn bolt_on(&mut self) { let mut n = 0; while self.t.s16(0x10055556 + n * 16) != -1 && n < 20 { n += 1; } let mut n = n as usize; let a = self.aim_at(BOLT, 8); if self.zoom_now > -80.0 { n = n.saturating_sub(3); } let reel = self.reel(0x100554f0); self.bolt = Some(Bolt { x: self.p.px() as i32 + self.aim_at(BOLT, 4), y: self.p.py() as i32 + self.aim_at(BOLT, 6), a, bend: [a; 20], max: n, n, seg: vec![], was: a, reel }); self.step(reel); } // 1001a440: longer while the camera is far away
    fn reel(&mut self, a: u32) -> Id { self.o.add(Ent { a, bank: 2, left: 0.0, ..Default::default() }) }
    pub fn rings_on(&mut self) { let (x, y, z) = (self.p.px() - 8.0, self.p.py() - 48.0, self.p.z); let r = [(0x100554a8, 32.0), (0x100554c0, -32.0)].map(|(a, deep)| { let e = self.reel(a); let q = &mut self.o[e]; q.x = x; q.y = y; q.z = z; q.deep = deep; e }); self.rings = Some(r); for e in r { self.step(e); } } // 1001a220, 1001a2b0: they stay where they were made and are never mirrored
    /// Table 10055320: ticks between two units
    pub fn pay(&mut self, n: i32) -> bool { let w = self.p.weapon as usize; let s = &mut self.stat; if s.reload[w] != 0 { return false; } s.ammo[w] -= n; if s.ammo[w] >= 1 { return false; } s.ammo[w] = 0; self.p.weapon = 0; true }
    pub fn shoot(&mut self) { // 10019f50
        let t = self.t.clone(); let o = (SHOT as i32 + self.p.aim * 10) as u32; let u = 0x10055448 + (t.byte(o) >> 2 & 0x3e) as u32 * 4; let (x, y, z, left) = (self.p.x / F + t.s16(o + 4) as f64, self.p.y / F + t.s16(o + 6) as f64, self.p.z, self.p.left);
        let e = self.object(0x4005, x, y, z, |e| { e.ai = Some(Ai::Fireball); e.shot = true; e.flat = Some([0.0, 0.0]); e.dir = left; e.up = true; e.ang = 0.0; e.mix = 1.0; e.glow = 224.0; e.deep = -16.0; e.mx = Some([t.s32(u) as f64 / F, 15.0, 0.625, 0.9375]); e.my = Some([t.s32(u + 4) as f64 / F, 10.0, 0.5, 0.625]); }); self.sounds.push(Sfx { id: 0x4811, at: Some(Who::Thing(e)), from: HERO }); self.pay(12); // heard at him first, then it goes with the ball
    }
    pub fn fireball(&mut self, e: Id) { // 1001a0f0, steering 1002b5e0
        self.step(e); self.o[e].ang -= 128.0; if let Some(q) = self.o[e].prey { if !self.aimable(q) { self.o[e].prey = None; } } else { self.o[e].prey = self.nearest_foe(e, 48.0, 320.0); } let q = self.o[e].prey; let b = q.and_then(|q| self.box0(q));
        if let Some(q) = q { let (qx, qy, _) = self.at(q); let mid = |a: f64, b: f64| (i(a + b) >> 1) as f64; let (vx, vy) = match b { Some(b) => (mid(b[0], b[3]), mid(b[1], b[4])), None => (qx, qy) }; let e = &mut self.o[e]; let steer = |m: &mut [f64; 4], s: &mut bool, at: f64, v: f64| { m[0] += if if *s { v <= at } else { at <= v } { m[2] } else { -m[3] }; if m[0] < 0.0 { m[0] = 0.0; *s = !*s; } if m[0] > 15.0 { m[0] = m[1]; } }; /* both against the limit for x */ if let Some(m) = &mut e.mx { steer(m, &mut e.dir, e.x, vx); } if let Some(m) = &mut e.my { steer(m, &mut e.up, e.y, vy); } } else if let Some(m) = &mut self.o[e].mx { m[0] = (m[0] + m[2]).min(15.0); }
        let r = &mut self.o[e]; let (a, b) = (r.mx.map_or(0.0, |m| m[0]), r.my.map_or(0.0, |m| m[0])); r.x += if r.dir { -a } else { a }; r.y += if r.up { -b } else { b };
        let down = self.try_land(e, true); let (x, y, z) = self.at(e); let wall = self.flags_at(x, y, z) & 1 != 0; let d = if q.is_some() { 256.0 } else { 64.0 }; if down && wall { self.o[e].gone = true; /* it bursts twice, and nothing is left */ } else if down || wall { self.flare(e, 0x4008); } else if self.off(e, d, d) { self.o[e].gone = true; }
    }
    pub fn flare(&mut self, e: Id, ty: i32) { let r = self.d(0x20) + (ty & 0x1ff) as u32 * 8; let (a, bank) = (self.t.u32(r), self.t.u16(r + 6) & 255); let q = &mut self.o[e]; q.ty = ty; q.ai = None; q.a = a; q.bank = bank; q.i = 0; q.left = 0.0; self.step(e); } // 10030290: the ball itself becomes the burst and keeps its light and turn
    pub fn aimable(&self, q: Id) -> bool { let q = &self.o[q]; !q.gone && !q.dead && !q.shy && (q.solid == 2.0 || q.hp > 0.0 && !q.solid.t() && (q.foe.is_some() || q.ai.is_some()) && !matches!(q.ai, Some(Ai::Fish1 | Ai::Fish2 | Ai::Dropper))) } // flag 0x200; 2 = heads and pop-up targets of Training
    fn nearest_foe(&self, e: Id, deep: f64, far: f64) -> Option<Id> { // 1002aea0
        let way = |a: f64, b: f64| (a.floor() - b.floor()).abs(); let (x, y, z) = self.at(e); let (mut far, mut best) = (far, None); for &q in &self.ents { if q == e || !self.aimable(q) || way(self.o[q].z, z) >= deep { continue; } let (a, b) = (way(self.o[q].x, x), way(self.o[q].y, y)); let m = i(a.min(b)); let d = a.max(b) + (m >> 2) as f64 + (m >> 3) as f64; if d < far { far = d; best = Some(q); } } best
    }
    /// 1001a9b0, 1002a810: does a power touch this box; spare: only asked, the power goes on (10030290 is not called)
    pub fn power_hit(&mut self, b: Option<Box6>, spare: bool) -> bool {
        if b.is_none() { return false; } if let Some(l) = &mut self.bolt { for k in 0..l.n { if let Some(s) = l.seg.get(k) { if overlap(Some(s.bx), b) { if !spare { l.n = k + 1; } return true; } } } }
        if let Some(r) = self.rings { if overlap(self.boxn(r[0], 1), b) { return true; } }
        let q = self.ents.iter().copied().find(|o| self.o[*o].shot && !self.o[*o].gone && overlap(self.dot(*o), b)); if let (Some(q), false) = (q, spare) { if self.o[q].ai.is_some() { self.flare(q, 0x4009); } else { self.o[q].gone = true; } } /* a burst still hits, and goes with it */ q.is_some()
    }
    pub fn choose_power(&mut self) { // 10012040, before his state is worked out
        let k = self.keys; if self.stat.chime != 0 { self.stat.chime -= 1; if self.stat.chime == 0 { self.sfx(0x14, NOWHERE); } }
        if self.p.state != "power" && !self.dying && self.stat.icon_power.is_none_or(|v| v % 12 == 5) { let old = self.p.weapon; let d = if k.prev { 4 } else { 1 }; if k.prev || k.next || k.weapon { let (p, s) = (&mut self.p, &mut self.stat); s.roll = k.prev as i32; s.chime = 0; loop { p.weapon = (p.weapon + d) % 5; if p.weapon == 0 || s.ammo[p.weapon as usize] != 0 { break; } } if p.weapon != old { s.chime = if p.weapon == 4 { 20 } else { 0 }; self.sfx(0x27, NOWHERE); } } self.stat.goal_power = self.t.s16(0x10055310 + self.p.weapon as u32 * 2); }
        self.panel_tick(); self.boss_tick();
    }
    pub fn use_powers(&mut self) { // every tick: movement of lightning and rings
        if self.p.state != "power" { self.bolt = None; } if self.beaming && self.bolt.is_none() { self.sfx(-0x26, HERO); } self.beaming = self.bolt.is_some(); // 1001a410, and 0x15 at the release in 10015d00: the sound stops with the thing
        if let Some(r) = self.rings { for e in r { let n = self.o[e].i; self.step(e); if self.o[e].i < n { self.rings = None; break; } } } // 1001a390: once through, whatever Hercules does meanwhile
        self.trails.retain_mut(|e| { e.frame += 2; e.frame < 28 });
        let Some(mut l) = self.bolt.take() else { return }; // 1001a5a0: 16 dot pieces that swing after the aim
        self.step(l.reel); if l.a != l.was && !l.seg.is_empty() { let s0 = l.seg[0]; self.trails.push(Trail { frame: 25, seg: l.seg.iter().take(l.n).map(|s| [s.fx + l.x - s0.fx, s.fy + l.y - s0.fy, s.a]).collect() }); } l.was = l.a; // effect 4 (1001a950): what it was hangs in the air for two ticks
        let (mut x, mut y, mut fx, mut fy, mut a) = (l.x, l.y, l.x, l.y, l.a); let mut acc = self.tick << 7; let mut frame = self.o[l.reel].frame; let s1 = self.sine((self.tick & 63) * 16); let z = self.p.z; l.n = l.max; l.seg.clear();
        for k in 0..l.max { let lim = self.t.u16(0x100553a8 + k as u32 * 2); let mut u = l.a - l.bend[k]; u = if u.abs() > lim { u - u.signum() * lim } else { 0 }; l.bend[k] += u; let w = (self.sine(acc) * 36 >> 16) + u / 2; acc += (s1 * 0x7e >> 16) + 0xbc; a -= w; if k > 0 { fy -= self.sine(a - 256) * 2 >> 12; fx += self.sine(a - 512) * 2 >> 12; } /* 100304f0: the picture is put one bend further than the box */
            let (bx, by) = (x as f64, y as f64); l.seg.push(Seg { x, y, fx, fy, a, frame, bx: [bx - 8.0, by - 8.0, z - 16.0, bx + 8.0, by + 24.0, z + 16.0] }); frame += 1; if frame > 20 { frame = 5; } y -= self.sine(a - 256) * 2 >> 12; x += self.sine(a - 512) * 2 >> 12; }
        let left = self.p.left; for k in 0..l.max { if k >= l.n { break; } let q = l.seg[k]; let (x, y) = (q.x as f64, q.y as f64); if self.flags_at(x + if left { -24.0 } else { 24.0 }, y + 24.0, z + 16.0) & 0x201 == 1 { l.n = k + 1; self.twinkle(x + if left { -8.0 } else { 8.0 }, y - 8.0, z - 16.0, 5, 0); } } self.bolt = Some(l);
    }
    pub fn draw_powers(&mut self, out: &mut Vec<Shown>) { // called while the list of things to draw is being made
        if let Some(r) = self.rings { let n = (self.p.frame - 0x15f).min(9).max(0) as u32; let v = self.t.s16(0x100554d8 + n * 2) as f64; for e in r { out.push(Shown::New(Box::new(Ent { place: 1.0, ty: 0x4006, flat: Some([160.0, v]), mix: 1.0, glow: 160.0, ..self.o[e].clone() }))); } }
        let z = self.p.z; let mut arc = |s: [i32; 3], frame: i32, ty: i32| for _ in 0..2 { out.push(Shown::New(Box::new(Ent { ty, place: 0.0, bank: 2, frame, x: s[0] as f64, y: s[1] as f64, z, ang: s[2] as f64, mix: 1.0, glow: 224.0, ..Default::default() }))); }; // light is added, template 10055548, and laid on twice, 100304f0
        for e in &self.trails { for (n, s) in e.seg.iter().enumerate() { arc(*s, e.frame + (n as i32 & 1), 0x2004); } } if let Some(b) = &self.bolt { for s in b.seg.iter().take(b.n) { arc([s.fx, s.fy, s.a], s.frame, 0x4001); } }
    }
    // ---- status panel: two balls that roll to the next picture, and the light in the two bolts (10012040, Hud_Draw 10032bd0) ----
    pub fn panel_tick(&mut self) {
        let s = &mut self.stat; if s.icon_lives.is_none() { s.icon_lives = Some(0x7d); s.goal_lives = 0x7d; s.up_lives = 0; s.wait = 100; s.icon_power = Some(0xb9); s.goal_power = 0xb9; s.had = s.lives; }
        if s.lives > s.had { s.gained = 1; if s.wait > 10 { s.wait = 10; } } s.had = s.lives;
        s.wait -= 1; if s.wait == 0 { s.wait = 127; if s.gained == 0 && s.goal_lives != 0x7d { s.goal_lives = 0x7d; s.up_lives = 0; } else { s.goal_lives = self.t.s16(0x10055330 + s.lives.min(9).max(0) as u32 * 2); s.up_lives = 1; s.gained = 0; } } // the face and the number of lives take turns
        let turn = |at: i32, goal: i32, up: bool| { let at = at + if up { 1 } else { -1 }; if at % 12 != 0 { at } else if up { goal - 5 } else { goal + 6 } }; let v = s.icon_lives.unwrap(); if self.tick & 1 != 0 && v != s.goal_lives { s.icon_lives = Some(turn(v, s.goal_lives, s.up_lives != 0)); }
        let v = s.icon_power.unwrap_or(0xb9); if v != s.goal_power { s.icon_power = Some(turn(v, s.goal_power, s.roll != 0)); }
        s.gauge = fill(s.gauge, if self.p.weapon != 0 { s.ammo[self.p.weapon as usize] } else { 255 }); // no power chosen: the bolt is lit
    }
    pub fn icon(&self, at: i32) -> [i32; 2] { let a = (0x1005dd80 + at * 2) as u32; [self.t.byte(a) * 24, self.t.byte(a + 1) * 24 + 56] }
    // ---- bar of a boss: slides in, fills, falls, waits 25 ticks and slides out (10012040); boss.fade = Hades' bar, which fades in and out instead ----
    pub fn boss_tick(&mut self) {
        let Some(b) = &mut self.boss else { return }; if b.bar == "gone" { return; } if b.bar.is_empty() { b.bar = if b.fade { "dawn" } else { "in" }; b.x = if b.fade { 208.0 } else { 328.0 }; b.light = if b.fade { -4 } else { 128 }; b.shown = 0.0; b.goal = 0.0; b.hold = 25; }
        if b.bar == "in" { b.x -= 8.0; if b.x <= 208.0 { b.x = 208.0; b.bar = "on"; b.health = 255.0; b.goal = 255.0; } } else if b.bar == "dawn" { b.light += 4; if b.light > 128 { b.light = 128; b.bar = "on"; b.health = 255.0; b.goal = 255.0; } }
        else if b.bar == "on" { b.goal = js::round(b.health).max(0.0); if b.goal == 0.0 && b.shown == 0.0 { b.bar = "out"; } } else if b.fade { b.light -= 8; if b.light < 1 { b.bar = "gone"; } } else if b.hold != 0 { b.hold -= 1; } else { b.x += 8.0; if b.x > 328.0 { b.bar = "gone"; } }
    }
    pub fn boss_bar(&self, px: &mut [u8]) { // end of 10032bd0
        let Some(b) = &self.boss else { return }; if b.bar.is_empty() || b.bar == "gone" || b.light == 0 { return; } let n = 63.min(i(b.shown) >> 2); let mut l = vec![[-20, 0, 0xa0, 0x50, 36, 16], [48, 0, 200, 0x50, 36, 16], [0, 3, 0x18, 0x28, 64, 13]]; for x in 0..64 { l.push([x, 6, x % 24, if x < n { 0x28 } else { 0x30 }, 1, 6]); } let (light, blend) = (&self.pal.light, &self.pal.blend); let bx = i(b.x);
        let back = 128 - ((128 - b.light) * (128 - b.light) >> 7); let front = b.light * b.light >> 7; let lit = |r: i32, c: i32| light.or0((r * 256 + c) as usize) as usize;
        l.reverse(); if hd::on() { let l: Vec<_> = l.iter().map(|&[x, y, u, v, w, h]| [bx + x, 208 + y, u, v, w, h]).collect(); for o in if b.light > 127 { vec![hd::SOLID] } else { vec![hd::Op { mix: 2, light: front }, hd::Op { mix: 1, light: back }] } { hd::parts(&self.panel, &self.pal.rgb, &l, o); } }
        for [x, y, u, v, w, h] in l { for j in 0..h { for k in 0..w { let c = self.panel.or0(((v + j) * 256 + u + k) as usize) as i32; let xx = bx + x + k; let q = ((208 + y + j) * 320 + xx) as usize; if c != 0 && xx < 320 { px[q] = if b.light > 127 { c as u8 } else { blend.or0(65536 + lit(back, c) * 256 + blend.or0(131072 + lit(front, c) * 256 + px[q] as usize) as usize) }; } } } }
    }
}
