// Hercules' collected powers, the turning icons and gauges of the status panel, and the bar of a boss. Added to Play; addresses are ENG1.DLL's.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Play, overlap, within } = node ? require('./play.js') : root.HercPlay, F = 65536;
const AIM = 0x10054c78; // direction keys (up 1, right 2, down 4, left 8) -> aim, 0 = right .. 16/24 = up .. 40 = left
const BOLT = 0x10054c98, SHOT = 0x10054d60; // aim positions: aim, frame of Hercules, x, y, angle

const more = {
  sine(a) { return this.t.s16(0x1005a848 + (a & 1023) * 2); },
  aimed(k, table) { // turns one step towards the direction held, 100182c0 and 10018550; true = already there
    const p = this.p, bits = (k.up ? 1 : 0) + (k.right ? 2 : 0) + (k.down ? 4 : 0) + (k.left ? 8 : 0); let goal = bits ? this.t.s16(AIM + bits * 2) : 200; if (goal === 200) goal = p.left ? 40 : 0; if (goal === 100) goal = p.left ? 24 : 16;
    const now = this.t.s16(table + p.aim * 10), there = now === goal; if (!there) p.aim += now < goal ? 1 : -1; if (--p.blinkWait < 0) { p.blinkWait = 1; p.wobble = (p.wobble + 1) % 5; } const at = this.t.s16(table + p.aim * 10); p.slot = this.t.s16(table + p.aim * 10 + 2) + p.wobble; p.left = at >= 0x15; return there;
  },
  beam() { // 100182c0: follows the keys and costs one a tick; true = it is used up
    const p = this.p, at = n => this.t.s16(BOLT + p.aim * 10 + n), b = this.bolt; if (this.pay(1)) return true; this.aimed(this.keys, BOLT); b.x = (p.x >> 16) + at(4); b.y = (p.y >> 16) + at(6); b.a = at(8); return false;
  },
  boltOn() { let n = 0; while (this.t.s16(0x10055556 + n * 16) !== -1 && n < 20) n++; const p = this.p, at = n => this.t.s16(BOLT + p.aim * 10 + n), t = at(8); this.bolt = { x: (p.x >> 16) + at(4), y: (p.y >> 16) + at(6), a: t, bend: Array(20).fill(t), max: n, n, seg: [], was: t, reel: { a: 0x100554f0, bank: 2, i: 0, left: 0, frame: 0 } }; if ((this.zoomNow || 0) > -0x50) this.bolt.max = this.bolt.n = n - 3; this.step(this.bolt.reel); }, // 1001a440: longer while the camera is far away
  ringsOn() { const p = this.p; this.rings = [0x100554a8, 0x100554c0].map((a, i) => ({ a, bank: 2, i: 0, left: 0, frame: 0, x: (p.x >> 16) - 8, y: (p.y >> 16) - 48, z: p.z, deep: i ? -32 : 32 })); this.rings.forEach(e => this.step(e)); }, // 1001a220, 1001a2b0: they stay where they were made and are never mirrored
  pay(n) { const s = this.stat; if (s.reload[this.p.weapon]) return false; // table 10055320: ticks between two units
    s.ammo[this.p.weapon] -= n; if (s.ammo[this.p.weapon] >= 1) return false; s.ammo[this.p.weapon] = 0; this.p.weapon = 0; return true; },
  shoot() { // 10019f50
    const p = this.p, o = SHOT + p.aim * 10, u = 0x10055448 + (this.t.byte(o) >> 2 & 0x3e) * 4; this.object(0x4005, p.x / F + this.t.s16(o + 4), p.y / F + this.t.s16(o + 6), p.z, { ai: 'fireball', shot: true, flat: [0, 0], dir: p.left, up: true, ang: 0, mix: 1, glow: 224, deep: -16, mx: [(this.t.u32(u) | 0) / F, 15, 0.625, 0.9375], my: [(this.t.u32(u + 4) | 0) / F, 10, 0.5, 0.625] }); if (this.sounds) this.sounds.push([0x4811, this.fx[this.fx.length - 1], p]); this.pay(12); // heard at him first, then it goes with the ball
  },
  fireball(e) { // 1001a0f0, steering 1002b5e0
    this.step(e); e.ang -= 128; if (e.aim && !this.aimable(e.aim)) e.aim = null; else if (!e.aim) e.aim = this.nearestFoe(e, 48, 320); const q = e.aim, x0 = e.x, y0 = e.y, b = q && this.box(q);
    if (q) for (const [k, s, v] of [['x', 'dir', b ? b[0] + b[3] >> 1 : q.x], ['y', 'up', b ? b[1] + b[4] >> 1 : q.y]]) { const m = e['m' + k]; m[0] += (e[s] ? v <= e[k] : e[k] <= v) ? m[2] : -m[3]; if (m[0] < 0) { m[0] = 0; e[s] = !e[s]; } if (m[0] > 15) m[0] = m[1]; /* both against the limit for x */ } else e.mx[0] = Math.min(15, e.mx[0] + e.mx[2]);
    e.x += e.dir ? -e.mx[0] : e.mx[0]; e.y += e.up ? -e.my[0] : e.my[0];
    const down = this.tryLand(e, true), wall = this.flagsAt(e.x, e.y, e.z) & 1; if (down && wall) e.gone = true; /* it bursts twice, and nothing is left */ else if (down || wall) this.flare(e, 0x4008); else if (this.off(e, q ? 256 : 64, q ? 256 : 64)) e.gone = true;
  },
  flare(e, type) { const r = this.d(0x20) + (type & 0x1ff) * 8; Object.assign(e, { type, ai: null, a: this.t.u32(r), bank: this.t.u16(r + 6) & 255, i: 0, left: 0 }); this.step(e); }, // 10030290: the ball itself becomes the burst and keeps its light and turn
  aimable(q) { return !q.gone && !q.dead && !q.shy && (q.solid === 2 || q.hp > 0 && !q.solid && !!(q.foe || q.ai) && !['fish1', 'fish2', 'dropper'].includes(q.ai)); }, // flag 0x200; 2 = heads and pop-up targets of Training
  nearestFoe(e, deep, far) { // 1002aea0
    const way = (a, b) => Math.abs(Math.floor(a) - Math.floor(b)); let best = null; for (const q of this.ents) { if (q === e || !this.aimable(q) || way(q.z, e.z) >= deep) continue; const a = way(q.x, e.x), b = way(q.y, e.y), m = Math.min(a, b), d = Math.max(a, b) + (m >> 2) + (m >> 3); if (d < far) { far = d; best = q; } } return best;
  },
  powerHit(b, spare) { // 1001a9b0, 1002a810: does a power touch this box; spare: only asked, the power goes on (10030290 is not called)
    if (!b) return false; const l = this.bolt; if (l) for (let i = 0; i < l.n; i++) { const s = l.seg[i]; if (s && overlap(s.box, b)) { if (!spare) l.n = i + 1; return true; } }
    if (this.rings && overlap(this.box(this.rings[0], 1), b)) return true;
    const q = this.ents.find(o => o.shot && !o.gone && overlap(this.dot(o), b)); if (q && !spare) if (q.ai) this.flare(q, 0x4009); else q.gone = true; /* a burst still hits, and goes with it */ return !!q;
  },
  choosePower() { // 10012040, before his state is worked out
    const s = this.stat, k = this.keys || {}, p = this.p; if (s.chime && !--s.chime) this.sfx(0x14);
    if (p.state !== 'power' && !this.dying && (s.iconPower === undefined || s.iconPower % 12 === 5)) { const old = this.p.weapon, d = k.prev ? 4 : 1; if (k.prev || k.next || k.weapon) { s.roll = k.prev ? 1 : 0; s.chime = 0; do this.p.weapon = (this.p.weapon + d) % 5; while (this.p.weapon && !s.ammo[this.p.weapon]); if (this.p.weapon !== old) { s.chime = this.p.weapon === 4 ? 20 : 0; this.sfx(0x27); } } s.goalPower = this.t.s16(0x10055310 + this.p.weapon * 2); }
    this.panelTick(); this.bossTick();
  },
  usePowers() { // every tick: movement of lightning and rings
    const p = this.p; if (p.state !== 'power') this.bolt = null; if (this.beaming && !this.bolt) this.sfx(-0x26, p); this.beaming = !!this.bolt; // 1001a410, and 0x15 at the release in 10015d00: the sound stops with the thing
    if (this.rings) for (const e of this.rings) { const i = e.i; this.step(e); if (e.i < i) { this.rings = null; break; } } // 1001a390: once through, whatever Hercules does meanwhile
    this.trails = (this.trails || []).filter(e => (e.frame += 2) < 28);
    const l = this.bolt; if (l) { // 1001a5a0: 16 px pieces that swing after the aim
      this.step(l.reel); if (l.a !== l.was && l.seg.length) this.trails.push({ frame: 25, seg: l.seg.slice(0, l.n).map(s => ({ X: s.X + l.x - l.seg[0].X, Y: s.Y + l.y - l.seg[0].Y, a: s.a })) }); l.was = l.a; // effect 4 (1001a950): what it was hangs in the air for two ticks
      let x = l.x, y = l.y, X = x, Y = y, a = l.a, acc = this.tick << 7, frame = l.reel.frame; const s1 = this.sine((this.tick & 63) * 16), z = p.z; l.n = l.max; l.seg = [];
      for (let i = 0; i < l.max; i++) { const lim = this.t.u16(0x100553a8 + i * 2); let u = l.a - l.bend[i]; u = Math.abs(u) > lim ? u - Math.sign(u) * lim : 0; l.bend[i] += u; const w = (this.sine(acc) * 36 >> 16) + Math.trunc(u / 2); acc += (s1 * 0x7e >> 16) + 0xbc; a -= w; if (i) { Y -= this.sine(a - 256) * 2 >> 12; X += this.sine(a - 512) * 2 >> 12; } /* 100304f0: the picture is put one bend further than the box */ l.seg.push({ x, y, X, Y, a, frame, box: [x - 8, y - 8, z - 16, x + 8, y + 24, z + 16] }); if (++frame > 20) frame = 5; y -= this.sine(a - 256) * 2 >> 12; x += this.sine(a - 512) * 2 >> 12; }
      for (let i = 0; i < l.n; i++) { const q = l.seg[i]; if ((this.flagsAt(q.x + (p.left ? -24 : 24), q.y + 24, z + 16) & 0x201) === 1) { l.n = i + 1; this.twinkle(q.x + (p.left ? -8 : 8), q.y - 8, z - 16, 5); } }
    }
  },
  drawPowers() { // called while the list of things to draw is being made
    const p = this.p; if (this.rings) { const i = Math.max(0, Math.min(9, p.frame - 0x15f)); this.rings.forEach(e => this.ents.push({ ...e, place: 1, type: 0x4006, flat: [0xa0, this.t.s16(0x100554d8 + i * 2)], mix: 1, glow: 160 })); }
    const arc = (s, frame, type) => { const e = { type, place: 0, bank: 2, frame, x: s.X, y: s.Y, z: p.z, ang: s.a, mix: 1, glow: 0xe0 }; this.ents.push(e, e); }; // light is added, template 10055548, and laid on twice, 100304f0
    for (const e of this.trails || []) e.seg.forEach((s, i) => arc(s, e.frame + (i & 1), 0x2004)); if (this.bolt) this.bolt.seg.slice(0, this.bolt.n).forEach(s => arc(s, s.frame, 0x4001));
  },
  // ---- status panel: two balls that roll to the next picture, and the light in the two bolts (10012040, Hud_Draw 10032bd0) ----
  panelTick() {
    const s = this.stat; if (s.iconLives === undefined) Object.assign(s, { iconLives: 0x7d, goalLives: 0x7d, upLives: 0, wait: 100, iconPower: 0xb9, goalPower: 0xb9, had: s.lives });
    if (s.lives > s.had) { s.gained = 1; if (s.wait > 10) s.wait = 10; } s.had = s.lives;
    if (--s.wait === 0) { s.wait = 127; if (!s.gained && s.goalLives !== 0x7d) { s.goalLives = 0x7d; s.upLives = 0; } else { s.goalLives = this.t.s16(0x10055330 + Math.max(0, Math.min(9, s.lives)) * 2); s.upLives = 1; s.gained = 0; } } // the face and the number of lives take turns
    const turn = (at, goal, up) => { at += up ? 1 : -1; return at % 12 ? at : up ? goal - 5 : goal + 6; }; if (this.tick & 1 && s.iconLives !== s.goalLives) s.iconLives = turn(s.iconLives, s.goalLives, s.upLives);
    const goal = s.goalPower; if (s.iconPower !== goal) s.iconPower = turn(s.iconPower, goal, s.roll);
    s.gauge = this.fill(s.gauge, this.p.weapon ? s.ammo[this.p.weapon] : 255); // no power chosen: the bolt is lit
  },
  fill(now, to) { const a = Math.min(16, to + 7 >> 4), b = Math.min(16, now + 7 >> 4); return a < b ? Math.max(0, now - 16) : a > b ? Math.min(255, now + 16) : now; }, // both bars of the panel, 10012040
  icon(at) { return [this.t.byte(0x1005dd80 + at * 2) * 24, this.t.byte(0x1005dd81 + at * 2) * 24 + 56]; },
  // ---- bar of a boss: slides in, fills, falls, waits 25 ticks and slides out (10012040); boss.fade = Hades' bar, which fades in and out instead ----
  bossTick() {
    const b = this.boss; if (!b || b.bar === 'gone') return; if (!b.bar) Object.assign(b, { bar: b.fade ? 'dawn' : 'in', x: b.fade ? 208 : 328, light: b.fade ? -4 : 128, shown: 0, goal: 0, hold: 25 });
    if (b.bar === 'in') { b.x -= 8; if (b.x <= 208) { b.x = 208; b.bar = 'on'; b.health = b.goal = 255; } } else if (b.bar === 'dawn') { b.light += 4; if (b.light > 128) { b.light = 128; b.bar = 'on'; b.health = b.goal = 255; } }
    else if (b.bar === 'on') { b.goal = Math.max(0, Math.round(b.health)); if (!b.goal && !b.shown) b.bar = 'out'; } else if (b.fade) { b.light -= 8; if (b.light < 1) b.bar = 'gone'; } else if (b.hold) b.hold--; else if ((b.x += 8) > 328) b.bar = 'gone';
  },
  bossBar(px) { // end of 10032bd0
    const b = this.boss; if (!b || !b.bar || b.bar === 'gone' || !b.light) return; const n = Math.min(63, b.shown >> 2), L = [[-20, 0, 0xa0, 0x50, 36, 16], [48, 0, 200, 0x50, 36, 16], [0, 3, 0x18, 0x28, 64, 13]], { light, blend } = this.pal; for (let x = 0; x < 64; x++) L.push([x, 6, x % 24, x < n ? 0x28 : 0x30, 1, 6]);
    const back = 128 - ((128 - b.light) ** 2 >> 7), front = b.light * b.light >> 7;
    for (const [x, y, u, v, w, h] of L.reverse()) for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const c = this.panel[(v + j) * 256 + u + i], X = b.x + x + i, q = (208 + y + j) * 320 + X; if (c && X < 320) px[q] = b.light > 127 ? c : blend[65536 + light[back * 256 + c] * 256 + blend[131072 + light[front * 256 + c] * 256 + px[q]]]; }
  },
};
Object.assign(Play.prototype, more);
if (node) module.exports = { Play };
})(this);
