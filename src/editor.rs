//! The level editor (F4 in a level): moves, adds and removes the things of things.txt with mouse and keys. Training, Forest and Thebes are shown as in the game; the running levels from above, the others as a plain map from the side.
use crate::data::Res;
use crate::folder::{placed, Kinds, Things};
use crate::hd;
use crate::menu::Flow;
use crate::play::Play;
use crate::run::{map::RunMap, run_dir};
use crate::ui::{dot, small, small_lines, GOLD, GREY, WHITE};
use std::collections::{BTreeSet, HashSet};

const HELP: [&str; 9] = ["Mouse: click a thing to choose it, drag to move it. The wheel and the arrows move the view, faster with Shift.", "Tab: next thing. With Ctrl the arrows move the chosen thing by one dot.", "Page Up, Page Down: the thing goes away from you or comes near; in the running levels it goes up or down.", "Comma, Period: another kind of thing. The kinds are those this level had in the original.", "N: a new thing like the chosen one, at the mouse. Delete: takes the chosen one away. U: undo.", "Home, End: look into another lane; in the running levels, another way.", "Enter: play the level with the changes. S: save. Escape: back to the game.", "Saved levels go into the mod that is on, or into a new one. The folder data is never changed.", "F1 closes this help."];
/// What a key has done
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Done { Stay, /** back to the game */ Close, /** the settings have changed: a new mod is on */ Saved }
enum Look { Side(Box<Play>), Above(Box<RunMap>), Plain }
/// ways: the things now; saved: those in the file; played: those of the level that waits; hold: mouse to thing while one is dragged
pub struct Editor { level: i32, difficulty: i32, dir: String, kinds: Kinds, known: Vec<i32>, look: Look, pub ways: Things, saved: Things, played: Things, undo: Vec<Things>, pub way: usize, pub pick: Option<usize>, hold: Option<[f64; 2]>, before: Option<Things>, mouse: [f64; 2], x: f64, y: f64, z: f64, down: HashSet<String>, sure: bool, help: bool, pub note: String }

