//! The game in a window. hercules [FOLDER WITH THE GAME FILES] [--mute] [--unpack] [--music TRACK2.WAV]; films come from the folder `films` beside the game files
#![windows_subsystem = "windows"]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use hercules::{audio::*, data::*, editor::{Done, Editor}, film::{shelf, Film}, hd, levels, menu::*, ui::*};
use std::cell::Cell;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Fullscreen, Window, WindowId};


const TICK: f64 = 33.0;
/// What the player gave at the start, and where the files are
struct Args { folder: PathBuf, mute: bool, unpack: bool, music: Option<PathBuf> }
fn args() -> Args {
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default(); let mut r = Args { folder: beside, mute: false, unpack: false, music: None }; let mut a = std::env::args_os().skip(1);
    while let Some(s) = a.next() { match s.to_str() { Some("--mute") => r.mute = true, Some("--unpack") => r.unpack = true, Some("--music") => r.music = a.next().map(PathBuf::from), _ => r.folder = PathBuf::from(s) } } r
}
/// A file of the folder, whatever the case of its name
fn find(folder: &Path, name: &str) -> Option<PathBuf> { std::fs::read_dir(folder).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name)).map(|e| e.path()) }
/// The folders in `mods`
fn mods(folder: &Path) -> Vec<String> { let mut l: Vec<String> = std::fs::read_dir(folder.join("mods")).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| mod_name(n)).collect(); l.sort(); l }
/// All files of the game, or what is wrong with them. The folder `data` stands in for the original files; --unpack makes it from them. extra: the folder of a mod
fn files(folder: &Path, unpack: bool, extra: Option<&Path>) -> Result<Files, String> {
    let data = folder.join("data"); hd::extra(extra.map(Path::to_path_buf)); let big = folder.join("data-hd"); hd::folders(big.is_dir().then_some(big), data.is_dir().then(|| data.clone())); let end = |e: String| format!("{e}\nPress Escape to close."); if unpack { let f = originals(folder)?; hercules::folder::unpack(&f, &data).map_err(end)?; } if data.is_dir() { return Files::modded(&data, extra).map_err(end); } if extra.is_some() { return Err("Mods need the folder data: start hercules --unpack once.".into()); } originals(folder)
}
fn originals(folder: &Path) -> Result<Files, String> {
    let got = ["HERCULES.FS", "ENG1.DLL", "TITLE.DLL", "ENG3.DLL"].map(|n| (n, find(folder, n))); let missing: Vec<&str> = got[..3].iter().filter(|g| g.1.is_none()).map(|g| g.0).collect();
    if !missing.is_empty() { return Err(format!("These game files are missing:\n{}\nLooked in:\n{}\nCopy HERCULES.FS, ENG1.DLL, ENG3.DLL and TITLE.DLL from your copy of the game next to this program, or start it with their folder: hercules FOLDER\nPress Escape to close.", missing.join(", "), folder.display())); }
    let read = |i: usize| -> Res<Bytes> { let (n, p) = &got[i]; match p { Some(p) => std::fs::read(p).map(Bytes::new).map_err(|e| format!("{n} could not be read: {e}\nClose other programs that use it and start again.\nPress Escape to close.")), None => Err((*n).into()) } }; let bad = |n: &str| format!("{n} is incomplete, damaged or from another version of the game. Copy it again from your game folder.\nPress Escape to close.");
    Ok(Files { arc: Rc::new(Archive::new(read(0)?).map_err(|_| bad(got[0].0))?), eng1: Rc::new(Tables::new(read(1)?, ENG1).map_err(|_| bad(got[1].0))?), title: Rc::new(Tables::new(read(2)?, TITLE).map_err(|_| bad(got[2].0))?), eng3: if got[3].1.is_some() { Some(Rc::new(Tables::new(read(3)?, ENG3).map_err(|_| bad(got[3].0))?)) } else { None }, plan: Rc::new(hercules::plan::Plan::usual()) })
}
fn settings_file() -> Option<PathBuf> { let dir = if cfg!(windows) { PathBuf::from(std::env::var_os("APPDATA")?) } else { PathBuf::from(std::env::var_os("HOME")?).join(".config") }; Some(dir.join("hercules").join("settings.json")) }
/// Written beside the old file first, so that a crash never leaves half a file
fn keep(s: &Settings) -> bool { let Some(p) = settings_file() else { return false }; let new = p.with_extension("new"); p.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&new, s.text()).is_ok() && std::fs::rename(&new, &p).is_ok() }

