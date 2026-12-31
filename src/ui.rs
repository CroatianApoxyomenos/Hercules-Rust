//! The windows of the PC version (help F1, options F2, Restart Level F3) and messages, drawn over the picture and used by keyboard. The game waits while one is open.
use crate::data::Bytes;
use crate::hd;
use crate::menu::{Flow, Settings, KEYS, POTS};
use std::collections::HashMap;

pub const W: i32 = 320;
pub const H: i32 = 240;
const NAMES: [&str; 9] = ["Up", "Down", "Left", "Right", "Sword", "Jump", "Punch", "Power Punch", "Weapon"]; // in the order of KEYS
const PAD_NAMES: [&str; 6] = ["Sword", "Jump", "Punch", "Power Punch", "Weapon", "Pause"]; // in the order of PADS
/// Buttons of a pad before anything is chosen, in the order of PADS: numbers as in a browser, see `BUTTONS` in main.rs
pub const USUAL: [u32; 6] = [1, 4, 8, 2, 0x10, 0x20];
/// 00436cf0: keys that cannot be chosen
fn refused(c: &str) -> bool { matches!(c, "Space" | "Enter" | "NumpadEnter" | "Tab" | "NumpadClear" | "Help" | "NumLock" | "PrintScreen" | "F1" | "F2" | "F3" | "F4" | "F10" | "ShiftLeft" | "ShiftRight" | "ControlLeft" | "ControlRight" | "AltLeft" | "AltRight") || c.len() > 24 || !c.bytes().all(|b| b.is_ascii_alphanumeric()) || c.is_empty() }
/// 00436cf0. shortcut: signs as on an American keyboard, keep the sign with the setting if others are wanted
fn shown(c: &str) -> String {
    match c { "" => "None", "Backspace" => "BackSpace", "NumpadMultiply" => "PadMul", "NumpadAdd" => "PadAdd", "NumpadSubtract" => "PadSub", "NumpadDecimal" => "PadDec", "NumpadDivide" => "PadDiv", "Semicolon" => ";", "Equal" => "=", "Comma" => ",", "Minus" => "-", "Period" => ".", "Slash" => "/", "Backquote" => "`", "BracketLeft" => "[", "Backslash" => "\\", "BracketRight" => "]", "Quote" => "'", _ => { for p in ["Key", "Digit", "Arrow"] { if let Some(r) = c.strip_prefix(p) { return r.into(); } } return c.replace("Numpad", "Pad"); } }.into()
}
fn on(b: bool) -> &'static str { if b { "ON" } else { "OFF" } }

/// A gamepad as it is now. buttons: bits; x, y: -1 to 1, down is positive
#[derive(Clone, Copy, Debug, Default)]
pub struct Pad { pub index: i32, pub buttons: u32, pub x: f64, pub y: f64 }
/// The pad chosen in the settings, or the first one
pub fn joystick(pads: &[Pad], joy: i32) -> Option<Pad> { pads.iter().find(|p| p.index == joy).or(pads.first()).copied() }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page { Help, Restart, Options, Keys, Pads }
#[derive(Clone, Copy, PartialEq)]
enum Do { Nothing, Level(i32), Close, Ok, Go(Page, usize), Ask(usize), ResetKeys, KeysOn, OtherPad, Sfx, Music, Volume, Hd, Difficulty, Lives, AllLevels, Mod }
struct Row { text: String, value: String, act: Do, on: bool }
/// What the window that was just used wants done
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { None, Closed, /** new settings are in the game and want to be kept: after OK, or the HD switch, which leaves the window open */ Changed }
/// draft: the settings while they are being changed; asking: number of the action and the buttons pressed for it so far
#[derive(Default)]
pub struct Ui { pub page: Option<Page>, row: usize, draft: Option<Settings>, asking: Option<(usize, u32)> }

