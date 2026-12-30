//! Progress is kept when a level is finished. Needs the game files in payload/, else it is passed over
use hercules::{level::*, levels, menu::*, ui::*};
use std::{cell::RefCell, rc::Rc};
#[test] fn finished_levels_are_kept() {
    if !std::path::Path::new("payload/HERCULES.FS").exists() { return; }
    for difficulty in 0..3 { for how in ["", "jump", "start", "esc", "space"] {
        let kept = Rc::new(RefCell::new(vec![])); let k2 = kept.clone(); let mut f = Flow::new(Files::test().unwrap(), Box::new(levels), Settings { difficulty, ..Default::default() }, Box::new(move |s| k2.borrow_mut().push(s.unlocked))).unwrap(); f.begin(1, "").unwrap(); let mut n = 0;
        while f.level < 3 || f.play.is_none() { n += 1; if n > 20000 { break; } if let Some(g) = &mut f.play { g.stat().over = Over::Complete; } let mut k = Keys::default(); if !how.is_empty() && n % 8 == 0 { k.set(how, true, true); } f.update(&k).unwrap(); }
        if ["jump", "esc", "space"].contains(&how) { assert_eq!(f.level, 3); let want = std::array::from_fn(|d| if d as i32 <= difficulty { 3 } else { 1 }); assert_eq!(kept.borrow().last(), Some(&want)); assert_eq!(Settings::read(&f.config.text()).unlocked, want); } else { assert_eq!(kept.borrow().len(), 1, "kept before the tally is left"); }
    } }
}
/// The F3 list shows the same password as the vases after the level before; a paused level shows the vases that were taken
#[test] fn passwords_and_vases() {
    if !std::path::Path::new("payload/HERCULES.FS").exists() { return; }
    for difficulty in 0..3 {
        let mut f = Flow::new(Files::test().unwrap(), Box::new(levels), Settings { difficulty, ..Default::default() }, Box::new(|_| ())).unwrap();
        for (done, next) in [(1, 2), (2, 3), (3, 5), (5, 6), (6, 7), (7, 8), (8, 9), (9, 10), (10, 11)] { if difficulty == 0 && next > 9 { assert_eq!(f.password_of(next), None); } else { assert_eq!(f.password_of(next), Some(password(&f.files.title, difficulty * 12 + done))); } }
        let (font, ui) = (Font::default(), Ui::default()); f.begin(1, "").unwrap();
        for n in 0..2000 { if f.pause != 0 { break; } if let Some(g) = &mut f.play { g.stat().vases = 5; } let mut k = Keys::default(); if n % 8 == 0 { k.set("start", true, true); } f.update(&k).unwrap(); }
        assert_ne!(f.pause, 0); assert_eq!(f.found, 5); let mut px = vec![0; 320 * 240]; ui.draw(&mut px, &font, Some(&f), &[]);
        let light: Vec<bool> = (0..4).map(|i| (170..210).any(|y| (70..110).any(|x| px[y * 320 + x + i * 49] >> 16 & 255 > 130))).collect(); assert_eq!(light, [true, false, true, false]);
        let mut list = vec![0; 320 * 240]; f.menu().unwrap(); while !f.at_menu() { f.update(&Keys::default()).unwrap(); } f.config.unlocked = [2; 3]; let mut ui = Ui::default(); ui.restart(&f); ui.key("ArrowDown", false, Some(&mut f), &[]); ui.draw(&mut list, &font, Some(&f), &[]);
        for i in [0, 2] { for y in 172..206 { for x in 80 + i * 49..98 + i * 49 { assert_eq!(px[y * 320 + x], list[(y - 68) * 320 + x + 50], "vase {i} at {x} {y}"); } } }
    }
}
