//! Mods: a folder whose files go before those of `data`. The last test needs the folder data, else it is passed over
use hercules::{data::*, folder::*, hd, menu::*, ui::*};
use std::{fs, path::*, time::*};
fn fresh(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("hercules-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
fn png(f: &Path, n: u32, c: [u8; 4], age: u64) { fs::create_dir_all(f.parent().unwrap()).unwrap(); let file = fs::File::create(f).unwrap(); let mut e = png::Encoder::new(&file, n, n); e.set_color(png::ColorType::Rgba); e.write_header().unwrap().write_image_data(&c.repeat((n * n) as usize)).unwrap(); file.set_modified(SystemTime::now() - Duration::from_secs(age)).unwrap(); }

#[test] fn settings() {
    let s = Settings { all_levels: true, extra: "Meine Götter".into(), ..Default::default() }; assert_eq!(Settings::read(&s.text()), s); let old = Settings::default(); assert_eq!(Settings::read(&old.text()), old); assert!(!old.text().contains("mod"));
    for bad in ["", ".", "..", "a/b", "a\\b", "C:", "a\"b", "a\nb"] { assert!(!mod_name(bad), "{bad}"); } let t = s.text().replace("Meine Götter", "../x"); assert_eq!(Settings::read(&t).extra, "", "no way out of the folder mods"); assert!(Settings::read(&t).all_levels);
}
/// The folder data is not written to; what was there before is kept
#[test] fn keeps_things() {
    let d = fresh("keep"); let f = Folder::new(&d.join("data"), None); let dir = "O:\\FOREST\\"; let file = |m: &str, n: &str| d.join("mods").join(m).join("maps/FOREST").join(n);
    assert_eq!(f.keep(dir, "0\n1 2 3 4\n").unwrap(), d.join("mods/my-mod")); assert_eq!(f.extra(), Some(d.join("mods/my-mod"))); assert_eq!(f.things(dir).unwrap(), [[[1, 2, 3, 4]]]); f.keep(dir, "0\n5 6 7 8\n").unwrap(); assert_eq!(f.things(dir).unwrap(), [[[5, 6, 7, 8]]]); assert_eq!(fs::read_to_string(file("my-mod", "things.bak")).unwrap(), "0\n1 2 3 4\n");
    f.sketch(dir, Some(vec![vec![]])); assert_eq!(f.things(dir).unwrap(), [[[0i32; 4]; 0]]); f.sketch(dir, None); assert_eq!(f.things(dir).unwrap().len(), 1); assert!(!d.join("data").exists()); assert_eq!(Folder::new(&d.join("data"), None).keep(dir, "0\n").unwrap(), d.join("mods/my-mod-2")); fs::remove_dir_all(d).unwrap();
}
/// A small picture of a mod is never hidden by the HD picture of the original, whatever their dates; an HD picture of the mod is always shown
#[test] fn hd_pictures() {
    let d = fresh("twin"); let (big, plain, m) = (d.join("data-hd"), d.join("data"), d.join("m")); png(&plain.join("s/0001.png"), 8, [0, 0, 255, 255], 90); png(&big.join("s/0001.png"), 32, [255, 0, 0, 255], 0); fs::create_dir_all(&m).unwrap(); let rgb = Bytes::new([vec![0; 3], vec![0, 0, 255]].concat());
    let look = || { let t = [Tile { x: 0, y: 0, w: 8, h: 8, u: 0, v: 0, tex: Some(std::rc::Rc::new(Pic::new(8, 8, vec![1; 64]))) }]; hd::turn(true); hd::tell(&t, "s", 1); hd::pic(t[0].tex.as_ref().unwrap(), &rgb).px[0] };
    hd::folders(Some(big), Some(plain)); assert_eq!(look(), 0xffff0000); hd::extra(Some(m.clone())); assert_eq!(look(), 0xffff0000); png(&m.join("s/0001.png"), 8, [0, 0, 255, 255], 9999); assert_eq!(look(), 0xff0000ff); png(&m.join("data-hd/s/0001.png"), 32, [0, 255, 0, 255], 99999); assert_eq!(look(), 0xff00ff00);
    hd::folders(None, None); assert!(hd::folder()); assert_eq!(look(), 0xff00ff00); hd::extra(None); assert!(!hd::folder()); fs::remove_dir_all(d).unwrap();
}
#[test] fn files_and_switches() {
    let data = Path::new("data"); if !data.join("story.txt").exists() { return; } let m = fresh("mod"); let a = Files::data(data).unwrap(); let hero = "P:\\SRC1\\HERO\\HERCULES\\ANIMPSX.BIN";
    fs::write(m.join("story.txt"), fs::read_to_string(data.join("story.txt")).unwrap().replace("text paused = PAUSED", "text paused = STOP")).unwrap(); png(&m.join("sprites/side/HERO/HERCULES/0020.png"), 40, [200, 30, 30, 255], 0); fs::create_dir_all(m.join("sounds")).unwrap(); let any = fs::read_dir(data.join("sounds")).unwrap().flatten().find(|e| e.file_name().to_string_lossy().starts_with("1001")).unwrap(); fs::copy(any.path(), m.join("sounds/1000-other.wav")).unwrap();
    let b = Files::modded(data, Some(&m)).unwrap(); assert_eq!((a.plan.words[1].as_str(), b.plan.words[1].as_str()), ("PAUSED", "STOP")); let w = |f: &Files, n| f.arc.bank(hero).unwrap().frame(n).unwrap().tiles.iter().map(|t| [t.x, t.y, t.w, t.h]).collect::<Vec<_>>(); assert_eq!((w(&b, 20).len(), w(&b, 20)[0][2]), (1, 40)); assert_ne!(w(&a, 20), w(&b, 20)); assert_eq!(w(&a, 21), w(&b, 21), "the rest comes from data");
    assert_eq!(b.arc.sound(1000).unwrap().pcm, a.arc.sound(1001).unwrap().pcm); assert_eq!(b.arc.sound(1002).unwrap().pcm, a.arc.sound(1002).unwrap().pcm); assert!(b.arc.trouble().is_none());
    fs::write(m.join("story.txt"), "[level 3]\npicture").unwrap(); assert!(Files::modded(data, Some(&m)).err().unwrap().contains("line 2")); fs::remove_dir_all(m).unwrap();
    // F2: all levels, and the mod, which counts after OK
    let mut f = Flow::new(a, Box::new(hercules::levels), Settings::default(), Box::new(|_| ())).unwrap(); while !f.at_menu() { f.update(&Default::default()).unwrap(); } f.mods = vec!["one".into(), "two".into()]; assert!(f.open(1) && !f.open(2)); let mut u = Ui::default(); u.options(&mut f, &[]);
    let mut go = |u: &mut Ui, l: &[&str]| { let mut r = Act::None; for c in l { r = u.key(c, false, Some(&mut f), &[]); } (r, f.config.clone(), [2, 10, 11].map(|l| f.open(l)), { let d = f.config.difficulty; f.config.difficulty = 0; let r = [9, 10, 11].map(|l| f.open(l)); f.config.difficulty = d; r }) }; let up = "ArrowUp";
    let (r, c, open, easy) = go(&mut u, &[up, up, up, "Enter", "Enter", up, "Enter", "ArrowDown", "ArrowDown", "Enter"]); assert_eq!((r, c.extra.as_str(), c.all_levels, open, easy, c.unlocked), (Act::Changed, "two", true, [true; 3], [true, false, false], [1; 3]), "beginners have no Torment and Vortex; progress stays as it is");
}