impl Ui {
    pub fn busy(&self) -> bool { self.page.is_some() }
    pub fn help(&mut self) { self.page = Some(Page::Help); self.row = 0; }
    pub fn restart(&mut self, f: &Flow) { if f.at_menu() { self.page = Some(Page::Restart); self.row = 0; } }
    pub fn options(&mut self, f: &mut Flow, pads: &[Pad]) { f.config.difficulty = f.difficulty; /* 00409620: that of the last password or demo */ let mut d = f.config.clone(); if joystick(pads, d.joy).is_some() && d.pad.is_none() { d.pad = Some(USUAL); } self.draft = Some(d); self.asking = None; self.page = Some(Page::Options); self.row = 0; }
    fn rows(&self, f: Option<&Flow>, pads: &[Pad]) -> Vec<Row> {
        let row = |text: &str, value: String, act| Row { text: text.into(), value, act, on: true }; let one = |text: String, act| Row { text, value: String::new(), act, on: true }; let menu = f.is_some_and(|f| f.at_menu());
        let (Some(page), draft) = (self.page, &self.draft) else { return vec![] };
        match (page, draft, f) {
            (Page::Restart, _, Some(f)) => { f.files.plan.stages.iter().map(|s| Row { on: f.open(s.level), ..one(s.name.clone(), Do::Level(s.level)) }).chain([one("Cancel".into(), Do::Close)]).collect() }
            (Page::Options, Some(d), _) => vec![one("Keyboard".into(), Do::Go(Page::Keys, 0)), one("GamePad".into(), Do::Go(Page::Pads, 0)), one(format!("Sounds are {}", on(d.sfx)), Do::Sfx), one(format!("Music is {}", on(d.music)), Do::Music), row("Sound Volume", format!("- {} +", (d.volume * 100 + 8191) / 16383), Do::Volume), Row { on: hd::folder(), ..one(format!("HD graphics are {}", on(d.hd && hd::folder())), Do::Hd) },
                Row { on: menu, ..one(format!("{} Difficulty", ["Beginner", "Medium", "Herculean"][d.difficulty as usize]), Do::Difficulty) }, Row { on: menu, ..one(format!("{} Lives", ["Two", "Three", "Four"][d.lives as usize - 2]), Do::Lives) },
                one(format!("All levels are {}", if d.all_levels { "open" } else { "as reached" }), Do::AllLevels), Row { on: menu && f.is_some_and(|f| !f.mods.is_empty()), ..row("Mod", if d.extra.is_empty() { "None".into() } else { d.extra.chars().take(20).collect() }, Do::Mod) }, one("OK".into(), Do::Ok), one("Cancel".into(), Do::Close)],
            (Page::Keys, Some(d), _) => NAMES.iter().enumerate().map(|(i, n)| row(n, if self.asking.is_some_and(|a| a.0 == i) { "Press a key".into() } else { shown(&d.keys[i]) }, Do::Ask(i))).chain([one("Reset Keys".into(), Do::ResetKeys), one(format!("Keys are {}", on(d.keys_on)), Do::KeysOn), one("Back".into(), Do::Go(Page::Options, 0))]).collect(),
            (Page::Pads, Some(d), _) => {
                let mut r = vec![]; if let (Some(p), Some(m)) = (joystick(pads, d.joy), d.pad) { if pads.len() > 1 { r.push(one("Use another gamepad".into(), Do::OtherPad)); } r.push(Row { on: false, ..one(format!("Joy {}", p.index + 1), Do::Nothing) }); for (i, n) in PAD_NAMES.iter().enumerate() { let l: Vec<String> = (0..28).filter(|b| m[i] >> b & 1 != 0).map(|b| (b + 1).to_string()).collect(); r.push(row(n, if self.asking.is_some_and(|a| a.0 == i) { "Press buttons".into() } else if l.is_empty() { "None".into() } else { l.join("+") }, Do::Ask(i))); } }
                r.push(one("Back".into(), Do::Go(Page::Options, 1))); r
            }
            _ => vec![one("Close".into(), Do::Close)],
        }
    }
    fn close(&mut self) -> Act { self.page = None; self.draft = None; self.asking = None; Act::Closed }
    fn go(&mut self, p: Page, row: usize) { self.page = Some(p); self.row = row; self.asking = None; }
    /// A key went down while a window is open. repeat: it is held and counts again
    pub fn key(&mut self, c: &str, repeat: bool, mut f: Option<&mut Flow>, pads: &[Pad]) -> Act {
        if let (Some((n, _)), Some(d)) = (self.asking, &mut self.draft) { // 00408dd0: a key does one thing only, so another action that had it loses it
            if repeat { return Act::None; } if self.page == Some(Page::Pads) { if c == "Space" { if let Some(m) = &mut d.pad { m[n] = 0; } } else if c != "Escape" { return Act::None; } }
            else if c != "Escape" { if refused(c) { return Act::None; } for k in &mut d.keys { if k == c { k.clear(); } } d.keys[n] = c.into(); } self.asking = None; return Act::None;
        }
        let rows = self.rows(f.as_deref(), pads); let len = rows.len(); if len == 0 { return self.close(); } let mut i = self.row.min(len - 1); if !rows[i].on { i = rows.iter().position(|r| r.on).unwrap_or(i); } self.row = i;
        match c {
            "ArrowUp" | "ArrowDown" => { for _ in 0..len { i = if c == "ArrowUp" { (i + len - 1) % len } else { (i + 1) % len }; if rows[i].on { break; } } self.row = i; }
            "Escape" if !repeat => match self.page { Some(Page::Keys) => self.go(Page::Options, 0), Some(Page::Pads) => self.go(Page::Options, 1), _ => return self.close() },
            "ArrowLeft" | "ArrowRight" if rows[i].act == Do::Volume => if let Some(d) = &mut self.draft { d.volume = (d.volume + if c == "ArrowLeft" { -819 } else { 819 }).clamp(0, 16383); if d.volume < 819 && c == "ArrowLeft" { d.volume = 0; } },
            "Enter" | "NumpadEnter" | "Space" if !repeat && rows[i].on => { let d = self.draft.as_mut(); match (rows[i].act, d) {
                (Do::Level(l), _) => { if let Some(f) = &mut f { if f.at_menu() { f.restart = l; } } return self.close(); }
                (Do::Close, _) => return self.close(),
                (Do::Go(p, r), _) => self.go(p, r),
                (Do::Ask(n), _) => self.asking = Some((n, 0)),
                (Do::Ok, _) => { if let (Some(f), Some(mut d)) = (f, self.draft.take()) { let menu = f.at_menu(); if !menu { d.difficulty = f.config.difficulty; d.lives = f.config.lives; d.extra = f.config.extra.clone(); } d.unlocked = f.config.unlocked; f.config = d; if menu { f.settle(); } self.close(); return Act::Changed; } return self.close(); }
                (Do::ResetKeys, Some(d)) => d.keys = KEYS.map(|k| k.1.into()),
                (Do::KeysOn, Some(d)) => d.keys_on = !d.keys_on,
                (Do::OtherPad, Some(d)) => if let Some(p) = joystick(pads, d.joy) { let i = pads.iter().position(|q| q.index == p.index).unwrap_or(0); d.joy = pads[(i + 1) % pads.len()].index.clamp(0, 15); d.pad = Some(USUAL); },
                (Do::Sfx, Some(d)) => d.sfx = !d.sfx, (Do::Music, Some(d)) => d.music = !d.music, (Do::Hd, Some(d)) => { d.hd = !d.hd; if let Some(f) = f { f.config.hd = d.hd; } return Act::Changed; } // counts at once, also without OK
                (Do::Difficulty, Some(d)) => d.difficulty = (d.difficulty + 1) % 3, (Do::Lives, Some(d)) => d.lives = if d.lives > 3 { 2 } else { d.lives + 1 },
                (Do::AllLevels, Some(d)) => d.all_levels = !d.all_levels, (Do::Mod, Some(d)) => if let Some(f) = f { d.extra = match f.mods.iter().position(|m| *m == d.extra) { Some(i) => f.mods.get(i + 1).cloned().unwrap_or_default(), None => f.mods.first().cloned().unwrap_or_default() }; },
                _ => {}
            } }
            _ => {}
        }
        Act::None
    }
    /// Up to three buttons at once are taken for the action that is asked for, when all are let go
    pub fn poll(&mut self, pads: &[Pad]) {
        if self.page != Some(Page::Pads) { return; } let (Some((n, had)), Some(d)) = (&mut self.asking, &mut self.draft) else { return }; let Some(p) = joystick(pads, d.joy) else { return };
        if p.buttons != 0 { if (*had | p.buttons).count_ones() < 4 { *had |= p.buttons; } } else if *had != 0 { if let Some(m) = &mut d.pad { m[*n] = *had; } self.asking = None; }
    }
    /// Draws the open window over the picture
    pub fn draw(&self, px: &mut [u32], font: &Font, f: Option<&Flow>, pads: &[Pad]) {
        let Some(page) = self.page else { if let Some(f) = f.filter(|f| f.pause != 0 && f.play.is_some()) { let from = px.len() / 3 * 2; for c in &mut px[from..] { *c = (*c >> 1 & 0x7f7f7f) + (*c >> 3 & 0x1f1f1f); } let code = f.code_after(); vases(px, f, 88, 204, std::array::from_fn(|i| if f.found >> i & 1 != 0 { code[i] } else { 4 }), f.found); let s = format!("Vases {} of 4", f.found.count_ones()); let x = (W - font.width(&s)) / 2; font.big(px, x + 1, 219, &s, 0); font.big(px, x, 218, &s, WHITE); } return }; for c in px.iter_mut() { *c = *c >> 2 & 0x3f3f3f; } let rows = self.rows(f, pads);
        let head = match page { Page::Help => "Help", Page::Restart => "Restart Level", Page::Options => "Options", Page::Keys => "Keyboard", Page::Pads => "GamePad" }; font.big(px, (W - font.width(head)) / 2, 10, head, GOLD); let mut y = 34;
        if page == Page::Help {
            let k = f.map_or(Settings::default().keys, |f| f.config.keys.clone()); let keys: Vec<String> = NAMES.iter().zip(&k).map(|(n, k)| format!("{n}: {}", shown(k))).collect();
            for t in [keys.join(". ") + ".", "Walk into the boulder to lift it; the sword key puts it down, Up and the sword key throws it into the screen. Down crouches, or makes a ground pound near the top of a jump. Hold the power punch key for a full one. Escape, Space or Enter pauses a level. In menus, choose with the arrows and confirm with Space, Enter or jump.".into(), "F1 Help, F2 Options, F3 Restart Level (in the main menu), F4 level editor (in a level), Alt+Enter full screen.".into(), "HERCULES. The game is copyright Disney Interactive 1997; this program holds none of its files.".into()] { y = small_lines(px, 10, y, &t, WHITE) + 5; }
        }
        let row = self.row.min(rows.len().saturating_sub(1)); let mark = if rows.get(row).is_some_and(|r| r.on) { row } else { rows.iter().position(|r| r.on).unwrap_or(row) };
        for (i, r) in rows.iter().enumerate() { let c = if !r.on { GREY } else if i == mark { GOLD } else { WHITE }; if i == mark { font.big(px, 24, y, ">", GOLD); } font.big(px, 40, y, &r.text, c); if !r.value.is_empty() { font.big(px, 40.max(180), y, &r.value, c); } y += 15; }
        if let (Some(Row { act: Do::Level(l), on: true, .. }), Some(f)) = (rows.get(mark), f) { if let Some(code) = f.password_of(*l) { font.big(px, 210 - font.width("Password") / 2, 74, "Password", WHITE); vases(px, f, 138, 136, code, 15); } }
        let note = match page { Page::Options if !f.is_some_and(|f| f.at_menu()) => "Difficulty, lives and mods are only available during the Title's main menu.", Page::Options => "Music needs a recording of audio track 2 of the game CD, as TRACK2.WAV beside the game files.", Page::Pads if rows.len() < 2 => "No gamepad found. Press a button on it and open this window again.", Page::Pads if self.asking.is_some() => "SPACE clears the button selection.", _ => "" }; small_lines(px, 10, y + 4, note, WHITE);
    }
}

