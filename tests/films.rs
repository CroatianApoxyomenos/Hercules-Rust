//! Which films are shown when. Needs the game files in payload/, else it is passed over
use hercules::{level::*, levels, menu::*};
fn flow(films: &[i32], difficulty: i32) -> Option<Flow> {
    if !std::path::Path::new("payload/HERCULES.FS").exists() { return None; } let f = Files { eng3: None, ..Files::test().unwrap() };
    let mut f = Flow::new(f, Box::new(levels), Settings { difficulty, ..Default::default() }, Box::new(|_| {})).unwrap(); f.films = films.to_vec(); Some(f)
}
fn key(n: &str) -> Keys { let mut k = Keys::default(); k.set(n, true, true); k }
fn list(f: &Flow) -> Vec<i32> { f.reels.iter().map(|r| r.n).collect() }
fn end(f: &mut Flow, over: Over) { f.play.as_mut().unwrap().stat().over = over; while f.play.is_some() { f.update(&Keys::default()).unwrap(); } }
const ALL: [i32; 23] = [1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 25, 27];

#[test] fn start_of_the_program() {
    let Some(mut f) = flow(&ALL, 1) else { return }; f.boot(); assert_eq!(list(&f), [1, 2, 3]); assert!(!f.film_keys(&Keys::default()).unwrap()); assert!(f.film_keys(&key("space")).unwrap()); assert_eq!(list(&f), [2, 3]); assert!(f.film_keys(&key("esc")).unwrap()); assert_eq!(list(&f), [3]); assert!(!f.film_keys(&key("esc")).unwrap()); f.film_over().unwrap(); assert!(f.reels.is_empty());
    let mut f = flow(&ALL, 1).unwrap(); f.boot(); f.film_keys(&key("esc")).unwrap(); assert_eq!(list(&f), [3]); // Escape passes over the logos
}
#[test] fn lost_and_asked() {
    let Some(mut f) = flow(&ALL, 1) else { return }; f.begin(1, "").unwrap(); f.continues = 2; end(&mut f, Over::Lost); assert_eq!(list(&f), [4, 22]); f.film_over().unwrap(); assert!(!f.film_keys(&Keys::default()).unwrap()); f.film_keys(&key("space")).unwrap(); assert_eq!((list(&f), f.continues, f.kind()), (vec![21], 1, Some(Kind::Story)));
    for no in ["esc", "charge", ""] { f.reels.clear(); f.begin(6, "").unwrap(); f.continues = 2; end(&mut f, Over::Lost); assert_eq!(list(&f), [20, 22]); f.film_over().unwrap(); if no.is_empty() { f.film_over().unwrap(); } else { f.film_keys(&key(no)).unwrap(); } assert_eq!((list(&f), f.kind()), (vec![9, 3], Some(Kind::Menu))); }
    f.film_keys(&key("esc")).unwrap(); assert!(f.reels.is_empty()); f.begin(9, "").unwrap(); f.continues = 0; end(&mut f, Over::Lost); assert_eq!(list(&f), [8, 9, 3]);
}
#[test] fn between_levels() {
    for (level, difficulty, film) in [(1, 1, vec![]), (3, 1, vec![12]), (5, 1, vec![13]), (6, 1, vec![14]), (7, 0, vec![17]), (9, 0, vec![]), (9, 1, vec![25]), (11, 1, vec![27]), (11, 2, vec![15])] {
        let Some(mut f) = flow(&ALL, difficulty) else { return }; f.begin(level, "").unwrap(); end(&mut f, Over::Complete); assert_eq!((list(&f), f.kind()), (vec![], Some(Kind::Tally))); let mut n = 0; while f.kind() == Some(Kind::Tally) { n += 1; assert!(n < 20000); f.update(&if n % 8 == 0 { key("jump") } else { Keys::default() }).unwrap(); } assert_eq!(list(&f), film, "level {level}");
    }
}
#[test] fn without_films() { let Some(mut f) = flow(&[], 1) else { return }; f.boot(); f.begin(1, "").unwrap(); f.continues = 1; end(&mut f, Over::Lost); assert_eq!((list(&f), f.kind()), (vec![], Some(Kind::Continue))); }
