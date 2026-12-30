// Hercules' states, one method per handler of ENG1.DLL's table at 0x10072040 (filled by Player_InitStates 10015090). Added to Play; addresses are ENG1.DLL's.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Play, within } = node ? require('./play.js') : root.HercPlay, F = 65536;
const SCRIPT = { idle: 0x10053820, breathe: 0x10053830, look: 0x10053878, wave: 0x100538d0, flex: 0x10053930, run: 0x10053a20, laneIn: 0x10053a90, laneOut: 0x10053ac8, stop: 0x10053b90, laneInEnd: 0x10053bb0, laneOutEnd: 0x10053bc8, turn: 0x10053c00, runTurn: 0x10053c18, jump: 0x10053cc0, runJump: 0x10053d10, land: 0x10053da0, fall: 0x10053df8, grab: 0x10054680, climb: 0x100546b0,
  carryIdle: 0x10053a10, carryRun: 0x10053b00, carryStop: 0x10053bf0, carryTurnR: 0x10053c40, carryTurnL: 0x10053c80, lift: 0x100544c0, putDown: 0x10054558, throw: 0x100545e8, crouch: 0x100547e8, pound: 0x10053e28, poundLand: 0x10053e58, poundThrough: 0x10053e80, swing: 0x10054810, swingOn: 0x10054850, swingTurn: 0x10054890, launch: 0x100548e8,
  sword: 0x10054120, punch: 0x10053ea0, charge: 0x10053f80, release: 0x10054018, punchEnd: 0x10053f20, uppercut: 0x10054078, airSword: 0x100541f8, airPunch: 0x100540c0, sheathe: 0x100541b0, lightning: 0x10054260, shoot: 0x100542a0, shootBack: 0x100542c8, shootUp: 0x10054318, shootSide: 0x10054380, rings: 0x100543d0, ringsEnd: 0x10054470, sheathed: 0x100541d8,
  hurtFront: 0x100546d8, hurtPush: 0x10054718, hurtBack: 0x10054750, hurtAir: 0x10054798, die: 0x10054930, dieStill: 0x100549f0, dieOver: 0x10054aa0, wait: 0x10054c30, win: 0x10054b50 };
// number of the state in the original -> name used in this program
const NAMES = { 0: 'idle', 1: 'run', 2: 'jump', 3: 'stop', 4: 'jump', 5: 'jump', 6: 'turn', 7: 'fall', 8: 'land', 9: 'swing', 10: 'enter', 0xb: 'crouch', 0xc: 'attack', 0xd: 'ride', 0xe: 'attack', 0x10: 'grab', 0x11: 'hurt', 0x12: 'attack', 0x13: 'jump', 0x14: 'haul', 0x16: 'dead', 0x17: 'jump', 0x18: 'pound', 0x19: 'won', 0x1c: 'lane', 0x29: 'attack', 0x2a: 'attack', 0x2b: 'power', 0x2c: 'power', 0x2d: 'power', 0x2e: 'attack', 0x2f: 'haul' };
const NUMBER = { idle: 0, run: 1, stop: 3, jump: 4, turn: 6, fall: 7, land: 8, swing: 9, crouch: 0xb, ride: 0xd, grab: 0x10, hurt: 0x11, attack: 0x2e, dead: 0x16, pound: 0x18, won: 0x19, lane: 0x1c, haul: 0x14, power: 0x2b, enter: 10 };
const HURTS = [0, 1, 3, 6, 8, 0xb, 0xc, 0xe, 0x29, 0x2a], AIR = [2, 4, 5, 7, 0x13], SAFE = [0x11, 0x16, 0x19, 0x1b], rand = n => Math.floor(Math.random() * n);