impl Editor {
    pub fn open(f: &Flow) -> Res<Editor> {
        let l = f.level; if f.play.is_none() || f.demo() { return Err("The editor opens in a level.".into()); } let a = &f.files.arc; let dir = format!("O:\\{}\\", run_dir(l).unwrap_or(crate::data::level_dir(l)));
        let mut ways = a.things(&dir)?.ok_or("The editor needs the folder data: start hercules --unpack.")?; let map = a.get(&(dir.clone() + "MAP_PSX.BIN"))?; let old = placed(&map)?; let mut saved = a.source().map_or(Ok(ways.clone()), |s| s.saved(&dir))?; for w in [&mut ways, &mut saved] { if w.len() < old.len() { w.resize(old.len(), vec![]); } }
        let kinds = Kinds::new(&f.files.eng1, f.files.eng3.as_ref(), l).ok_or("No tables for this level")?; let known: BTreeSet<i32> = old.iter().chain(&ways).flatten().map(|q| q[3]).collect(); let look = if run_dir(l).is_some() { Look::Above(Box::new(RunMap::new(map)?)) } else { Look::Plain };
        let first = ways.iter().flatten().min_by_key(|q| q[0]).copied().unwrap_or([160, 500, 0, 0]); let mut e = Editor { level: l, difficulty: f.difficulty, dir, kinds, known: known.into_iter().collect(), look, played: ways.clone(), saved, ways, undo: vec![], way: 0, pick: None, hold: None, before: None, mouse: [160.0, 110.0], x: first[0] as f64, y: 500.0, z: 0.0, down: HashSet::new(), sure: false, help: false, note: "F1 shows the keys.".into() };
        if [1, 3, 5].contains(&l) { e.build(f)?; } if let Some((w, p)) = f.play.as_ref().and_then(|p| p.eye()) { e.way = w.min(e.ways.len() - 1); [e.x, e.y, e.z] = p; } e.bound(); if e.look_side() { e.see(); } Ok(e)
    }
    fn build(&mut self, f: &Flow) -> Res<()> { self.look = Look::Side(Box::new(Play::new(&f.files.arc, &f.files.eng1, self.level, self.difficulty)?)); Ok(()) }
    fn look_side(&self) -> bool { matches!(self.look, Look::Side(_)) }
    fn running(&self) -> bool { matches!(self.look, Look::Above(_)) }
    /// Dots of the level in one dot of the map
    fn scale(&self) -> f64 { if self.running() { 8.0 } else { 4.0 } }
    pub fn dirty(&self) -> bool { self.ways != self.saved }
    /// The numbers of a running level go below 0; the file has them as 65536 less
    fn value(&self, v: i32) -> f64 { if self.running() { v as i16 as f64 } else { v as f64 } }
    fn store(&self, v: f64) -> i32 { let v = v.round() as i32; if self.running() { v.clamp(-32768, 32767) & 0xffff } else { v.clamp(0, 32767) } }
    /// Where a thing is seen, and how many dots of the level one dot is there; None: behind the eye
    pub fn spot(&mut self, q: [i32; 4]) -> Option<([f64; 2], f64)> {
        let o = self.kinds.off(q[3]).map(f64::from); let (x, y, z) = (q[0] as f64 + o[0], self.value(q[1]) + o[1], self.value(q[2]) + o[2]); let k = self.scale(); let (cx, cy) = (self.x, self.y); let v = if self.running() { z } else { y };
        if let Look::Side(g) = &mut self.look { if !g.r.ready || (x - cx).abs() > 700.0 { return None; } let c = g.r.cam; let far = z - c.z; let flat = ([160.0 + (x - cx) * 320.0 / far, c.cy + (y - cy) * 320.0 / far], far / 320.0);
            let p = g.r.project(x, y, z); return if p[2] > 32.0 && (p[0] - flat.0[0]).abs().max((p[1] - flat.0[1]).abs()) < 200.0 { Some(([p[0], p[1]], p[2] / 320.0)) } else if far > 32.0 { Some(flat) } else { None }; } // in the air, away from all paths, the map does not say which piece of the path counts
        Some(([160.0 + (x - cx) / k, 110.0 + (v - cy) / k], k))
    }
    fn chosen(&self) -> Option<[i32; 4]> { self.ways.get(self.way)?.get(self.pick?).copied() }
    fn set(&mut self, q: [i32; 4]) { if let (Some(w), Some(i)) = (self.ways.get_mut(self.way), self.pick) { if let Some(p) = w.get_mut(i) { *p = q; } } }
    /// Moves a thing until it is seen at a place; several steps, for paths may be bent
    fn aim(&mut self, mut q: [i32; 4], to: [f64; 2]) -> [i32; 4] {
        let axis = if self.running() { 2 } else { 1 }; for _ in 0..6 { let Some((p, k)) = self.spot(q) else { break }; let (dx, dy) = ((to[0] - p[0]) * k, (to[1] - p[1]) * k); if dx.abs() < 0.5 && dy.abs() < 0.5 { break; } q[0] = (q[0] as f64 + dx).round().clamp(0.0, 65535.0) as i32; q[axis] = self.store(self.value(q[axis]) + dy); } q
    }
    /// After a change: `was` can be had back, and the level is made anew with the things where they are now
    fn changed(&mut self, was: Things, f: &Flow) { if was == self.ways { return; } self.undo.push(was); self.apply(f); }
    fn apply(&mut self, f: &Flow) {
        self.sure = false; if let Some(s) = f.files.arc.source() { s.sketch(&self.dir, if self.dirty() { Some(self.ways.clone()) } else { None }); } if self.pick.is_some_and(|i| i >= self.ways[self.way].len()) { self.pick = None; }
        if self.look_side() { if let Err(e) = self.build(f) { self.note = e; } else { self.see(); } }
    }
    /// The picture of the level, in its own colours; None: it is drawn as a map
    fn see(&mut self) -> Option<Vec<u8>> { let (x, y, z) = (self.x, self.y, self.z); if let Look::Side(g) = &mut self.look { Some(g.survey(x, y, z)) } else { None } }
    fn bound(&mut self) {
        if let Look::Side(g) = &self.look { let a = &g.map.areas[0]; self.x = self.x.clamp(160.0, a.w as f64 * 64.0 - 160.0); self.y = self.y.clamp(124.0, a.h as f64 * 64.0 - 64.0); self.z = self.z.clamp(0.0, (a.rows - 1) as f64 * 128.0); }
        else { self.x = self.x.clamp(0.0, 65535.0); self.y = if self.running() { 0.0 } else { self.y.clamp(0.0, 4096.0) }; }
    }
    fn show(&mut self) { if let Some(q) = self.chosen() { self.x = q[0] as f64; if !self.running() { self.y = q[1] as f64; } self.bound(); } }