/// The four vases in a row, the first with its foot at x, y; those that are not lit are dark
fn vases(px: &mut [u32], f: &Flow, x: i32, y: i32, symbols: [i32; 4], lit: i32) {
    let Some((bank, rgb)) = &f.vases else { return };
    for i in 0..4 { let Some(p) = bank.frame(POTS[i] + symbols[i]) else { continue }; for t in p.tiles.iter().rev() { if let Some(tex) = &t.tex {
        if hd::on() && size(px) == hd::K as i32 { let m = hd::pic(tex, rgb); let k = hd::K as i32; for v in 0..t.h * k { for u in 0..t.w * k { let c = m.px.get((t.v * k + v) as usize * m.w + (t.u * k + u) as usize).copied().unwrap_or(0) & 0xffffff; let (a, b) = ((x + i as i32 * 49 + t.x) * k + u, (y + t.y) * k + v); if c != 0 && (0..W * k).contains(&a) && (0..H * k).contains(&b) { px[(b * W * k + a) as usize] = if lit >> i & 1 != 0 { c } else { c >> 2 & 0x3f3f3f }; } } } continue; }
        for v in 0..t.h { for u in 0..t.w {
        let c = tex.px.get(((t.v + v) * tex.w + t.u + u) as usize).copied().unwrap_or(0) as usize * 3; if c == 0 { continue; } let c = (rgb.or0(c) as u32) << 16 | (rgb.or0(c + 1) as u32) << 8 | rgb.or0(c + 2) as u32;
        dot(px, x + i as i32 * 49 + t.x + u, y + t.y + v, if lit >> i & 1 != 0 { c } else { c >> 2 & 0x3f3f3f });
    } } } } }
}

