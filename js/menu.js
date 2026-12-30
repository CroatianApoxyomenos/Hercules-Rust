// Title module of Hercules (TITLE.DLL): main menu, password and cheat screens, story cards, end-of-level tally, credits, pause menu, demos, and the order in which they run.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', H = node ? require('./herc.js') : root.Herc, { Tables } = node ? require('./engine.js') : root.HercGame, { Play } = node ? require('./vortex.js') : root.HercPlay;
const W = 320, HT = 240, rand = n => Math.floor(Math.random() * n), ADD = 1, SUB = 2, SHOTS = 'M:\\GRAFIX\\MOVIE\\SCREENS\\', SHOTS2 = 'M:\\LANGUAGE\\GRAFIX\\MOVIE\\SCREENS\\';
const titleTables = u8 => new Tables(u8, [0x10025a30, 56]);
const list = (t, a) => { const r = []; for (let v; r.length < 500 && (v = t.s16(a)) !== -1; a += 2) r.push(v); return r; }; // 16-bit list ended by -1
const PASS = 0x10025a30, password = (t, i) => [0, 1, 2, 3].map(k => t.u32(PASS + i * 24 + k * 4)); // 42 rows: four symbols, level, difficulty
// How long the game holds a speech after its sound has ended, in ticks: length in HERCULES.EXE 004352b8 less that of the wave (scripts/speechlen.js), lines 0 to 21; the few on the tally differ by less
const HOLD = [17, 12, 44, 9, 10, 4, 16, 9, 3, 10, 6, 0, 8, 0, 16, 12, 0, 16, 14, 11, 12, 13];
const DRIFT = [0, 0, 2, 0, 1, 0, 0, 0, 0, 0, -2, 0, -1, 0, 0, 0]; // sideways step of a falling sparkle by its height (10019870, 1000d290)

// ---- settings: the block HERCULES.EXE keeps in the registry (Config_Load, near 00404d00). It is the only thing the PC game saves. ----
const KEYS = { up: 'ArrowUp', down: 'ArrowDown', left: 'ArrowLeft', right: 'ArrowRight', sword: 'KeyX', jump: 'KeyZ', punch: 'KeyC', charge: 'KeyD', weapon: 'KeyS' };
const settings = () => ({ unlocked: [1, 1, 1], difficulty: 1, lives: 3, music: true, sfx: true, volume: 0x3fff, keysOn: true, keys: { ...KEYS }, pad: null, joy: 0 });
function readSettings(text) { // like the original: one bad value and all of it goes back to the defaults
  let c; const d = settings(), whole = (v, a, b) => Number.isInteger(v) && v >= a && v <= b; try { c = JSON.parse(text); } catch { return d; } if (!c || typeof c !== 'object') return d;
  const ok = Array.isArray(c.unlocked) && c.unlocked.length === 3 && c.unlocked.every(v => whole(v, 1, 11)) && whole(c.difficulty, 0, 2) && whole(c.lives, 2, 4) && whole(c.volume, 0, 0x3fff) && ['music', 'sfx', 'keysOn'].every(n => typeof c[n] === 'boolean')
    && c.keys && Object.keys(KEYS).every(n => typeof c.keys[n] === 'string' && /^[A-Za-z0-9]{0,24}$/.test(c.keys[n])) && (c.pad === null || typeof c.pad === 'object' && ['sword', 'jump', 'punch', 'charge', 'weapon', 'start'].every(n => whole(c.pad[n], 0, 0xffffffff)));
  if (!ok || !whole(c.joy || 0, 0, 15)) return d; const r = {}; for (const n of Object.keys(d)) r[n] = c[n]; r.joy = c.joy || 0; r.keys = {}; for (const n of Object.keys(KEYS)) r.keys[n] = c.keys[n]; if (c.pad) { r.pad = {}; for (const n of ['sword', 'jump', 'punch', 'charge', 'weapon', 'start']) r.pad[n] = c.pad[n]; } return r;
}

function padActions(held, map) { // 00407aa0 and 00407e90: combinations of three buttons first, and each button serves only one action
  const k = {}; for (let n = 3; n; n--) for (const a of ['sword', 'jump', 'punch', 'charge', 'weapon', 'start']) { const m = map[a]; if (m.toString(2).replace(/0/g, '').length === n && (held & m) === m) { k[a] = 1; held &= ~m; } } return k;
}

class Screen {
  constructor(flow, pal, bank) {
    this.f = flow; this.t = flow.title; const a = flow.arc; this.pal = new H.Palette(a.get('M:\\GRAFIX\\MAPS\\TITLE\\' + pal + '\\MAP_PSX.CIF')); this.base = this.pal.rgb; this.keys = []; // what Esc and Space stand for here (00407f10)
    this.bank = bank && new H.Bank(a.get('M:\\LANGUAGE\\GRAFIX\\CHOP\\TITLE\\' + bank + '\\ANIMPSX.BIN')); this.px = new Uint8Array(W * HT); this.n = 0; this.fade = 0; this.sparks = []; this.done = null; this.talk = null; this.lip = 0;
  }
  shot(name, dir = SHOTS) { return this.f.arc.get(dir + name + '.TGA').subarray(0x312); }
  colours(name) { const t = this.f.arc.get(SHOTS + name + '.TGA'), c = Uint8Array.from(this.base); for (let i = 0; i < 128; i++) for (let j = 0; j < 3; j++) c[i * 3 + j] = t[0x12 + i * 3 + 2 - j]; this.base = c; } // a TGA replaces the first 128 colours
  sfx(id, e) { this.f.sounds.push(e ? [id, e] : id); }
  hear(e) { return [160 + e.x, 160]; } // where a sprite of a title screen is heard: its column, at the depth of the picture
  say(id) { if (this.talk) return; const p = 'Q:\\PC_' + (id + 1000) + '.ESF'; if (!this.f.arc.has(p)) return; const s = H.decodeSound(this.f.arc.get(p)); const heard = Math.ceil(s.pcm.length / s.rate / 0.033); this.talk = { at: 0, heard, end: heard + (HOLD[id] || 0) }; this.f.speech = id + 1000; } // Speech_Play does nothing while another clip runs
  hush() { if (this.talk) this.f.speech = -1; this.talk = null; }
  mouth() { this.lip += ((this.talk && this.talk.at < this.talk.heard ? rand(32) : 0) - this.lip) >> 1; const s = this.lip; return s > 30 ? 5 : s > 24 ? 4 : s > 18 ? 2 : s > 6 ? 3 : 1; } // 1000cc90 with 00401ee0: the level is a random number, not the loudness
  step(k) { this.n++; if (this.talk && ++this.talk.at > this.talk.end) this.talk = null; for (const s of this.sparks) this.glow(s); this.sparks = this.sparks.filter(s => s.b > 0); this.update(k); }
  // The PC version (DrawOTag 0040ac60) knows no brightness for what is not see-through (0040cab0, 0040d420) and leaves out plain rectangles: pictures and solid sprites never fade there, and the white flashes of 100028c0 are not seen
  picture(p, ox = 0, oy = 0) { for (let y = Math.max(0, oy); y < Math.min(HT, oy + 256); y++) for (let x = Math.max(0, ox); x < Math.min(W, ox + W); x++) { const c = p[(y - oy) * W + x - ox]; if (c) this.px[y * W + x] = c; } }
  put(n, x, y, { b = 128, z = 0, flip = false, mix = -1, turn = 0 } = {}) { // sprite n at x, y from the screen centre, turned by turn/1024 of a circle. b: brightness when see-through; z only pulls the place to the centre, the size stays (100195f0, 10003d10)
    const f = this.bank.frame(n), L = Math.min(255, b) * 256, { light, blend } = this.pal; if (!f) return; const X0 = 160 + (Math.floor(x) * (1024 - z) >> 10), Y0 = 120 + (Math.floor(y) * (1024 - z) >> 10);
    const dot = (X, Y, c) => { if (!c || X < 0 || Y < 0 || X >= W || Y >= HT) return; const q = Y * W + X; this.px[q] = mix < 0 ? c : blend[mix * 65536 + (b === 128 ? c : light[L + c]) * 256 + this.px[q]]; };
    if (turn) { const s = Math.sin(turn * Math.PI / 512), c = Math.cos(turn * Math.PI / 512), R = Math.ceil(Math.max(...f.tiles.map(t => Math.hypot(Math.max(-t.x, t.x + t.w), Math.max(-t.y, t.y + t.h))))); for (let j = -R; j < R; j++) for (let i = -R; i < R; i++) { const u = Math.round(c * i + s * j), v = Math.round(c * j - s * i); for (const t of f.tiles) if (t.tex && u >= t.x && u < t.x + t.w && v >= t.y && v < t.y + t.h) { const p = t.tex.px[(t.v + v - t.y) * t.tex.w + t.u + u - t.x]; if (p) { dot(X0 + i, Y0 + j, p); break; } } } return; }
    for (let i = f.tiles.length - 1; i >= 0; i--) { const t = f.tiles[i]; if (t.tex) for (let v = 0; v < t.h; v++) for (let u = 0; u < t.w; u++) dot(X0 + (flip ? -t.x - 1 - u : t.x + u), Y0 + t.y + v, t.tex.px[(t.v + v) * t.tex.w + t.u + u]); }
  }
  text(n, x, y, b, z = 0, d = 2, dark = 2) { this.put(n, x + d, y + d, { b: b * dark, z, mix: SUB }); this.put(n, x, y, { b, z, mix: ADD }); } // lettering with its shadow
  spark(n, x, y, z = 0, b = 128, turn = rand(1024)) { if (this.sparks.length < 48) this.sparks.push({ n, x, y, z, b, turn }); } // 10019a40
  glow(s) { s.b -= 4; if (s.n > 0x23f) s.n--; s.x += DRIFT[Math.floor(s.y) & 15]; s.y++; s.turn += rand(7); } // 10019870
  shine() { for (const s of this.sparks) this.put(s.n, s.x, s.y, { b: s.b, z: s.z, mix: ADD, turn: s.turn & 1023 }); }
  frame() { this.px.fill(0); this.paint(); this.pal.rgb = this.base; return this.px; }
}

