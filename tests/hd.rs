//! The HD picture has to show the same as the small one: each of its 4 x 4 dots together about the colour of the small dot. HDROOT: a folder data-hd to test with; SHOTS: pictures of it are written there
use hercules::{hd, level::*, levels, menu::*};
fn save(n: &str, w: u32, px: &[u32]) { let mut e = png::Encoder::new(std::fs::File::create(n).unwrap(), w, px.len() as u32 / w); e.set_color(png::ColorType::Rgb); e.write_header().unwrap().write_image_data(&px.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>()).unwrap(); }
/// Mean difference of a colour value, of 255
fn compare(f: &mut Flow, name: &str) -> f64 {
    let (p, c) = (f.draw(), f.rgb()); let mut big = vec![]; hd::copy(&mut big); assert_eq!(big.len(), p.len() * 16); let mut d = 0; for (n, i) in p.iter().enumerate() { let (x, y) = (n % 320 * 4, n / 320 * 4); for k in 0..3 { let mut s = 0; for q in 0..16 { s += (big[(y + q / 4) * 1280 + x + q % 4] >> (16 - 8 * k) & 255) as i32; } d += (s / 16 - c.or0(*i as usize * 3 + k) as i32).abs(); } }
    if let Ok(s) = std::env::var("SHOTS") { save(&format!("{s}/{name}.png"), 1280, &big); save(&format!("{s}/{name}-small.png"), 320, &p.iter().map(|i| hd::colour(&c, *i) & 0xffffff).collect::<Vec<_>>()); } d as f64 / (p.len() * 3) as f64
}
fn flow() -> Flow { let root = std::env::var_os("HDROOT").map(Into::into); hd::folders(root, None); hd::turn(true); Flow::new(Files::test().unwrap(), Box::new(levels), Settings { unlocked: [9, 11, 1], ..Default::default() }, Box::new(|_| ())).unwrap() }
fn go(l: i32) {
    let mut f = flow(); f.begin(l, "").unwrap(); let (mut n, mut worst, mut all, mut first) = (0, 0f64, vec![], 0.0);
    while n < 420 && f.play.is_some() { let mut k = Keys::default(); k.set("right", n % 160 < 120, false); k.set("jump", n % 50 < 12, n % 50 == 0); k.set("sword", n % 37 < 3, n % 37 == 0); f.update(&k).unwrap(); n += 1; let a = std::time::Instant::now(); if n % 60 == 0 { let d = compare(&mut f, &format!("l{l}-{n}")); println!("level {l} tick {n}: {d:.2}"); worst = worst.max(d); } else { f.draw(); let t = a.elapsed().as_secs_f64() * 1000.0; if n == 1 { first = t; } else { all.push(t); } } }
    all.sort_by(f64::total_cmp); println!("level {l}: worst {worst:.2}; picture: middle {:.1} ms, 95% {:.1}, slowest {:.0}; first {:.0}", all[all.len() / 2], all[all.len() * 95 / 100], all[all.len() - 1], first); assert!(worst < 14.0, "level {l}: {worst}");
}
macro_rules! level { ($($n:ident $l:expr),*) => { $(#[test] fn $n() { go($l) })* } }
level!(training 1, gauntlet 2, forest 3, thebes 5, hydra 6, medusa 7, cyclops 8, titans 9, torment 10, vortex 11);
#[test] fn screens() {
    let mut f = flow(); while !f.at_menu() { f.update(&Keys::default()).unwrap(); } let (mut worst, mut all) = (0f64, vec![]);
    for n in 0..700 { let mut k = Keys::default(); if n > 200 && n % 40 == 0 { k.set("jump", true, true); } f.update(&k).unwrap(); if n % 50 == 49 { let d = compare(&mut f, &format!("screen-{n}")); println!("screen {n}: {d:.2}"); worst = worst.max(d); } else { let a = std::time::Instant::now(); f.draw(); all.push(a.elapsed().as_secs_f64() * 1000.0); } } all.sort_by(f64::total_cmp); println!("menu and first level: middle {:.1} ms, 95% {:.1}", all[all.len() / 2], all[all.len() * 95 / 100]); assert!(worst < 14.0, "{worst}");
}
/// Of a small picture and its HD twin the one that was changed last is shown; a small one that only has a new date is not a change
#[test] fn changed() {
    use hercules::data::*; use std::{fs, rc::Rc, time::*}; let dir = std::env::temp_dir().join(format!("hercules-hd-{}", std::process::id())); let (hd_, plain) = (dir.join("data-hd"), dir.join("data")); hd::folders(Some(hd_.clone()), Some(plain.clone())); hd::turn(true); let rgb = Bytes::new([vec![0; 3], vec![0, 0, 255]].concat()); let (red, blue) = (0xffff0000, 0xff0000ff);
    let png = |f: &std::path::Path, n: u32, c: [u8; 4], age: u64| { fs::create_dir_all(f.parent().unwrap()).unwrap(); let file = fs::File::create(f).unwrap(); let mut e = png::Encoder::new(&file, n, n); e.set_color(png::ColorType::Rgba); e.write_header().unwrap().write_image_data(&c.repeat((n * n) as usize)).unwrap(); file.set_modified(SystemTime::now() - Duration::from_secs(age)).unwrap(); };
    for (name, made_for, ages, want) in [("same", true, [0, 90], red), ("small", false, [0, 90], blue), ("big", false, [90, 0], red)] {
        let t = [Tile { x: 0, y: 0, w: 8, h: 8, u: 0, v: 0, tex: Some(Rc::new(Pic::new(8, 8, vec![1; 64]))) }]; png(&plain.join(name).join("0001.png"), 8, [0, 0, 255, 255], ages[0]); png(&hd_.join(name).join("0001.png"), 32, [255, 0, 0, 255], ages[1]); fs::write(hd_.join(name).join("made-for.txt"), format!("1 {:08x}\n", if made_for { hd::print(&t) } else { 5 })).unwrap();
        hd::tell(&t, name, 1); assert!(hd::pic(t[0].tex.as_ref().unwrap(), &rgb).px.iter().all(|c| *c == want), "{name}");
    } fs::remove_dir_all(dir).unwrap();
}
/// The game does not notice whether HD is on: the same small pictures and random numbers
#[test] fn unnoticed() {
    let play = |on: bool| { let mut f = flow(); hd::turn(on); hercules::js::seed(5); f.begin(3, "").unwrap(); let mut l = vec![]; for n in 0..150 { let mut k = Keys::default(); k.set("right", true, n == 0); k.set("sword", n % 20 < 3, n % 20 == 0); f.update(&k).unwrap(); l.push(f.draw()); } (l, hercules::js::random_state()) }; let (a, b) = (play(false), play(true)); assert!(a == b);
}
/// The switch in the options counts at once: Escape afterwards does not take it back
#[test] fn switch() {
    let mut f = flow(); hd::folders(Some("data-hd".into()), None); let mut u = hercules::ui::Ui::default(); assert!(f.config.hd);
    for want in [false, true] { u.options(&mut f, &[]); for _ in 0..5 { u.key("ArrowDown", false, Some(&mut f), &[]); } assert!(u.key("Enter", false, Some(&mut f), &[]) == hercules::ui::Act::Changed && u.busy()); u.key("Escape", false, Some(&mut f), &[]); assert!(!u.busy() && f.config.hd == want); }
}