    pub fn release(&mut self, c: &str) { self.down.remove(c); }
    pub fn away(&mut self) { self.down.clear(); self.hold = None; }
    pub fn key(&mut self, c: &str, repeat: bool, shift: bool, ctrl: bool, f: &mut Flow) -> Done {
        if c == "F1" { if !repeat { self.help = !self.help; } return Done::Stay; } if self.help { if c == "Escape" && !repeat { self.help = false; } return Done::Stay; } if self.hold.is_some() { return Done::Stay; }
        if let ("ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown", false) = (c, ctrl) { self.down.insert(c.into()); return Done::Stay; } let was = self.ways.clone(); let n = self.ways[self.way].len(); if !matches!(c, "Escape") { self.note.clear(); }
        match c {
            "Escape" if !repeat => { if self.dirty() { if !self.sure { self.sure = true; self.note = "Not saved. S saves; Escape once more throws the changes away.".into(); return Done::Stay; } self.ways = self.saved.clone(); if let Some(s) = f.files.arc.source() { s.sketch(&self.dir, None); } } if self.ways != self.played { self.start(f); } return Done::Close; }
            "Enter" | "NumpadEnter" if !repeat => { self.start(f); return Done::Close; }
            "KeyS" if !repeat => return self.save(f),
            "KeyU" => if let Some(w) = self.undo.pop() { self.ways = w; self.apply(f); } else { self.note = "Nothing to undo.".into(); },
            "Tab" if n > 0 => { self.pick = Some(match self.pick { Some(i) => if shift { (i + n - 1) % n } else { (i + 1) % n }, None => 0 }); self.show(); }
            "Delete" => if let Some(i) = self.pick.take() { self.ways[self.way].remove(i); self.changed(was, f); },
            "KeyN" if !repeat => { let Some(kind) = self.chosen().map(|q| q[3]).or(self.known.first().copied()) else { self.note = "This level has no things to copy.".into(); return Done::Stay; }; let q = self.chosen().unwrap_or([self.x as i32, self.store(self.y), self.store(self.z), kind]); let q = self.aim([self.x as i32, q[1], q[2], kind], self.mouse); self.ways[self.way].push(q); self.pick = Some(n); self.changed(was, f); }
            "Comma" | "Period" => if let Some(mut q) = self.chosen() { let k = self.known.len(); let i = self.known.iter().position(|v| *v == q[3]).unwrap_or(0); q[3] = self.known[if c == "Comma" { i + k - 1 } else { i + 1 } % k]; self.set(q); self.changed(was, f); },
            "PageUp" | "PageDown" | "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" => if let Some(mut q) = self.chosen() {
                let (a, d) = match (c, self.running()) { ("ArrowLeft", _) => (0, -1.0), ("ArrowRight", _) => (0, 1.0), ("ArrowUp", r) => (1 + r as usize, -1.0), ("ArrowDown", r) => (1 + r as usize, 1.0), ("PageUp", true) => (1, -8.0), (_, true) => (1, 8.0), ("PageUp", _) => (2, 8.0), _ => (2, -8.0) };
                q[a] = if a == 0 { (q[0] + d as i32).clamp(0, 65535) } else { self.store(self.value(q[a]) + d) }; self.set(q); self.changed(was, f); },
            "Home" | "End" => { let up = c == "Home"; if self.running() { let n = self.ways.len(); self.way = if up { self.way + n - 1 } else { self.way + 1 } % n; self.pick = None; if let Some(q) = self.ways[self.way].first() { self.x = q[0] as f64; } } else { self.z += if up { 128.0 } else { -128.0 }; } self.bound(); }
            _ => {}
        }
        Done::Stay
    }
    fn start(&mut self, f: &mut Flow) { if let Err(e) = f.begin(self.level, "") { f.note = e; } }
    fn save(&mut self, f: &mut Flow) -> Done {
        if !self.dirty() { self.note = "Nothing has changed.".into(); return Done::Stay; } let Some(s) = f.files.arc.source() else { return Done::Stay };
        match s.keep(&self.dir, &self.kinds.text(&self.ways)) { Err(e) => { self.note = e; Done::Stay } Ok(m) => { s.sketch(&self.dir, None); self.saved = self.ways.clone(); let name = m.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(); self.note = format!("Saved in mods\\{name}"); if f.config.extra == name { return Done::Stay; } if !f.mods.contains(&name) { f.mods.push(name.clone()); } f.config.extra = name; hd::extra(Some(m)); Done::Saved } }
    }
    pub fn wheel(&mut self, d: f64) { self.x -= d * 32.0 * if self.running() { 4.0 } else { 1.0 }; self.bound(); }
    /// The mouse, in dots of 320 x 240
    pub fn point(&mut self, to: [f64; 2]) { self.mouse = to; if let (Some(h), Some(q)) = (self.hold, self.chosen()) { let q = self.aim(q, [to[0] + h[0], to[1] + h[1]]); self.set(q); } }
    pub fn press(&mut self) {
        if self.help { self.help = false; return; } let m = self.mouse; let mut best = (12.0, None, [0.0; 2]); for i in 0..self.ways[self.way].len() { let q = self.ways[self.way][i]; let Some((p, _)) = self.spot(q) else { continue }; let d = (p[0] - m[0]).hypot(p[1] - m[1]) - if self.pick == Some(i) { 2.0 } else { 0.0 }; if d < best.0 { best = (d, Some(i), [p[0] - m[0], p[1] - m[1]]); } }
        self.pick = best.1; self.note.clear(); if best.1.is_some() { self.hold = Some(best.2); self.before = Some(self.ways.clone()); }
    }
    pub fn let_go(&mut self, f: &Flow) { if self.hold.take().is_some() { if let Some(w) = self.before.take() { self.changed(w, f); } } }
    /// Once in every tick: the arrows that are held
    pub fn tick(&mut self, shift: bool) { let d = if shift { 48.0 } else { 12.0 } * if self.running() { 4.0 } else { 1.0 }; for (n, x, y) in [("ArrowLeft", -d, 0.0), ("ArrowRight", d, 0.0), ("ArrowUp", 0.0, -d), ("ArrowDown", 0.0, d)] { if self.down.contains(n) { self.x += x; self.y += y; } } self.bound(); }