const MUSES = [[0x100238b0, 0x7c, -125, 85, 0x80], [0x10023af8, 0x3c, -80, 105, 0x70], [0x10023f88, 0xce, 80, 105, -0x80], [0x10023668, 0x5b, 110, 95, -0x70], [0x10023d40, 0xaf, 135, 75, -0x60]], HELD = ['left', 'right', 'up', 'down', 'jump', 'punch', 'sword', 'charge', 'weapon', 'start'];
class Menu extends Screen { // 10007510: Hercules carries the menu in the first time
  constructor(flow, quick) {
    super(flow, 'MAINMENU', 'MENU1'); const t = this.t; this.keys = ['', 'jump']; this.cards = ['T015', 'T013', 'T003', 'T001', 'T012', 'T010'].map(n => this.shot(n)); this.logo = this.shot('MENUB'); this.muses = MUSES.map(m => list(t, m[0])); this.pick = 0; this.wait = 0; this.card = 0; this.after = flow.loadCard(); this.back = false; this.idle = 0;
    this.lists = [0x10024230, 0x10024278, 0x100242b8, 0x100232b0].map(a => list(t, a)); this.hx = -350; this.hy = 80; this.hero = 0x16; this.ox = -516; this.oy = 0; this.st = quick ? 4 : -1; this.quick = quick; if (quick) this.ox = 0; this.live = !!quick; this.idx = 0; flow.menuAt = (flow.menuAt + 60) % 60; if (flow.menuAt > 38) flow.menuAt -= 60; // the count goes on, but a change that was cut off does not; 10008140 lets a change pass when the next picture has not been read yet (22 ticks)
  }
  open() { this.st = 4; this.opened = true; this.sfx(0x303); } // the panel is moved after everything has been placed, so it is seen there in the next tick
  hercules() { // 10008320
    const t = this.t, L = this.lists[this.st], n = this.i = this.i || 0;
    if (this.st === 0) { this.hero = L[n] + 0x16; this.i = n + 1 < L.length ? n + 1 : 4; this.hx += 3; this.ox = this.hx; this.oy = t.s16(0x100241a4 + this.hero * 2) - 0xa9 + this.hy; if (this.hx >= -48) { this.hero = 7; this.st = 1; this.i = 0; } return; }
    if (this.st === 1) {
      this.hero = L[n] + 7; this.i = n + 1; if (this.i >= L.length) { this.st = 2; this.i = 0; this.hero = 0x26; this.oy += 20; return; }
      this.ox = t.s16(0x100241e2 + this.hero * 2) + this.hx; this.oy = t.s16(0x10024202 + this.hero * 2) - 0xa9 + this.hy; return;
    }
    if (this.st === 2) { this.hero = L[n] + 0x26; if (++this.i >= L.length) { this.st = 3; this.i = 0; } } else { this.hero = L[n] + 0x26; this.i = (n + 1) % L.length; this.hy += 6; if (this.hy > 400) this.st = 4; }
    this.ox = 0; if (this.oy < 0) { this.oy += 20; return; } if (!this.thud) { this.thud = true; this.sfx(0x326); } if (this.hero < 0x2e) this.oy = -rand(16); else { this.oy = 0; this.live = true; } // from here on the menu can be used, while he still drops out of view
  }
  glow(s) { s.b -= 8; if (s.n > 0xf8) s.n--; s.turn += rand(47); } // 100199b0
  leave(go) { this.go = go; this.out = 136; } // states 4 to 7: 17 ticks of fading, then black until the next process has been made: two ticks for a screen of the menu's own, six by way of 100164b0 (0xfffe, 0x28, 0x29, 100), and state 0x14 for Restart Level
  update(k) {
    if (this.quick && this.n < 2) return; /* state 1 makes the figures */ this.bare = false; if (this.opened) { this.opened = false; this.live = true; this.ox = this.oy = 0; }
    const t = this.t, f = this.f; if (this.out === undefined && this.st >= 0 && f.restart) { this.leave('restart'); this.bare = true; return; } /* level chosen in the Restart Level window: state 2 looks first and leaves everything as it stands */ if (this.st >= 0 && !(this.out <= 0)) { this.idx++; if (++f.menuAt === 69) { this.card = this.after; this.after = f.loadCard(); this.back = !this.back; } if (f.menuAt === 120) f.menuAt = 60; } // 100071e0, 10008140: a new picture every 60 ticks, also while the screen is left; the first one is loaded twice and so stays twice as long
    if (this.out !== undefined) { this.sparks = []; this.out -= 8; if (this.out <= -8 * ({ start: 6, idle: 6, restart: 7 }[this.go] || 2)) this.done = this.go; return; }
    if (this.st < 0) { if (this.n === 55) this.st = 0; return; } // state 10: MENU1 is read at five sectors a tick (00403f00), and picture 0xf8, which ends at byte 538832, has to be in: 53 ticks
    const ok = k.jumpPressed || k.startPressed; if (this.st < 4) this.hercules();
    if (rand(100) < 7) { const i = rand(24); this.spark(0xf8 + rand(3), t.u32(0x100242e8 + i * 8) - 0x98 + this.ox, t.u32(0x100242ec + i * 8) - 0x84 + this.oy); }
    if (!this.live) { if (ok) this.open(); return; }
    if (++this.idle === 900) { this.leave('idle'); return; } const held = HELD.some(n => k[n]); if (held) this.idle = 0; else this.wait = 0;
    if (this.wait) this.wait--;
    else if (k.up && this.pick) { this.pick--; this.wait = 15; this.sfx(0x301); } else if (k.down && this.pick < (this.f.flags & 0x80000000 ? 3 : 2)) { this.pick++; this.wait = 15; this.sfx(0x300); }
    if (ok) { this.sfx(0x302); if (this.pick === 2) this.done = 'exit'; else this.leave(['start', 'passwords', '', 'cheats'][this.pick]); }
  }
  paint() {
    if (this.out < 0 || this.n < (this.quick ? 1 : 2)) return; if (!this.live) this.picture(this.logo); if (this.st < 0) return; const b = this.out === undefined ? 128 : Math.min(128, this.out), at = this.f.menuAt, { ox, oy } = this, bare = this.quick && this.n < 2;
    if (!bare && !this.bare) this.picture(this.cards[at > 59 && at < 69 && !this.back ? this.after : this.card], ox, oy); // the 9 ticks of the change: both pictures are drawn, without brightness, and the one in the second place covers the other
    const n = Math.max(0, this.idx - 1), pose = i => { const L = this.muses[i]; return L[n < L.length ? n : 0x17 + (n - 0x17) % (L.length - 0x17)] + MUSES[i][1]; }; MUSES.forEach((m, i) => this.put(pose(i), ox + m[2], oy + m[3] - 12, { b: 0, mix: 0, turn: m[4] })); // their shadows
    if (this.st < 4) this.put(this.hero, this.hx, this.hy); for (const i of [0, 1, 4, 3, 2]) this.put(pose(i), ox + MUSES[i][2], oy + MUSES[i][3]);
    for (const n of bare ? [1] : [1, this.pick + 2]) this.put(n, ox + 2, oy + 2, { b: this.out === undefined || this.out > 128 ? 128 : b * 2, mix: SUB }); for (const n of bare ? [1] : [1, this.pick + 2]) this.put(n, ox, oy, { b, mix: ADD }); this.shine(); // the shadows get twice the light only while the screen fades (10007510, state 5)
  }
}