pub const WHITE: u32 = 0xe6e2d6;
pub const GOLD: u32 = 0xffc020;
pub const GREY: u32 = 0x707070;
/// Real dots in one of the 320 x 240, each way: 1, or more for an HD picture
pub fn size(px: &[u32]) -> i32 { (px.len() as i32 / (W * H)).isqrt() }
pub fn dot(px: &mut [u32], x: i32, y: i32, c: u32) { if (0..W).contains(&x) && (0..H).contains(&y) { let k = size(px); for j in 0..k { let o = ((y * k + j) * W * k + x * k) as usize; px[o..o + k as usize].fill(c); } } }
/// 5 x 7 dots, column by column, lowest bit on top; from the space on. For what the game's own lettering lacks, and for messages before its files are read
const DOTS: [[u8; 5]; 95] = [[0, 0, 0, 0, 0], [0, 0, 95, 0, 0], [0, 7, 0, 7, 0], [20, 127, 20, 127, 20], [36, 42, 127, 42, 18], [35, 19, 8, 100, 98], [54, 73, 86, 32, 80], [0, 0, 7, 0, 0], [0, 28, 34, 65, 0], [0, 65, 34, 28, 0], [42, 28, 127, 28, 42], [8, 8, 62, 8, 8], [0, 128, 112, 48, 0], [8, 8, 8, 8, 8], [0, 0, 96, 96, 0], [32, 16, 8, 4, 2],
    [62, 81, 73, 69, 62], [0, 66, 127, 64, 0], [114, 73, 73, 73, 70], [33, 65, 73, 77, 51], [24, 20, 18, 127, 16], [39, 69, 69, 69, 57], [60, 74, 73, 73, 49], [65, 33, 17, 9, 7], [54, 73, 73, 73, 54], [70, 73, 73, 41, 30], [0, 0, 20, 0, 0], [0, 64, 52, 0, 0], [0, 8, 20, 34, 65], [20, 20, 20, 20, 20], [0, 65, 34, 20, 8], [2, 1, 89, 9, 6], [62, 65, 93, 89, 78],
    [124, 18, 17, 18, 124], [127, 73, 73, 73, 54], [62, 65, 65, 65, 34], [127, 65, 65, 65, 62], [127, 73, 73, 73, 65], [127, 9, 9, 9, 1], [62, 65, 65, 81, 115], [127, 8, 8, 8, 127], [0, 65, 127, 65, 0], [32, 64, 65, 63, 1], [127, 8, 20, 34, 65], [127, 64, 64, 64, 64], [127, 2, 28, 2, 127], [127, 4, 8, 16, 127], [62, 65, 65, 65, 62], [127, 9, 9, 9, 6], [62, 65, 81, 33, 94], [127, 9, 25, 41, 70], [38, 73, 73, 73, 50], [3, 1, 127, 1, 3], [63, 64, 64, 64, 63], [31, 32, 64, 32, 31], [63, 64, 56, 64, 63], [99, 20, 8, 20, 99], [3, 4, 120, 4, 3], [97, 89, 73, 77, 67],
    [0, 127, 65, 65, 0], [2, 4, 8, 16, 32], [0, 65, 65, 127, 0], [4, 2, 1, 2, 4], [64, 64, 64, 64, 64], [0, 1, 2, 4, 0], [32, 84, 84, 120, 64], [127, 40, 68, 68, 56], [56, 68, 68, 68, 40], [56, 68, 68, 40, 127], [56, 84, 84, 84, 24], [0, 8, 126, 9, 2], [24, 164, 164, 156, 120], [127, 8, 4, 4, 120], [0, 68, 125, 64, 0], [32, 64, 64, 61, 0], [127, 16, 40, 68, 0], [0, 65, 127, 64, 0], [124, 4, 120, 4, 120], [124, 8, 4, 4, 120], [56, 68, 68, 68, 56], [252, 24, 36, 36, 24], [24, 36, 36, 24, 252], [124, 8, 4, 4, 8], [72, 84, 84, 84, 36], [4, 4, 63, 68, 36], [60, 64, 64, 32, 124], [28, 32, 64, 32, 28], [60, 64, 48, 64, 60], [68, 40, 16, 40, 68], [76, 144, 144, 144, 124], [68, 100, 84, 76, 68], [0, 8, 54, 65, 0], [0, 0, 119, 0, 0], [0, 65, 54, 8, 0], [2, 1, 2, 4, 2]];
