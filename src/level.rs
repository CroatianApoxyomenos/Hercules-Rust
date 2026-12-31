//! What every level, of either kind, offers to the menus, the sound and the window.
use crate::data::{Bytes, Palette, Tables};
use crate::ent::Id;
use std::rc::Rc;

macro_rules! keys { ($($n:ident $p:ident)*) => {
    /// The keys of one tick; `_pressed`: newly down
    #[derive(Clone, Copy, Default, Debug, PartialEq)] pub struct Keys { $(pub $n: bool, pub $p: bool,)* }
    impl Keys {
        pub const NAMES: &'static [&'static str] = &[$(stringify!($n),)*];
        pub fn set(&mut self, name: &str, down: bool, pressed: bool) { match name { $(stringify!($n) => { self.$n = down; self.$p = pressed; })* _ => {} } }
        pub fn held(&self, name: &str) -> bool { match name { $(stringify!($n) => self.$n,)* _ => false } }
        /// None of the keys counts as newly pressed
        pub fn stale(&mut self) { $(self.$p = false;)* }
    }
} }
keys! { left left_pressed right right_pressed up up_pressed down down_pressed jump jump_pressed punch punch_pressed sword sword_pressed charge charge_pressed start start_pressed prev prev_pressed next next_pressed weapon weapon_pressed esc esc_pressed space space_pressed }
impl Keys {
    /// One bit per key: left, right, up, down, jump, punch, sword, charge, weapon, start, prev, next. `was`: the bits of the tick before
    pub fn from_bits(now: u32, was: u32) -> Keys { let mut k = Keys::default(); for (n, name) in ["left", "right", "up", "down", "jump", "punch", "sword", "charge", "weapon", "start", "prev", "next"].iter().enumerate() { let b = 1 << n; k.set(name, now & b != 0, now & !was & b != 0); } k }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Over { #[default] No, Complete, Lost }
/// Life, points and lives of the player
#[derive(Clone, Debug)]
pub struct Stat {
    pub health: i32, pub max: i32, pub shown: i32, pub shown_max: i32, pub lives: i32, pub coins: i32, pub letters: i32, pub vases: i32, pub deaths: i32, pub total: i32, pub over: Over, pub endless: bool,
    pub ammo: [i32; 5], pub reload: [i32; 5], pub gauge: i32, pub charge: i32, pub quick: i32, pub had: i32, pub gained: i32, pub roll: i32, pub chime: i32, pub wait: i32, /** all powers at the start of a life: the cheat */ pub full: Option<[bool; 5]>,
    pub icon_lives: Option<i32>, pub icon_power: Option<i32>, pub goal_lives: i32, pub goal_power: i32, pub up_lives: i32,
}
impl Default for Stat { fn default() -> Self { Stat { health: 128, max: 128, shown: 0, shown_max: 0, lives: 3, coins: 0, letters: 0, vases: 0, deaths: 0, total: 0, over: Over::No, endless: false, ammo: [0; 5], reload: [0; 5], gauge: 0, charge: 0, quick: 0, had: 0, gained: 0, roll: 0, chime: 0, wait: 0, full: None, icon_lives: None, icon_power: None, goal_lives: 0, goal_power: 0, up_lives: 0 } } }

/// Who makes a sound
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Who { Hero, Thing(Id), Spot(f64, f64, f64) }
/// A call for a sound: number with the flags described in audio.rs, the thing it goes with, and where it is heard first
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sfx { pub id: i32, pub at: Option<Who>, pub from: Option<Who> }

pub trait Level {
    fn update(&mut self, k: &Keys);
    /// 320 x 240 dots
    fn draw(&mut self) -> Vec<u8>;
    fn stat(&mut self) -> &mut Stat;
    fn number(&self) -> i32;
    fn tables(&self) -> Rc<Tables>;
    fn pal(&self) -> Rc<Palette>;
    fn panel(&self) -> Option<Bytes> { None }
    /// The sounds asked for since the last call
    fn take_sounds(&mut self) -> Vec<Sfx>;
    /// Speech asked for: 0 none, -1 silence, other negative numbers cut off the old one
    fn take_speech(&mut self) -> i32;
    /// The picture is to become dark: 0 no, 1 yes, 2 quickly
    fn take_fade(&mut self) -> i32;
    /// A new life has begun since the last call, also with the cheat, which counts no death: the picture comes in again. Only the running levels say so; for the others compare the deaths
    fn take_born(&mut self) -> bool { false }
    /// Light of the picture, of 128
    fn set_dusk(&mut self, v: i32);
    fn set_paused(&mut self, on: bool);
    fn paused(&self) -> bool;
    fn set_difficulty(&mut self, d: i32);
    /// He dies or has won: the pause key does nothing
    fn busy(&self) -> bool;
    /// Starts at a later point, for the demos: checkpoint = n, respawn(), invuln = 0. The menus add the life before it and clear deaths and fade after it (`begin` in menu.js)
    fn start_at(&mut self, checkpoint: i32);
    /// Stands in for a level that cannot run: the menus go on to the next one
    fn skip(&self) -> bool { false }
    /// Screen column and half the depth of a thing, or None when it is not drawn
    fn place(&mut self, who: Who) -> Option<(i32, i32)>;
    /// Gone or put to sleep: its sounds end
    fn gone(&self, who: Who) -> bool;
    /// The things of the level; a sound is not heard before its thing has been here for a tick. Empty where that rule does not count
    fn things(&self) -> Vec<Id> { vec![] }
    /// Way and place that are looked at, for the editor
    fn eye(&self) -> Option<(usize, [f64; 3])> { None }
    /// The fight with Nessus has begun: other sounds and other music
    fn arena(&self) -> bool { false }
}