const VASES = [[-85, 0x1e3], [-18, 0x121], [45, 0x182], [109, 0xc0]];
const HINTS = { 1: 9, 2: 10, 3: 12, 5: 18, 6: 14, 7: 8, 8: 15, 9: 16, 10: 9, 11: 9, 12: 17 }, REFUSALS = [7, 20, 6, 21, 19];
class Password extends Screen { // 1000f460 the screen, 1000d910 Meg, who turns four vases
  constructor(flow) {
    super(flow, 'PSWD', 'PSWD'); const t = this.t; this.keys = ['charge', 'jump']; this.back = this.shot('PSWD'); const L = a => list(t, a); this.L = { point: L(0x10025890), up: L(0x100258b0), down: L(0x10025900), turn: L(0x10025950), idle: L(0x10025968), more: L(0x100259b8), rest: L(0x100259d0), shrug: L(0x100259e8), toLeft: L(0x10025860), toRight: L(0x10025878) };
    this.meg = { x: -188, n: 2, flip: false }; this.col = 1; this.v = [...(flow.lastCode || [24, 24, 24, 24])]; this.dy = [0, 0, 0, 0]; this.go('in'); this.lag = 15; this.half = {}; this.bump = 0; this.made = 0;
    this.stops = [0, 1, 2, 3].map(c => new Set([89, ...Array.from({ length: 42 }, (_, i) => t.u32(PASS + i * 24 + c * 4))])); // the symbols that occur in passwords
  }
  go(s, i = 0) { this.s = s; this.i = i; this.c = 0; }
  walk(n) { return this.t.u32(0x100257e8 + n * 4) / 65536; }
  ready(i = this.L.point.length - 1) { this.go('wait', i); }
  tape(L) { this.meg.n = L[this.i++] + 0x20; while (L[this.i] === 999) { this.sfx(L[this.i + 1]); this.i += 2; } return this.i < L.length; } // 999 = a sound
  stride(way) { const m = this.meg; m.n++; m.x += way * this.walk(m.n); return m.n; }
  glow(s) { const odd = this.n & 1; if (s.ring) { s.b -= 4; if (odd && ++s.n === 0xc0) s.n = 0xb6; return; } if (odd && s.n > 0xb6) s.n--; s.b -= 2; s.x += DRIFT[Math.floor(s.y) & 15]; s.y++; s.turn++; } // 1000d440, 1000d290
  update(k) { // Meg is a thing and moves before the screen itself reads the pad, so she hears the keys of the tick before
    if (!(this.out < 0)) this.acts(this.heard || {}); this.heard = k;
    if (this.out === undefined) this.fade = Math.min(128, this.fade + 16); else if ((this.out -= this.view ? 4 : 8) < 0) { if (this.out <= (!this.result ? -24 : !this.view ? -64 : this.quit ? -36 : -32)) this.done = this.result || 'menu'; return; } // states 10 and 0xfffe follow, without a picture; to a level it goes through the menu (1, 0xfffe) and 100164b0 (0x28, 0x29, 100)
    if (!HELD.some(n => k[n])) this.lag = 0; if (this.lag) this.lag--; else if (k.charge && !this.quit && (this.view || this.out === undefined)) { this.quit = true; this.sfx(0x303); this.hush(); this.out = this.view ? -4 : this.fade; }
  }
  acts(k) {
    const m = this.meg, L = this.L, T = this.left ? 10 : 60;
    switch (this.s) {
      case 'in': m.x += this.walk(m.n++); if (m.n === 0x16 && !this.i) { m.n = 9; this.i = 1; } else if (m.n === 0x1d) { m.n = 0xa7; this.go('hands'); } return;
      case 'hands': if (++m.n === 0xab) { this.say(0); this.go('hello'); } return;
      case 'hello': m.n = this.mouth() + 0x2d; if (!this.talk) this.ready(); return;
      case 'wait': if (this.left) m.x = [-30, 35, 99][this.col] ?? m.x; else m.x = [m.x, -77, -12, 53][this.col]; m.flip = !!this.left; if (this.i < L.point.length) { m.n = L.point[this.i++] + 0xa6; this.c = 0; } if (++this.c >= T) { m.n = 0x21; this.go('idle'); } break;
      case 'idle': if (!this.tape(L.idle)) this.go('more'); break;
      case 'more': if (!this.tape(L.more)) this.i = 1; if (++this.c > 59) { if (this.left) this.hint(); this.go('rest'); } break;
      case 'rest': if (this.left && this.talk) this.talk.end++; /* her count of the line only starts afterwards */ if (!this.tape(L.rest)) { this.go(this.left ? 'chat' : 'hint'); } break;
      case 'hint': this.hint(); this.go('chat'); break;
      case 'chat': m.n = this.mouth() + 0x2d; if (!this.talk) this.go('idle'); break;
      case 'shrug': m.n = L.shrug[this.i] + 0x20; if (L.shrug[this.i] !== 9 || !k[this.way]) this.i++; if (this.i >= L.shrug.length) this.ready(); return;
      case 'spin': { // states 8 (down) and 9 (up): one symbol every second tick, up to the next symbol that passwords use
        const S = this.dir > 0 ? L.up : L.down; if (this.i >= S.length || this.hit) { if (k.punch || k.sword) this.spin(k.punch ? 1 : -1, true); else this.ready(); return; }
        m.n = S[this.i++] + 0xa6; if (!(this.i & 1)) { const c = this.col, d = this.left ? -this.dir : this.dir; let v = this.v[c] + d; if (d > 0 && v > 91) v = 4; if (d < 0 && v < 5) v = 92; this.v[c] = v; this.hit = this.stops[c].has(v); } return;
      }
      case 'turn': if (this.i < L.turn.length) m.n = L.turn[this.i++] + 0xa6; else { this.go('step'); m.n = this.keep ? 2 : 12; } return;
      case 'step': { const n = this.stride(this.left ? -1 : 1); if (this.keep && n === 0x1a) this.col += this.left ? -1 : 1; if (n === 0x1d) { if (this.keep) this.ready(0); else this.go('face'); } return; }
      case 'face': { const F = this.left ? L.toRight : L.toLeft; if (this.left) m.flip = false; if (this.i < F.length) m.n = F[this.i++] + 0x1c; else { this.col += this.left ? 1 : -1; this.left = !this.left; this.ready(0); } return; }
      case 'lose': if (++this.c === 1) { this.f.lastCode = null; const busy = this.talk; this.say(REFUSALS[rand(5)]); if (busy) this.talk = null; /* Speech_Play refuses while she speaks: nothing to wait for */ } if (this.c < 3) return; m.n = this.mouth() + 0x2d; if (!this.talk && this.out === undefined) this.out = 128; return;
      case 'win': return this.win();
    }
    this.input(k);
  }
  hint() { this.say(1 + this.f.line++ % 5); }
  spin(dir, again) { this.dir = again && this.left ? -dir : dir; this.hit = false; this.sfx(0x4311, { x: VASES[this.col][0] }); this.go('spin'); } // punch turns up and sword down, the other way round when she faces left
  input(k) { // 1000d720 facing right, 1000d4b0 facing left: later keys win
    const L = this.left; if (k.jumpPressed || k.startPressed) { const l = this.lookup(); if (l === -1) this.go('lose'); else if (l < 100) { this.go('win'); this.level = l; } else this.sfx(0x302); }
    if (k.leftPressed && (L || this.col)) { this.hush(); this.sfx(0x301); this.keep = L; if (L && !this.col) { this.way = 'left'; this.go('shrug'); } else this.go('turn'); }
    if (k.rightPressed) { this.hush(); this.sfx(0x300); this.keep = !L; if (this.col > 2) { this.way = 'right'; this.go('shrug'); } else this.go('turn'); }
    if (k.upPressed || k.downPressed) { this.hush(); this.spin(k.upPressed && !(k.downPressed && !L) ? 1 : -1); }
  }
  lookup() { // 1000cd30: rows 36 to 41 are cheat codes, which work in pairs
    const f = this.f, t = this.t, i = Array.from({ length: 42 }, (_, n) => n).find(n => password(t, n).every((v, c) => v === this.v[c])); if (i === undefined) return -1; const l = t.u32(PASS + i * 24 + 16), h = this.half;
    if (l === 100 || l === 102 || l === 104) { h[l] = true; return l; }
    if (l === 101 && h[100]) { f.flags |= 0x80000000; f.cheatMode = 0; return l; } if (l === 103 && h[102]) { f.flags |= 0x80000000; f.cheatMode = 1; return l; } if (l === 105 && h[104]) { f.flags |= 0x80000008; f.mode = 3; return 1; }
    f.difficulty = t.u32(PASS + i * 24 + 20); f.lastCode = password(t, i); return l;
  }
  start(l) { this.result = { level: l }; this.meg.n = 0x33; if (this.talk) this.hush(); else this.say(HINTS[l]); if (this.talk) this.talk.end -= 2; this.part = 0; }
  add(s) { if (this.made > 63) return; this.made++; this.glow(s); if (s.b > 0) this.sparks.push(s); } // the list 1002a288 has 64 places and 1000d290 never gives one back; Meg makes them in front of their turn, so they move at once
  ring(i) { this.add({ n: 0xb6, x: VASES[i][0], y: this.dy[i] - 18, z: 0, b: 255, turn: 0, ring: true }); this.sfx(0x4316, { x: VASES[i][0] }); this.part = i + 1; this.c = 0; }
  win() { // states 24 and 25: the vases rise one by one, then a picture of the level
    if (!this.result) this.start(this.level); const t = this.c; this.meg.n = this.talk ? this.mouth() + 0x3c : this.meg.n; if (!this.part) { this.ring(0); return; }
    const up = Math.min(4, this.part); for (let i = up; i--;) { // 1000d380: every fifth turn of a vase makes a sparkle
      if (this.bump + 1 < 8) this.bump += 2; else { this.bump = 0; this.add({ n: 0xb6 + rand(3), x: VASES[i][0] + rand(24) - 12, y: this.dy[i] - 2 - rand(12), z: 0, b: rand(128), turn: rand(1024) }); } if (++this.v[i] > 91) this.v[i] = 4;
    }
    if (this.part < 7) for (let i = 0; i < up; i++) this.dy[i] -= i === this.part - 1 && t < 16 ? t / 16 : Math.sin(((t + [0, 4, -8, -4][i]) & 15) / 8 * Math.PI) / 2;
    this.c++; if (this.part < 4) { if (this.c > 32) this.ring(this.part); } else if (this.part === 4) { if (!this.talk && this.c > 47) { this.part = 5; this.c = 0; } }
    else if (this.part === 5) this.part = 6;
    else if (this.part === 6) { if (this.c < 22) return; /* 41 sectors, five a tick, and 12 ticks until the file counts as closed (00403f00) */ const n = 'PSWD\\LEV' + this.result.level; this.colours(n); this.view = this.shot(n); this.part = 7; this.c = 0; }
    else if (this.out === undefined && this.c > 60) this.out = 128;
  }
  paint() {
    if (this.out < -8) return; if (this.view) { if (this.out === undefined || this.quit) this.picture(this.view); return; } // the picture of the level covers everything, then black. The rippling net over it (100025c0) goes through call 90 of HERCULES.EXE, which draws nothing (0040ac40)
    if (this.n) this.picture(this.back); /* not yet in the tick that makes the figures */ VASES.forEach(([x, base], i) => this.put(this.v[i] + base, x, -2 + this.dy[i])); this.shine(); this.put(this.meg.n, this.meg.x | 0, 93, { flip: this.meg.flip }); this.text(1, 16, 108, this.out === undefined ? this.fade : Math.max(0, this.out), 0, 1, 1);
  }
}

