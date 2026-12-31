//! Disney's Hercules, rebuilt. The levels are plain state machines: feed `Keys` once per tick and take a picture of 320 x 240 dots.
pub mod film;
pub mod folder;
pub mod hd;
pub mod plan;
pub mod audio;
pub mod data;
pub mod editor;
pub mod ent;
pub mod js;
pub mod level;
pub mod map;
pub mod menu;
pub mod play;
pub mod render;
pub mod run;
pub mod ui;

use {data::Res, level::Level, menu::Files, play::Play, run::Run};
/// Makes a level. 2, 8 and 10 are the running levels; the menus ask for them only when ENG3.DLL is there
pub fn levels(f: &Files, level: i32, difficulty: i32) -> Res<Box<dyn Level>> { Ok(match (level, &f.eng3) { (2 | 8 | 10, Some(t)) => Box::new(Run::new(&f.arc, t, level, difficulty)?), _ => Box::new(Play::new(&f.arc, &f.eng1, level, difficulty)?) }) }
