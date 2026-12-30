//! Number rules the levels rely on: 32-bit wrapping shifts, rounding halves up, and one shared source of random numbers.
use std::cell::Cell;

/// A number cut to 32 bits, wrapping, as every shift and mask of the game does. Fractions are dropped towards zero.
#[inline]
pub fn i(v: f64) -> i32 {
    let q = v as i32;
    if q as f64 == v { return q; }
    if !v.is_finite() { return 0; }
    let t = v.trunc();
    if t.abs() < 9.2e18 { t as i64 as i32 } else { (t % 4294967296.0) as i64 as i32 }
}
/// Halves are rounded up, also below zero.
#[inline]
pub fn round(v: f64) -> f64 { let f = v.floor(); if v - f >= 0.5 { f + 1.0 } else { f } }
/// -1, 0 or 1.
#[inline]
pub fn sign(v: f64) -> f64 { if v > 0.0 { 1.0 } else if v < 0.0 { -1.0 } else { 0.0 } }
/// Sine and cosine to the last bit as in V8, for angles up to a million
pub fn sin(v: f64) -> f64 { trig(v, 0) }
pub fn cos(v: f64) -> f64 { trig(v, 1) }
pub fn atan2(y: f64, x: f64) -> f64 { libm::atan2(y, x) }
pub fn hypot(x: f64, y: f64) -> f64 { let m = x.abs().max(y.abs()); if m == 0.0 { return 0.0; } let (a, b) = (x / m, y / m); (a * a + b * b).sqrt() * m }

thread_local! { static SEED: Cell<i32> = const { Cell::new(12345) }; static CALLS: Cell<u64> = const { Cell::new(0) }; }
/// Restarts the random numbers; the recorded runs depend on it.
pub fn seed(n: i32) { SEED.with(|s| s.set(n)); CALLS.with(|c| c.set(0)); }
/// Goes on from another number without a new count
pub fn reseed(n: i32) { SEED.with(|s| s.set(n)); }
/// How many random numbers were drawn since `seed`; tests compare it.
/// Seed and count, for tests
pub fn random_state() -> (i32, u64) { (SEED.with(|s| s.get()), calls()) }
pub fn set_random_state(r: (i32, u64)) { SEED.with(|s| s.set(r.0)); CALLS.with(|c| c.set(r.1)); }
pub fn calls() -> u64 { CALLS.with(|c| c.get()) }
/// 0 up to, not including, 1. The formula of the recorded runs.
pub fn random() -> f64 {
    CALLS.with(|c| c.set(c.get() + 1));
    SEED.with(|s| { let r = s.get().wrapping_mul(1103515245).wrapping_add(12345) & 0x7fffffff; s.set(r); ((r >> 8) % 65536) as f64 / 65536.0 })
}
/// A whole number from 0 up to, not including, n.
pub fn rand(n: i32) -> i32 { (random() * n as f64).floor() as i32 }

/// Kernel cosine of the fdlibm that V8 uses; the crate's is a later one that differs in the last bit now and then, which moves a dot of a turned model
fn k_cos(x: f64, y: f64) -> f64 {
    let ix = (x.to_bits() >> 32) as u32 & 0x7fffffff; if ix < 0x3e400000 && x as i32 == 0 { return 1.0; }
    let z = x * x; let r = z * (4.16666666666666019037e-02 + z * (-1.38888888888741095749e-03 + z * (2.48015872894767294178e-05 + z * (-2.75573143513906633035e-07 + z * (2.08757232129817482790e-09 + z * -1.13596475577881948265e-11)))));
    if ix < 0x3fd33333 { return 1.0 - (0.5 * z - (z * r - x * y)); } let q = if ix > 0x3fe90000 { 0.28125 } else { f64::from_bits(((ix - 0x00200000) as u64) << 32) }; let h = 0.5 * z - q; let a = 1.0 - q; a - (h - (z * r - x * y))
}
fn k_sin(x: f64, y: f64, tail: bool) -> f64 {
    let ix = (x.to_bits() >> 32) as u32 & 0x7fffffff; if ix < 0x3e400000 && x as i32 == 0 { return x; }
    let z = x * x; let v = z * x; let r = 8.33333333332248946124e-03 + z * (-1.98412698298579493134e-04 + z * (2.75573137070700676789e-06 + z * (-2.50507602534068634195e-08 + z * 1.58969099521155010221e-10)));
    if !tail { x + v * (-1.66666666666666324348e-01 + z * r) } else { x - ((z * (0.5 * y - v * r) - y) - v * -1.66666666666666324348e-01) }
}
/// Rest after quarter turns, in two parts, and their number
fn quarters(x: f64) -> (i64, f64, f64) {
    let hi = |v: f64| (v.to_bits() >> 32) as i32; let ix = hi(x) & 0x7fffffff; let (p1, p1t) = (1.57079632673412561417e+00, 6.07710050650619224932e-11); let (p2, p2t) = (6.07710050630396597660e-11, 2.02226624879595063154e-21); let (p3, p3t) = (2.02226624871116645580e-21, 8.47842766036889956997e-32);
    if ix < 0x4002d97c { let s = if x > 0.0 { 1.0 } else { -1.0 }; let mut z = x - s * p1; let mut t = p1t; if ix == 0x3ff921fb { z -= s * p2; t = p2t; } let y = z - s * t; return (s as i64, y, (z - y) - s * t); }
    let t = x.abs(); let n = (t * 6.36619772367581382433e-01 + 0.5) as i64; let f = n as f64; let mut r = t - f * p1; let mut w = f * p1t; let mut y = r - w; let far = |y: f64| (ix >> 20) - (hi(y) >> 20 & 0x7ff);
    if far(y) > 16 { let t = r; w = f * p2; r = t - w; w = f * p2t - ((t - r) - w); y = r - w; if far(y) > 49 { let t = r; w = f * p3; r = t - w; w = f * p3t - ((t - r) - w); y = r - w; } }
    let e = (r - y) - w; if x < 0.0 { (-n, -y, -e) } else { (n, y, e) }
}
fn trig(v: f64, quarter: i64) -> f64 {
    if v.is_nan() || v.abs() > 1e6 { return if quarter == 0 { libm::sin(v) } else { libm::cos(v) }; }
    let (n, x, y) = if (v.to_bits() >> 32) as u32 & 0x7fffffff <= 0x3fe921fb { (0, v, 0.0) } else { quarters(v) }; let q = n + quarter & 3; let r = if q & 1 == 0 { k_sin(x, y, n != 0) } else { k_cos(x, y) }; if q & 2 != 0 { -r } else { r }
}