class Cheat extends Screen { // 100016f0: Left, Up and Down switch the three cheats, Right chooses the level; the smaller screen only has the level (Up and Down)
  constructor(flow) { super(flow, 'CHEAT', 'CHEATS'); this.keys = ['', 'start']; this.back = this.shot('CHEAT'); this.small = !!flow.cheatMode; this.row = 0; this.ready = false; }
  update(k) {
    const f = this.f, flip = b => { f.flags ^= b; this.sfx(0x302); }; if (this.leave) { if (this.fade <= -80) this.done = { level: this.at(4) }; this.fade -= 16; return; } /* black: 0xfffe here and in the menu, then 0x28, 0x29 and 100 of 100164b0 */ if (this.fade < 128) { this.fade += 16; return; }
    if (!this.ready) { this.ready = true; return; } // state 0 ends in a tick of its own
    if (k.startPressed) this.leave = true;
    if (this.small) { if (k.downPressed) { this.row++; this.sfx(0x301); } if (k.upPressed) { this.row--; this.sfx(0x300); } }
    else { if (k.upPressed) flip(8); if (k.leftPressed) flip(0x10); if (k.downPressed) flip(0x800000); if (k.rightPressed) { this.row++; this.sfx(0x301); } }
    this.row = (this.row + 10) % 10;
  }
  at(o) { return this.t.u32((this.small ? 0x10022080 : 0x10022030) + this.row * 8 + o); }
  paint() { if (!this.n || this.fade < -16) return; const b = Math.max(0, this.fade), g = this.f.flags; this.picture(this.back); const L = this.small ? [0x13, 0x1d, this.at(0)] : [0x11, this.at(0), g & 8 ? 1 : 4, g & 0x10 ? 2 : 5, g & 0x800000 ? 3 : 6]; for (const n of L) this.put(n, 1, 1, { b: b * 2, mix: SUB }); for (const n of L) this.put(n, 0, 0, { b }); } // 10001300
}

