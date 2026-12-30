//! Everything a level is made of besides Hercules: one record for all kinds of things, kept in a store and named by number (`Id`).
//! A number that was never set is NaN: it counts as "no" in `.t()`, fails every comparison and becomes 0 in `js::i`.
use std::rc::Rc;

/// Set and not zero
pub trait Truth { fn t(self) -> bool; }
impl Truth for f64 { #[inline] fn t(self) -> bool { self != 0.0 && !self.is_nan() } }
impl Truth for i32 { #[inline] fn t(self) -> bool { self != 0 } }
impl Truth for u32 { #[inline] fn t(self) -> bool { self != 0 } }
/// The number, or another one when it was never set
#[inline] pub fn or(v: f64, d: f64) -> f64 { if v.is_nan() { d } else { v } }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub struct Id(pub u32);
/// x0, y0, z0, x1, y1, z1
pub type Box6 = [f64; 6];

/// Names of the handlers of things; the value is the method that moves it
macro_rules! ais { ($($v:ident = $s:literal,)*) => {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Ai { $($v,)* }
    impl Ai { pub fn name(self) -> &'static str { match self { $(Ai::$v => $s,)* } } }
} }
include!("ais.rs");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ball { Rest, Held, Roll, Thrown }
#[derive(Clone, Copy, Debug)]
pub struct Foe { pub hurt: i32, pub hp: f64, pub bird: bool, pub fish: bool }

macro_rules! ent { (num { $($n:ident)* } flag { $($f:ident)* } id { $($r:ident)* } other { $($o:ident: $t:ty = $d:expr,)* }) => {
    #[derive(Clone)] pub struct Ent { $(pub $n: f64,)* $(pub $f: bool,)* $(pub $r: Option<Id>,)* $(pub $o: $t,)* }
    impl Default for Ent { fn default() -> Self { Ent { $($n: f64::NAN,)* $($f: false,)* $($r: None,)* $($o: $d,)* } } }
} }
ent! {
    num { // all of them NaN until they are set
        n x y z hx hy hz vx vy vz x0 y0 x1 y1 z1 dx dy dz ax ay az turn size sy sx ang glow lit mix cast hp st wait life left anim slab column check pick letter place no drawn_x
        aim amount ax_by ax_to born cloud cnt count cry cut dip disc drift drip every first flags free from g gear goal grow guard gust gx gy gz halo hits hops kick kind knocks lane last lean lies line load loops low mad need next noise_n odd order pace part phase pull q quake ride rock roll rounds run safe score seq shade shade_at shape shine shown shrink solid sound speed spin sway t tag tall then thrown told top turn1 turned turns v way word zone script at back prog dark deep sz own_pick extra_at rest rec
    }
    flag { above aimed always anew archer asleep away brake broken cell crate_ dead deck dir done down due dust exit far fell flip gone grip heard hide homing landed loud maker mean melts near on once out own pairs puff remade rise rope set shot shrinks shy still temp tumble up used wet wheel wide wild }
    id { id of own_id prey held_id tub to spot wind bolt fire foe0 extra }
    other {
        ty: i32 = 0, a: u32 = 0, list: u32 = 0, looks: u32 = 0, i: i32 = 0, moves: i32 = 0, frame: i32 = 0, bank: i32 = 0, mark: i32 = 0,
        ai: Option<Ai> = None, run_ai: Option<Ai> = None, awake: Option<bool> = None, unseen: Option<bool> = None, own_a: u32 = 0, ball: Option<Ball> = None, foe: Option<Foe> = None,
        mx: Option<[f64; 4]> = None, my: Option<[f64; 4]> = None, mz: Option<[f64; 4]> = None,
        off: Option<[f64; 3]> = None, flat: Option<[f64; 2]> = None, was: Option<[f64; 3]> = None, drawn_at: Option<[f64; 3]> = None, scr: Option<[f64; 2]> = None,
        boulder: &'static str = "", reach: Option<[f64; 2]> = None, noise: [i32; 8] = [0; 8], stages: Vec<i32> = vec![], to3: [f64; 3] = [f64::NAN; 3], fly: [[f64; 4]; 3] = [[f64::NAN; 4]; 3], neg: [bool; 3] = [false; 3], spin3: Option<[f64; 3]> = None,
        kids: Vec<Id> = vec![], parts: Vec<Id> = vec![], base: Option<Rc<Ent>> = None,
    }
}

/// All things made since the level began. A thing that is gone keeps its record, because others may still look at it.
/// shortcut: grows by about 1 KB for every thing made; sweep it between lives if a level ever lasts for hours
#[derive(Default)]
pub struct Store { pub v: Vec<Ent> }
impl Store { pub fn add(&mut self, mut e: Ent) -> Id { let id = Id(self.v.len() as u32); e.id = Some(id); self.v.push(e); id } }
impl std::ops::Index<Id> for Store { type Output = Ent; #[inline] fn index(&self, i: Id) -> &Ent { &self.v[i.0 as usize] } }
impl std::ops::IndexMut<Id> for Store { #[inline] fn index_mut(&mut self, i: Id) -> &mut Ent { &mut self.v[i.0 as usize] } }