pub fn small(px: &mut [u32], x: i32, y: i32, s: &str, c: u32) { for (n, ch) in s.chars().enumerate() { let d = (ch as usize).checked_sub(32).and_then(|i| DOTS.get(i)).unwrap_or(&DOTS[31]); for (i, col) in d.iter().enumerate() { for j in 0..8 { if col >> j & 1 != 0 { dot(px, x + n as i32 * 6 + i as i32, y + j, c); } } } } }
/// Words in as many lines as they need; returns the place below them
pub fn small_lines(px: &mut [u32], x: i32, mut y: i32, s: &str, c: u32) -> i32 { let most = ((W - 2 * x) / 6) as usize; let mut l = String::new(); for w in s.split_whitespace() { if !l.is_empty() && l.chars().count() + 1 + w.chars().count() > most { small(px, x, y, &l, c); l.clear(); y += 9; } if !l.is_empty() { l.push(' '); } l += w; } if !l.is_empty() { small(px, x, y, &l, c); y += 9; } y }
/// The small lettering of the game's panel picture (STPANEL1.DAT), twice as large; without that file the dots above
#[derive(Default)]
pub struct Font { pub panel: Option<Bytes> }
impl Font {
    /// Place of a sign in the panel picture and its size; colour 26 is the ink
    fn find(&self, ch: char) -> Option<(usize, i32, i32)> { let n = ch.to_ascii_uppercase() as usize; match ch.to_ascii_uppercase() { 'A'..='Z' => Some((98 * 256 + 120 + (n - 65) * 4, 3, 5)), '+' => Some((98 * 256 + 224, 3, 5)), '-' => Some((98 * 256 + 228, 3, 5)), '0'..='9' => { let n = n - 48; Some(((n / 2 * 8 + 1) * 256 + 232 + n % 2 * 6, 5, 6)) } _ => None } }
    pub fn big(&self, px: &mut [u32], mut x: i32, y: i32, s: &str, c: u32) {
        for ch in s.chars() { if let (Some(p), Some((at, w, h))) = (&self.panel, self.find(ch)) { for j in 0..h * 2 { for i in 0..w * 2 { if p.or0(at + (j / 2 * 256 + i / 2) as usize) == 26 { dot(px, x + i, y + j, c); } } } x += w * 2 + 2; } else { small(px, x, y + 2, ch.encode_utf8(&mut [0; 4]), c); x += 7; } }
    }
    pub fn width(&self, s: &str) -> i32 { s.chars().map(|c| if self.panel.is_some() { self.find(c).map_or(7, |g| g.1 * 2 + 2) } else { 7 }).sum() }
}
/// A message instead of the game
pub fn message(px: &mut [u32], text: &str) { px.fill(0x14181c); small(px, 130, 20, "HERCULES", GOLD); let mut y = 50; for l in text.lines() { y = small_lines(px, 16, y, l, WHITE) + 4; } }

