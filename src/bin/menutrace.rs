//! Test program: replays the commands of tools/menutrace.js from the standard input and prints the same lines. Its level is the `Dummy` of that file, statement by statement.
use hercules::{audio::*, data::*, ent::Id, js, js::rand as r, level::*, menu::*};
use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy)]
struct Thing { x: i32, z: i32, gone: bool, asleep: bool, id: u32 }
struct Shared { plan: [i32; 8], ids: Vec<i32>, want: Option<Stat>, t3: Rc<Tables>, pal: Rc<Palette>, panel: Bytes, log: Vec<String> }
type Sh = Rc<RefCell<Shared>>;
struct Dummy { sh: Sh, n: i32, t: Rc<Tables>, s: Stat, x: i32, z: i32, busy: bool, sounds: Vec<Sfx>, speech: i32, fade: i32, tick: i32, ents: Vec<Thing>, made: u32, old: Vec<Thing>, dusk: i32, paused: bool, diff: i32, born: bool, arena: bool }
impl Dummy {
    fn new(sh: Sh, f: &Files, n: i32, d: i32) -> Dummy { let t = if [2, 8, 10].contains(&n) { sh.borrow().t3.clone() } else { f.eng1.clone() }; Dummy { sh, n, t, s: Stat::default(), x: 200 + n, z: 128, busy: false, sounds: vec![], speech: 0, fade: 0, tick: d, ents: (0..6).map(|i| Thing { x: 100 + i as i32 * 40, z: 128, gone: false, asleep: false, id: i }).collect(), made: 6, old: vec![], dusk: 0, paused: false, diff: 0, born: false, arena: false } }
    fn any(&self) -> Who { let n = r(8); if n < 6 { Who::Thing(Id(self.ents[n as usize].id)) } else if n < 7 { Who::Hero } else { let x = r(400) as f64; Who::Spot(x, 0.0, r(3000) as f64) } }
    fn find(&self, i: Id) -> Option<&Thing> { self.ents.iter().chain(&self.old).find(|e| e.id == i.0) }
}
impl Level for Dummy {
    fn update(&mut self, k: &Keys) {
        let sh = self.sh.clone(); let (p, ids) = { let s = sh.borrow(); (s.plan, s.ids.clone()) }; let one = || ids[r(ids.len() as i32) as usize];
        self.tick += 1; self.x += r(9) - 4 + if k.right { 3 } else { 0 } - if k.left { 3 } else { 0 }; if k.jump_pressed { self.z = r(300); } self.busy = k.weapon || k.charge;
        for e in &mut self.ents { e.x += r(41) - 20; e.z += r(61) - 30; if r(1000) < p[5] { e.gone = !e.gone; } if r(1000) < p[5] { e.asleep = !e.asleep; } } if r(1000) < p[5] { let i = r(6) as usize; let e = std::mem::replace(&mut self.ents[i], Thing { x: 200, z: 128, gone: false, asleep: false, id: self.made }); self.made += 1; self.old.push(e); }
        if r(100) < p[0] {
            let n = one(); let c = r(10); let mut add = |id, at, from| self.sounds.push(Sfx { id, at, from });
            match c {
                0 => add(-0x800, None, None), 1 => add(-n, None, None), 2 => { let e = self.ents[r(6) as usize].id; add(-n, Some(Who::Thing(Id(e))), None) } 3 => add(n, None, None), 4 => add(n | r(32) << 11, None, None),
                _ => { let f = if c < 7 { 0 } else if c < 9 { r(32) << 11 } else { 0x10000 | r(32) << 11 }; let e = self.any(); let from = if r(3) != 0 { None } else { Some(self.any()) }; self.sounds.push(Sfx { id: n | f, at: Some(e), from }) }
            }
        }
        if r(1000) < p[1] { let n = one(); self.speech = if r(4) != 0 { n } else if r(2) != 0 { -n } else { -1 }; } if r(1000) < p[2] { self.fade = 1 + r(2); } let st = &mut self.s; if r(1000) < p[3] { st.deaths += 1; st.lives -= 1; if st.lives < 1 { st.over = Over::Lost; } }
        if r(1000) < p[4] { st.over = Over::Complete; st.coins = r(60); st.total = if r(3) != 0 { 60 } else { 0 }; st.letters = if r(3) != 0 { r(256) } else { 255 }; st.vases = if r(3) != 0 { r(16) } else { 15 }; st.lives = 1 + r(9); } if r(1000) < p[6] { self.born = true; } self.arena = p[7] > 0 && self.tick > p[7];
        let w = sh.borrow_mut().want.take(); if let Some(w) = w { *st = Stat { endless: st.endless, ..w }; }
    }
    fn draw(&mut self) -> Vec<u8> { let a = self.tick * 7 + self.dusk * 3 + if self.paused { 50 } else { 0 } + self.diff * 11 + if self.s.endless { 90 } else { 0 } + self.s.lives; (0..76800).map(|i| (i * 3 + a + (i >> 9)) as u8).collect() }
    fn stat(&mut self) -> &mut Stat { &mut self.s }
    fn number(&self) -> i32 { self.n }
    fn tables(&self) -> Rc<Tables> { self.t.clone() }
    fn pal(&self) -> Rc<Palette> { self.sh.borrow().pal.clone() }
    fn panel(&self) -> Option<Bytes> { if self.n == 8 { let p = &self.sh.borrow().panel; Some(p.sub(256, p.len())) } else { None } }
    fn take_sounds(&mut self) -> Vec<Sfx> { std::mem::take(&mut self.sounds) }
    fn take_speech(&mut self) -> i32 { std::mem::take(&mut self.speech) }
    fn take_fade(&mut self) -> i32 { std::mem::take(&mut self.fade) }
    fn take_born(&mut self) -> bool { std::mem::take(&mut self.born) }
    fn set_dusk(&mut self, v: i32) { self.dusk = v; }
    fn set_paused(&mut self, on: bool) { self.paused = on; }
    fn paused(&self) -> bool { self.paused }
    fn set_difficulty(&mut self, d: i32) { self.diff = d; }
    fn busy(&self) -> bool { self.busy }
    fn start_at(&mut self, n: i32) { self.tick = n * 100; self.s.deaths = 9; self.fade = 1; }
    fn place(&mut self, w: Who) -> Option<(i32, i32)> { let (x, z) = match w { Who::Hero => (self.x, self.z), Who::Spot(x, _, z) => (x as i32, z as i32), Who::Thing(i) => self.find(i).map(|e| (e.x, e.z))? }; let d = (320 + z - self.z) >> 1; if d != 0 && d < 0x480 { Some((160 + x - 200, d)) } else { None } }
    fn gone(&self, w: Who) -> bool { if let Who::Thing(i) = w { self.find(i).is_some_and(|e| e.gone || e.asleep) } else { false } }
    fn things(&self) -> Vec<Id> { if [6, 7].contains(&self.n) { vec![] } else { self.ents.iter().map(|e| Id(e.id)).collect() } }
    fn arena(&self) -> bool { self.arena }
}

