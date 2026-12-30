//! Test program: draws the random scenes of tools/scene.js. scene LEVEL COUNT
use hercules::{data::*, js::rand as r0, map::*, render::*};
use std::rc::Rc;
fn main() -> Res<()> {
    let a: Vec<i32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); let (l, n) = (a[0], a[1]); let r = |m: usize| r0(m as i32);
    let hercules::menu::Files { arc: ar, eng1: t, .. } = hercules::menu::Files::test()?; let d = format!("O:\\{}\\", level_dir(l)); let m = Rc::new(GameMap::new(ar.get(&(d.clone() + "MAP_PSX.BIN"))?)?); let pal = Rc::new(Palette::new(&ar.get(&(d + "MAP_PSX.CIF"))?)); let mut re = Renderer::new(m.clone(), pal, l);
    let mut banks = vec![]; for i in 1..90 { if banks.len() < 12 { if let Ok(b) = ar.bank(&(t.bank_path(i) + "\\ANIMPSX.BIN")) { banks.push(b); } } }
    let (aw, ah, rows) = (m.areas[0].w, m.areas[0].h, m.areas[0].rows); let ff = || if r(2) != 0 { (r(512) - 256) as f64 } else { r(4096) as f64 / 4.0 - 512.0 }; let nm = m.c.n_models;
    for k in 0..n {
        let x = (160 + r0(aw * 64 - 320)) as f64; let y = (124 + r0((ah * 64 - 188).max(1))) as f64; let z = r0(rows * 128) as f64; re.even = r(256); re.dusk = if r(3) != 0 { 128 } else { r(129) }; re.torn = r(2) != 0;
        let cz = z - 320.0 + r(3) as f64 * 16.0; let cy = [128.0, 160.0, 96.0][r(3) as usize]; let py = y + r(200) as f64; re.begin(View { x, y, z: cz, cy, py, pz: z }); if r(2) != 0 { m.animate(r(64)); } if r(2) != 0 { let i = r(3) as usize; let (a, b) = (r(5) - 2, r(5) - 2); m.slide(i, a, b); } if l < 6 { let a = r(900); let b = r(200); re.sky(a, b, 0, 320, 240); } re.world();
        for _ in 0..r(12) { let b = &banks[r(banks.len()) as usize]; let fr = b.frame(r0(b.count) + 1); let xx = x + r(400) as f64 - 200.0; let yy = y + r(240) as f64 - 80.0; let zz = z + r(500) as f64 - 200.0 + r(4) as f64 / 4.0; let mir = r(2) != 0; let size = if r(2) != 0 { 1.0 } else { r(768) as f64 / 256.0 }; let mix = if r(2) != 0 { None } else { Some(r(4)) }; let mut o = Look::default();
            if r(3) == 0 { o.sy = Some(r(600) as f64 / 256.0); } if r(3) == 0 { o.ang = r(1024) as f64; } if r(4) == 0 { o.glow = Some(r(300) as f64); } if r(4) == 0 { o.flat = Some([ff(), ff()]); } if r(4) == 0 { o.cut = Some(r(60) as f64); o.above = r(2) != 0; } if r(5) == 0 { o.off = Some([ff(), ff(), ff()]); } if r(6) == 0 { o.deep = r(20) as f64 - 10.0; } if r(8) == 0 { o.lit = Some(r(200) as f64); } re.sprite(fr, xx, yy, zz, mir, size, mix, o); }
        for _ in 0..r(6) { let a = m.c.model(r(nm) + 1).unwrap(); let b = if r(3) != 0 { None } else { m.c.model(r(nm) + 1) }; let mut e = Pose { x: x + r(400) as f64 - 200.0, y: y + r(240) as f64 - 80.0, z: z + r(300) as f64 - 100.0, ax: ff(), ay: ff(), az: ff(), size: if r(2) != 0 { 1.0 } else { r(512) as f64 / 256.0 }, mirror: r(2) != 0, mean: r(2) != 0, wheel: r(3) == 0, ..Default::default() }; if r(3) == 0 { e.glow = Some(r(300) as f64); } let kk = r(257) as f64 / 256.0; let b = b.as_deref().map(|b| (b, kk)); if r(2) != 0 { re.solid(&a, &e, b, None, None); } else { re.model(Some(&a), &e, r(100) as f64 / 50.0, b); } }
        re.end(); let h = re.ras.px.iter().fold(0x811c9dc5u32, |h, c| (h ^ *c as u32).wrapping_mul(0x01000193)); println!("{k} {h}");
    }
    Ok(())
}