// picture, muse x and y, mirrored, title y and x, title frame (the muse's frames are the others)
const CARDS = { 1: ['SEQ5', -100, 100, false, -16], 2: ['SEQ6', -100, 100, false, -16], 3: ['SEQ4', 100, 40, true, 0], 5: ['SEQ1', 100, 100, true, 0], 6: ['SEQ9', 100, 100, true, -24, -8], 7: ['SEQ2', 100, 100, true, -24, -10, 16], 8: ['SEQ3', -100, 100, false, 0], 9: ['SEQ7', -100, 100, false, 0], 10: ['SEQ8', -100, 40, false, 0], 11: ['SEQ10', -100, 40, false, 0, 0, 16] };
class Story extends Screen { // Story_Seq*: a picture, a muse and the level's title; no button skips it
  constructor(flow, level) { const c = CARDS[level]; super(flow, 'LOADLEV', c[0]); this.c = c; this.level = level; this.back = this.shot(c[0]); this.L = [...list(this.t, 0x10025f50), 11, 12, 13, 14, 15]; this.first = c[6] ? 0 : 1; this.muse = 1 + this.first; this.ink = 0; this.n = -1; }
  update() { if (this.end !== undefined) { if (this.n - this.end === 5) this.done = { level: this.level }; return; } const i = this.n >> 1, l = this.L.length; if (i && i <= l) this.muse = this.L[i - 1] + this.first; if (this.n > 18) this.ink = Math.min(128, this.ink + 8); if (this.n > 2 * l + ([5, 6, 11].includes(this.level) ? 1 : 2)) this.end = this.n; } // 10012810: a step every other tick, from the second on; three of the cards look for the end after the step, not before
  paint() { const [, x, y, flip, ty, tx = 0, title = 1] = this.c; if (this.end !== undefined) { if (this.n === this.end) this.picture(this.back); return; } /* the figures go first, then 0xfffe, 0xfffd and 100164b0 take five black ticks */ if (this.n > 0) this.picture(this.back); /* states 0xffff and 1 leave it out */ this.put(this.muse, x, y, { flip }); this.text(title, tx, ty, this.ink, 0, 1, this.level === 9 ? 1 : 2); }
}

class Credits extends Screen { // 10001a70: C1 to C31, two seconds each; the easy game first shows ENDEASY for ten
  constructor(flow) { super(flow, 'CREDITS'); this.keys = ['start', 'start']; const easy = !flow.difficulty; this.i = easy ? 0 : 1; this.c = easy ? -240 : 0; this.next(); }
  next() { this.back = this.shot(this.i ? 'C' + this.i : 'ENDEASY', SHOTS2); }
  update(k) {
    if (this.leave) { if (this.fade < -32) this.done = 'menu'; this.fade -= 16; return; } /* 0xfffe, then 0xce and 0xf0 of 100164b0 */ if (k.startPressed && (this.c !== -1 || !this.i)) { this.sfx(0x303); this.leave = true; return; }
    if (this.i < 2) this.fade = Math.min(128, this.fade + 16); if (++this.c === 0 && this.i) this.next(); if (this.c <= 60) return; if (++this.i === 29) this.i = 30; if (this.i < 32) this.c = -22; else this.leave = true; // the old picture stays for the 21 ticks in which the next one is read, five sectors a tick (00403f00), and one more
  }
  paint() { if (this.fade >= -16) this.picture(this.back); }
}

// Lettering of the levels (10002450): a line of capitals from the panel picture; '\' is the question mark
function write(px, pal, panel, t, s, x, y, faint) {
  for (const ch of s) { const n = (ch.charCodeAt(0) - 1) & 31; if (n === 31) { x += 16; continue; } const a = 0x1004d760 + n * 3, u = t.byte(a), v = t.byte(a + 1), w = t.byte(a + 2); for (let j = 0; j < 18; j++) for (let i = 0; i < w; i++) { const c = panel[(v + j) * 256 + u + i], q = (y + j) * W + x + i; if (c && x + i < W) px[q] = faint ? pal.blend[c * 256 + px[q]] : c; } x += w; }
}
// shortcut: stands in for movie 0x16, during which jump means "go on" (state 200 of 100164b0); the movie was on the CD. Its 270 frames are taken as 15 a second. Replace it if the CD turns up.
class Continue {
  constructor(flow, play) { this.f = flow; this.pal = play.pal; this.keys = ['start', 'jump']; this.px = new Uint8Array(W * HT); this.n = 0; this.done = null; }
  step(k) { if (k.jumpPressed) this.done = 'on'; else if (k.chargePressed) this.done = 'over'; /* 00401f60: both end the film, only jump goes on; Esc does nothing (10009980) */ else if (++this.n > 540) this.done = 'over'; }
  frame() { this.px.fill(0); write(this.px, this.pal, this.f.panel, this.f.eng1, 'CONTINUE \\', 85, 100, this.n & 16); return this.px; }
}