/// The keyboard as the page keeps it. down: keys that are held, by code, with the action they stand for
#[derive(Default)]
pub struct Board { down: HashMap<String, String>, keys: HashMap<String, bool>, pressed: HashMap<String, bool>, alt: bool, /** 00408040: after a window has closed the keyboard counts again when all keys are up */ quiet: bool }
impl Board {
    fn action(c: &str, s: &Settings) -> Option<String> { match c { "Escape" => Some("esc".into()), "Space" | "Enter" | "NumpadEnter" => Some("space".into()), _ => KEYS.iter().zip(&s.keys).find(|(_, k)| *k == c && !c.is_empty()).map(|(n, _)| n.0.into()) } }
    /// Notes that a key is held, also while a window is open
    pub fn note(&mut self, c: &str, s: &Settings) { self.down.insert(c.into(), Self::action(c, s).unwrap_or_default()); }
    pub fn press(&mut self, c: &str, repeat: bool, alt: bool, s: &Settings) {
        let a = Self::action(c, s); if alt { self.alt = true; if let (Some(a), false) = (a, repeat) { self.keys.insert(a, true); } return; } // 00407f30: no keys while Alt is down
        if let (Some(a), true, false) = (a, s.keys_on, repeat) { self.keys.insert(a.clone(), true); self.pressed.insert(a, true); } // a key held while a window closes counts again only after it was let go (00408040)
    }
    pub fn release(&mut self, c: &str, s: &Settings) { if let Some(a) = self.down.remove(c).or_else(|| Self::action(c, s)) { self.keys.insert(a, false); } }
    pub fn alt_up(&mut self) { if self.alt { self.alt = false; for (n, on) in &self.keys { if *on { self.pressed.insert(n.clone(), true); } } } }
    /// A window opens
    pub fn hush(&mut self) { self.quiet = true; self.keys.clear(); }
    /// Another program comes to the front
    pub fn away(&mut self) { self.hush(); self.alt = false; self.down.clear(); }
    /// The keys of a tick; pad and before: what the gamepad does now and did in the tick before
    pub fn tick(&mut self, pad: &[(&str, bool)], before: &[(&str, bool)]) -> crate::level::Keys {
        if self.quiet { self.quiet = !self.down.is_empty(); } if self.alt || self.quiet { self.pressed.clear(); } let mut k = crate::level::Keys::default(); let is = |l: &[(&str, bool)], n: &str| l.iter().any(|p| p.0 == n && p.1); let has = |m: &HashMap<String, bool>, n: &str| m.get(n).copied().unwrap_or(false);
        for n in KEYS.iter().map(|k| k.0).chain(["start", "esc", "space"]) { let (p, new) = (is(pad, n), has(&self.pressed, n)); k.set(n, has(&self.keys, n) && !self.alt && !self.quiet || new || p, new || p && !is(before, n)); } self.pressed.clear(); k
    }
}
/// The gamepad as actions (00407e90): directions beyond a third of the way, up to three buttons for each action. 00407c50: whole hundredths, rounded down, more than 33
pub fn pad_keys(p: Option<Pad>, map: Option<[u32; 6]>) -> Vec<(&'static str, bool)> { let Some(p) = p else { return vec![] }; let a = crate::menu::pad_actions(p.buttons, &map.unwrap_or(USUAL)); crate::menu::PADS.iter().copied().zip(a).chain([("left", p.x < -0.33), ("right", p.x >= 0.34), ("up", p.y < -0.33), ("down", p.y >= 0.34)]).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn board() {
        let s = Settings::default(); let mut b = Board::default(); let go = |b: &mut Board| b.tick(&[], &[]); b.note("KeyZ", &s); b.press("KeyZ", false, false, &s); let k = go(&mut b); assert!(k.jump && k.jump_pressed); let k = go(&mut b); assert!(k.jump && !k.jump_pressed); b.release("KeyZ", &s); assert!(!go(&mut b).jump);
        b.note("KeyZ", &s); b.press("KeyZ", false, false, &s); b.release("KeyZ", &s); let k = go(&mut b); assert!(k.jump && k.jump_pressed, "a tap between two ticks counts"); // the same tick
        b.note("Enter", &s); b.hush(); assert_eq!(go(&mut b), Default::default()); b.note("KeyZ", &s); b.press("KeyZ", false, false, &s); assert_eq!(go(&mut b), Default::default(), "quiet until all keys are up"); b.release("Enter", &s); b.release("KeyZ", &s); assert_eq!(go(&mut b), Default::default()); b.note("Escape", &s); b.press("Escape", false, false, &s); assert!(go(&mut b).esc_pressed); b.away();
        b.press("KeyX", false, true, &s); assert_eq!(go(&mut b), Default::default(), "no keys with Alt"); b.alt_up(); let k = go(&mut b); assert!(k.sword && k.sword_pressed); let off = Settings { keys_on: false, ..s }; b.away(); b.press("KeyZ", false, false, &off); assert_eq!(go(&mut b), Default::default());
        let p = pad_keys(Some(Pad { index: 0, buttons: 5, x: 0.34, y: -0.5 }), None); let k = b.tick(&p, &[]); assert!(k.sword && k.sword_pressed && k.jump && k.right && k.up && !k.down && !k.left); assert!(!b.tick(&p, &p).sword_pressed); assert!(pad_keys(None, None).is_empty());
    }
    #[test] fn windows() {
        let mut u = Ui { page: Some(Page::Options), draft: Some(Settings::default()), ..Default::default() }; let go = |u: &mut Ui, l: &[&str], p: &[Pad]| for c in l { u.key(c, false, None, p); };
        go(&mut u, &["Enter", "ArrowDown", "Enter"], &[]); assert!(u.asking == Some((1, 0))); go(&mut u, &["Enter"], &[]); assert!(u.asking.is_some(), "Enter cannot be chosen"); go(&mut u, &["KeyX"], &[]); let d = u.draft.as_ref().unwrap(); assert_eq!((d.keys[1].as_str(), d.keys[4].as_str()), ("KeyX", ""), "the sword loses its key"); assert_eq!(Settings::read(&d.text()), *d);
        go(&mut u, &["Escape", "ArrowDown", "ArrowDown", "Enter", "ArrowDown", "ArrowDown", "ArrowLeft"], &[]); let d = u.draft.as_ref().unwrap(); assert!(!d.sfx && d.volume == 16383 - 819); go(&mut u, &["ArrowDown"], &[]); assert_eq!(u.row, 8, "difficulty and lives are locked outside the main menu"); go(&mut u, &["Escape"], &[]); assert!(!u.busy());
        let mut p = [Pad::default(), Pad { index: 3, ..Default::default() }]; let mut u = Ui { page: Some(Page::Pads), draft: Some(Settings { pad: Some(USUAL), ..Default::default() }), ..Default::default() }; go(&mut u, &["Enter", "ArrowDown", "Enter"], &p); assert_eq!(u.draft.as_ref().unwrap().joy, 3); assert!(u.asking == Some((0, 0)));
        p[1].buttons = 1; u.poll(&p); p[1].buttons = 6; u.poll(&p); p[1].buttons = 8; u.poll(&p); p[1].buttons = 0; u.poll(&p); assert_eq!(u.draft.as_ref().unwrap().pad.unwrap()[0], 7, "three buttons at most"); go(&mut u, &["Enter", "Space"], &p); assert_eq!(u.draft.as_ref().unwrap().pad.unwrap()[0], 0);
    }
}