struct Rec { sh: Sh, n: u64 }
impl Rec { fn log(&self, s: String) { self.sh.borrow_mut().log.push(s); } }
impl Out for Rec {
    fn start(&mut self, id: i32, _: &Arc<Wave>, looped: bool, l: f64, r: f64) -> u64 { self.n += 1; self.log(format!("start {id} {looped} {l:.6} {r:.6}")); self.n }
    fn set(&mut self, h: u64, l: f64, r: f64) { self.log(format!("set {h} {l:.6} {r:.6}")); }
    fn stop(&mut self, h: u64) { self.log(format!("stop {h}")); }
    fn music(&mut self, p: Option<(f64, f64)>) { self.log(p.map_or("music null".into(), |(a, b)| format!("music {a:.3} {b:.3}"))); }
}

fn main() { if let Err(e) = run() { eprintln!("{e}"); std::process::exit(1); } }
fn run() -> Res<()> {
    let Files { arc, eng1, title, eng3, plan } = Files::test()?; let t3 = eng3.ok_or("ENG3.DLL")?;
    let sh: Sh = Rc::new(RefCell::new(Shared { plan: [0; 8], ids: vec![1], want: None, t3: t3.clone(), pal: Rc::new(Palette::new(&arc.get("O:\\TRAINING\\MAP_PSX.CIF")?)), panel: arc.get("M:\\LANGUAGE\\SRCLANG\\STPANEL1.DAT")?, log: vec![] }));
    let names = ["left", "right", "up", "down", "jump", "punch", "sword", "charge", "weapon", "start", "esc", "space"]; let mut game: Option<(Flow, Sound)> = None; let (mut every, mut n) = (3u64, 0u64); let hash = |a: &[u8]| a.iter().fold(0x811c9dc5u32, |h, c| (h ^ *c as u32).wrapping_mul(0x01000193));
    let mut o = std::io::BufWriter::new(std::io::stdout().lock()); let mut without: Vec<i32> = vec![]; let mut real = false;
    macro_rules! say { ($($a:tt)*) => { writeln!(o, $($a)*).map_err(|e| e.to_string())? } }
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?; let (c, rest) = line.split_once(' ').unwrap_or((&line, "")); let v: Vec<i64> = if c == "json" || c == "new" { vec![] } else { rest.split(' ').filter_map(|s| s.parse().ok()).collect() }; let w = |i: usize| v[i] as i32;
        match c {
            "json" => { say!("{}", Settings::read(rest).text()); continue; }
            "pad" => { let m: [u32; 6] = std::array::from_fn(|i| v[i + 1] as u32); say!("{}", pad_actions(v[0] as u32, &m).map(|b| if b { "1" } else { "0" }).concat()); continue; }
            "gains" => { for i in 0..16384 { let (a, b) = (gains(i, i * 7 % 16384), gains(i, i)); say!("{:.9} {:.9} {:.9} {:.9}", a[0], a[1], b[0], b[1]); } continue; }
            "pan" => { let p = pan(w(0), w(1), w(2)); say!("{} {}", p[0], p[1]); continue; }
            "flags" => { for i in 0..0x800 { say!("{}", flags(i)); } continue; }
            "plan" => { sh.borrow_mut().plan = std::array::from_fn(w); continue; }
            "real" => { real = true; continue; }
            "ids" => { sh.borrow_mut().ids = v.iter().map(|v| *v as i32).collect(); continue; }
            "want" => { sh.borrow_mut().want = Some(Stat { over: [Over::No, Over::Complete, Over::Lost][w(0) as usize], letters: w(1), coins: w(2), total: w(3), vases: w(4), deaths: w(5), lives: w(6), ..Stat::default() }); continue; }
            "new" => {
                js::seed(12345); let (e, text) = rest.split_once(' ').ok_or("new")?; let files = Files { plan: plan.clone(), arc: arc.clone(), eng1: eng1.clone(), title: title.clone(), eng3: if e == "1" { Some(t3.clone()) } else { None } }; let (a, b, d) = (sh.clone(), sh.clone(), sh.clone()); a.borrow_mut().log.clear();
                let mut f = Flow::new(files, Box::new(move |f, n, d| if real { hercules::levels(f, n, d) } else { Ok(Box::new(Dummy::new(a.clone(), f, n, d))) }), Settings::read(text), Box::new(move |c| b.borrow_mut().log.push(format!("save {}", c.text()))))?; f.have.retain(|l| !without.contains(l)); game = Some((f, Sound::new(arc.clone(), eng1.clone(), Box::new(Rec { sh: d, n: 0 })))); n = 0; continue;
            }
            _ => {}
        }
        let (f, s) = game.as_mut().ok_or("no game")?;
        match c {
            "menu" => f.menu()?,
            "begin" => { let (l, d) = rest.split_once(' ').ok_or("begin")?; f.begin(l.parse().map_err(|_| "level")?, d)?; }
            "set" => { let x = v[0]; let y = x as i32; let on = x != 0; match rest.split(' ').next().unwrap_or("") {
                "restart" => f.restart = y, "flags" => f.flags = x as u32, "mode" => f.mode = y, "cheat" => f.cheat_mode = y, "continues" => f.continues = y, "difficulty" => f.difficulty = y, "on" => { s.on = on; if !on { s.stop_all(); } } "music" => s.set_music(on), "stereo" => s.stereo = on, "loud" => s.loud = y, "option" => s.option = [y, y], "every" => every = x as u64, "ticks" => s.ticks += x as f64, "seed" => js::reseed(y),
                "without" => { without.push(y); f.have.retain(|l| *l != y); } "all" => { without.clear(); f.have = ORDER.to_vec(); } "menuset" => { f.config.difficulty = y % 3; f.config.lives = 2 + y % 3; f.settle(); } k => return Err(format!("set {k}")) } }
            "k" => {
                let mut k = Keys::default(); for (i, m) in names.iter().enumerate() { k.set(m, w(0) >> i & 1 != 0, w(1) >> i & 1 != 0); } f.update(&k)?;
                let who = |w: Who| if real { String::new() } else { match w { Who::Hero => "H".to_string(), Who::Spot(x, ..) => format!("S{x}"), Who::Thing(i) => format!("T{}", i.0) } }; let snd: Vec<String> = f.sounds.iter().map(|x| x.id.to_string() + &x.at.map_or(String::new(), |e| format!("@{}{}", who(e), x.from.map_or(String::new(), |e| ">".to_string() + &who(e))))).collect(); let sp = f.speech;
                s.step(f); n += 1; let px = if n % every == 0 { let p = f.draw(); if std::env::var("AT").is_ok_and(|v| v == n.to_string()) { std::fs::write("out/p.rs.px", &p).unwrap(); } format!("{} {}", hash(&p), hash(f.rgb().all())) } else { "-".into() };
                let kind = f.kind().map_or("Level".to_string(), |k| format!("{k:?}")); let voices: Vec<String> = s.v.iter().enumerate().filter(|(_, v)| v.on).map(|(i, v)| format!("{i}:{}:{}:{}:{:.6}:{:.6}", v.id, v.l, v.r, v.gain[0], v.gain[1])).collect(); let log = std::mem::take(&mut sh.borrow_mut().log).join(";");
                say!("{n}|{px}|{}|{kind}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{sp}|{}|{}|{}|{log}", js::calls(), f.level, f.pause, f.difficulty, f.lives, f.continues, f.mode, f.flags, f.at_menu() as i32, f.note, snd.join(","), s.master, voices.join(" "));
            }
            _ => return Err(line),
        }
    }
    o.flush().map_err(|e| e.to_string())
}
