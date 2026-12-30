//! Training, Forest and Thebes: the goats, the second kind of thug, crumbs of floor slabs, checkpoint, exit, sparkles, the letters of the name, the lights of Thebes, broken blocks.
//! Handlers and tables are those of ENG1.DLL; the address of each handler stands at its method.
use super::*;

fn crumbs_of(l: i32) -> u32 { match l { 1 => 0x10066d68, 3 => 0x1004dce8, 5 => 0x10060268, _ => 0 } } // sounds and models of broken stone, 10071714
/// The letters of his name come down over the picture when one is found (10012620, 10012790)
#[derive(Clone)]
pub struct Word { pub wait: i32, pub letter: i32, pub hold: i32, pub y: [i32; 8], pub delay: [i32; 8], pub goal: i32, pub e: Id }

impl Play {
    // ---- goats: actor 0x25 (1000f430, 1000f4f0, choices 1000f770). They walk about and change lanes ----
    pub fn goat_start(&mut self, e: Id) { let glow = 96.0 + rand(128) as f64; let dir = rand(2) != 0; let v = some(0xc00, 512); let g = (0x8000 + rand(0x2000)) as f64 / F; let q = &mut self.o[e]; q.ai = Some(Ai::Goat); q.st = 0.0; q.on = true; q.always = true; q.glow = glow; q.pace = 1.0; q.dir = dir; q.flip = dir; q.turns = 4.0; q.near = true; q.my = Some([0.0, v, g, 0.0]); self.settle(e); self.set_anim(e, 0); }
    pub fn goat(&mut self, e: Id) {
        if self.unborn(e) { return; } let ox = self.o[e].x; let row = (i(self.o[e].z + 64.0) & 0xf80) as f64; self.pair_step(e); self.stride3(e); let (x, y, z) = self.at(e); let (st, goal, dir) = (self.o[e].st, self.o[e].goal, self.o[e].dir);
        let turn = |g: &mut Self, n: i32| { let q = &mut g.o[e]; q.z = q.goal; q.dir = !q.dir; g.set_anim(e, n); g.o[e].st = 0.0; };
        if st == 1.0 || st == 11.0 { if z < goal { if self.flags_at(x, y, row) & 0x20 != 0 { self.o[e].goal -= 128.0; } else { turn(self, 21); } } }
        else if st == 2.0 || st == 12.0 { if z > goal { if self.flags_at(x, y, row) & 0x10 != 0 { self.o[e].goal += 128.0; } else { turn(self, 15); } } }
        else if st != 3.0 { if self.flags_at(x + if dir { -24.0 } else { 24.0 }, y - 16.0, row) & 3 != 0 { self.set_anim(e, 9); } else if self.flags_at(x, y, row) & 0xc0 != 0 { self.set_anim(e, 27); } }
        self.o[e].cast = 8.0; if !self.follow1(e, ox) { self.bounce(e, false); self.o[e].cast = 9.0; } let q = &mut self.o[e]; q.flip = q.dir; if q.y > 1264.0 || (q.x - self.cam.x).abs() > 1280.0 { self.rest(e); }
    }
    pub fn goat_think(&mut self, e: Id) {
        let q = &mut self.o[e]; if q.st != 5.0 { q.st = 0.0; } if (q.x - q.hx).abs() > 2048.0 { return self.set_anim(e, 9); } let (x, y, z) = self.at(e); let f = self.flags_at(x, y, (i(z + 64.0) & 0xf80) as f64); let base = (i(z.floor()) & 0x7f80) as f64; let dir = self.o[e].dir;
        if !dir && f & 0x10 != 0 { self.o[e].goal = base + 128.0; self.set_anim(e, 12); self.o[e].st = 2.0; return; } if dir && f & 0x20 != 0 { self.o[e].goal = base - 128.0; self.set_anim(e, 18); self.o[e].st = 1.0; return; }
        if self.o[e].turns.t() { self.o[e].turns -= 1.0; return; } self.o[e].turns = (rand(4) + 4) as f64; if self.o[e].st == 5.0 || self.o[e].st == 6.0 { return self.set_anim(e, 40); } let n = [31, 32, 33, 27].get(rand(12) as usize).copied().unwrap_or(38); self.set_anim(e, n);
    }
    // ---- the second kind of thug, actor 0x27: he keeps his distance and shoots (choices 10001910, arrow 10001d50 and 10001d80) ----
    pub fn archer_think(&mut self, e: Id) { self.archer_choice(e); let q = &mut self.o[e]; if q.st != 5.0 { q.flip = q.dir; } }
    fn archer_choice(&mut self, e: Id) {
        let q = &self.o[e]; let (x, y, z, dir, st) = (q.x, q.y, q.z, q.dir, q.st); if st == 5.0 { let f = self.frame_of(q.bank, q.frame); let (ox, oy) = f.map_or((0.0, 0.0), |f| (if dir { -f.ox } else { f.ox } as f64, f.oy as f64)); self.object(0x4027, x + ox, y + oy, z, |a| { a.ai = Some(Ai::Arrow); a.still = true; a.a = 0; a.frame = 0xa3; a.dir = dir; a.flip = dir; }); return; }
        if st == 9.0 { let at = |d: f64| { let f = self.floor(x + d, y, z); [f.down.unwrap_or(32767.0), f.up.unwrap_or(32767.0)] }; let (l, r) = (at(-64.0), at(64.0)); let none = |v: [f64; 2]| v == [0.0, 0.0]; if none(if dir { r } else { l }) { return; } if none(if dir { l } else { r }) { self.o[e].dir = !dir; return; } let (a, b) = (l[0].min(l[1]), r[0].min(r[1])); if a.min(b) < 32767.0 { self.o[e].dir = b <= a; } return; }
        if st > 2.0 { return; } let dx = (x - self.p.x / F).floor(); let a = dx.abs(); let n = if self.dying { 999 } else if (z - self.p.z).abs() > 16.0 { 99 } else { self.attackers() };
        if a > 96.0 && rand(9) == 0 { return self.set_anim(e, 0); } if dx < 128.0 && self.ahead(e, -48.0) & 0xc2 != 0 { let n = if rand(2) != 0 { 9 } else { 12 }; return self.set_anim(e, n); }
        if if dx < 0.0 { dir } else { !dir } { return self.set_anim(e, if a < 20.0 { 22 } else { 1 }); } if a < 76.0 { return self.set_anim(e, 22); } let anim = self.o[e].anim; if a > 127.0 { return self.set_anim(e, if anim == 4.0 || anim == 5.0 { 5 } else { 4 }); }
        if rand(6) == 0 { return self.set_anim(e, 4); } if n < 2 { let n = if rand(8) == 0 { 22 } else if rand(6) != 0 { 9 } else { 0 }; return self.set_anim(e, n); } let n = if rand(8) != 0 { 0 } else { 22 }; self.set_anim(e, n);
    }
    pub fn blaze(&mut self, e: Id) { if self.pair_step(e) { self.o[e].gone = true; } } // the flash of the blow that ends Nessus, actor 0x54 (1000c8c0)
    pub fn cinder(&mut self, e: Id) { self.step(e); let (x, _, z) = self.at(e); if self.o[e].dead { self.o[e].gone = true; } else if (i(z) ^ i(self.p.z)) & !15 == 0 && (i(x) ^ self.p.px() as i32) & !15 == 0 && overlap(self.body(0), self.box0(e)) { self.hurt(0x10, x, 0); } } // sparks of the burning man, effect 0x2a of Thebes (10033d70, 10033db0)
    pub fn arrow(&mut self, e: Id) { let q = &mut self.o[e]; q.x += if q.dir { -11.0 } else { 11.0 }; let x = q.x; if overlap(self.body(0), self.dot(e)) { self.hurt(3, x, 0); self.o[e].gone = true; } if self.off(e, 64.0, 64.0) { self.o[e].gone = true; } }
    // ---- crumbs of broken stone: objects 0x4024 (100102c0) and 0x4023 (1000fe60), made by 1000ff70 and 10010120 ----
    pub fn crumbs(&mut self, e: Id, wide: i32, slow: bool) {
        let t = crumbs_of(self.level); let n = rand(11) + 8; if t == 0 { return; } for _ in 0..n { let (v, w, u) = (some(0x800, 512), some(0x100, 256), some(0x100, 512)); let (x, y, z) = self.at(e); let x = x + (rand(wide * 2) - wide) as f64; let frame = self.t.u16(t + 6 + rand(2) as u32 * 2); let size = (rand(if slow { 160 } else { 128 } - n * 3) - n * 3 + 64) as f64 / 256.0; let dir = rand(2) != 0;
            let mx = [u, u, (0x1000 + rand(0x1000)) as f64 / F, 0.0]; let my = [if slow { v / 8.0 } else { v }, v, 0.0, (0x4000 + rand(0x2000)) as f64 / F]; let mz = [w, w, (0x1000 + rand(0x1000)) as f64 / F, 0.0]; self.object(0x4024, x, y, z, |c| { c.still = true; c.bank = 0; c.a = 0; c.ai = Some(Ai::Crumb); c.frame = frame; c.size = size; c.dir = dir; c.near = true; c.up = true; c.knocks = 0.0; c.mx = Some(mx); c.my = Some(my); c.mz = Some(mz); }); }
    }
    pub fn crumb(&mut self, e: Id) {
        let q = &mut self.o[e]; q.ax = (1024 - (i(q.z * 8.0) & 1023)) as f64; q.ay = (1024 - (i(q.x * 8.0) & 1023)) as f64; let n = self.bounce(e, true); if n & 2 != 0 { self.o[e].gone = true; return; } if n & 1 != 0 && self.o[e].knocks < (rand(2) + 1) as f64 { let s = self.t.u16(crumbs_of(self.level) + 2 + rand(2) as u32 * 2) | 0xc000; self.sfx(s, e); self.o[e].knocks += 1.0; } if self.o[e].z < -256.0 || self.o[e].y > 1408.0 || self.off(e, 128.0, 400.0) { self.o[e].gone = true; }
    }
    pub fn slab_piece(&mut self, e: Id) { // a third of the slab falls and bursts
        let q = &mut self.o[e]; q.ax = or(q.ax, 0.0) + q.sx; q.az = or(q.az, 0.0) + q.sz; q.y += 32.0; if let Some(w) = &mut q.was { w[1] += 32.0; } let n = self.bounce(e, true); let q = &mut self.o[e]; q.y -= 32.0; if n & 1 == 0 { if q.y > 4096.0 { q.gone = true; } return; } q.y += 32.0; self.crumbs(e, 16, false); let s = self.t.u16(crumbs_of(self.level)) | 0xc000; self.sfx(s, e); let (x, y, z) = self.at(e); self.effect(x, y - 32.0, z - 32.0, 0x27); let x = x + rand(32) as f64 - 16.0; let y = y - 16.0 - rand(32) as f64; let w = rand(10) + 10; self.late(x, y, z - 32.0, w as f64); self.o[e].gone = true;
    }
    pub fn break_stone(&mut self, b: Id) { // 10025190: a thrown block of Thebes
        let (bx, by, bz) = self.at(b); self.effect(bx, by - 32.0, bz, 0x27); self.sfx(0xc150, b); let n = rand(8) + 24; let ax = |m, s, g: i32, r| { let v = some(m, s); [v, v, (g + rand(r)) as f64 / F, 0.0] };
        for k in 0..n { let v = some(0xa00, 512); let x = bx + (rand(128) - 64) as f64; let y = by - (rand(128) - 64).max(0) as f64; let z = bz + (rand(96) - 48) as f64; let frame = 9 + rand(2); let size = (rand(128) - n * 2 + 144 >> if k > 24 { 1 } else { 0 }) as f64 / 256.0; let near = rand(2) != 0; let mx = ax(0x100, 512, 0x1000, 0x1000); let my = [v, v, 0.0, (0x6000 + rand(0x1000)) as f64 / F]; let mz = ax(0x200, 256, 0x2000, 0x1000); self.splinter(x, y, z, frame, size, |e| { e.near = near; e.mx = Some(mx); e.my = Some(my); e.mz = Some(mz); }); }
    }
    /// Effect 0x27 with a delay, 10001e00 and 10001e30
    pub fn late(&mut self, x: f64, y: f64, z: f64, wait: f64) { self.effect(x, y, z, 0x27); if let Some(q) = self.fx.last() { let q = &mut self.o[*q]; q.ai = Some(Ai::Puff); q.wait = wait; q.hide = true; } }
    pub fn puff(&mut self, e: Id) { let q = &mut self.o[e]; if q.wait.t() { q.wait -= 1.0; return; } q.hide = false; self.step(e); }
    // ---- sparkles, effect 0x10 (10012a10, 10012b00): kind 0 stays, 1 to 4 fall, 5 flies to Hercules ----
    /// a: another script than the usual one, 0 = none
    pub fn twinkle(&mut self, x: f64, y: f64, z: f64, kind: i32, a: u32) { let a = if a != 0 { a } else { [0x100535a8, 0x100535b0, 0x100535b0, 0x100535b0, 0x100535b0, 0x100535b8][kind as usize] }; let vy = if kind == 5 { if rand(2) != 0 { 1.0 } else { -1.0 } } else { kind as f64 }; let ang = rand(1024) as f64; self.make_fx(Ent { x, y, z, a, bank: 2, left: 0.0, temp: true, ty: 0x2010, ai: Some(Ai::Glitter), kind: kind as f64, vy, n: 0.0, mix: 1.0, glow: 128.0, ang, ..Default::default() }); }
    pub fn glitter(&mut self, e: Id) { let hx = self.p.x / F; let q = &mut self.o[e]; q.y += q.vy; if q.kind == 5.0 { q.x += if q.x < hx { 2.0 } else { -2.0 }; } q.n += 1.0; q.ang += 4.0; q.x += match i(q.n) & 15 { 2 => 2.0, 4 => 1.0, 10 => -2.0, 12 => -1.0, _ => 0.0 }; q.glow -= if q.glow < 13.0 { q.glow } else { 12.0 }; self.step(e); }
    pub fn spot(&self, e: Id) -> [f64; 2] { let q = &self.o[e]; match self.frame_of(q.bank, q.frame) { Some(f) => [q.x + if q.flip { -f.ox } else { f.ox } as f64, q.y + f.oy as f64], None => [q.x, q.y] } } // 10031000
    pub fn sign9(&mut self, e: Id) { // checkpoint 0x400a to 0x4011 (10013990, 100139f0): it hovers, and rises when it is the one in use
        if self.again(e, 320.0) { let q = &mut self.o[e]; q.y = q.hy; q.n = 0.0; q.i = 0; q.left = 0.0; } // made anew on the ground
        let (x, y, z) = self.at(e); let f = self.map_floor(x.floor(), y.floor(), z).down.unwrap_or(0.0); let q = &mut self.o[e]; if q.check != self.checkpoint as f64 { q.n = if q.n.t() { q.n } else { 1.0 } + 4.0; q.y += (8.0 * js::cos((i(q.n) & 255) as f64 * std::f64::consts::PI / 128.0)).floor() + f - 16.0; return; }
        let [x, y] = self.spot(e); let t = |g: &mut Self, r: i32, k: i32| { let a = x + rand(r) as f64; let b = y + rand(r) as f64; g.twinkle(a, b, z, k, 0); }; t(self, 5, 2); if self.tick & 1 != 0 { t(self, 2, 0); t(self, 5, 1); } self.o[e].y += if f > 50.0 { 1.0 } else if f < 50.0 { -1.0 } else { 0.0 };
    }
    /// Left behind it is taken away (1002a9e0) and made anew near the picture (10026480, stir)
    pub fn again(&mut self, e: Id, dx: f64) -> bool { if self.o[e].remade { self.o[e].remade = false; return true; } if self.off(e, dx, f64::NAN) { self.o[e].anew = true; } self.o[e].anew }
    pub fn gateway(&mut self, e: Id, met: bool) { // exit 0x200a (10013840, 10013880)
        if !self.o[e].temp && self.again(e, 320.0) { let q = &mut self.o[e]; q.i = 0; q.left = 0.0; } if !self.reached.is_empty() { return; }
        let [x, y] = self.spot(e); if met { self.reached = "exit"; self.sfx(0x4012, NOWHERE); let q = &mut self.o[e]; q.a = 0x10053600; q.i = 0; q.left = 0.0; q.mix = 1.0; q.glow = 128.0; q.temp = true; } /* temp: its burst ends with -6 and it is gone */ if self.tick & 1 != 0 { let z = self.o[e].z; self.twinkle(x, y + 8.0, z, 0, 0); }
    }
    pub fn swap(&mut self, e: Id) { // 10012c00: what he cannot use any more becomes health when it is made again off the screen
        let s = &self.stat; let q = &mut self.o[e]; if q.own_pick.is_nan() { q.own_pick = q.pick; q.own_a = q.a; } let k = q.own_pick; if k != 18.0 && k != 2.0 || (q.x - self.cam.x).abs() <= 192.0 { return; } let full = if k == 2.0 { s.max == 255 } else { s.lives >= 9 }; let n = if full { 19.0 } else { k }; if n != q.pick { q.pick = n; q.a = if full { 0x10053550 } else { q.own_a }; q.i = i(q.x + q.y) >> 1 & 7; q.left = 0.0; }
    }
    pub fn name(&mut self, letter: i32) { let a = self.t.u32(0x100537e0 + letter as u32 * 4); let e = self.o.add(Ent { a, left: 0.0, ..Default::default() }); self.word = Some(Word { wait: 142, letter, hold: 60, y: [0; 8], delay: std::array::from_fn(|n| n as i32 * 4), goal: 70, e }); }
    pub fn name_tick(&mut self) {
        let Some(mut w) = self.word.take() else { return }; w.wait -= 1; if w.wait < 1 { if w.goal != 0 { w.goal = 0; w.wait = 100; w.delay = std::array::from_fn(|n| n as i32 * 4); } else { return; } }
        for n in 0..8 { if w.delay[n] != 0 { w.delay[n] -= 1; if w.delay[n] == 0 { self.sfx(13, NOWHERE); } } else { w.y[n] += (w.goal - w.y[n]).min(6).max(-6); } } self.step(w.e); if w.hold != 0 { w.hold -= 1; } else if self.o[w.e].bank == 2 { let q = &mut self.o[w.e]; q.i = 0; q.left = 0.0; } self.word = Some(w); // after 60 ticks it turns to the end and stands still
    }
    pub fn name_draw(&self, px: &mut [u8]) {
        let Some(w) = &self.word else { return }; let (light, blend) = (&self.pal.light, &self.pal.blend); let q = &self.o[w.e]; for n in 0..8usize { if w.y[n] == 0 { continue; } let own = self.stat.letters >> n & 1 != 0; let turns = n as i32 == w.letter && q.frame > 0; let Some(f) = self.frame_of(if turns && q.bank != 0 { q.bank } else { 2 }, if turns { q.frame } else { self.t.u16(0x10052b70 + n as u32 * 4) }) else { continue }; let x0 = self.t.s16(0x10052b52 + n as u32 * 4);
            for t in f.tiles.iter().rev() { let Some(tex) = &t.tex else { continue }; if hd::on() { let m = hd::pic(tex, &self.pal.rgb); hd::draw(|c| c.part(&m, [x0 + t.x, w.y[n] + t.y, t.u, t.v, t.w, t.h], false, if own { hd::SOLID } else { hd::Op { mix: 3, light: 128 } })); } for v in 0..t.h { for u in 0..t.w { let (x, y) = (x0 + t.x + u, w.y[n] + t.y + v); let c = tex.px.get(((t.v + v) * tex.w + t.u + u) as usize).copied().unwrap_or(0); if c != 0 && (0..320).contains(&x) && (0..240).contains(&y) { let q = (y * 320 + x) as usize; px[q] = if own { c } else { blend.or0(3 * 65536 + light.or0(128 * 256 + c as usize) as usize * 256 + px[q] as usize) }; } } } } }
    }
}