class Tally extends Screen { // 1001c500: first page letters, coins and rating; second page the next password when all four vases were found
  constructor(flow, s) {
    super(flow, 'TALLY', 'TALLYUP'); this.keys = ['jump', 'jump']; this.back = this.shot('T007'); this.s = s; const t = this.t, words = a => [0, 1, 2, 3, 4, 5, 6, 7].map(i => t.u32(a + i * 4)); this.first = words(0x100265d8); this.per = words(0x100265f8); this.page = 1; this.st = 0; this.fade = 0;
    if (flow.flags & 0x800000) s.vases = 15; this.all = s.letters === 0xff; this.coins = Tally.coins(s); this.rating = Tally.rating(s); this.extra = this.rating > [40, 60, 80][flow.difficulty] && s.lives < 9;
    const none = [6, 7, 11].includes(flow.level); this.L = this.first.map((f, i) => ({ st: none ? 12 : 0, f, x: rand(320) - 160, y: rand(256) - 128, z: 1000, vx: 0, vy: 0, tx: i * 32 - 112, ty: -42, c: 0 })); this.lz = this.tz = this.cz = 1000; // the three levels without letters go straight to the coins
    this.gone = this.after = 0; this.bonus = 99; this.bb = 0; this.horse = { st: 2, f: 0x21c, y: -350 }; this.goat = 0x1eb; this.asleep = true; this.cs = 2; this.shown = 0; this.god = { st: 1, f: 0x335, x: -200, y: -32, i: 0 }; this.hero = { st: 1, f: 0x229, x: -85, flip: false, i: 0, d: 0 }; this.stand = 0x17; this.col = 0; this.rt = -9; this.coin = 0; this.life = null;
  }
  static coins(s) { return s.total ? Math.min(100, Math.floor(s.coins * 100 / s.total)) : 0; }
  static rating(s) { const c = s.total ? Math.floor(s.coins * 100 / s.total) : 0; return Math.max(0, Math.min(100, 50 + (c >> 1) - 25 * s.deaths)); }
  second() { this.gap = 1; this.page = 2; this.st = this.fade = 0; this.sparks = []; this.keys = ['jump', 'start']; this.count = 0; const c = this.f.nextCode; this.pots = [0x14a, 0x88, 0xe9, 0x27].map((b, i) => { let f = c[i] + b; const lo = [0x18e, 0xcc, 0x12d, 0x6b][i]; if (f < lo) f += 0x5c; return { f, lo, hi: [0x1e5, 0x123, 0x184, 0xc2][i], goal: c[i] + [0x18a, 200, 0x129, 0x67][i], plain: c[i] === 4, x: i * 60 - 90, z: 1000, st: 0 }; }); }
  spark(n, x, y, z = 0) { if (this.st !== 4) super.spark(n, x, y, z, this.fade); }
  update(k) {
    if (this.end) { if (++this.end > this.rest4 + this.page) this.done = 'next'; return; } // black: 0xfffe (a tick later on page 2), then 0xd3, 0xb6 to 0xbe and 0x29 or 0xcd of 100164b0
    if (this.gap === 1) { this.gap = 2; return; } this.gap = 0; const st = this.st; if (st === 0) { if (this.fade < 128) this.fade += 8; else this.st = 1; } else if (st === 4) { if (this.fade <= 0) { if (this.page === 1 && this.s.vases === 15) this.second(); else { this.hush(); this.end = 1; this.rest4 = this.f.level === 11 || this.f.level === 9 && !this.f.difficulty ? 3 : 4; } return; } this.fade -= 8; }
    if (this.page === 2) this.vases(); else { if (this.gone === 8) this.after++; if (this.after && this.cs === 2) this.cs = 1; if (this.after === 121) this.rt = -8; this.word(); if (this.n > 1) this.pegasus(); /* the first tick only makes the figures */ this.money(); this.tz = this.tz < 1 ? 0 : this.tz - 75; this.hermes(); if (!(this.n & 1) && this.n > 2) this.goats(); if (this.n > 1) this.hercules(); this.prize(); if (this.cs !== 2) { this.coinZ = this.cz; this.cz = this.cz < 1 ? 0 : this.cz - 75; this.coin += this.n & 1; } /* 10019fa0 */ this.letters(); if (this.rt > -9) this.rt = Math.min(144, this.rt + 8); }
    if (this.st === 1 && k.jumpPressed || this.st === 1 && this.page === 2 && k.startPressed) { if (this.page === 2) for (const p of this.pots) p.st = 6; this.st = 4; this.sfx(0x302); }
  }
  vases() { // 1001bcf0, 1001ac90
    this.count++; this.pots.forEach((p, i) => {
      if (p.st === 0 && this.count > (i * 10 || 1)) { p.st = 2; this.sfx(0x318); } if (p.st === 2 || p.st === 4) { if (++p.f > p.hi) p.f = p.lo; }
      if (p.st === 2) { if (p.z <= 0) { p.z = 0; p.st = 4; this.sfx(0x4319, p); } else p.z -= 100; }
      else if (p.st === 4) { if ((!i || this.pots[i - 1].st > 4) && p.f === p.goal) { p.st = 5; p.c = 32; this.sfx(-0x319, p); this.sfx(0x31a); if (i === 3) this.sfx(0x31e); if (!p.plain) for (let n = 0; n < 5; n++) this.spark(0x23f + rand(3), i * 60 - 90 + rand(32) - 16, rand(32) - 40); } } // 1001ac10: none for symbol 4
      else if (p.st === 5) { if (!p.c--) p.st = 6; if (!rand(20)) this.spark(0x23f + rand(3), i * 60 - 90 + rand(32) - 16, rand(4)); }
    });
  }
  word() { if (this.bonus === 1) { if (this.bb < 128) this.bb += 16; else this.bonus = 2; } else if (this.bonus === 2 && this.gone === 8) this.bonus = 3; else if (this.bonus === 3) this.bonus = 4; } // 1001b710: seen once more, 4 higher, before it goes
  pegasus() { const u = this.horse; if (u.st === 2) { if (u.y < 106) u.y += 8; else { u.y = 106; u.st = 3; this.sfx(0x431f, { x: -125 }); } } else if (this.n & 1) { u.f++; if (u.st === 3 ? u.f === 0x229 : u.f === 0x21c) { u.f = 0x20b; u.st = 4; } } } // 1001a630
  money() { // 1001a3a0
    if (this.cs === 3) { if (this.extra) { this.sfx(0x31d); this.life = { st: 1, x: 80, y: 60, vx: rand(8) - 5, vy: -10, f: 0x24d + rand(8), b: 128 }; } this.cs = 4; } if (this.cs === 4) { if (this.extra && this.hero.st === 1) this.hero.st = 5; return; }
    if (this.cs !== 1 || this.cz > 0) return; if (this.shown < this.coins) { if (this.shown % 10 === 0) this.sfx(0x31b); this.shown++; }
    if (this.shown === this.coins && !this.cz) { const r = this.rating; this.hero.f = 3; this.hero.st = 2; this.cs = 3; this.say(r < 10 ? 22 : r < 20 ? 26 : r < 40 ? 28 : r < 60 ? 34 : r < 80 ? 33 : r < 100 ? 27 : 31); }
  }
  hermes() { // 1001beb0: flies in when all letters are there, turns round once and flies on
    const p = this.god; if (p.st === 1 || p.st === 4 && p.x >= 200) return; const fly = p.st !== 3; if (fly) { p.f = this.t.u32(0x10026618 + p.i * 4); p.i = (p.i + 1) % 4; } const f = this.bank.frame(p.f); this.spark(0x23f, p.x + (f ? f.ox : 0) + rand(16) - 8, p.y + (f ? f.oy : 0) + rand(16) - 8); p.x += 3; p.near = fly;
    if (!fly) { p.f = this.t.u32(0x10026630 + p.i * 8); p.near = this.t.u32(0x10026634 + p.i * 8) < 50; if (this.t.s16(0x10026638 + p.i++ * 8) === -1) p.i = 0; }
    if (p.st === 2 && p.x > -128) { p.st = 3; p.i = 0; } else if (p.st === 3 && p.x > 64 && p.f === 0x335) { p.st = 4; p.i = 0; }
  }
  goats() { if (this.asleep) { if (rand(100) < 11) this.asleep = false; } else if (++this.goat === 0x1f7) { this.goat = 0x1eb; this.asleep = true; if (rand(100) < 25) this.sfx(0x4320, { x: 110 }); } } // 1001a180
  act(base, a, loop, dx) { const h = this.hero, s8 = n => (this.t.byte(a + n) << 24) >> 24; if (h.d < 1) { h.f = base + s8(h.i); h.d = s8(h.i + 1); h.i += 2; if (s8(h.i) === -1) h.i = loop; } else h.d--; h.x += h.flip ? -dx : dx; } // 10005cc0
  hercules() { // 1001a7c0
    const h = this.hero, odd = this.n & 1, go = (st, f) => { h.st = st; h.i = h.d = 0; h.f = f; };
    if (h.st === 1 || h.st === 9) this.act(0x229, 0x10023270, 0, 0);
    else if (h.st === 2) h.st = 3; else if (h.st === 3) { if (odd) { this.stand++; h.f++; if (h.f === 8) this.sfx(0x4321, h); if (h.f === 0xf) this.sfx(0x430f, h); if (h.f === 0x16) { h.st = 1; h.f = 0x229; this.stand = 0x17; this.col = 1; } } }
    else if (h.st === 5) { go(6, 0x229); h.c = 0; } else if (h.st === 6) { this.act(0x229, 0x10023270, 0, 0); if (++h.c > 5) go(7, 0x231); }
    else { this.act(0x231, 0x10023290, 4, 6); if (h.st === 7 && h.x > 200) { h.flip = true; h.st = 8; } else if (h.st === 8 && h.x < 0) { go(9, 0x229); this.sfx(0x4323, { x: -85 }); } }
    if (this.col === 1) { this.stand = 0x302; this.col = 2; } else if (this.col === 2) { if (odd && ++this.stand === 0x30d) this.col = 3; } else if (this.col === 3 && odd && rand(100) < 50 && ++this.stand === 0x31c) this.stand = 0x30d;
  }
  prize() { // 10019c90: the extra life hops towards Hercules
    const l = this.life; if (!l || !l.st) return; if (l.new === undefined) { l.new = 0; return; } l.x += l.vx; l.vx -= l.vx / 16; if (++l.f === 0x255) l.f = 0x24d;
    if (l.st === 1) { l.y += l.vy; if (rand(100) < 50) this.spark(0x23f + rand(3), l.x + rand(16) - 8, l.y + rand(16) - 8); if (l.y < 70) this.hero.c = 0; if (l.y > 70) { l.y = 70; l.vy /= -4; } if (l.x < this.hero.x) { this.sfx(0x4322, this.hero); l.st = 2; l.b = this.fade; this.spark(0x248, l.x + rand(16) - 8, l.y + rand(16) - 8); } l.vy += .5; } else { l.thin = true; l.b -= 4; l.y -= 3; if (l.b <= 0) l.st = 0; }
  }
  letters() { // 1001b150
    const L = this.L; this.gone = 0; for (let i = 0; i < 8; i++) {
      const l = L[i], turn = () => { if (++l.f === this.first[i] + this.per[i]) l.f = this.first[i]; };
      if (l.st === 0) l.st = 4; else if (l.st === 4) { l.st = 1; l.seen = true; }
      else if (l.st === 1) { turn(); l.z = this.lz = this.lz < 1 ? 0 : this.lz - 75; if (!this.lz) l.st = 2; }
      else if (l.st === 2) { if (this.st !== 4 && l.c !== -1) { l.c++; if (l.f === this.first[i] && l.c >= i * 25 + 30) { l.c = -1; if (this.all && this.god.st === 1) this.god.st = 2; if (i === 7) { if (this.all) { this.sfx(0x325); this.say([95, 90, 85][rand(2)]); } L[0].st = 9; } } else turn(); } } // the third line can never come: the original asks for 0 or 1
      else if (l.st === 9) { if (this.all && this.bonus === 99) this.bonus = 1; if (!this.all || this.god.st === 4 && this.bonus === 2) l.st = 13; }
      else if (l.st === 13) L.forEach((q, j) => { q.st = 10; q.c = 60 - j * 4; });
      else if (l.st === 10) { if (++l.c > 59) { l.vy = 0; l.st = 11; } } else if (l.st === 11) { l.y += l.vy--; if (l.y < -160) l.st = 12; } else this.gone++;
      if (l.st === 12) continue; if (this.s.letters >> i & 1 && rand(100) < 3) this.spark(0x23f + rand(3), l.x + rand(16) - 8, l.y - rand(24), l.z);
      if (l.st === 1 || l.st === 2) { l.x += l.vx; l.y += l.vy; l.vx = (l.tx - l.x) / 8; l.vy = (l.ty - l.y) / 8; }
    }
  }
  paint() {
    if (this.end) { if (this.end === 1) this.picture(this.back); return; } if (this.gap === 2) return; /* a tick without a picture between the pages */ const b = this.fade, P = this.god; this.picture(this.back);
    if (this.page === 2) { this.pots.forEach(p => { if (p.st) this.put(p.f, p.x, 8, p); }); this.text(0x57, 0, 0, b); this.text(0x59, 0, 0, b); this.shine(); return; }
    const o = {}; if (P.st === 3 && !P.near) this.put(P.f, P.x, P.y); // at the same depth the thing made first lies on top
    if (this.n > 1) this.put(this.goat, 110, 66, { flip: true }); this.put(this.stand, -85, 33); this.put(this.hero.f, this.hero.x, 33, this.hero); this.put(this.horse.f, -125, this.horse.y);
    for (let i = 8; i--;) { const l = this.L[i]; if (l.seen && l.st !== 12) this.put(l.f, l.x, l.y, this.s.letters >> i & 1 ? { z: l.z } : { z: l.z, b: b >> 1, mix: ADD }); }
    if (this.cs !== 2) { const n = this.shown; o.z = this.coinZ; this.put(0x2b + this.coin % 22, -64, -52, o); this.put(0x41 + this.coin % 22, 0, -52, o); this.put(100, -32, -52, o); this.put(0x65, 32, -52, o); if (n > 99) this.put(0x5b, 52, -52, o); if (n > 9) this.put(0x5a + (n / 10 | 0) % 10, 64, -52, o); this.put(0x5a + n % 10, 76, -52, o); this.put(0x66, 92, -52, o); }
    if (this.bonus < 4 && this.bb) { const y = this.bonus === 3 ? -4 : 0; this.put(0x31c, 2, y + 2, { b: this.bb * 2, mix: SUB }); this.put(0x31c, 0, y); } this.text(2, 0, 0, b); if (this.life && this.life.st) this.put(this.life.f, this.life.x, this.life.y, this.life.thin ? { b: this.life.b, mix: ADD } : {});
    if (this.rt >= 0) this.text(this.rating > 80 ? 0x301 : this.rating > 60 ? 0x300 : this.rating > 40 ? 0x2ff : this.rating > 20 ? 0x2fe : 0x2fd, 0, -112, this.rt < 144 ? Math.min(128, this.rt) : b); /* 1001b900: comes up on its own, also while the page fades */ this.text(1, 0, 0, b, this.tz); this.shine(); if (P.near) this.put(P.f, P.x, P.y);
  }
}

