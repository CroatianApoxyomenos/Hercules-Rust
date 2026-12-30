//! story.txt: order of the levels, their story cards, the films around them, the words over the picture
use crate::data::Res;
pub const TEXT: &str = include_str!("story.txt");
/// at, title: right of and below the middle. won: by difficulty. Films are numbers, 0 = none
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stage { pub level: i32, pub name: String, pub pic: String, pub at: [f64; 2], pub flip: bool, pub title: [f64; 2], pub title_pic: i32, pub before: i32, pub won: [i32; 3], pub lost: i32 }
/// words: demo, paused, go on, quit, sure, no, yes
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan { pub stages: Vec<Stage>, pub start: Vec<i32>, pub idle: i32, pub ask: i32, pub on: i32, pub over: Vec<i32>, pub credits: i32, pub easy: i32, pub words: [String; 7] }
const WORDS: [&str; 7] = ["text demo", "text paused", "text go on", "text quit", "text sure", "text no", "text yes"];
impl Plan {
    /// The order of the original
    pub fn usual() -> Plan { Plan::read(TEXT).expect("story.txt") }
    pub fn read(text: &str) -> Res<Plan> {
        let mut p = if text == TEXT { Plan::default() } else { Plan { stages: vec![], ..Plan::usual() } };
        for (n, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let line = line.trim(); if line.is_empty() || line.starts_with('#') { continue; } let bad = |why: &str| format!("story.txt, line {}: {why}: {line}", n + 1);
            if let Some(l) = line.strip_prefix("[level ").and_then(|l| l.strip_suffix(']')) {
                let level = l.trim().parse().map_err(|_| bad("not a number"))?; if !crate::menu::ORDER.contains(&level) { return Err(bad("there is no such level")); } if p.pos(level).is_some() { return Err(bad("this level is there twice")); }
                p.stages.push(Stage { level, ..Default::default() }); continue;
            }
            let (k, v) = line.split_once('=').ok_or_else(|| bad("= is missing"))?; let (k, v) = (k.trim(), v.trim()); let nums = || v.split_whitespace().map(|w| w.parse::<i32>().map_err(|_| bad("not a number"))).collect::<Res<Vec<i32>>>();
            let one = || nums().and_then(|l| if l.len() == 1 { Ok(l[0]) } else { Err(bad("one number is needed")) }); let two = || nums().and_then(|l| if l.len() == 2 { Ok([l[0] as f64, l[1] as f64]) } else { Err(bad("two numbers are needed")) });
            if let Some(w) = WORDS.iter().position(|w| *w == k) { p.words[w] = v.to_uppercase(); continue; }
            match k { "films at start" => p.start = nums()?, "film after waiting in the menu" => p.idle = one()?, "film question to continue" => p.ask = one()?, "film continue" => p.on = one()?, "films give up" => p.over = nums()?, "film after the credits" => p.credits = one()?, "easy ends after" => p.easy = one()?,
                _ => { let s = p.stages.last_mut().ok_or_else(|| bad("unknown name"))?; match k {
                    "name" => s.name = v.into(), "picture" => s.pic = v.to_uppercase(), "muse" => s.at = two()?, "muse mirrored" => s.flip = v.eq_ignore_ascii_case("yes"), "title" => s.title = two()?, "title sprite" => s.title_pic = one()?, "film before" => s.before = one()?, "film lost" => s.lost = one()?,
                    "film won" => s.won = nums()?.try_into().map_err(|_| bad("three numbers are needed"))?, _ => return Err(bad("unknown name")) } } }
        }
        if p.stages.is_empty() { return Err("story.txt has no level".into()); } if let Some(s) = p.stages.iter().find(|s| s.pic.is_empty()) { return Err(format!("story.txt: level {} has no picture", s.level)); } Ok(p)
    }
    pub fn pos(&self, level: i32) -> Option<usize> { self.stages.iter().position(|s| s.level == level) }
    pub fn stage(&self, level: i32) -> Option<&Stage> { self.pos(level).map(|i| &self.stages[i]) }
    /// Levels of this difficulty: all, on easy only the first ones
    pub fn len(&self, difficulty: i32) -> usize { match self.pos(self.easy) { Some(i) if difficulty == 0 => i + 1, _ => self.stages.len() } }
}
#[test] fn bad_lines_are_named() {
    assert_eq!(Plan::usual().stages.len(), 10); let e = |t: &str| Plan::read(t).unwrap_err(); assert!(e("[level 4]").contains("line 1")); assert!(e("[level 1]\nfilm won = 1").contains("line 2")); assert!(e("").contains("no level")); assert!(e("[level 1]").contains("no picture"));
    let p = Plan::read("[level 3]\npicture = seq4\n[level 1]\npicture = SEQ5\neasy ends after = 3").unwrap(); assert_eq!((p.len(0), p.len(1), p.pos(1), p.start.len()), (1, 2, Some(1), 4));
}