const hero = {
  go(n, script) { const p = this.p; p.n = n; p.state = NAMES[n]; this.start(script); },
  start(name) { const p = this.p; p.anim = name; p.a = SCRIPT[name]; p.i = -1; p.left_ = 0; p.done = false; this.animate(); },
  play(name) { this.start(name); },
  script(name) { const p = this.p; p.anim = name; p.a = SCRIPT[name]; p.i = -1; p.left_ = 0; },
  begin() { // the rest of 10015090: Hercules stands beside the start or the checkpoint and is on the ground within two ticks; the camera begins above him
    const p = this.p, s = this.stat, a = this.t.u32(0x1005a690 + this.level * 0x18 + 12) + this.checkpoint * 24, x = this.t.u16(a), y = this.t.u16(a + 2), ammo = n => s.full && s.full[n] && !(this.r.ring && n < 4) ? 255 : 0; // the arenas have no powers, not even by the cheat
    this.tick = -1; /* 0 in the first picture of every life */ this.push5 = 0; this.jolts = []; this.word = null; this.boss = null; if (this.flock === 'on') this.flock = ''; /* 10011fc0: a fight that was not won starts again */ this.lift = this.level === 1 ? 62 : 0; this.fresh = true; this.lifeStart = 5; this.resetPlaces(); if (!this.r.ring) for (const e of this.ents) if (e.hx === undefined) continue; else if (!e.ball) e.awake = false; else if (e.looks) { e.gone = true; e.maker = false; } Object.assign(s, { shown: 0, iconLives: undefined, gained: 0, roll: 0, chime: 0, charge: 0 }); Object.assign(p, { on: null, swooshLeft: false, full: false, x: (x - 32) * F, y: (y + 64) * F, z: this.t.byte(a + 4) * 128, vx: 0, vy: 0, max: 0, acc: 0, dec: 0, vmax: 0, pull: 0, brake: 0, up: false, air: 2, leap: 0, left: false, atk: 0, spent: 0, swoosh: 0, swooshFor: 0, rest: 0, power: 0, weapon: 0, pose: 0, roll: 0, sheath: 0, ready: false, free: true, noCrouch: 0, steps: 0, wait: 2, climb: false, launched: false });
    s.health = 128; s.ammo = [0, ammo(1), ammo(2), ammo(3), ammo(4)]; s.reload = [0, 0, 0, 0, 0]; this.invuln = 0; this.hit = { c: 0 }; this.carry = this.bolt = this.rings = null; this.trails = []; this.reached = this.dying = false; this.shock = 0; this.home = [p.x, p.y, p.z];
    this.cam.x = this.r.ring ? x : Math.max(160, x); this.cam.y = y; this.camAt = [x, y]; this.cam.z = undefined; this.start('idle'); p.rest = 2; p.n = 10; p.state = 'enter'; this.home = [p.x, p.y, p.z]; this.tick10(); // 10015090 runs the state once itself
    this.stiff = false; this.follow(); // Level_Reset 1001f320
  },
  // ---- walls, ground ----
  solid7(dx, dy) { const p = this.p, x = (p.x + dx * F) >> 16, y = (p.y >> 16) + dy; this.met = this.ballAt(x, y); return !!(this.flags(x, y) & 1); },
  clear(left, far) { // 10019820 and 10019900 from a stand (36 px), 100197b0 and 10019890 in a run (28 px); 28 more with a load
    const d = (this.carry ? 28 : 0) + far, wall = this.solid7(left ? -d : d, left ? -1 : -8); if (wall && this.met && !this.carry) this.push = this.met; return !wall;
  },
  reachOf(d) { return d < 4 ? d + 4 : d + 2; },
  walkOn() { // Entity_FollowGround 10029c20
    const p = this.p, H = this.home, reach = this.reachOf(Math.abs((p.x - H[0]) >> 16)) + Math.abs(p.z - H[2]), x = p.x / F; let y = p.y >> 16;
    if (p.on) { const top = p.on.gone ? null : this.topOf(p.on, x); if (top !== null) { p.y = Math.floor(top * F); return true; } p.on = null; } // what he stands on takes him along, up and down
    const o = this.deckAt(x, p.y / F, p.z); if (o.up !== null && o.up <= reach) y -= o.up; else if (o.down !== null && o.down <= reach) { p.y = (y + o.down) * F; p.on = o.on; return true; }
    const f = this.mapFloor(p.x >> 16, y, p.z); if (f.up !== null && f.up <= reach) { p.y = (y - f.up) * F; return true; } p.y += (y - (p.y >> 16)) * F; if (f.down !== null && f.down <= reach) { p.y += f.down * F; return true; } return false;
  },
  stepUp() { const p = this.p, f = this.mapFloor(p.x >> 16, p.y >> 16, p.z); if (f.up !== null && f.up <= Math.max(4, Math.abs((p.x - this.home[0]) >> 16)) + 8) p.y = ((p.y >> 16) - f.up) * F; }, // 10029da0
  lands() { // Entity_TryLand 10029e20
    const p = this.p, H = this.home, o = this.deckAt(p.x / F, p.y / F, p.z), f = this.mapFloor(p.x >> 16, p.y >> 16, p.z), near = Math.abs((p.x - H[0]) >> 16) + Math.abs((p.y - H[1]) >> 16), moved = near + Math.abs(p.z - H[2]); p.on = null; if (o.land !== null && o.land <= near + 2) { p.y -= o.land * F; p.on = o.over; return true; } if (f.down === 0) return true; if (f.up !== null && f.up <= moved * 2 + 16) { p.y -= f.up * F; return true; } return false;
  },
  drive() { // Player_ApplyRunSpeed 10019a10, limits 10019c30
    const p = this.p; if (p.vx !== p.max) { if (p.max < p.vx) p.vx = Math.max(p.max, p.vx - p.dec); else p.vx = Math.min(p.max, p.vx + p.acc); } p.x += p.left ? -p.vx : p.vx; if (this.r.ring) return; const w = this.map.areas[0].w * 64 * F; p.x = Math.max(64 * F, p.x); if (p.x > w - 64 * F) p.x = w - 64; // the last column's far edge, as in the original
  },
  bar(dy) { return [1, 3, 5].includes(this.level) ? this.ents.find(e => e.grip && Math.abs(e.x - (this.p.x >> 16)) < 200 && this.inside(e, dy)) : null; }, // Player_BarTouch 10019970
  inside(e, dy) { return within(this.body(), e.x, e.y + dy, e.z); },
  vertical() { // Player_ApplyVertical 10019d70
    const p = this.p, h = this.map.areas[0].h * 64 * F;
    if (p.up) { this.stepUp(); p.vy -= p.brake; if (p.vy < 0) { p.vy = 0; p.up = false; p.vmax = 0xd0000; p.pull = 0x6000; if (p.n !== 0x16) { if (p.n !== 4 || !this.keys.down) { p.n = 7; p.state = 'fall'; return; } this.go(0x18, 'pound'); p.pull = 0x10000; p.vmax = 0x200000; p.swoosh = 0; } } else if (!this.bar(16)) p.y = Math.max(64 * F, p.y - p.vy); return; }
    p.vy = Math.min(p.vmax, p.vy + p.pull); p.y += p.vy; if (p.y <= h) { p.y = Math.max(64 * F, p.y); return; } if (p.n !== 0x16) { this.spring(0x17, 'jump'); p.air = 0x40000; p.acc = 0x8000; } p.y = h; p.vy = 0x80000; // below the map he springs up again, 100170c0
  },
  // ---- entering a state ----
  toIdle() { if (this.reached) return this.toWin(); if (!this.dying) { this.go(0, 'idle'); this.p.rest = 2; return; } if (this.carry) this.go(0x2f, 'putDown'); else this.toDeath(); }, // 10016790
  toRun() { const p = this.p, c = !!this.carry; this.go(1, c ? 'carryRun' : 'run'); p.max = c ? 0x40000 : 0x80000; p.acc = c ? 0x2000 : 0x8000; p.vx = c ? 0x20000 : 0x40000; p.vy = p.vmax = 0; }, // 10016a60
  toStop() { const p = this.p; if (this.carry) this.go(3, 'carryStop'); else if (p.vx < 0x40000) this.toIdle(); else this.go(3, 'stop'); p.steps = p.max = p.vx = p.acc = p.vy = p.vmax = 0; }, // 10016c40
  toTurn() { const p = this.p; this.go(6, this.carry ? p.left ? 'carryTurnL' : 'carryTurnR' : p.n === 1 ? 'runTurn' : 'turn'); }, // 10016e70
  toFall() { const p = this.p; this.go(7, 'fall'); p.air = p.max; p.max = 0x40000; p.dec = 0x8000; p.acc = 0x2000; p.vy = 0x40000; p.vmax = 0xd0000; p.pull = 0x8000; p.up = false; p.leap = 7; }, // 10017340
  spring(n, script) { const p = this.p; this.go(n, script); if (n !== 0x17) p.leap = n; if (n !== 4) p.on = null; p.up = true; p.vy = 0xe0000; p.pull = 0x7000; p.brake = 0xe000; p.vmax = 0xd0000; p.max = 0; p.ready = false; p.swoosh = 0; p.atk = p.spent = 0; }, // 10017130
  tryJump() { const p = this.p; if (!this.keys.jumpPressed || this.carry) return false; if (p.n === 1) { this.spring(2, 'runJump'); p.air = p.vx; } else { this.spring(4, 'jump'); p.air = 0x40000; p.acc = 0x8000; } return true; }, // 10016fa0, 10016fd0
  toLand() { const p = this.p; this.go(8, 'land'); p.leap = p.vx = p.air = p.acc = 0; p.y = (p.y >> 16) * F; if (this.water && p.y >> 16 > this.water) this.sfx(0x4276, p); p.swoosh = 0; }, // 100176e0
  toWin() { const p = this.p; if (this.reached === 'exit') this.go(0x19, 'win'); /* the pictures came with the exit, both are in bank 5 */ else { this.go(0x19, 'wait'); p.load = 7; } /* bank 5 is 35 sectors and 00403f00 reads five a tick */ if (this.carry) this.carry = null; }, // 10019160
  toDeath() { // 10018f60: he falls to the side that has room
    const p = this.p, s = this.stat; if (!s.endless) s.lives = Math.max(0, s.lives - 1); this.speech = -1; this.walkOn(); const x = p.x >> 16, y = p.y >> 16, shut = d => { let n = 0; for (let i = 16; i < 65; i += 16) { if (this.flags(x + d * i, y - 2) & 1) n++; const f = this.floor(x + d * i, y, p.z); if (f.down !== 0) n++; } return n; }; let right = shut(1), left = shut(-1);
    if (left && right) { this.go(0x16, 'dieStill'); return; } if (!left && !right && rand(100) < 50) left = 1; this.go(0x16, (left ? !p.left : p.left) ? 'dieOver' : 'die');
  },
  tryRun() { // 10016990
    const p = this.p, k = this.keys; if (k.left) { if (!p.left) { this.toTurn(); return true; } if (!this.clear(true, 36)) return false; this.toRun(); return true; } if (!k.right) return false; if (p.left) { this.toTurn(); return true; } if (!this.clear(false, 36)) return false; this.toRun(); return true;
  },
  tryTurn() { const p = this.p; if (!(p.left ? this.keys.right : this.keys.left)) return false; this.toTurn(); return true; }, // 10016e30
  tryLane() { const p = this.p, k = this.keys, d = this.depth; if (!d || !(k.up && p.z < d[1]) && !(k.down && d[0] < p.z)) return false; p.vx = p.max = p.vy = p.vmax = 0; p.deep = !!k.up; this.go(0x1c, k.up ? 'laneIn' : 'laneOut'); p.pace = this.t.s16(0x10055240 + this.level * 4 + (p.deep ? 0 : 2)); return true; }, // 10017d00, 10017d60
  tryCrouch() { if (!this.keys.down || this.p.noCrouch) return false; this.go(0xb, 'crouch'); return true; },
  tryPunch() { const k = this.keys, p = this.p; if (k.punch) this.go(0x29, 'punch'); else if (k.charge) this.go(0x2a, 'charge'); else return false; p.vx = 0; return true; }, // 10017ba0
  trySword() { // 10017ff0
    const p = this.p; if (!this.keys.sword) return false; if (p.weapon > 0 && p.weapon < 4) { this.startPower(); return true; } if (p.sheath) return false; this.go(0xc, 'sword'); p.sheath = 1; p.vx = 0; return true;
  },
  startPower() { const p = this.p, n = p.weapon; p.vx = 0; p.aim = 0; p.blinkWait = p.wobble = 0; p.slot = 0xd9; this.go(0x2a + n, ['', 'lightning', 'shoot', 'rings'][n]); if (p.left) p.aim = n === 1 ? 19 : 5; },
  tryLift() { const b = this.push; if (!b || this.carry) return false; b.ball = 'held'; this.carry = b; this.p.pose = this.p.roll = 0; this.go(0x14, 'lift'); return true; }, // 10018b10
  tryPut() { const k = this.keys; if (!k.sword || k.up && this.carry.tall) return false; this.go(0x2f, k.up ? 'throw' : 'putDown'); return true; }, // 10018bb0: the tall stone cannot be thrown
  tryLedge() { // 100188a0, 10018900
    const p = this.p; if (p.n === 0x13 || !(this.flags((p.x >> 16) + (p.left ? -36 : 36), (p.y >> 16) - 48) & 0x3000)) return false; p.x = (((p.x >> 16) & ~63) + (p.left ? 24 : 40)) * F; p.y = ((((p.y >> 16) - 8) & ~63) + 24) * F; p.swoosh = p.vx = p.vy = p.max = p.vmax = p.pull = p.brake = 0; p.ready = false; p.sheath = 0; this.go(0x10, 'grab'); return true;
  },
  tryBar() { // 10017810: the third box, his hands, touches a point to swing from
    const p = this.p, h = this.body(2), g = h && this.ents.find(e => e.grip && within(h, e.x, e.y, e.z)); if (!g) return false; p.x = g.x * F; p.y = (g.y + 48) * F; p.n = 9; p.state = 'swing'; this.script('swing'); p.frame = 0x126; p.left_ = 1; return true;
  },
  tryAir() { const p = this.p, k = this.keys; if (!p.ready) return; if (k.sword && !p.sheath) { this.script('airSword'); p.sheath = 1; p.ready = false; } else if (k.punch) { this.script('airPunch'); p.ready = false; } }, // 10017290
  airControl() { // 100174e0
    const p = this.p, k = this.keys; p.max = 0; if (p.n === 0x13) p.vx = p.max = 0x30000; else if (k.left || k.right) p.max = p.air;
    if (p.left ? k.right : k.left) { if (p.leap !== 5) p.left = !p.left; else if (p.vx >= 0xc000) { p.max = 0x4000; p.dec = 0x5000; } else { p.acc = 0x6000; p.left = !p.left; } } this.drive(); if (p.n === 0x13) return;
    const x = p.x >> 16, y = p.y >> 16, d = p.left ? -28 : 28; for (const h of [32, 16, 0]) if (this.flags(x + d, y - h) & 1) { p.x = this.home[0]; break; } if (this.squeeze()) return; const b = this.bar(0); if (b) p.x += p.x < b.x * F ? -0x20000 : 0x20000;
  },
  squeeze() { const p = this.p, y = (p.y >> 16) - 1, l = this.flags((p.x - 28 * F) >> 16, y) & 1, r = this.flags((p.x + 28 * F) >> 16, y) & 1; if (l && r) return true; if (l) p.x += 0x20000; if (r) p.x -= 0x20000; return false; },
  // ---- the states ----
  tick0() { // 10016840
    const p = this.p; if (this.reached) return this.toWin(); if (this.dying) return this.carry ? this.go(0x2f, 'putDown') : this.toDeath(); if (p.anim !== 'flex') p.swoosh = 0; this.push = null; p.atk = p.spent = 0; if (!this.walkOn()) return this.toFall();
    if (this.carry ? this.tryPut() : this.trySword() || this.tryPunch() || this.tryLane() || this.tryCrouch()) return; if (this.depth && p.z & 127) return this.animate(); if (this.tryJump() || this.tryRun() || this.tryLift()) return; this.animate();
  },
  tick1() { // 10016b40
    const p = this.p, k = this.keys; if (this.reached || this.dying) return this.toStop(); if (!this.carry && (this.trySword() || this.tryPunch() || this.tryJump())) return; this.animate();
    if (!(p.left ? k.left : k.right)) return (p.left ? k.right : k.left) ? this.toTurn() : this.toStop(); this.drive(); if (!this.walkOn()) return this.toFall(); if (!this.clear(p.left, 28)) { p.x = this.home[0]; this.toStop(); this.walkOn(); }
  },
  tick3() { // 10016da0
    const p = this.p; this.walkOn(); if (!this.carry && !this.reached && !this.dying) { if (this.trySword() || this.tryPunch()) return; const [lo, hi] = this.depth || [p.z, p.z]; if ((p.z === lo || p.z === hi) && (this.tryJump() || this.tryRun())) return; if (this.tryLane() || this.tryCrouch()) return; } if (this.animate()) this.toIdle();
  },
  tick6() { if (!this.carry && !this.reached && !this.dying && (this.tryLane() || this.tryCrouch() || this.tryJump())) return; this.walkOn(); if (this.animate()) this.toIdle(); }, // 10016f40
  tick4() { // 100171b0
    const p = this.p; this.airControl(); if (!this.dying) { if (this.tryBar() || this.tryLedge()) return; this.tryAir(); if ((p.n === 4 || p.n === 2) && !this.keys.jump) p.vy = Math.max(0, p.vy - 0xc000); } this.stepUp(); if (p.frame !== 0x1c7 && p.frame !== 0x1c8) this.vertical(); if (p.frame === 0x1c9) p.on = null; this.animate();
  },
  tick7() { // 10017400
    const p = this.p; this.vertical(); if (!this.dying) { if (p.leap !== 0x12 && (this.tryLedge() || this.tryBar())) return; this.tryAir(); const e = this.ents.find(e => e.ride === 1), h = e && this.box(e, 2), x = p.x >> 16, y = p.y >> 16; if (h && x >= h[0] && x <= h[3] && y >= h[1] && y <= h[4]) { e.ride = 2; p.n = 0xd; p.state = 'ride'; return; } /* onto Nessus' back */ } if (this.lands()) return this.toLand(); this.airControl(); this.animate();
  },
  tick8() { if (!this.reached && !this.dying && (this.trySword() || this.tryPunch() || this.tryJump() || this.tryRun() || this.tryLane() || this.tryCrouch() || this.tryTurn())) return; this.walkOn(); if (this.animate()) this.toIdle(); }, // 100177a0
  tick9() { const p = this.p; if (this.coach) this.coach.bored = 0; if (!this.animate()) return; this.go(5, 'launch'); p.leap = 5; p.up = true; p.vy = 0xf0000; p.pull = 0x7000; p.brake = 0xe000; p.vmax = 0xd0000; p.ready = false; if (this.dying) { p.max = p.vx = 0x8000; p.acc = 0x1000; } else { p.max = p.vx = 0x40000; p.acc = 0x4000; } p.air = p.vx; }, // 100178f0
  tick10() { const p = this.p; if (!--p.air) this.toIdle(); this.animate(); const f = this.mapFloor(p.x >> 16, p.y >> 16, p.z); if (f.down !== null && f.down < 0x140) p.y += f.down * F; else if (f.up !== null && f.up < 0x100) p.y -= f.up * F; }, // 10019440, Entity_SnapToFloor 1002a290
  face() { const p = this.p, k = this.keys; if (p.left ? k.right : k.left) p.left = p.swooshLeft = !p.left; }, // 10017ae0
  tick11() { if (!this.walkOn()) return this.toFall(); if (this.tryJump()) return; this.face(); if (!this.keys.down && this.tryRun()) return; if (this.animate()) this.toIdle(); }, // 10017a90
  tick12() { if (!this.walkOn()) return this.toFall(); if (this.p.anim === 'sheathe' && this.trySword() || this.tryJump()) return; this.face(); if (this.animate()) { this.toIdle(); this.p.sheath = 0; } }, // 10018240
  tick13() { const p = this.p, e = this.ents.find(e => e.ai === 'nessus'); p.frame = 0; if (e) { p.x = e.x * F | 0; p.y = e.y * F | 0; } }, // 10019260: on Nessus' back, where that was in the tick before
  tick14() { if (!this.walkOn()) return this.toFall(); if (!this.tryJump() && this.animate()) this.toIdle(); }, // 10017cd0
  tick16() { // 10018a10
    const p = this.p; if (!this.animate()) return; this.go(0x13, 'climb'); p.leap = 0x13; p.up = true; p.vy = 0xc0000; p.pull = 0x4000; p.brake = 0x10000; p.vmax = 0xf0000; p.max = p.vx = p.air = 0x40000; p.acc = 0x8000; p.sheath = 0; p.on = null;
  },
  tick17() { // 10018ed0
    const p = this.p; p.rest = 3; if (!this.walkOn()) return this.toFall(); if (p.free && (this.trySword() || this.tryPunch() || this.tryJump() || this.tryRun() || this.tryLane() || this.tryCrouch() || this.tryTurn())) return; if (this.animate()) this.toIdle();
  },
  tick18() { this.p.noCrouch = 50; this.walkOn(); if (!this.animate()) return; if (this.p.anim !== 'poundThrough') return this.toIdle(); this.toFall(); this.p.leap = 0x12; }, // 100193f0
  tick20() { if (this.animate()) this.toIdle(); },
  tick22() { this.walkOn(); if (this.animate()) this.respawn(); }, // 10019140
  tick24() { // 10019290
    const p = this.p; this.vertical(); if (!this.lands()) { this.animate(); this.squeeze(); return; } if (this.dying) return this.toLand(); this.go(0x12, p.on && p.on.slab === 2 ? 'poundThrough' : 'poundLand'); p.leap = p.vx = p.air = p.acc = 0; this.pounded = true; this.shake = 8;
  },
  tick25() { if (this.p.anim === 'wait') { if (--this.p.load < 1) this.go(0x19, 'win'); else this.animate(); return; } if (this.animate()) this.stat.over = 'Level complete'; }, // 100191e0
  tick28() { // 10017eb0
    const p = this.p, k = this.keys; p.noCrouch = 50; this.stiff = true; if (p.deep ? k.down : k.up) { p.deep = !p.deep; p.anim = p.deep ? 'laneIn' : 'laneOut'; p.a = SCRIPT[p.anim]; } p.z += p.deep ? p.pace : -p.pace; // +0xf4: the pace of the start, also after turning round
    const [lo, hi] = this.depth || [this.home[2], this.home[2]], end = () => { this.go(3, p.deep ? 'laneInEnd' : 'laneOutEnd'); p.vx = p.max = p.acc = 0; this.stiff = false; }; if (p.z < lo || p.z > hi) { p.z = p.z < lo ? lo : hi; if (!this.walkOn()) return this.toFall(); return end(); }
    if (!k.up && !k.down) { const d = (this.home[2] & 127) - (p.z & 127); if (p.deep ? d >= 0 : d <= 0) { this.walkOn(); p.z = (p.z & 0x7f80) + (p.deep ? 0 : 128); return end(); } } if (!this.walkOn()) return this.toFall(); this.animate();
  },
  tick41() { if (!this.walkOn()) return this.toFall(); if (this.tryJump()) return; this.face(); if (this.animate()) this.toIdle(); }, // 10017c30
  tick42() { const p = this.p; if (p.atk & 2 && p.power) p.power = Math.max(0, p.power - 60); if (!this.walkOn()) return this.toFall(); if (!this.tryJump() && this.animate()) this.toIdle(); }, // 10017c70
  sheathed() { this.bolt = null; this.go(0x2e, 'sheathed'); },
  tick43() { if (!this.walkOn()) { this.bolt = null; return this.toFall(); } if (this.tryJump()) { this.bolt = null; return; } if (this.bolt && this.beam()) return this.sheathed(); if (this.animate()) this.sheathed(); }, // 100182c0
  tick44() { // 10018550
    const p = this.p; if (!this.walkOn()) return this.toFall(); if (this.tryJump()) return; if (this.t.s16(p.a + p.i * 4) === -28 && this.aimed(this.keys, 0x10054d60)) this.script({ 0xeb: 'shootUp', 0xf5: 'shootSide', 0xfa: 'shootBack' }[this.t.s16(0x10054d60 + p.aim * 10 + 2)] || p.anim); if (this.animate()) this.sheathed();
  },
  tick45() { if (!this.walkOn()) return this.toFall(); if (this.tryJump()) return; if (this.rings && this.pay(1)) { this.rings = null; this.p.n = 0x2e; this.p.state = 'attack'; return this.script('ringsEnd'); } if (this.animate()) this.toIdle(); }, // 10018770
  tick46() { const p = this.p; if (!p.weapon && p.ready && this.trySword()) return; if (this.tryJump() || this.tryRun() || this.tryPunch() || this.tryCrouch()) return; if (!this.walkOn()) return this.toFall(); if (this.animate()) this.toIdle(); }, // 10018830
  tick47() { if (!this.animate()) return; if (this.carry) { this.letGo(this.carry); this.carry = null; } this.toIdle(); }, // 10018c30
  // ---- Player_Animate 10015d00: pairs of picture and ticks, negative pictures are commands. True when the script has ended ----
  animate() {
    const p = this.p, k = this.keys || {}; p.done = false; if (--p.left_ >= 0) return false; let c, v; const at = n => { p.a += (p.i + 1) * 4; p.i = n; }, change = (n, s) => { p.n = n; p.state = NAMES[n]; this.script(s); this.animate(); };
    for (let n = 0; n < 200; n++) {
      p.i++; c = this.t.s16(p.a + p.i * 4); v = this.t.s16(p.a + p.i * 4 + 2); if (c >= 0) { p.frame = c; p.left_ = v; return false; }
      switch (c) {
        case -52: if (this.water && [1, 3].includes(this.level)) { if (p.y >> 16 > this.water) { this.sfx(v, p); p.steps = 3; } else if (p.steps) { this.sfx([0x4020, 0x401f, 0x401e][--p.steps], p); } } break; // wet feet go on sounding for three steps
        case -50: p.roll = (p.roll + (p.anim === 'carryTurnR' ? 16 : -16)) & 1023; break; case -49: p.pose = v; break;
        case -48: if (!this.dying && !(p.left ? k.left : k.right)) this.script('swingOn'); break; case -47: if (p.left ? k.right : k.left && !this.dying) this.script('swingTurn'); break;
        case -46: p.swoosh = 0; break; case -45: p.swoosh = (v === 0x1df || v === 0x1e0) && this.water && this.water - 8 < p.y >> 16 ? 0 : v; p.swooshFor = 5; p.glint = false; p.swooshLeft = p.left; break; case -23: p.swoosh = v; p.swooshFor = 2; p.glint = true; p.swooshLeft = p.left; break;
        case -44: p.free = true; break; case -43: p.atk &= ~v; p.spent &= ~v; break; case -42: p.atk |= v; break;
        case -41: this.rings = null; break; case -40: this.ringsOn(); break; case -39: if (!k.sword || p.weapon !== 2) change(0x2e, 'sheathed'); break;
        case -37: p.ready = false; break; case -36: p.ready = true; break; case -35: if (!k.punch) { if (k.left || k.right) this.toIdle(); else change(0x29, 'punchEnd'); } break;
        case -34: if (k.down) change(0xb, 'crouch'); else this.toIdle(); break; case -33: if (k.punch) { p.n = 0xe; p.state = 'attack'; this.script('uppercut'); } else if (!k.down) at(-1); else p.i = -1; break;
        case -32: if (!k.sword) { p.n = 0x2e; p.state = 'attack'; this.script('ringsEnd'); } break; case -31: if (!k.sword) { p.swoosh = 0; p.ready = false; p.n = 0x2e; p.state = 'attack'; this.script('sheathe'); } break;
        case -30: if (!k.charge || this.dying) { this.script('release'); this.sfx(-0x15, p); } else if ((p.power = (p.power || 0) + 16) > 255) { if (!p.full) { p.full = true; this.sfx(0x4029, p); } p.power = 255; } break;
        case -29: if (p.n !== 0xd) this.sfx(v, p); break; case -28: p.frame = p.slot; p.left_ = v; return false; case -27: if (k.sword) p.i = -1; else at(-1); break; case -26: this.bolt = null; break; case -25: this.boltOn(); break;
        case -24: p.x += (p.left ? 16 : -16) * F; break; case -17: if (v === 0x4005) this.shoot(); else if ((v & 0x7000) === 0x2000) this.effect(p.x >> 16, p.y >> 16, p.z, v & 0xfff); break; case -13: p.bank = v & 255; break; case -14: if (v & 8) { const x = this.home[0] >> 16, y = this.home[1] >> 16; p.stay = [x, y + (this.floor(x, y - 2, p.z).down || 0)]; } break; case -15: if (v & 8) p.stay = null; break; // on a ledge the shadow stays where he was
        case -12: if (k.up) p.i = -1; else at(-1); break; case -11: case -9: case -3: p.done = true; if (c !== -3) p.i--; return true; case -10: this.fade = 1; break;
        case -8: if (p.anim !== 'breathe') p.rest = 2; this.script('idle'); break; case -7: this.script(this.pickIdle()); break; case -5: if (k.down) p.i = -1; else at(-1); break; case -4: p.left = p.swooshLeft = !p.left; break; case -2: at(-1); break; case -1: p.i = -1; break;
      }
    }
    return false;
  },
  pickIdle() { const p = this.p; if (this.carry) return 'carryIdle'; let n = 10; if (p.rest) p.rest--; else n = (this.flags((p.x >> 16) + (p.left ? -56 : 56), (p.y >> 16) - 1) & 1 ? 2 : 0) + rand(20); return ['wave', 'flex', 'look'][n] || 'breathe'; },
  // ---- Player_Update 10015780 ----
  update(k) {
    const p = this.p, s = this.stat; if (this.level === 9) return this.titansTick(k); if (s.over) return; this.follow(); /* first of all, 10020300: the camera is one tick behind him */ const off = this.dying || this.reached; k = off ? { ...k, down: 0, jump: 0, jumpPressed: 0, punch: 0, charge: 0, sword: 0, punchPressed: 0, chargePressed: 0, swordPressed: 0 } : k; this.keys = k; this.lastPy = p.y;
    if (NAMES[p.n] !== p.state) { p.n = NUMBER[p.state]; if (p.n === 7 || p.n === 4) { p.air = p.max || 0x40000; p.vmax = 0xd0000; p.pull = 0x8000; p.brake = 0xe000; p.up = p.n === 4; p.leap = p.n; p.dec = 0x8000; p.acc = p.acc || 0x8000; } } // something else has moved him
    this.harpyArena(); /* things with flag 1 come before him */ this.listSolids(); // 100258e0 lists them before he moves; the things move after him and the level (10020300)
    if (--p.swooshFor < 0) p.swoosh = p.swooshFor = 0; this.open = !this.invuln && p.weapon !== 4; if (this.invuln && --this.invuln < 34) this.invuln = 0; // the blinking of 100552d0 lasts 26 ticks
    const f = this.flags(p.x >> 16, p.y >> 16); if (this.level === 5 && this.flock !== 'gone' && this.attr(p.x >> 16, p.y >> 16, p.z) === 25) p.x = Math.min(p.x, 10750 * F); /* 100117b0 */ this.depth = f & 0x30 ? this.corridor() : null; if (--s.reload[p.weapon] < 0) s.reload[p.weapon] = this.t.s16(0x10055320 + p.weapon * 2); if (p.weapon === 4) { this.invuln = 0; if (!s.reload[4]) this.pay(1); } this.choosePower();
    if (this.shake) { this.shock = 1; this.shake = 0; } this.push5 = 0; if (this.shock) { this.push5 = (this.t.u32(0x100551e8 + ++this.shock * 4) | 0) / F; if (!this.push5) this.shock = 0; }
    if (p.sheath && !k.sword) p.sheath = 0; if (p.noCrouch) p.noCrouch = k.down ? p.noCrouch - 1 : 0; if (p.full && p.power < 129) p.full = false; if (p.power && p.n !== 0x2a) p.power = 0; s.charge = this.fill(s.charge, p.power | 0); p.spent = 0; // walls and statues ask for the bar, which is behind the power by a few ticks
    if (s.health <= 0) this.dying = true; if (this.saved) { this.dying = false; s.health = Math.max(10, s.health); } if (!this.dying) this.takeHit(); this.hit = { c: 0 }; this.home = [p.x, p.y, p.z]; const deaths = s.deaths; this['tick' + p.n](); this.lastX = this.home[0]; if (s.over || s.deaths !== deaths) return; // a new life begins with the next tick
    this.nameTick(); if (this.r.ring) this.arenaTick(); this.world(); this.easeView(); this.mark(); const b = this.boss; for (let i = 0; i < 2; i++) { if (b && b.bar) b.shown += Math.sign(b.goal - b.shown); s.shown += Math.sign(s.health - s.shown); } for (let i = 0; i < 3; i++) s.shownMax += Math.sign(s.max - s.shownMax);
  },
  corridor() { const z = this.p.z, f = this.flags(this.p.x >> 16, this.p.y >> 16); let lo = z, hi = z; const add = a => { lo = Math.min(lo, a); hi = Math.max(hi, a + 128); }; if (f & 0x10) add(z & 0x7f80); if (f & 0x20) add((z - 64) & 0x7f80); return [lo, hi]; }, // Surface_Apply 1002ff50
  hurt(cls, from, src) { if (this.hit.c <= cls + 1) this.hit = { c: cls + 1, x: from.x, src }; return this.open !== false; }, // 100266a0: the strongest of a tick counts; true if he can be hurt now
  takeHit() { // 10018c50
    const p = this.p, s = this.stat, h = this.hit; if (SAFE.includes(p.n)) return; let c = h.c; const back = c & 0x20 || h.src === 0x66 || h.src === 0x67; let still = c & 0x10; c &= ~0x10; if (c < 2) still = 1; if (!c || this.invuln || p.weapon === 4) return;
    if (HURTS.includes(p.n)) { if (!still && !this.carry) { p.free = false; const front = h.x < p.x / F === p.left; this.go(0x11, !front ? 'hurtBack' : back && this.roomBehind() ? 'hurtPush' : 'hurtFront'); p.power = 0; p.swoosh = 0; } } else if (AIR.includes(p.n)) { this.script('hurtAir'); p.ready = false; p.swoosh = 0; }
    s.health = Math.max(0, s.health - (this.t.u32(0x10055348 + ((c - 1 & 7) + (this.difficulty & 3) * 8) * 4) << 16 >> 16)); this.invuln = 60; if (still) p.vx = 0; if (!s.health) this.dying = true;
  },
  roomBehind() { const p = this.p, x = (p.x >> 16) + (p.left ? 28 : -28), y = p.y >> 16; if ([32, 16, 0].some(d => this.flags(x, y - d) & 1)) return false; const f = this.mapFloor(x, y, p.z); return f.down === 0 && f.up === 0; }, // 100196f0, 1002a010: exactly on the ground, so never on a slab or a block
  respawn() { // Level_Reset 1001f320 without loading: what was beaten or taken stays away, everything else starts again
    const s = this.stat; s.deaths++; /* 10018f60 counts it with the no-life-lost cheat too */ if (s.lives <= 0) { s.lives = 0; s.over = 'Game over'; return; } if (this.carry) { this.carry.ball = 'rest'; this.drop(this.carry); this.carry = null; } if (this.arena) { this.arena = false; this.focus = null; this.camMin = 0; this.ents = this.ents.filter(e => e.ai !== 'nessus'); } this.renewAll(); this.begin(); if (this.r.ring) this.arenaStart(); if (this.level === 11) this.vortexStart();
  },
  renewAll() { // records with flag 0x200 come back even when they were used up: health and powers, and the statues of Thebes
    this.fx = []; this.ents = this.ents.filter(e => !e.temp); /* Entities_ClearPlaced */ this.haltFor = undefined; /* 10033700 */ for (const e of [...this.ents]) if (e.check !== undefined) e.anew = true; else if (e.gone && !e.of && e.type >= 0x2013 && e.type <= 0x2017) e.gone = false; else if (e.gone && this.level === 5 && e.type === 0x49) { this.ents = this.ents.filter(q => q.of !== e); this.ents.push(...this.kids(e)); e.base.kids = e.kids; this.revive(e); }
    else if (!e.gone && !e.temp && !e.of && (e.type & 0x7000) === 0 && e.hx !== undefined && !e.ball && e.slab === undefined && e.home9 === undefined) { if (e.tub) e.tub.gone = true; if (e.ai === 'barrel' && e.st > 8) e.gone = true; else if ((e.foe && e.foe.bird || e.st !== undefined && e.ai || e.rock) && !(e.ai === 'skeleton' && e.hp <= 0) && !(e.ai === 'minotaur' && e.st === 9)) this.revive(e); } }, // the bones of a skeleton stay, flag 0x80, and so does the beaten Minotaur, 10024270
  // ---- the load on his shoulders: table 10052c08, row = the pose his script asks for ----
  haul() { const p = this.p, b = this.carry, at = (p.pose || 0) * 10, row = 0x10052c08 + at, own = b.tall ? 0x10052e70 + at : b.crate ? 0x100530d8 + at : row, side = p.left ? -1 : 1, A = Math.PI / 512; if (p.anim === 'putDown' && p.pose === 47 || p.anim === 'throw' && p.pose === 48) { this.letGo(b); this.carry = null; return; } if (!(p.pose > 0)) return; if (b.tall) b.dir = p.left; const was = b.x; b.x = p.x / F + side * this.t.s16(own) - (p.left ? 1 / F : 0); /* ~ and not - turns it round, 10013e6e */ b.y = p.y / F + this.t.s16((b.tall ? own : row) + 2) - (b.tall || 32); b.ax = this.t.s16(own + 4); b.ay = side * this.t.s16(own + 6) + (b.tall ? p.roll >> 1 : p.roll); b.turn = (b.tall ? side : 1) * this.t.s16(own + 8) * A; if (this.blocked7(b)) b.x = was; }, // its depth stays the one it lay at
  blocked7(b) { return !!(this.kindOf(this.attr((b.x | 0) + (b.dir ? -32 : 32), b.y | 0, b.z)) & 7); }, // 10014d80: the map alone
  letGo(b) { // states 2 and 4 of the boulder 10013d70 and of the block 100142d0; the tall stone cannot be thrown, 10018bb0
    const p = this.p; if (b.gone) return; b.dir = p.left; b.up = true; b.near = p.anim !== 'throw'; b.heard = false; if (b.near) { Object.assign(b, { ball: 'roll', mx: [4, 4, 0, 1 / 16], my: [1, 1, 0, 0.375], mz: null }); this.roll(b); return; } const v = b.crate ? 12 : 8, w = b.crate ? 4 : 8; Object.assign(b, { ball: 'thrown', mx: [0, 0, 0, 0.1875], my: [v, v, 0, 0.375], mz: [w, w, 0, 0] }); this.hurl(b);
  },
  fallOn(b) { this.mover = b; const n = this.bounce(b); this.mover = null; return n; },
  roll(b) { // two steps a tick
    const x = b.x, r = b.tall || 32, back = (v, n) => v < 0 ? Math.min(0, v + n) : v > 127 + n ? 0 : Math.max(0, v - n); if (b.tall) b.dir = this.p.left; /* 10014850 */ b.y += r; let n = this.fallOn(b); if (n & 1 && !b.heard) { b.heard = true; this.sfx(b.crate ? 0x4151 : 0x404c, b); } n = this.fallOn(b); b.y -= r; if (n & 2) b.ball = 'rest'; else if (!b.up) { b.my[1] = 10; b.my[2] = 4; b.my[3] = 0; } if (this.blocked7(b)) b.x = x; const A = Math.PI / 512; if (b.crate && !b.tall) b.ay = back(b.ay || 0, 6); else b.turn = back(Math.round((b.turn || 0) / A), 2) * A;
  },
  hurl(b) { // into the screen; the block flies on until it is over the street
    b.y += 32; if (b.crate && b.x < 0x1560) b.x += 2; const n = this.fallOn(b); if (b.crate ? n || b.z >= 192 && b.y >= 1088 : n & 2 || b.z > 1024) return this.smash(b); b.y -= 32; if (!b.up) { b.my[1] = 10; b.my[2] = 4; b.my[3] = 0; }
  },
};
for (const n of [2, 5, 19, 23]) hero['tick' + n] = hero.tick4;
Object.assign(Play.prototype, hero);
if (node) module.exports = { Play, SCRIPT };
})(this);