// StartMusic(0, n) in each screen; -1: silence, as before the story cards and after a level
for (const [C, n] of [[Menu, 4], [Password, 1], [Cheat, 2], [Story, -1], [Tally, 4], [Credits, 4], [Continue, -1]]) C.prototype.music = n;
const ORDER = [1, 2, 3, 5, 6, 7, 8, 9, 10, 11], plain = f => new Play(f.arc, f.eng1, f.level, f.difficulty); // the original's order; 4 does not exist
const LEVELS = { 1: plain, 3: plain, 5: plain, 6: plain, 7: plain }; // level number -> function (flow) that makes it; levels that are not here yet are passed over
if (Play.prototype.titansStart) LEVELS[9] = plain; if (Play.prototype.vortexStart) LEVELS[11] = plain;
const PAD = { up: 0x10, right: 0x20, down: 0x40, left: 0x80, start: 8, weapon: 0x800, charge: 0x1000, punch: 0x2000, jump: 0x4000, sword: 0x8000 }, DEMO_END = 0x374; // button bits of the pad word
class Flow { // Title_FlowController (100164b0) and the shell around the levels: pause, demos, lives, continues, difficulty
  constructor(arc, eng1, title, { eng3 = null, config = settings(), save = () => {} } = {}) {
    this.arc = arc; this.eng1 = eng1; this.eng3 = eng3; this.title = title; this.config = config; this.save = save; this.sounds = []; this.speech = 0; this.play = null; this.note = ''; this.panel = arc.get('M:\\LANGUAGE\\SRCLANG\\STPANEL1.DAT');
    this.flags = 0; this.cheatMode = 0; this.mode = 0; this.nextCard = this.menuAt = 0; this.demoNext = 0; this.restart = 0; this.continues = 0; this.line = 0; this.pause = 0; this.was = {}; this.settle(); this.screen = new Menu(this);
  } // mode: 1 a demo has run, 3 the levels follow each other without a tally (cheat 104 and 105)
  loadCard() { const c = this.nextCard; this.nextCard = (c + 1) % 6; return c; } // goes on from visit to visit until a level is loaded
  settle() { this.difficulty = this.config.difficulty; this.lives = this.full = this.config.lives; } // Config_RestartLevel(-2), read when the main menu closes
  get stat() { return this.play ? this.play.stat : {}; }
  get pal() { return (this.play || this.screen).pal; }
  get atMenu() { return this.screen instanceof Menu && this.screen.out === undefined; } // the only place where the settings of the game and Restart Level can be used
  get fading() { return !!this.play && (this.dim < 0 || !this.dim && !this.dark); }
  get demo() { return !!(this.play && this.tape); }
  unlock(level) { const u = this.config.unlocked, was = u.join(); for (let d = this.difficulty; d >= 0; d--) u[d] = Math.max(u[d], level); u[0] = Math.min(9, u[0]); if (u.join() !== was) this.save(this.config); } // Config_UnlockLevel
  story(level) { this.play = null; this.level = level; this.screen = new Story(this, level); }
  begin(level, demo) {
    this.screen = null; this.level = level; this.pause = this.age = 0; this.tape = null; this.ended = false; this.dark = 0; this.dim = 8; this.clock = 5400; this.visited = false; this.nextCard = this.menuAt = this.line = 0; const t = demo && this.arc.get('M:\\DEMO\\' + demo + '.DAT');
    if (t) { this.difficulty = t[4]; this.lives = 3; } const g = this.play = LEVELS[level](this); g.difficulty = this.difficulty; g.stat.lives = this.lives; g.stat.endless = !!(this.flags & 8);
    if (t) { this.tape = i => t[i * 2] | t[i * 2 + 1] << 8; this.at = 3; if (t[0]) { g.checkpoint = t[0]; g.stat.lives++; g.respawn(); g.stat.deaths = 0; g.invuln = 0; g.fade = 0; } } // 10005ea0: start point, cheat bits, difficulty, then one pad word per tick
  }
  menu() { this.play = this.tape = null; this.pause = 0; this.screen = new Menu(this, this.visited); }
  next(from) { // state 0x29
    let l = from === 3 ? 5 : from + 1, gap = false; for (; l < 12 && !LEVELS[l] && !(l > 9 && !this.difficulty); l++) gap = true; if (gap) this.note = 'Some levels are not rebuilt yet and were left out.'; this.play = null;
    if (l > 11 || l > 9 && !this.difficulty) this.screen = new Credits(this); else this.story(l);
  }
  update(k) {
    const m = this.play ? ['start', 'start'] : this.screen.keys; k = { ...k }; ['esc', 'space'].forEach((n, i) => { if (!m[i]) return; if (k[n]) k[m[i]] = 1; if (k[n + 'Pressed']) k[m[i]] = k[m[i] + 'Pressed'] = 1; });
    if (k.up) k.down = 0; if (k.left) k.right = 0; for (const n of ['up', 'down', 'left', 'right']) k[n + 'Pressed'] = k[n] && !this.was[n] ? 1 : 0; this.was = k; if (this.play) { this.run(k); return; }
    const c = this.screen; c.step(k); const d = c.done; if (!d) return; this.note = '';
    if (c instanceof Menu) {
      if (d === 'exit') { this.note = 'You can close this page now.'; this.menu(); this.screen = new Menu(this, true); return; } this.settle();
      if (d === 'start') { if (this.mode !== 3) this.mode = 0; this.continues = 0; this.next(0); } else if (d === 'restart') { const l = this.restart; this.restart = 0; this.go(l); } else if (d === 'cheats') this.screen = new Cheat(this);
      else if (d === 'passwords') { this.visited = true; this.screen = new Password(this); } else if (this.mode) { this.mode = 0; this.menu(); } // every second time movie 0xb played here
      else { this.mode = 1; const a = 0x10026068 + this.demoNext++ % 7 * 8, l = this.title.byte(a), n = this.title.byte(a + 4); if (LEVELS[l]) this.begin(l, ['DEMO', 'DEMO1_1', 'DEMO1_2', 'DEMO1_3', 'DEMO2_1', 'DEMO3_1', 'DEMO5_1', 'DEMO5_2'][n]); else this.menu(); }
    } else if (c instanceof Password) { if (d === 'menu') { this.menu(); this.screen.pick = 1; /* the choice stays where it was */ } else { this.continues = 0; this.lives = this.full; this.go(d.level); } } else if (c instanceof Cheat) { this.lives = this.full; this.go(d.level); }
    else if (c instanceof Story) this.begin(d.level); else if (c instanceof Tally) { if (this.level === 9 && !this.difficulty || this.level === 11) this.screen = new Credits(this); else this.next(this.level); }
    else if (c instanceof Continue && d === 'on') { this.continues--; this.lives = this.full; this.story(this.level); } else this.menu(); // after a lost game or the credits
    const s = this.screen; if (s && !(s instanceof Password || s instanceof Cheat || c instanceof Password && s instanceof Menu)) s.step(k); // what 100164b0 makes does its first tick at once: its list comes before that of the screens (10005e40)
  }
  go(level) { // a level chosen by password, cheat screen or Restart Level (state 0x28): only a new game and a password clear the continues
    if (level > 11) { if (this.difficulty) { this.note = 'The film that ends the game was on the CD and is not in these files.'; this.menu(); } else this.screen = new Credits(this); } else if (level > 9 && !this.difficulty) this.screen = new Credits(this);
    else if (LEVELS[level]) { if (this.mode !== 3) this.mode = 0; this.story(level); } else { this.note = 'This level is not rebuilt yet.'; this.mode = 0; this.menu(); }
  }
  run(k) { // one tick of a level
    const g = this.play, lost = g.stat.deaths; if (!this.pause) this.age++; if (this.dim) { this.dark += this.dim; if (this.dark <= 0 || this.dark > 128) { this.dark = this.dark > 0 ? 128 : 0; this.dim = 0; } }
    if (this.tape && !this.pause) { if (this.ended) { this.menu(); return; } this.ended = HELD.some(n => k[n]) || this.at >= DEMO_END; /* the level still does this tick */ const was = this.tape(this.at++), now = this.tape(this.at); k = {}; for (const n in PAD) { k[n] = now & PAD[n] ? 1 : 0; k[n + 'Pressed'] = now & ~was & PAD[n] ? 1 : 0; } } // 10006005
    if (this.pause) { this.paused(k); if (this.pause || !this.play) return; for (const n in k) if (n.endsWith('Pressed')) k[n] = 0; } /* the level goes on in the same tick */ if (k.startPressed && !this.tape && this.mode !== 3 && !this.dim && this.dark === 128 && !(g.p && (g.p.state === 'dead' || g.p.anim === 'win')) && !g.stat.over) { this.pause = 0x40; g.paused = true; this.speech = -1; return; }
    g.update(k); if (g.fade) { this.quick = g.fade > 1; g.fade = 0; this.dim = -8; } if (g.stat.deaths !== lost && !g.stat.over) { this.dark = 0; this.dim = 8; } // Fade_Update 10005d50: 8 of 128 a tick, in at the start of every life, out when a script asks for it
    this.sounds.push(...g.sounds); g.sounds = []; if (g.speech) { this.speech = g.speech; g.speech = 0; } const s = g.stat;
    if (this.tape) { if (s.over) this.menu(); } else if (this.mode === 3) { if (--this.clock < 0 || s.over) { this.lives = s.lives || this.full; this.next(s.over && this.level < 11 ? this.level : 0); /* when the time is up 100062c3 forgets the level: back to Training */ } } else if (s.over) this.after(s);
  }
  paused(k) { // 10002180, 10002290: 2 CONTINUE, 3 QUIT, 4 NO, 5 YES
    const p = this.pause, sfx = n => this.sounds.push(n), ok = k.jumpPressed || k.startPressed; if (p === 0x40) { sfx(0x339); this.pause = 2; return; }
    if (k.upPressed || k.downPressed) { const q = k.upPressed ? p & 6 : p | 1; if (q !== p) sfx(0x337); this.pause = q; return; } if (!ok) return; sfx(0x338); if (p === 5) this.menu(); else { this.pause = [0, 0, 0, 4, 2][p]; this.play.paused = !!this.pause; }
  }
  after(s) { // the end of a level or of the last life
    if (s.over === 'Level complete') { this.tally = s; this.unlock(this.level === 3 ? 5 : Math.min(11, this.level + 1)); /* the original keeps the progress only of those who found all four vases */ this.nextCode = password(this.title, Math.min(41, this.difficulty * 12 + this.level)); this.play = null; const c = this.screen = new Tally(this, s); this.lives = s.lives + (c.extra ? 1 : 0); if (c.all) this.continues++; c.step({}); return; } // row = level just finished
    if (this.flags & 0x10) this.continues = 1; if (this.continues) { this.screen = new Continue(this, this.play); this.play = null; } else this.menu();
  }
  draw() {
    if (!this.play) return this.screen.frame(); const g = this.play; (g.r || g.view).dusk = this.dark; const px = g.draw(), panel = g.panel || this.panel, say = (s, x, y, faint) => write(px, g.pal, panel, this.eng1, s, x, y, faint), p = this.pause; // 10001f40
    if (this.tape && this.age & 16) say('DEMO MODE', 0x55, 0x70); if (this.mode === 3) { const n = (this.clock + 30) / 60 | 0; [[n / 10 | 0, 0x18], [n % 10, 0x25]].forEach(([d, x]) => { for (let j = 0; j < 16; j++) for (let i = 0; i < 16; i++) { const c = panel[(d * 16 + 40 + j) * 256 + 240 + i]; if (c) px[(0xd0 + j) * W + x + i] = c; } }); }
    if (p === 4 || p === 5) { say('ARE YOU SURE \\', 0x3f, 0x50); say('NO', 0x8d, 0x78, p === 5); say('YES', 0x8b, 0x8c, p === 4); } else if (p) { say('PAUSED', 0x72, 0x50); say('CONTINUE', 0x62, 0x78, p !== 2); say('QUIT', 0x83, 0x8c, p === 2); }
    if (this.dark < 128) for (let i = 0, row = this.dark * 256; i < px.length; i++) px[i] = g.pal.light[row + px[i]]; return px; // 004070c0
  }
}
const api = { Flow, Menu, Password, Cheat, Story, Credits, Continue, Tally, ORDER, LEVELS, settings, readSettings, padActions, titleTables, password }; if (node) module.exports = api; else root.HercMenu = api;
})(this);
