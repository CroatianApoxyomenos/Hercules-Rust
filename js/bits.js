// Training, Forest and Thebes: the goats, the second kind of thug, floor slabs with their crumbs, checkpoint, exit, sparkles, the letters of the name, lights of Thebes, the third thing to carry. Added to Play.
// Handlers and tables are those of ENG1.DLL; the address of each handler stands at its method.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Play, overlap } = node ? require('./play.js') : root.HercPlay, F = 65536;
const rand = n => Math.floor(Math.random() * n), some = (base, span) => (base + rand(span)) / 256;
const CRUMBS = { 1: 0x10066d68, 3: 0x1004dce8, 5: 0x10060268 }; // sounds and models of broken stone, 10071714

const more = {
  // ---- goats: actor 0x25 (1000f430, 1000f4f0, choices 1000f770). They walk about and change lanes ----
  goatStart(e) { e.ai = 'goat'; e.st = 0; e.on = e.always = true; e.glow = 96 + rand(128); e.pace = 1; e.dir = e.flip = !!rand(2); e.turns = 4; e.near = true; e.my = [0, some(0xc00, 512), (0x8000 + rand(0x2000)) / F, 0]; this.settle(e); this.setAnim(e, 0); },
  goat(e) {
    if (this.unborn(e)) return; const ox = e.x, row = Math.floor(e.z + 64) & 0xf80, turn = n => { e.z = e.goal; e.dir = !e.dir; this.setAnim(e, n); e.st = 0; }; this.pairStep(e); this.stride3(e);
    if (e.st === 1 || e.st === 11) { if (e.z < e.goal) { if (this.flagsAt(e.x, e.y, row) & 0x20) e.goal -= 128; else turn(21); } }
    else if (e.st === 2 || e.st === 12) { if (e.z > e.goal) { if (this.flagsAt(e.x, e.y, row) & 0x10) e.goal += 128; else turn(15); } }
    else if (e.st !== 3) { if (this.flagsAt(e.x + (e.dir ? -24 : 24), e.y - 16, row) & 3) this.setAnim(e, 9); else if (this.flagsAt(e.x, e.y, row) & 0xc0) this.setAnim(e, 27); }
    e.cast = 8; if (!this.follow1(e, ox)) { this.bounce(e); e.cast = 9; } e.flip = e.dir; if (e.y > 1264 || Math.abs(e.x - this.cam.x) > 1280) this.rest(e);
  },
  goatThink(e) {
    if (e.st !== 5) e.st = 0; if (Math.abs(e.x - e.hx) > 2048) return this.setAnim(e, 9); const z = Math.floor(e.z + 64) & 0xf80, f = this.flagsAt(e.x, e.y, z), base = Math.floor(e.z) & 0x7f80;
    if (!e.dir && f & 0x10) { e.goal = base + 128; this.setAnim(e, 12); e.st = 2; return; } if (e.dir && f & 0x20) { e.goal = base - 128; this.setAnim(e, 18); e.st = 1; return; }
    if (e.turns) { e.turns--; return; } e.turns = rand(4) + 4; if (e.st === 5 || e.st === 6) return this.setAnim(e, 40); this.setAnim(e, [31, 32, 33, 27][rand(12)] || 38);
  },
  // ---- the second kind of thug, actor 0x27: he keeps his distance and shoots (choices 10001910, arrow 10001d50 and 10001d80) ----
  archerThink(e) {
    this.archerChoice(e); if (e.st !== 5) e.flip = e.dir;
  },
  archerChoice(e) {
    const go = n => this.setAnim(e, n); if (e.st === 5) { const f = this.bank(e.bank).frame(e.frame); this.object(0x4027, e.x + (f ? e.dir ? -f.ox : f.ox : 0), e.y + (f ? f.oy : 0), e.z, { ai: 'arrow', still: true, a: 0, frame: 0xa3, dir: e.dir, flip: e.dir }); return; }
    if (e.st === 9) { const at = d => { const f = this.floor(e.x + d, e.y, e.z); return [f.down === null ? 32767 : f.down, f.up === null ? 32767 : f.up]; }, l = at(-64), r = at(64), none = v => v[0] === 0 && v[1] === 0; if (none(e.dir ? r : l)) return; if (none(e.dir ? l : r)) { e.dir = !e.dir; return; } if (Math.min(...l, ...r) < 32767) e.dir = Math.min(...r) <= Math.min(...l); return; }
    if (e.st > 2) return; const dx = Math.floor(e.x - this.p.x / F), a = Math.abs(dx), n = this.dying ? 999 : Math.abs(e.z - this.p.z) > 16 ? 99 : this.attackers(e);
    if (a > 96 && !rand(9)) return go(0); if (dx < 128 && this.ahead(e, -48) & 0xc2) return go(rand(2) ? 9 : 12);
    if (dx < 0 ? e.dir : !e.dir) return go(a < 20 ? 22 : 1); if (a < 76) return go(22); if (a > 127) return go(e.anim === 4 || e.anim === 5 ? 5 : 4);
    if (!rand(6)) return go(4); if (n < 2) return go(!rand(8) ? 22 : rand(6) ? 9 : 0); go(rand(8) ? 0 : 22);
  },
  blaze(e) { if (this.pairStep(e)) e.gone = true; }, // the flash of the blow that ends Nessus, actor 0x54 (1000c8c0)
  cinder(e) { this.step(e); if (e.dead) e.gone = true; else if (!((e.z ^ this.p.z) & ~15) && !((e.x ^ this.p.x >> 16) & ~15) && overlap(this.body(), this.box(e))) this.hurt(0x10, e); }, // sparks of the burning man, effect 0x2a of Thebes (10033d70, 10033db0)
  arrow(e) { e.x += e.dir ? -11 : 11; if (overlap(this.body(), this.dot(e))) { this.hurt(3, e); e.gone = true; } if (this.off(e, 64, 64)) e.gone = true; },
  // ---- crumbs of broken stone: objects 0x4024 (100102c0) and 0x4023 (1000fe60), made by 1000ff70 and 10010120 ----
  crumbs(e, wide, slow) {
    const T = CRUMBS[this.level], n = rand(11) + 8; if (!T) return; for (let i = n; i--;) { const v = some(0x800, 512), w = some(0x100, 256), u = some(0x100, 512); this.object(0x4024, e.x + rand(wide * 2) - wide, e.y, e.z, { still: true, bank: 0, a: 0, ai: 'crumb', frame: this.t.u16(T + 6 + rand(2) * 2), size: (rand((slow ? 160 : 128) - n * 3) - n * 3 + 64) / 256, dir: !!rand(2), near: true, up: true, knocks: 0, mx: [u, u, (0x1000 + rand(0x1000)) / F, 0], my: [slow ? v / 8 : v, v, 0, (0x4000 + rand(0x2000)) / F], mz: [w, w, (0x1000 + rand(0x1000)) / F, 0] }); }
  },
  crumb(e) {
    e.ax = 1024 - (e.z * 8 & 1023); e.ay = 1024 - (e.x * 8 & 1023); const n = this.bounce(e, true); if (n & 2) { e.gone = true; return; } if (n & 1 && e.knocks < rand(2) + 1) { this.sfx(this.t.u16(CRUMBS[this.level] + 2 + rand(2) * 2) | 0xc000, e); e.knocks++; } if (e.z < -256 || e.y > 1408 || this.off(e, 128, 400)) e.gone = true;
  },
  slabPiece(e) { // a third of the slab falls and bursts
    e.ax = (e.ax || 0) + e.sx; e.az = (e.az || 0) + e.sz; e.y += 32; if (e.was) e.was[1] += 32; const n = this.bounce(e, true); e.y -= 32; if (!(n & 1)) { if (e.y > 4096) e.gone = true; return; } e.y += 32; this.crumbs(e, 16); this.sfx(this.t.u16(CRUMBS[this.level]) | 0xc000, e); this.effect(e.x, e.y - 32, e.z - 32, 0x27); this.late(e.x + rand(32) - 16, e.y - 16 - rand(32), e.z - 32, rand(10) + 10); e.gone = true;
  },
  breakStone(b) { // 10025190: a thrown block of Thebes
    this.effect(b.x, b.y - 32, b.z, 0x27); this.sfx(0xc150, b); const n = rand(8) + 24, ax = (m, s, g, r) => { const v = some(m, s); return [v, v, (g + rand(r)) / F, 0]; };
    for (let i = 0; i < n; i++) { const v = some(0xa00, 512); this.splinter(b.x + rand(128) - 64, b.y - Math.max(0, rand(128) - 64), b.z + rand(96) - 48, 9 + rand(2), (rand(128) - n * 2 + 144 >> (i > 24 ? 1 : 0)) / 256, { near: !!rand(2), mx: ax(0x100, 512, 0x1000, 0x1000), my: [v, v, 0, (0x6000 + rand(0x1000)) / F], mz: ax(0x200, 256, 0x2000, 0x1000) }); }
  },
  late(x, y, z, wait) { this.effect(x, y, z, 0x27); const q = this.fx[this.fx.length - 1]; q.ai = 'puff'; q.wait = wait; q.hide = true; }, // effect 0x27 with a delay, 10001e00 and 10001e30
  puff(e) { if (e.wait) { e.wait--; return; } e.hide = false; this.step(e); },
  // ---- sparkles, effect 0x10 (10012a10, 10012b00): kind 0 stays, 1 to 4 fall, 5 flies to Hercules ----
  twinkle(x, y, z, kind, a) { this.fx.push({ x, y, z, a: a || [0x100535a8, 0x100535b0, 0x100535b0, 0x100535b0, 0x100535b0, 0x100535b8][kind], bank: 2, i: 0, left: 0, frame: 0, temp: true, type: 0x2010, ai: 'glitter', kind, vy: kind === 5 ? rand(2) ? 1 : -1 : kind, n: 0, mix: 1, glow: 128, ang: rand(1024) }); },
  glitter(e) { e.y += e.vy; if (e.kind === 5) e.x += e.x < this.p.x / 65536 ? 2 : -2; const k = ++e.n & 15; e.ang += 4; e.x += k === 2 ? 2 : k === 4 ? 1 : k === 10 ? -2 : k === 12 ? -1 : 0; e.glow -= e.glow < 13 ? e.glow : 12; this.step(e); },
  spot(e) { const b = this.bank(e.bank), f = b && b.frame(e.frame); return f ? [e.x + (e.flip ? -f.ox : f.ox), e.y + f.oy] : [e.x, e.y]; }, // 10031000
  sign9(e) { // checkpoint 0x400a to 0x4011 (10013990, 100139f0): it hovers, and rises when it is the one in use
    if (this.again(e, 320)) { e.y = e.hy; e.n = e.i = e.left = 0; } // made anew on the ground
    const f = this.mapFloor(Math.floor(e.x), Math.floor(e.y), e.z).down || 0; if (e.check !== this.checkpoint) { e.n = (e.n || 1) + 4; e.y += Math.floor(8 * Math.cos((e.n & 255) * Math.PI / 128)) + f - 16; return; }
    const [x, y] = this.spot(e); this.twinkle(x + rand(5), y + rand(5), e.z, 2); if (this.tick & 1) { this.twinkle(x + rand(2), y + rand(2), e.z, 0); this.twinkle(x + rand(5), y + rand(5), e.z, 1); } e.y += f > 50 ? 1 : f < 50 ? -1 : 0;
  },
  again(e, dx) { if (e.remade) { e.remade = false; return true; } if (this.off(e, dx)) e.anew = true; return !!e.anew; }, // left behind it is taken away (1002a9e0) and made anew near the picture (10026480, stir)
  gateway(e, met) { // exit 0x200a (10013840, 10013880)
    if (!e.temp && this.again(e, 320)) e.i = e.left = 0; if (this.reached) return;
    const [x, y] = this.spot(e); if (met) { this.reached = 'exit'; this.sfx(0x4012); Object.assign(e, { a: 0x10053600, i: 0, left: 0, mix: 1, glow: 128, temp: true }); } /* temp: its burst ends with -6 and it is gone */ if (this.tick & 1) this.twinkle(x, y + 8, e.z, 0);
  },
  swap(e) { // 10012c00: what he cannot use any more becomes health when it is made again off the screen
    const s = this.stat, own = e.own || (e.own = { pick: e.pick, a: e.a }), k = own.pick; if (k !== 0x12 && k !== 2 || Math.abs(e.x - this.cam.x) <= 192) return; const full = k === 2 ? s.max === 255 : s.lives >= 9, n = full ? 0x13 : k; if (n !== e.pick) Object.assign(e, { pick: n, a: full ? 0x10053550 : own.a, i: (e.x + e.y >> 1) & 7, left: 0 });
  },
  // ---- the letters of his name come down over the picture when one is found (10012620, 10012790) ----
  name(letter) { this.word = { st: 2, wait: 142, letter, hold: 60, y: Array(8).fill(0), delay: Array.from({ length: 8 }, (_, i) => i * 4), goal: 70, e: { a: this.t.u32(0x100537e0 + letter * 4), i: 0, left: 0, frame: 0 } }; },
  nameTick() {
    const w = this.word; if (!w) return; if (--w.wait < 1) { if (w.goal) { w.goal = 0; w.wait = 100; w.delay = w.delay.map((_, i) => i * 4); } else { this.word = null; return; } }
    for (let i = 0; i < 8; i++) if (w.delay[i]) { if (!--w.delay[i]) this.sfx(13); } else w.y[i] += Math.max(-6, Math.min(6, w.goal - w.y[i])); this.step(w.e); if (w.hold) w.hold--; else if (w.e.bank === 2) w.e.i = w.e.left = 0; // after 60 ticks it turns to the end and stands still
  },
  nameDraw(px) {
    const w = this.word; if (!w) return; const { light, blend } = this.pal; for (let i = 0; i < 8; i++) { if (!w.y[i]) continue; const own = this.stat.letters >> i & 1, turns = i === w.letter && w.e.frame > 0, f = this.bank(turns && w.e.bank || 2).frame(turns ? w.e.frame : this.t.u16(0x10052b70 + i * 4)); if (!f) continue; const X = this.t.s16(0x10052b52 + i * 4);
      for (const t of [...f.tiles].reverse()) if (t.tex) for (let v = 0; v < t.h; v++) for (let u = 0; u < t.w; u++) { const x = X + t.x + u, y = w.y[i] + t.y + v, c = t.tex.px[(t.v + v) * t.tex.w + t.u + u]; if (c && x >= 0 && x < 320 && y >= 0 && y < 240) { const q = y * 320 + x; px[q] = own ? c : blend[3 * F + light[128 * 256 + c] * 256 + px[q]]; } } }
  },
};
for (const k in more) if (Play.prototype[k]) throw new Error('Name used twice: ' + k);
Object.assign(Play.prototype, more);
if (node) module.exports = { Play };
})(this);