/// Opens the sound card. The stream lives as long as what is returned
fn speaker(m: Arc<Mutex<Mixer>>) -> Option<cpal::Stream> {
    fn run<T: cpal::SizedSample + cpal::FromSample<f32>>(d: &cpal::Device, c: cpal::StreamConfig, m: Arc<Mutex<Mixer>>) -> Option<cpal::Stream> {
        let (n, rate) = (c.channels as usize, c.sample_rate as f64); let mut two = vec![];
        d.build_output_stream(c, move |out: &mut [T], _: &cpal::OutputCallbackInfo| { two.resize(out.len() / n * 2, 0.0); m.lock().unwrap_or_else(|e| e.into_inner()).fill(&mut two, rate); for (o, s) in out.chunks_exact_mut(n).zip(two.chunks_exact(2)) { for (i, o) in o.iter_mut().enumerate() { *o = T::from_sample(if n == 1 { (s[0] + s[1]) / 2.0 } else if i < 2 { s[i] } else { 0.0 }); } } }, |_| {}, None).ok()
    }
    let d = cpal::default_host().default_output_device()?; let c = d.default_output_config().ok()?; if c.channels() == 0 { return None; } let f = c.sample_format(); let c = c.config();
    let s = match f { cpal::SampleFormat::F32 => run::<f32>(&d, c, m), cpal::SampleFormat::I16 => run::<i16>(&d, c, m), cpal::SampleFormat::I32 => run::<i32>(&d, c, m), cpal::SampleFormat::U16 => run::<u16>(&d, c, m), cpal::SampleFormat::U8 => run::<u8>(&d, c, m), _ => None }?; s.play().ok()?; Some(s)
}

/// Buttons in the order in which a browser numbers them
const BUTTONS: [gilrs::Button; 17] = { use gilrs::Button::*; [South, East, West, North, LeftTrigger, RightTrigger, LeftTrigger2, RightTrigger2, Select, Start, LeftThumb, RightThumb, DPadUp, DPadDown, DPadLeft, DPadRight, Mode] };
fn read_pads(g: &mut Option<gilrs::Gilrs>) -> Vec<Pad> {
    let Some(g) = g else { return vec![] }; while g.next_event().is_some() {}
    g.gamepads().map(|(id, p)| Pad { index: usize::from(id) as i32, buttons: BUTTONS.iter().enumerate().fold(0, |v, (i, b)| v | (p.is_pressed(*b) as u32) << i), x: p.value(gilrs::Axis::LeftStickX) as f64, y: -p.value(gilrs::Axis::LeftStickY) as f64 }).collect()
}