    pub fn draw(&mut self, px: &mut Vec<u32>) {
        if let Some(p) = self.see() { if let Look::Side(g) = &self.look { hd::real(&p, &g.pal.rgb, px); } } else { px.clear(); px.resize(320 * 240, 0x10161c); self.chart(px); }
        let pick = self.pick; for i in (0..self.ways[self.way].len()).filter(|i| Some(*i) != pick).chain(pick) {
            let q = self.ways[self.way][i]; let Some((p, _)) = self.spot(q) else { continue }; let (x, y) = (p[0].round() as i32, p[1].round() as i32); if !(-4..324).contains(&x) || !(-4..244).contains(&y) { continue; } let own = Some(i) == self.pick; let c = if own { GOLD } else { match self.kinds.name(q[3]).as_bytes().first() { Some(b'a') => 0xff5040, Some(b'o') => 0x50b0ff, Some(b'e') => 0x60e060, _ => GREY } };
            let r: i32 = if own { 5 } else { 2 }; for j in -r - 1..=r + 1 { for i in -r - 1..=r + 1 { let edge = i.abs().max(j.abs()); if edge == r || !own && edge < r { dot(px, x + i, y + j, c); } else if edge == r + 1 { dot(px, x + i, y + j, 0); } } }
        }
        let k = crate::ui::size(px) as usize; let from = 320 * k * 221 * k; px[from..].fill(0x14181c); let w = &self.ways[self.way]; let s = match (self.pick, self.chosen()) { (Some(i), Some(q)) => format!("{}/{} {} x{} y{} z{}", i + 1, w.len(), self.kinds.name(q[3]).trim_end(), q[0], self.value(q[1]), self.value(q[2])), _ => format!("{} things", w.len()) }; let s = if self.ways.len() > 1 { format!("Way {}: {s}", self.way) } else { s };
        small(px, 4, 222, &s, GOLD); let s = if self.note.is_empty() { format!("{}F1 keys, S save, Enter play, Esc back", if self.dirty() { "Not saved. " } else { "" }) } else { self.note.clone() }; small(px, 4, 231, &s, WHITE);
        if self.help { for c in px.iter_mut() { *c = *c >> 2 & 0x3f3f3f; } let mut y = 12; for l in HELP { y = small_lines(px, 10, y, l, WHITE) + 5; } }
    }
    /// The map behind the things: rows of 128 dots, and in the running levels where there is ground, lighter where it is high
    fn chart(&self, px: &mut [u32]) {
        let k = self.scale(); if let Look::Above(m) = &self.look { for y in (0..221).step_by(2) { for x in (0..320).step_by(2) { let (wx, wz) = (self.x + (x - 160) as f64 * k, self.y + (y - 110) as f64 * k); if wx < 0.0 { continue; } let g = m.ground(wx as i64, -4096, wz as i64, self.way as i64); if g.down == crate::run::map::NONE { continue; } let v = (120 - (g.down - 4096) / 6).clamp(40, 150) as u32; let c = v * 3 / 4 << 16 | v << 8 | v / 2; for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] { dot(px, x + i, y + j, c); } } } }
        let step = if self.running() { 128.0 } else { 256.0 }; for x in 0..320 { let w = self.x + (x - 160) as f64 * k; if w >= 0.0 && w % step < k { for y in (0..221).step_by(4) { dot(px, x, y, 0x3a444e); } } }
    }
}