struct Game { flow: Flow, sound: Sound, films: Vec<(i32, PathBuf)>, show: Option<Show> }
/// The film that runs: at = milliseconds from its start, drawn = pictures shown so far, voice = its sound
struct Show { film: Film, at: f64, drawn: usize, voice: u64 }
type Surface = softbuffer::Surface<Rc<Window>, Rc<Window>>;
/// trouble: shown instead of the game. note, shown_for: the line below the picture and for how many ticks it stays
/// editor: open over the game, which waits; place: size and corner of the picture in the window
struct App { editor: Option<Editor>, shift: bool, ctrl: bool, place: [f64; 3], cursor: [f64; 2], args: Args, window: Option<Rc<Window>>, surface: Option<Surface>, game: Option<Game>, trouble: String, font: Font, ui: Ui, board: Board, pads: Option<gilrs::Gilrs>, pad_was: Vec<(&'static str, bool)>, mixer: Arc<Mutex<Mixer>>, _stream: Option<cpal::Stream>, unsaved: Rc<Cell<bool>>, away: bool, alt: bool, last: Instant, acc: f64, note: String, shown_for: i32, /** the last picture of the game */ pic: Vec<u32>, px: Vec<u32> }
impl App {
    fn start(args: Args) -> App {
        let mixer: Arc<Mutex<Mixer>> = Default::default(); let stream = if args.mute { None } else { speaker(mixer.clone()) }; let config = settings_file().and_then(|p| std::fs::read_to_string(p).ok()).map_or(Settings::default(), |t| Settings::read(&t));
        let mut a = App { editor: None, shift: false, ctrl: false, place: [1.0, 0.0, 0.0], cursor: [160.0, 110.0], args, window: None, surface: None, game: None, trouble: String::new(), font: Font::default(), ui: Ui::default(), board: Board::default(), pads: gilrs::Gilrs::new().ok(), pad_was: vec![], mixer, _stream: stream, unsaved: Rc::new(Cell::new(false)), away: false, alt: false, last: Instant::now(), acc: 0.0, note: String::new(), shown_for: 0, pic: vec![0; (W * H) as usize], px: vec![0; (W * H) as usize] }; a.load(config, true); a
    }
    /// Reads the files and goes to the main menu. A mod that cannot be read is left out, and the line below the picture says why
    fn load(&mut self, config: Settings, first: bool) {
        if let Some(g) = &mut self.game { g.sound.stop_all(); g.sound.out.music(None); } self.game = None; let name = config.extra.clone(); let extra = if name.is_empty() { None } else { Some(self.args.folder.join("mods").join(&name)) }; let mut note = String::new();
        if extra.as_ref().is_some_and(|e| !e.is_dir()) { note = format!("There is no mod {name} in the folder mods."); } else if extra.is_some() { match self.make(config.clone(), first, first && self.args.unpack, extra.as_deref()) { Ok(n) => return self.ready(n), Err(e) => note = format!("Mod left out: {}", e.replace(&format!("{}{}", self.args.folder.join("mods").display(), std::path::MAIN_SEPARATOR), "").replace('\n', " ")) } }
        let unpack = first && self.args.unpack && !(extra.is_some() && self.args.folder.join("data").is_dir()); match self.make(config, first, unpack, None) { Ok(n) => self.ready(if note.is_empty() { n } else { note }), Err(e) => { eprintln!("{e}"); self.trouble = e; } }
    }
    fn ready(&mut self, note: String) { self.shown_for = if note.is_empty() { 0 } else { 300 }; self.note = note; self.last = Instant::now(); self.acc = 0.0; self.mix(); self.hold(); }
    fn make(&mut self, config: Settings, first: bool, unpack: bool, extra: Option<&Path>) -> Res<String> {
        let (args, mixer, font) = (&self.args, &self.mixer, &mut self.font); let mut note = String::new();
        self.game = Some(files(&args.folder, unpack, extra).and_then(|f| {
            let flag = self.unsaved.clone(); if f.eng3.is_none() { note = "ENG3.DLL is missing: Gauntlet, Cyclops and Torment will be left out.".into(); }
            let cd = args.music.clone().or_else(|| find(&args.folder, "TRACK2.WAV")).and_then(|p| Cd::open(&p).map_err(|e| note = e).ok()); let out: Box<dyn Out> = if self._stream.is_some() { Box::new(Player { m: mixer.clone(), cd }) } else { Box::new(Silent) };
            let sound = Sound::new(f.arc.clone(), f.eng1.clone(), out); let mut flow = Flow::new(f, Box::new(levels), config, Box::new(move |s| if !keep(s) { flag.set(true) }))?; font.panel = Some(flow.panel.clone()); let own = extra.map(|e| shelf(&e.join("films"))).unwrap_or_default(); let mut films = shelf(&find(&args.folder, "films").unwrap_or_default()); films.retain(|f| own.iter().all(|o| o.0 != f.0)); films.extend(own); flow.films = films.iter().map(|f| f.0).collect(); flow.mods = mods(&args.folder); if first { flow.boot(); } Ok(Game { flow, sound, films, show: None })
        })?); Ok(note)
    }
    fn mix(&mut self) { let Some(g) = &mut self.game else { return }; let want = g.flow.config.hd && hd::folder(); if hd::on() != want { hd::turn(want); if self.ui.busy() && g.show.is_none() { let r = hercules::js::random_state(); picture(&mut g.flow, &mut self.pic); hercules::js::set_random_state(r); } } /* the picture behind the window changes too; the game must not notice */ let (c, s, on) = (&g.flow.config, &mut g.sound, !self.args.mute); s.loud = c.volume; s.on = on && c.sfx; if !s.on { s.stop_all(); } s.set_music(on && c.music); }
    fn hold(&self) { let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner()); m.frozen = self.ui.busy() || self.editor.is_some() || self.away && self.game.as_ref().is_some_and(|g| g.show.is_some()); m.away = self.away; } // 00405a50: a window stops the sounds; another program stops the music, the sounds run on unheard
    fn full(&self) { if let Some(w) = &self.window { w.set_fullscreen(if w.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) }); } }
    fn tell(&mut self, s: String) { self.shown_for = if s.is_empty() { 0 } else { 150 }; self.note = s; }
    fn settings(&self) -> Settings { self.game.as_ref().map_or(Settings::default(), |g| g.flow.config.clone()) }
    fn key(&mut self, c: &str, down: bool, repeat: bool, el: &ActiveEventLoop) {
        let s = self.settings(); if !down { self.board.release(c, &s); if let Some(e) = &mut self.editor { e.release(c); } return; } self.board.note(c, &s); if self.game.is_none() { if c == "Escape" { el.exit(); } if self.alt && c == "Enter" && !repeat { self.full(); } return; }
        if self.editor.is_some() && self.alt && c == "Enter" { if !repeat { self.full(); } return; }
        if let (Some(e), Some(g)) = (&mut self.editor, &mut self.game) { match e.key(c, repeat, self.shift, self.ctrl, &mut g.flow) { Done::Stay => {} Done::Close => { self.editor = None; self.board.hush(); let n = g.flow.note.clone(); if !n.is_empty() { self.tell(n); } self.hold(); } Done::Saved => if !keep(&g.flow.config) { self.unsaved.set(true); } } return; }
        let pads = read_pads(&mut self.pads); if self.ui.busy() { let done = self.ui.key(c, repeat, self.game.as_mut().map(|g| &mut g.flow), &pads); if done == Act::Changed { let s = self.settings(); if !keep(&s) { self.unsaved.set(true); } let on = self.game.as_ref().and_then(|g| g.flow.files.arc.source()?.extra()).and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned())).unwrap_or_default(); if s.extra != on && self.game.as_ref().is_some_and(|g| g.flow.at_menu()) { self.load(s, false); } else { self.mix(); } } if done != Act::None { self.hold(); } return; }
        if let ("F1" | "F2" | "F3", Some(g)) = (c, &mut self.game) { match c { "F1" => self.ui.help(), "F2" => self.ui.options(&mut g.flow, &pads), _ => self.ui.restart(&g.flow) } if self.ui.busy() { self.board.hush(); self.hold(); } return; }
        if let ("F4", Some(g), false) = (c, &self.game, repeat) { if g.show.is_none() && g.flow.play.is_some() { match Editor::open(&g.flow) { Ok(mut e) => { e.point(self.cursor); self.editor = Some(e); self.board.hush(); self.hold(); } Err(e) => self.tell(e) } } return; }
        if self.alt && c == "Enter" { if !repeat { self.full(); } return; } self.board.press(c, repeat, self.alt, &s);
    }
    /// One round of the page's loop: as many ticks as the time that went by asks for, two at most
    fn turn(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now(); let gone = now.duration_since(self.last).as_secs_f64() * 1000.0; self.last = now; let pads = read_pads(&mut self.pads); self.ui.poll(&pads); let waits = self.away || self.ui.busy() || self.editor.is_some(); if let (Some(e), false) = (&mut self.editor, self.away) { e.tick(self.shift); }
        if let Some(w) = &self.window { let t = if waits { "Disneys Hercules - Waiting" } else { "Disneys Hercules" }; if w.title() != t { w.set_title(t); } }
        let Some(g) = &mut self.game else { return }; if waits { if !self.away { g.sound.ticks += gone / TICK; } return; } // music and its clock go on behind a window
        if !g.flow.reels.is_empty() { return self.film(gone, &pads); }
        self.acc = (self.acc + gone).min(66.0); let pad = pad_keys(joystick(&pads, g.flow.config.joy), g.flow.config.pad); if self.acc < TICK { return; } let mut note = None; let old = g.flow.note.clone();
        while self.acc >= TICK {
            self.acc -= TICK; let k = self.board.tick(&pad, &self.pad_was); self.pad_was = pad.clone(); if let Err(e) = g.flow.update(&k) { self.trouble = format!("One of the files is incomplete, damaged or from another version of the game: {e}\nPress Escape to close."); eprintln!("{}", self.trouble); g.sound.stop_all(); self.game = None; self.mixer = Default::default(); self._stream = None; return; }
            if g.flow.quit { el.exit(); return; } self.shown_for -= 1; if !g.flow.reels.is_empty() { self.acc = 0.0; if g.flow.note != old { let n = g.flow.note.clone(); self.tell(n); } return; } g.sound.step(&mut g.flow); if let Some(e) = g.flow.files.arc.trouble() { eprintln!("{e}"); note = Some(e); } if g.flow.note != old { note = Some(g.flow.note.clone()); }
        }
        picture(&mut g.flow, &mut self.pic); // only here, after ticks: drawing can be a part of the game (random numbers)
        if let Some(n) = note { self.tell(n); } if self.unsaved.take() { self.tell("The settings could not be saved; they are lost when you close the game.".into()); }
    }
    /// A moment of a film. The game stands still until the last one is over
    fn film(&mut self, gone: f64, pads: &[Pad]) {
        let Some(g) = &mut self.game else { return }; self.shown_for -= 1; self.acc = 0.0; let pad = pad_keys(joystick(pads, g.flow.config.joy), g.flow.config.pad); let k = self.board.tick(&pad, &self.pad_was); self.pad_was = pad;
        if g.show.is_none() { let n = g.flow.reels[0].n; let path = g.films.iter().find(|f| f.0 == n).map(|f| f.1.clone()).unwrap_or_default(); match Film::open(&path) { Ok(film) => { let voice = g.sound.film(film.wave.as_ref()); g.show = Some(Show { film, at: 0.0, drawn: 0, voice }); } Err(e) => { g.flow.reels.pop_front(); return self.tell(e); } } return; } // a film that cannot be played is left out; without film 22 the game asks in writing
        let Some(s) = &mut g.show else { return }; s.at += gone; let n = (s.at / s.film.frame) as usize; if n < s.film.len() && n >= s.drawn { let k = if hd::on() { hd::K } else { 1 }; if let Some(p) = s.film.picture(n, W as usize * k, H as usize * k) { self.pic = p; } s.drawn = n + 1; }
        let done = if n >= s.film.len() { g.flow.film_over().map(|_| true) } else { g.flow.film_keys(&k) }; match done { Ok(false) => {} Ok(true) => { let v = s.voice; g.show = None; g.sound.out.stop(v); } Err(e) => { g.show = None; self.trouble = e; self.game = None; self.mixer = Default::default(); self._stream = None; } }
    }
    fn paint(&mut self) {
        let (Some(w), Some(s)) = (&self.window, &mut self.surface) else { return }; let size = w.inner_size(); let (Some(a), Some(b)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return };
        if let Some(e) = &mut self.editor { e.draw(&mut self.px); } else if let Some(g) = &mut self.game { self.px.clone_from(&self.pic); if self.shown_for > 0 { let from = self.px.len() / 240 * 226; self.px[from..].fill(0x14181c); small(&mut self.px, 4, 230, &self.note, WHITE); } let pads = if self.ui.busy() { read_pads(&mut self.pads) } else { vec![] }; self.ui.draw(&mut self.px, &self.font, Some(&g.flow), &pads); } else { message(&mut self.px, &self.trouble); }
        if s.resize(a, b).is_err() { return; } let Ok(mut o) = s.buffer_mut() else { return }; let (sw, sh) = (size.width as usize, size.height as usize); let (tw, th) = if sw * 3 > sh * 4 { (sh * 4 / 3, sh) } else { (sw, sw * 3 / 4) }; let (x0, y0) = ((sw - tw) / 2, (sh - th) / 2); self.place = [tw as f64 / W as f64, x0 as f64, y0 as f64]; if self.px.len() > (W * H) as usize { smooth(&self.px, &mut o, [sw, tw, th, x0, y0]); w.pre_present_notify(); let _ = o.present(); return; } let cols: Vec<usize> = (0..tw).map(|x| x * W as usize / tw).collect(); // the largest 4:3 picture that fits
        let mut row = usize::MAX; for y in 0..sh { if y < y0 || y >= y0 + th { o[y * sw..(y + 1) * sw].fill(0); continue; } let from = (y - y0) * H as usize / th * W as usize; if from == row { o.copy_within((y - 1) * sw..y * sw, y * sw); continue; } row = from; let line = &mut o[y * sw..(y + 1) * sw]; line[..x0].fill(0); line[x0 + tw..].fill(0); for (o, x) in line[x0..x0 + tw].iter_mut().zip(&cols) { *o = self.px[from + x]; } }
        w.pre_present_notify(); let _ = o.present();
    }
}
/// The picture of this moment in real colours, HD or not
fn picture(f: &mut Flow, to: &mut Vec<u32>) {
    let (p, c) = (f.draw(), f.rgb()); hd::real(&p, &c, to);
}
/// An HD picture in the window: each dot is mixed from the four around its place. at: width of the window, size and place of the picture
fn smooth(px: &[u32], o: &mut [u32], [sw, tw, th, x0, y0]: [usize; 5]) {
    let (w, h) = (W as usize * hd::K, H as usize * hd::K); if tw == 0 || th == 0 { return o.fill(0); } let place = |i: usize, n: usize, of: usize| { let p = ((i * 2 + 1) * of * 128 / n).saturating_sub(128); (p >> 8, (p & 255) as u32) }; let cols: Vec<_> = (0..tw).map(|x| place(x, tw, w)).collect();
    let mix = |a: u32, b: u32, f: u32| { let (r, g) = (a & 0xff00ff, a & 0xff00); ((r * (256 - f) + (b & 0xff00ff) * f) >> 8 & 0xff00ff) | ((g * (256 - f) + (b & 0xff00) * f) >> 8 & 0xff00) };
    let rows = (o.len() / sw).div_ceil(4).max(1); std::thread::scope(|s| for (n, part) in o.chunks_mut(rows * sw).enumerate() { let cols = &cols; s.spawn(move || for (y, line) in part.chunks_mut(sw).enumerate() {
        let y = n * rows + y; if y < y0 || y >= y0 + th { line.fill(0); continue; } let (r, f) = place(y - y0, th, h); let (a, b) = (&px[r * w..][..w], &px[(r + 1).min(h - 1) * w..][..w]); line[..x0].fill(0); line[x0 + tw..].fill(0);
        for (q, &(x, g)) in line[x0..x0 + tw].iter_mut().zip(cols) { let e = (x + 1).min(w - 1); *q = mix(mix(a[x], a[e], g), mix(b[x], b[e], g), f); }
    }); });
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() { return; } let w = match el.create_window(Window::default_attributes().with_title("Disneys Hercules").with_inner_size(LogicalSize::new(960.0, 720.0)).with_min_inner_size(LogicalSize::new(320.0, 240.0))) { Ok(w) => Rc::new(w), Err(e) => { eprintln!("No window: {e}"); el.exit(); return; } };
        self.surface = softbuffer::Context::new(w.clone()).and_then(|c| softbuffer::Surface::new(&c, w.clone())).map_err(|e| eprintln!("No picture: {e}")).ok(); if self.surface.is_none() { el.exit(); } self.window = Some(w); self.last = Instant::now();
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => self.paint(),
            WindowEvent::Focused(on) => { self.away = !on; if !on { self.board.away(); self.alt = false; if let (Some(e), Some(g)) = (&mut self.editor, &self.game) { e.let_go(&g.flow); e.away(); } } self.hold(); }
            WindowEvent::ModifiersChanged(m) => { let alt = m.state().alt_key(); if self.alt && !alt { self.board.alt_up(); } self.alt = alt; self.shift = m.state().shift_key(); self.ctrl = m.state().control_key(); }
            WindowEvent::CursorMoved { position: p, .. } => { let [k, x, y] = self.place; self.cursor = [(p.x - x) / k, (p.y - y) / k]; if let Some(e) = &mut self.editor { e.point(self.cursor); } }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => if let (Some(e), Some(g)) = (&mut self.editor, &self.game) { if state == ElementState::Pressed { e.press(); } else { e.let_go(&g.flow); } },
            WindowEvent::MouseWheel { delta, .. } => if let Some(e) = &mut self.editor { e.wheel(match delta { MouseScrollDelta::LineDelta(x, y) => (x + y) as f64, MouseScrollDelta::PixelDelta(p) => (p.x + p.y) / 40.0 }); },
            WindowEvent::KeyboardInput { event, is_synthetic, .. } => if let PhysicalKey::Code(c) = event.physical_key { let down = event.state == ElementState::Pressed; if !(is_synthetic && down) { self.key(&format!("{c:?}"), down, event.repeat, el); } }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if el.exiting() { return; } let due = self.last + Duration::from_secs_f64((TICK - self.acc).max(0.0) / 1000.0); if Instant::now() >= due { self.turn(el); if let Some(w) = &self.window { w.request_redraw(); } }
        el.set_control_flow(ControlFlow::WaitUntil(self.last + Duration::from_secs_f64((TICK - self.acc).max(1.0) / 1000.0)));
    }
    fn exiting(&mut self, _: &ActiveEventLoop) { if let Some(g) = &mut self.game { g.sound.stop_all(); keep(&Settings { difficulty: g.flow.difficulty, ..g.flow.config.clone() }); } } // 00405e90, 00404da0: settings are written when the program ends
}
fn main() {
    let el = match EventLoop::new() { Ok(l) => l, Err(e) => { eprintln!("No window: {e}"); std::process::exit(1); } }; let mut app = App::start(args()); if let Err(e) = el.run_app(&mut app) { eprintln!("{e}"); std::process::exit(1); }
}
