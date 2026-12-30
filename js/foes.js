// Ground enemies, bosses, breakable slabs and walls, passers-by: added to Play. State numbers and distances are those of ENG1.DLL.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { Play, overlap, within } = node ? require('./play.js') : root.HercPlay, F = 65536;
const rand = n => Math.floor(Math.random() * n), laneOf = z => (z + 64) >> 7, some = (base, span) => (base + rand(span)) / 256;
const SLAB = { 1: 0x40, 3: 0x4f, 5: 0x46 }; // floor slabs that a ground pound breaks
const LIGHT = ['citizen', 'harpy']; // flag 0x80000 (10010540, 10011c47): the map alone carries them
const AI = { 3: { 0x26: 'thug', 0x27: 'thug', 0x29: 'centaur', 0x46: 'griffon', 0x47: 'hopper' }, 5: { 0x26: 'thug', 0x27: 'thug', 0x38: 'harpy', 0x47: 'guard', 0x39: 'citizen', 0x3a: 'citizen', 0x3b: 'citizen', 0x37: 'minotaur', 0x3e: 'skeleton' } };

const more = {
  foeStart(e, id, flags) {
    if (this.sceneStart(e, id)) return; if ((this.level === 1 || this.level === 5 && id === 0x49) && this.trainStart(e, id)) return;
    const r = this.d(0x18) + id * 16;
    if (id === SLAB[this.level]) { let a = this.t.u32(r) + 2, v; e.stages = []; e.noise = []; while ((v = this.t.s16(a)) !== 0) { if (v > 0) e.stages.push(v); else if (v < -0x26) { a += 2; if (v === -40) e.noise[e.stages.length] = this.t.u16(a); } a += 2; } e.slab = 0; e.frame = e.stages[0]; return; }
    if (id === 0x25) return this.goatStart(e);
    if (this.level === 3 && (id === 0x4c || id === 0x4e)) { e.rock = 50; if (id === 0x4e) { this.settle(e); e.y -= 64; } else e.y = this.water - 32; e.solid = 3; e.deck = true; e.frame = this.t.u16(this.t.u32(r) + 2); return; }
    const ai = (AI[this.level] || {})[id]; if (!ai) return;
    e.ai = ai; e.st = 0; e.pace = 0; e.dir = false; e.run = e.vy = e.g = 0; this.settle(e);
    if (ai === 'thug') { e.born = this.tick; e.archer = id === 0x27; e.dir = !!rand(2); e.pace = 3; this.setAnim(e, 0); }
    else if (ai === 'skeleton') { e.born = this.tick; e.safe = 60; this.setAnim(e, 34); }
    else if (ai === 'centaur' || ai === 'griffon' || ai === 'hopper') { if (ai === 'hopper') e.y--; /* 1000ddd0 */ e.dir = e.flip = true; e.st = 1; this.setAnim(e, 0); if (ai !== 'centaur') this[ai + 'Next'](e); }
    else if (ai === 'minotaur') { e.dir = true; e.seq = -1; e.aim = 0; e.quake = 0; this.setAnim(e, 0); this.pairStep(e); }
    else if (ai === 'harpy') this.harpyIdle(e); else if (ai === 'guard') { e.dir = e.flip = true; this.setAnim(e, 0); }
  },
  settle(e) { const f = this.mapFloor(e.x | 0, e.y | 0, e.z | 0); if (f.down !== null && f.down < 0x140) e.y += f.down; else if (f.up !== null && f.up < 0x100) e.y -= f.up; }, // 1002a290: the ground below comes first, and the map alone counts
  follow1(e, ox) { // Entity_FollowGround 10029c20
    const way = v => Math.abs(Math.floor(v)), d = way(e.x - ox), reach = (d < 4 ? d + 4 : d + 2) + (e.was ? way(e.z - e.was[2]) : 0); if (!LIGHT.includes(e.ai)) { const o = this.deckAt(e.x, e.y, e.z); if (o.up !== null && o.up <= reach) e.y -= o.up; else if (o.down !== null && o.down <= reach) { e.y = Math.floor(e.y) + o.down; return true; } }
    const f = this.mapFloor(Math.floor(e.x), Math.floor(e.y), Math.floor(e.z)); if (f.up !== null && f.up <= reach) { e.y = Math.floor(e.y) - f.up; return true; } if (f.down !== null && f.down <= reach) { e.y += f.down; return true; } return false;
  },
  tryLand(e, mapOnly) { // 10029e20: how far below the ground he may be follows from the way of this tick; 10029f50 is stricter and knows the map alone
    const x = e.x | 0, y = e.y | 0, w = e.was || [e.x, e.y - (e.vy || 0), e.z], way = v => Math.abs(Math.floor(v)), dx = way(e.x - w[0]), dy = way(e.y - w[1]), all = dx + dy + way(e.z - w[2]), on = f => { e.y -= f.up; return true; }; // whole px are taken off, the fraction stays
    if (!mapOnly && !LIGHT.includes(e.ai)) { const o = this.deckAt(e.x, e.y, e.z); if (o.land !== null && o.land <= dy + dx + 2) { e.y -= o.land; return true; } }
    const f = this.mapFloor(x, y, e.z); return f.down === 0 || f.up !== null && f.up <= (mapOnly ? all + 8 : all * 2 + 16) && on(f);
  },
  ahead(e, d) { return this.flagsAt(e.x + (e.dir ? -d : d), e.y, e.z); },
  move(e) { if (e.on) e.x += e.dir ? -e.pace : e.pace; },
  dot(e) { const x = Math.floor(e.x), y = Math.floor(e.y), z = Math.floor(e.z); return [x, y, z, x, y, z]; }, // a point asked against boxes, 1002a810
  thrownAt(e) { return this.ents.find(q => (q.ball === 'thrown' || q.ball === 'roll' && !q.tall) && !q.gone && overlap(this.box(q), this.box(e)) || q.type === 0x403d && !q.gone && overlap(this.dot(q), this.box(e))); }, // 10026cd0, 10026d50, flag 0x800000: only heads, pop-up targets and the Minotaur ask for it, and it flies on
  struck(e, sword, shot = 100) { // sub_10026de0 + sub_10019b40: hit points taken by Hercules' blow this tick; a power takes `shot`
    if (this.powerHit(this.box(e, 0))) return shot; return this.blow(this.box(e, 0), sword);
  },
  grazed(e) { return overlap(this.body(1), this.box(e, 0)); }, // 10026de0 answers 0x80 for a blow that is used up too: many callers then start the safe time all the same
  blowSound(n, sword = 0x10) { this.sfx(n & 0x18 ? sword : rand(2) ? 0x24 : 0x25); }, // 1001ab50, and 1001aba0 with 0x27a for the sword
  blow(b, sword) { // 10019b40: a blow lands once, then its bit is used up; fewer points on the harder levels
    const p = this.p, n = [2, 1, 4, 8, 16, 64].find(n => p.atk & n), d = Math.min(2, this.difficulty); if (!n || !overlap(this.body(1), b)) return 0; p.atk &= ~n; p.spent |= n; this.blowSound(n, sword);
    return n === 2 ? Math.max(5 - d, Math.min(15 - d * 3, p.power | 0)) : 5 - d;
  },
  touch(e, n) { return overlap(this.body(), this.box(e, Math.max(0, n - 1))); }, // box numbers as in the original: 0 and 1 are both the first,
  pack() { return this.level !== 5 ? [] : this.ents.filter(o => (o.ai === 'thug' || o.ai === 'skeleton') && !o.gone && !o.asleep && Math.abs(o.x - this.cam.x) < 541).sort((a, b) => (a.born | 0) - (b.born | 0)); }, // everybody linked to the marker 0x24 of Thebes, in the order they were made; Forest has no marker, so nobody counts there
  attackers() { return this.pack().slice(0, -1).filter(o => o.st === 4).length; }, // 100015e0: the last of the chain is left out
  think(e) { if (e.ai === 'thug') e.archer ? this.archerThink(e) : this.thugThink(e); else if (e.ai === 'goat') this.goatThink(e); else if (e.ai === 'skeleton') this.skeletonThink(e); else if (e.ai === 'minotaur') this.minotaurThink(e); else if (e.ai === 'harpy') this.harpyThink(e); else if (e.ai === 'phil') this.philThink(e); else if (e.ai === 'barrel') this.barrelThink(e); else if (e.ai === 'charger') this.chargerThink(e); else if (e.ai === 'shaker') this.shakerThink(e); },

  // ---- thugs: actors 0x26 and 0x27 (100010f0, 100013c0, decisions 100015e0) ----
  thug(e) {
    const ox = e.x, oy = e.y; this.pairStep(e); if (e.st > 8) return; this.move(e);
    if (!e.safe) { const d = e.st === 8 && this.powerHit(this.box(e, 0), true) ? 100 : this.struck(e); if (d) { if (e.st < 8) { e.hp -= d; this.setAnim(e, 15); } else if (d < 100) this.setAnim(e, 19); } if (d || this.grazed(e)) e.safe = 5; }
    if (e.st === 8) return; if (e.hp <= 0) { this.setAnim(e, 18); return; }
    if (!this.follow1(e, ox) || this.ahead(e, 48) & 0xc2) { e.x = ox; e.y = oy; this.setAnim(e, 1); }
    if (e.st === 2) { if (this.touch(e, 0)) this.setAnim(e, 6); } else if (this.touch(e, 2)) this.hurt(e.anim === 12 && !e.archer ? 0x23 : 3, e);
    e.flip = e.dir;
  },
  thugThink(e) {
    if (e.st > 2) return; const dx = Math.floor(e.x - this.p.x / F), a = Math.abs(dx), n = Math.abs(e.z - this.p.z) > 16 ? 99 : this.dying ? 999 : this.attackers(e), go = v => this.setAnim(e, v), back = this.ahead(e, -48) & 0xc2;
    if (a > 64 && !rand(9)) return go(0); if (dx < 86 && back) return go(rand(2) ? 9 : 12);
    if (dx < 0 ? e.dir : !e.dir) return go(a < 20 ? 22 : 1); if (n < 3) { if (a < 16) return go(22); if (a < 34) return go(27); } else go(22);
    if (a < 44) { if (!rand(3)) return go(27); if (n < 4) return go(rand(3) ? 9 : 22); return go(22); }
    if (a > 85) return go(e.anim === 4 || e.anim === 5 ? 5 : 4);
    if (n < 2) { if (a > 50 && !rand(6)) return go(30); if (!rand(8)) return go(22); return go(rand(6) ? 12 : 0); }
    if (!rand(6)) return go(30); go(rand(8) ? 0 : 22);
  },
  // ---- skeletons: actor 0x3e (100352f0, decisions 10035590) ----
  skeleton(e) {
    const ox = e.x, oy = e.y; if (e.noise) e.noise--; this.pairStep(e); if (e.hp <= 0) return; this.move(e);
    if (!e.safe) { const d = this.struck(e, 0x27a); if (d) { e.hp -= d; this.setAnim(e, 18); } if (d || this.grazed(e)) e.safe = 40; }
    if (e.hp <= 0) { this.setAnim(e, 21); this.effect(e.x, e.y - 32, e.z, 0x27); return; }
    if (e.st > 1 && (!this.follow1(e, ox) || this.flagsAt(e.x, e.y, e.z) & 2)) { e.x = ox; e.y = oy; this.setAnim(e, 1); }
    if (e.st === 3 && this.touch(e, 0)) this.setAnim(e, 6);
    if (this.touch(e, 3) || this.touch(e, 2)) { this.hurt(3, e); if (!e.noise) { this.sfx(0x51dd, e); e.noise = 20; } }
    e.flip = e.dir;
  },
  skeletonThink(e) {
    if (e.st === 8) { if (e.tag & 63) this.item(e.x, e.y - 32, e.z, (e.tag & 63) - 1); this.bonesFly(e); return; }
    const dx = Math.floor(e.x - this.p.x / F), a = Math.abs(dx), go = v => this.setAnim(e, v), kin = this.pack(), n = this.dying ? 999 : kin.filter(o => o.st === 4).length;
    if (e.st === 0) { const up = kin.filter(o => o.st > 0 && o.st < 10).length; if (Math.abs(e.z - this.p.z) > 16 || Math.abs(e.y - (this.p.y >> 16)) > 16 || a < 32 || up && rand(3) + 2 <= up || a > 256) return; if (!this.off(e, 32, 32)) go(31); else if (!up) go(0); return; } // the first one stands already when he comes near it outside the picture
    if (e.st > 3) return; if (a > 64 && !rand(9)) return go(0); if (dx < 0 ? e.dir : !e.dir) return go(a < 20 ? 25 : 1);
    if (n < 3) { if (a < 16) return go(25); if (a < 34) return go(28); } else go(25);
    if (a < 44) { if (n > 4) return go(rand(5) ? 25 : 28); if (!rand(5)) return go(25); return go(rand(2) ? 9 : 12); }
    if (a > 85) return go(e.anim === 4 || e.anim === 5 ? 5 : 4); if (n > 1) { if (!rand(6)) return go(28); return go(rand(8) ? 0 : 25); }
    if (a > 60 && !rand(4)) return go(15); if (!rand(10)) return go(25); go(rand(8) ? 12 : 28);
  },
  // ---- shared by centaur, griffons and Nessus ----
  set(e, st, n) { e.st = st; this.setAnim(e, n); return this.pairStep(e); },
  charge(e) { const x = e.x; e.x += e.dir ? -e.run : e.run; const b = this.box(e, 0); if (b && this.flagsAt(e.dir ? b[0] : b[3], e.y, e.z) & 2) { e.x = x; return false; } return true; },
  fall(e) { if (e.vy < 0 || !this.tryLand(e)) { e.vy += e.g; e.y += e.vy; } else e.vy = 0; },
  leaves(e) { const home = e.x - e.hx; return this.stat && this.stat.health <= 0 || home < -320 && e.dir || home > 320 && !e.dir; },
  // ---- centaur: actor 0x29 (100092c0) ----
  centaur(e) {
    const ox = e.x, dx = e.x - this.p.x / F, a = Math.abs(dx), near = laneOf(e.z) === laneOf(this.p.z) && a < 240, idle = () => this.set(e, 1, 0), rest = () => { e.st = 1; this.setAnim(e, 0); }, strike = () => { if (rand(2)) { e.st = 0x17; this.setAnim(e, 16); } else this.set(e, 0x16, 6); };
    if (e.st === 1) {
      if (this.leaves(e)) { this.set(e, 0x47, 1); this.pairStep(e); } else { this.settle(e); if (!near) this.set(e, 11, 3); else if (dx < 0 ? e.dir : !e.dir) this.set(e, 9, 1); else if (a < 105) this.set(e, 0x15, 4); else { e.run = 3; this.set(e, 10, 2); } }
    } else if (e.st === 10) { this.charge(e); this.settle(e); if (Math.abs(e.x - this.p.x / F) < 105) { this.sfx(-0x800, e); strike(); } if (this.pairStep(e)) e.st = 1; else if (e.i > 0x13) e.run /= 2; }
    else {
      const done = this.pairStep(e);
      if (e.st === 9) { if (done) { rest(); e.flip = e.dir; } } else if (e.st === 11) { if (done) { if (near) idle(); else this.set(e, 9, 1); } } else if (e.st === 0x15) strike();
      else if (e.st === 0x16 && e.anim !== 6 || e.st === 0x17 && e.anim !== 16) rest(); else if (e.st === 0x24 && done) idle(); else if (e.st === 0x47 && done) { e.run = 3; this.set(e, 10, 2); }
    }
    if (e.st === 0x23) return this.lies(e, 199); if (e.st !== 0x24) {
      if (this.touch(e, 2)) this.hurt(4, e, e.st === 0x16 ? 0x67 : 0x66); else if (this.touch(e, 0)) { e.x = ox; this.hurt(0x22, e); }
      else { const d = this.struck(e, 0x10, 2); if (d) { this.blowSound(this.p.spent); /* once more, 100091f0 */ this.sfx(-0x800, e); e.hp -= d; if (e.hp <= 0) { this.set(e, 0x23, 11); this.spoils(e, 0x1e002042); } else this.set(e, 0x24, 9); this.sfx(e.hp <= 0 ? 0x60e0 : 0x60df, e); } }
    }
    this.follow1(e, ox);
  },
  lies(e, n) { if (e.left > 98) e.left = n; }, // a beaten one keeps its last picture until it is taken away
  spoils(e, last) { for (const n of [0xa002041, 0x14002021, last]) this.item(e.x, e.y, e.z, n); },
  // ---- griffon: actor 0x46 (1000d7d0, decisions 1000d560) ----
  griffonNext(e) {
    this.settle(e); const dx = e.x - this.p.x / F, a = Math.abs(dx); if (this.leaves(e)) { this.set(e, 0x47, 1); this.pairStep(e); return; }
    if (a > 180 || laneOf(e.z) !== laneOf(this.p.z)) { if (rand(2)) this.set(e, 0x40, 9); else this.set(e, 11, 6); return; }
    if (dx < 0 ? e.dir : dx > 0 && !e.dir) { this.set(e, 9, 1); return; } if (a > 150) { e.run = 5; this.set(e, 10, 2); return; }
    if (a > 60) { this.sfx(0x68e1, e); this.set(e, 0x3f, 3); return; } this.set(e, 0x3a, 5);
  },
  griffon(e) {
    if (e.st === 10) { this.charge(e); this.settle(e); if (this.pairStep(e)) this.griffonNext(e); }
    else if (e.st === 0x23) { this.fall(e); this.pairStep(e); this.lies(e, 199); return; } else if (e.st === 0x24) { this.fall(e); if (!this.pairStep(e)) return; this.griffonNext(e); }
    else if (e.st === 0x3b) { this.leap(e); if (this.pairStep(e)) this.griffonNext(e); }
    else if (this.pairStep(e)) { if (e.st === 0x3f) { this.sfx(rand(2) ? 0x68e3 : 0x68e2, e); e.vy = -5.5; e.g = 0.53125; this.set(e, 0x3b, 4); } else if (e.st === 0x47) { e.run = 5; this.set(e, 10, 2); } else this.griffonNext(e); }
    this.clash(e, 7, 8);
  },
  leap(e) { this.charge(e); if (e.vy <= 0 || !this.tryLand(e)) { if (e.run) { e.vy += e.g; e.y += e.vy; } } else e.vy = 0; },
  clash(e, dead, hit) { if (this.touch(e, 2)) return this.hurt(4, e); const d = this.struck(e, 0x10, 2); if (d) { e.hp -= dead === 6 ? 100 : d; this.sfx(-0x800, e); this.sfx(e.hp <= 0 ? 0xe0e7 : 0xe0e6, e); if (e.hp <= 0) { if (dead === 7) this.set(e, 0x23, dead); else { e.st = 0x23; this.setAnim(e, dead); } /* 1000dcb0 waits a tick */ if (dead === 7) this.spoils(e, 0x1e002041); else this.item(e.x, e.y, e.z, 1); } else this.set(e, 0x24, hit); } else if (this.touch(e, 1)) this.hurt(0x22, e); },
  // ---- small griffon: actor 0x47 (1000de50) ----
  hopperNext(e) { if (Math.abs(e.x - this.p.x / F) > 180 || laneOf(e.z) !== laneOf(this.p.z)) { this.set(e, 11, 5); return; } e.run = 0; e.vy = -5.5; e.g = 0.53125; this.sfx(rand(2) ? 0x68e2 : 0x68e3, e); this.set(e, 0x3b, 3); },
  hopper(e) { if (e.st === 0x23) { this.fall(e); this.pairStep(e); this.lies(e, 111); return; } if (e.st === 0x3b) { this.leap(e); if (this.pairStep(e)) this.set(e, 9, 1); } else if (this.pairStep(e)) this.hopperNext(e); this.clash(e, 6, 6); },
  // ---- Minotaur: actor 0x37 (10024320, decisions 100244d0). Ground pounds bring columns down on him; his defeat opens the stairs ----
  minotaur(e) {
    const px = this.p.x / F; if (e.st < 7 && !this.boss && px > 5392 && px < 6016 && this.p.y / F > 1088) this.boss = { foe: e, health: 255 };
    this.pairStep(e); if (e.st === 8) e.z -= 4; if (!this.follow1(e, e.was[0])) [e.x, e.y, e.z] = e.was; e.flip = e.dir; // beaten he goes down the stairs
    const fight = this.boss && this.boss.bar !== 'gone'; if (fight && this.pounded && --e.quake < 0) { e.quake = [2 + rand(2), 3 + rand(3), 999][this.difficulty] || 999; this.object(0x4029, px, e.y - 256, e.z, { still: true, mean: true, bank: 0, a: 0, frame: this.t.u16(0x100601ac + rand(8) * 2), column: 0, roll: 0, dir: false, up: true, near: true, my: [0, (rand(512) + 0xc00) / 256, 0, (0x8000 + rand(0x2000)) / F], mz: [0, 15, 0, 0], foe0: e }); }
    if (fight && this.pounded) { const n = 10 + rand(7); for (let i = n; i--;) this.splinter(px + rand(128) - 64, e.y - 256, e.z, this.t.byte(0x1005ef60 + 11 + rand(27)), (rand(160 - n * 3) - n * 3 + 64) / 256); } // 10024c60
    if (e.st < 7 && this.boss && this.boss.foe === e && this.thrownAt(e)) return this.minoHit(e, 1); // a block thrown from the street
    if (this.touch(e, 0)) this.hurt(3, e); this.breakLoad(this.box(e));
  },
  breakLoad(b) { if (this.carry || this.p.n === 0x2f) return; const q = this.ents.find(o => o.crate && !o.tall && !o.gone && o.made && overlap(this.box(o), b)); if (q) this.smash(q); }, // the block of the spawner, unless Hercules has it on his shoulder (1007201c)
  minotaurThink(e) {
    const px = this.p.x / F, next = () => { let v = this.t.s16(0x1005a060 + ++e.seq * 2); if (!v) { e.seq = this.t.s16(0x1005a062 + e.seq * 2); v = this.t.s16(0x1005a060 + e.seq * 2); } return v; };
    if (e.st === 0) {
      if (px < e.x ? !e.dir : e.dir) return this.setAnim(e, 20); const v = next();
      if (v === 6) { this.setAnim(e, 15); this.fx.push({ x: e.x, y: e.y - 120, z: e.z, bank: 0, a: 0, frame: 24, boulder: 'held', temp: true, type: 0x41, foe0: e, up: false, near: true, g: (0x3000 + rand(0x2000)) / F, my: [16, 16, (0x3000 + rand(0x2000)) / F, 0], mz: (v => [v, v, 0.25, 0])((rand(512) + 0xa80) / 256) }); e.aim = this.t.s16(0x1005a060 + ++e.seq * 2); } else this.setAnim(e, v === 2 ? 1 : v === 3 ? 2 : 0);
    } else if (e.st === 2) { e.dir = px < e.x; if (e.aim) { e.aim--; return; } const [x, y] = this.gap(e, { x: px, y: this.p.y / F, z: 0 }); e.throw = this.sine(this.slope(x, y) + 256) * 32 / F; this.setAnim(e, x < 80 ? 23 : 17); }
  },
  minoHit(e, n) { const one = Math.floor(256 / (this.difficulty * 2 + 6)); e.hits = (e.hits === undefined ? this.difficulty * 2 + 6 : e.hits) - n; this.hitBoss(e.hits < 1 ? 300 : one * n + (n === 2 ? 3 : 1)); },
  hitBoss(n) { const b = this.boss, e = b.foe, soon = b.bar !== 'on'; if (!soon) b.health = Math.max(0, b.health - n); if (soon || b.health <= 0) { /* while the bar slides in it stands at 0 (10012040 states 2, 3): beaten at once, and then it stays full */ this.setAnim(e, 29); e.st = 7; this.gate = { 11: 0x10, 12: 0x20 }; b.over = 60; } else this.setAnim(e, 26); },
  missile(e) { // the thrown rock (10024780) and the falling column (10024f50)
    const m = e.foe0, b0 = this.box(e);
    if (e.boulder) {
      const burst = () => { this.burstStone(e); e.gone = true; }; if (e.boulder === 'thrown') { e.ax = (e.ax || 0) + 64; if (this.bounce(e, true) & 1) { (this.jolts = this.jolts || []).push(-64); burst(); return; } }
      else { if (m.st >= 7 || m.gone) return burst(); const f = this.bank(m.bank).frame(m.frame); if ([2, 4, 5].includes(m.st) && f) { e.x = m.x + (m.flip ? -f.ox : f.ox); e.y = m.y + f.oy; e.dir = m.dir; } else if (m.st === 6) { m.st = 0; const v = m.throw; e.mx = [v, v, e.g, 0]; e.mz[0] = e.mz[1] += v / 6; e.boulder = 'thrown'; } }
      const b = this.box(e); if (!b) return; if (overlap(this.body(1), b)) { /* any picture with a blow, 1006fec4 */ burst(); const n = this.rockGifts = (this.rockGifts || 0) + 1; this.item(e.x, e.y, e.z, n < 4 ? n + 1 : 1); } if (this.touch(e, 0)) this.hurt(3, e); if (this.off(e, 256, 256)) e.gone = true; return;
    }
    e.ax = (e.ax || 0) + e.roll; if (!e.used && m.st !== 7 && m.st !== 8 && b0 && this.box(m) && overlap(b0, this.box(m))) { e.used = true; this.minoHit(m, 2); }
    e.y += 24; if (this.bounce(e, true) & 1) { const n = [0, 0.25, 0.5].indexOf(e.mz[2]); if (n >= 0) this.sfx(0x4150 + n, e); e.mz[0] += 2; e.mz[2] += 0.25; e.roll += 32; } e.y -= 24; if (this.touch(e, 0)) this.hurt(3, e);
    this.breakLoad(this.box(e)); if (e.z < -128 || e.z > 496 || this.off(e, 128)) e.gone = true;
  },
  // ---- harpies: actor 0x38 (100105a0, decisions 10011450), their arena 0x3d and the people running through it, 0x3c ----
  harpyArena() { // 10011ac0, 100119a0 and the barrier surface 25 (100117b0)
    const p = this.p, x = p.x / F, y = p.y / F; if (this.level !== 5) return; this.crowd(); if (this.flock === 'gone') return; const all = this.ents.filter(e => e.ai === 'harpy' && !e.gone);
    if (!this.flock) { if (x > 8960 && x < 10752 && y > 1024) { this.flock = 'on'; if (this.boss && this.boss.bar === 'on') this.boss.foe = null; else this.boss = { foe: null, health: 255 }; } }
    else if (this.boss.health <= 0) { this.flock = 'gone'; this.boss.over = 60; for (const e of all) if (e.st === 15) e.gone = true; else if (e.st < 12) { this.fly3(e, { x: e.hx, y: 128, z: e.hz }, [15, 0.6875, 0.625], [2, 0.375, 0.25], [15, 0.6875, 0.625]); e.st = 12; this.setAnim(e, 9); } return; }
    else if (all.filter(e => e.awake && e.st < 14).length < 3) for (const e of all) if (e.st === 15) { e.shy = true; /* flag 0x200 is gone for good */ e.hp = 3; e.safe = 0; this.harpyHome(e); }

  },
  crowd() { // 100119a0
    if (this.checkpoint === 3 && (this.people = (this.people || 0) - 1) < -1) {
      const n = this.ents.filter(e => e.ai === 'citizen' && !e.gone).length; this.people = n > 10 ? rand(20) + 20 : rand(n < 6 ? 10 : 20); if (n > 19) return;
      const a = 0x10052100 + rand(12) * 8, id = this.t.u16(a + 6), r = this.d(0x18) + id * 16, z = this.t.u16(a + 4), e = { x: this.t.u16(a), y: this.t.u16(a + 2), z: z ? z + rand(48) : -rand(24), type: id, list: this.t.u32(r + 4), bank: this.t.byte(r + 12), pairs: true, foe: {}, ai: 'citizen', st: 0, on: true, vy: 0, i: -1, left: 0, frame: 0, temp: true, far: true };
      e.dir = e.flip = e.x >= 9472; e.cry = 0x5800 | (id === 57 ? 0x146 : 0x144) + rand(2); e.pace = id === 57 ? 3 + rand(4) : id === 58 ? 2 + rand(2) : 3 + rand(2); this.settle(e); this.setAnim(e, 0); this.fx.push(e);
    }
  },
  fly3(e, to, ...ax) { e.to = to; e.ax = ax.map(([max, up, down]) => ({ v: 0, neg: true, max, up, down })); }, // 1002b9a0: speed up towards the goal, brake past it, turn round at rest
  chase(e) {
    let braking = false; ['x', 'y', 'z'].forEach((k, i) => { const a = e.ax[i]; if (i === 0) a.neg = e.dir; if (a.neg ? e.to[k] <= e[k] : e[k] <= e.to[k]) a.v += a.up; else { a.v -= a.down; if (!i) braking = true; } if (a.v < 0) { a.v = 0; a.neg = !a.neg; if (!i) e.dir = a.neg; } if (a.v > e.ax[0].max) a.v = a.max; });
    ['x', 'y', 'z'].forEach((k, i) => { e[k] += e.ax[i].neg ? -e.ax[i].v : e.ax[i].v; }); return braking && e.ax[0].v < 6;
  },
  goneFrom(e) { return this.gap(e, e.to)[4]; }, // 1002ad70
  drift(e) { const a = 0x100527d0 + (e.pace - 1) * 4, vx = this.t.s16(a); if (!e.on) return; e.x += e.dir ? -vx : vx; e.y += this.t.s16(a + 2); },
  free(e) { if (e.prey) { e.prey.held = null; e.prey = null; } },
  harpyIdle(e) { e.vy = 0; e.pace = 4 + rand(3); e.dir = false; e.st = 1; this.setAnim(e, 0); }, // 100107c0
  harpyHome(e) { e.dir = true; e.wait = 40; e.st = 4; this.fly3(e, { x: e.hx, y: e.hy, z: e.hz }, [15, 0.5, 0.9375], [8, 0.375, 0.9375], [15, 0.5, 0.625]); this.setAnim(e, 13); }, // 10010a40
  harpyUp(e) { e.dir = true; e.wait = 40; e.st = 7; const n = this.turns | 0; this.turns = n + 1 & 31; this.fly3(e, { x: e.hx + rand(128) - 64, y: 848, z: this.t.u16(0x10052790 + n * 2) }, [15, 0.5, 0.9375], [8, 0.375, 0.9375], [15, 0.5, 0.625]); this.setAnim(e, 13); }, // 10010cc0
  harpyOff(e) { e.st = 2; e.pace = 1; this.free(e); this.setAnim(e, 41); }, // 100108b0
  harpy(e) {
    const p = this.p, px = p.x >> 16, ox = e.x, oy = e.y, turn = n => { if (e.st === 3 && e.brake) this.setAnim(e, n); }; if (!e.awake) { if (Math.abs(e.hx - this.cam.x) > 416) return; e.awake = e.on = true; } const st = e.st; // made when its place comes near
    if (e.st === 15) { this.pairStep(e); e.y = 384; if (this.flock === 'gone') e.gone = true; return; } if (e.st === 14) { this.pairStep(e); return; }
    if (e.st >= 12) { this.pairStep(e); if (this.chase(e) && e.st === 12) this.setAnim(e, 46); /* 100113c0 leaves the mirror flag as it is */ if (e.y < 144 || this.off(e, 64, 64)) { this.free(e); e.gone = true; } return; }
    if ((st === 5 || st === 9 || st === 11) && this.mapFloor(e.x | 0, e.y | 0, e.z).down === null) this.harpyUp(e); this.pairStep(e); // no ground below: up again, and the rest of the state still runs once
    switch (st) {
      case 1: this.drift(e); if (this.held(e, ox, oy, 16, 2)) this.setAnim(e, 2); break;
      case 2: this.drift(e); break;
      case 3: case 6: e.brake = this.chase(e); turn(10); if (e.wait) e.wait--; break;
      case 4: this.chase(e); if (this.goneFrom(e) < 8) { this.free(e); e.st = 5; this.setAnim(e, 17); } break;
      case 5: this.drift(e); for (const k of ['x', 'z']) e[k] += Math.sign(Math.trunc(e.to[k] - e[k])); if (this.tryLand(e)) { e.x = e.to.x; e.z = e.to.z; this.harpyIdle(e); } break;
      case 7: this.chase(e); if (this.goneFrom(e) < 32) { e.st = 8; e.prey = null; e.wait = e.count = 0; this.setAnim(e, 21); } break;
      case 8: {
        e.z += Math.sign(Math.trunc(e.to.z - e.z)); if (e.wait) { e.wait--; break; } const lane = z => (e.z <= 64 || z >= 0) && (e.z >= 64 || z <= 128), dy = Math.floor(((p.y >> 16) - e.y) / 16);
        if (lane(p.z) && Math.abs(px - e.x) < 97) { e.sx = dy ? Math.trunc((px - e.x) / dy) : 0; e.st = 11; e.vy = 16; this.setAnim(e, 44); break; }
        const m = this.ents.find(q => q.ai === 'citizen' && !q.gone && !q.held && lane(q.z) && Math.abs(q.x - e.x) < 97); if (m) { const n = Math.floor((m.y - e.y) / 8); e.sx = n ? Math.trunc((m.x - e.x) / n) : 0; e.prey = m; m.held = e; e.st = 9; e.vy = 8; this.setAnim(e, 24); break; }
        if (++e.count > 90) this.harpyUp(e); break;
      }
      case 9: { const m = e.prey; e.y += 8; e.x += e.sx; const d = Math.floor(e.x - m.x); if (Math.abs(d) < 8) { e.x = m.x; e.z = m.z; } if (d) e.dir = d > 0;
        if (!m.gone && overlap(this.box(e), this.box(m))) { e.y -= 8; e.st = 10; e.pace = 1; e.wait = rand(60) + 30; this.setAnim(e, 8); m.st = 1; this.setAnim(m, 5); this.sfx(m.cry, m); } if (this.tryLand(e)) this.harpyOff(e); break; }
      case 10: this.drift(e); if (e.wait) e.wait--; else this.harpyHome(e); break;
      case 11: e.y += 16; e.x += e.sx; e.dir = e.x < px; if (overlap(this.body(), this.box(e))) { this.hurt(3, e); this.harpyUp(e); } if (this.tryLand(e)) this.harpyIdle(e); break;
    }
    if (![2, 4, 5, 7, 10].includes(st) && (st !== 3 || e.st === 3) && e.st !== 6) e.flip = e.dir; /* on her way up she keeps looking the way she flew off, 100109e0 */ e.z = Math.max(-128, Math.min(767, e.z));
    if (!e.safe) { const d = this.struck(e, 0x27a); if (!d && this.grazed(e)) { this.blowSound(this.p.atk | this.p.spent, 0x27a); e.safe = 20; } if (d) { e.hp -= d; e.safe = 20; if (e.hp <= 0) { this.free(e); e.st = 14; this.setAnim(e, 36); const b = this.boss; if (b && b.cutAt !== this.tick) { b.cutAt = this.tick; b.health = Math.max(0, b.health - Math.floor(256 / (this.difficulty * 6 + 7)) - 1); } /* 10072184 is set, not added: two in one tick count once */ } } }
  },
  harpyThink(e) { // 10011450
    if (e.st === 2) { e.st = 3; e.wait = 10; this.fly3(e, { x: e.x + (e.dir ? 384 : -384), y: e.y - 48, z: e.z - 256 }, [15, 0.6875, 0.625], [8, 0.375, 0.625], [15, 0.6875, 0.625]); this.setAnim(e, 9); return; }
    if (e.st === 3) { if (!e.wait && !rand(2)) this.harpyUp(e); return; } if (e.st !== 1) return;
    if (e.z >= 256) { const n = rand(7); if (n === 1) this.setAnim(e, 33); if (n === 2) this.setAnim(e, 2); if (n >= 4) this.harpyOff(e); return; }
    const dx = e.x - (this.p.x >> 16), a = Math.abs(dx); if (Math.abs(e.z - this.p.z) > 15) { const n = rand(14); if (n < 2) this.setAnim(e, 2); if (n < 4) this.setAnim(e, 33); if (n >= 7) this.harpyOff(e); return; }
    if (a > 64) { if (dx < 0 ? e.dir : !e.dir) this.setAnim(e, 2); else if (dx > 80 && !rand(4)) this.harpyOff(e); return; }
    if (rand(10)) this.setAnim(e, a < 41 ? 2 : 5); else this.harpyOff(e);
  },
  guard(e) { // actor 0x47 (10011690): blocks the way out of the arena until the flock is beaten
    const p = this.p; if (e.away) { e.cast = 0; this.chase(e); if (e.y < 144 || this.off(e, 64, 64)) e.gone = true; this.pairStep(e); return; }
    e.y = 928; if (Math.abs(Math.floor(e.x - p.x / F)) < 512 && p.y / F < 928) { if (!e.up) { e.up = true; this.setAnim(e, 4); } e.y = p.y / F; } else if (e.up) { e.up = false; this.setAnim(e, 0); } e.cast = e.up ? 9 : 0; if (this.flock === 'gone' && Math.abs(Math.floor(e.x - p.x / F)) < 512) { e.away = true; this.setAnim(e, 5); this.fly3(e, { x: 8864, y: 128, z: e.z }, [20, 0.6875, 0.25], [1, 0.125, 0.125], [0, 0, 0]); } if (this.touch(e, 0)) this.hurt(3, e); this.pairStep(e);
  },
  citizen(e) { // 10011df0
    const ox = e.x, oy = e.y; this.pairStep(e);
    if (e.st === 0) { this.move(e); if (this.held(e, ox, oy, 16, 4)) this.setAnim(e, 2); }
    else if (e.st === 1) { const h = e.held; if (!h) { e.st = 2; e.vy = -0.375; /* the first tick only turns him downwards, 1002bc50 */ this.setAnim(e, 8); e.z = e.z + 64 & ~127; if (e.z === 0) e.y = Math.min(e.y, 1118); if (e.z === 128) e.y = Math.min(e.y, 990); this.sfx(e.cry + 1 & 0xfffe, e); } else { const [x, y] = this.spot(e); e.x += h.x + x - 2 * e.x; e.y += h.y - y; e.z = h.z; } } // he hangs by the mark of his own picture
    else if (e.st === 2) { e.vy = Math.min(6, e.vy + 0.375); e.y += e.vy; if (this.tryLand(e)) { e.z = e.z + 64 & ~127; e.st = 3; this.setAnim(e, 10); } }
    e.flip = e.dir; if (e.z < 127 ? e.x < 8864 || e.x > 10864 : e.x < 9232 || e.x > 10480) { e.gone = true; }
  },
  // ---- Nessus: actor 0x2f (1000bc50). Lure him into a wall, drop onto his back while he is dazed, finish with a full power punch ----
  nessusArena() { // actors 9 and 0x53
    const p = this.p, x = p.x >> 16; if (this.level !== 3) return; if (this.rammed) { if (![2, 4, 7, 9, 0x10, 0x13, 0x16, 0x17, 0x19, 0x1b].includes(p.n)) this.hurt(0x22, this.rammed); this.rammed = null; } if (!this.arena && p.x / F > 18456 && p.y / F > 549) { this.arena = true; this.cry = 61; this.checkpoint = 5; this.focus = { y: 0, z: -24 }; const list = this.t.u32(this.d(0x18) + 0x2f * 16 + 4), e = { x: x + 320, y: 631, z: 512, hx: x + 320, hy: 631, hz: 512, type: 0x2f, foe: {}, ai: 'nessus', list, bank: 68, pairs: true, frame: 0, left: 0, i: -1, st: 0x37, cnt: 2, dir: true, flip: true, hp: 1, run: 0, vy: 0, kick: 0 }; this.setAnim(e, 0); this.pairStep(e); this.fx.push(e); this.boss = { foe: e, health: 255 }; }
    if (this.cry && !--this.cry) this.sfx(0x100); // his laugh, 60 ticks after he came: 1000c7e0
    if (this.arena) { if (this.cam.x < 18536) this.camMin = this.cam.x; const f = this.focus, to = Math.floor((768 - p.y / F) / 2); if (f.there) f.y = to; else if (f.y < to) f.y += 2; else f.there = true; } // 10014e10: the camera does not go back, and looks lower
  },
  nessus(e) {
    const p = this.p, dx = e.x - p.x / F, a = Math.abs(dx), b = this.boss, swing = () => { if (e.kick) this.set(e, 0x46, 5); else this.set(e, 0x16, 10); e.cnt = rand(3) + 1 + this.difficulty; }, wall = () => this.flagsAt(e.x + (e.dir ? -64 : 64), e.y, e.z) & 2;
    switch (e.st) {
      case 0x37: { const f = this.floor(e.x - 128, e.y, e.z); if (f.down !== null) e.y += f.down; this.pairStep(e); if (e.cnt-- <= 0) this.set(e, 1, 0); break; }
      case 1: if (this.stat.health <= 0) { e.run = -3; e.st = 0x44; this.setAnim(e, 11); } else { const turn = dx < 0 ? e.dir : !e.dir; if (turn) this.set(e, 9, 1); else if (a >= 80) { e.run = 6; this.set(e, 10, 2); } else swing(); if (dx >= 0 || !turn && a < 80) this.pairStep(e); /* 1000be9d: most ways take two steps in this tick */ } break;
      case 9: if (this.pairStep(e)) { this.set(e, 1, 0); e.flip = e.dir; } break;
      case 10: if (this.charge(e) && a >= 80) { if (this.pairStep(e)) this.set(e, 1, 0); } else swing(); break;
      case 0x16: case 0x46: if (!this.pairStep(e)) break; if (!wall()) { this.set(e, 1, 0); break; } if (dx < 0 ? e.dir : !e.dir) e.cnt = 0; if (e.cnt-- < 1) { e.run = -3; this.set(e, 0x44, 11); } else this.pairStep(e); break;
      case 0x44: this.charge(e); if (this.pairStep(e)) { this.set(e, 0x45, 9); e.ride = 1; } break;
      case 0x45: if (e.ride === 2) { e.ride = 0; this.set(e, 0x41, 6); } else if (this.pairStep(e)) { this.set(e, 1, 0); e.kick ^= 1; } break;
      case 0x41: e.x += 2; if (this.tick & 1) b.health = Math.max(0, b.health - 1); if (this.pairStep(e)) { this.set(e, 0x42, 7); e.kick ^= 1; } break;
      case 0x42: if (e.i === 7 && p.state === 'ride') { p.y = (e.y - 60) * F; p.left = !e.dir; p.x = (e.x + (e.dir ? 68 : -68)) * F; this.toFall(); p.vx = (e.dir ? -8 : 8) * F; } if (this.pairStep(e)) this.set(e, 0x47, 1); break;
      case 0x47: if (this.pairStep(e)) { e.flip = e.dir; if (b.health < 1) { this.sfx(0x610f, e); this.set(e, 0x43, 8); e.cnt = 10; } else { e.st = 1; this.setAnim(e, 0); } } break;
      case 0x43: this.pairStep(e); if (p.atk && p.anim === 'release' && this.stat.charge > 0x64 && overlap(this.body(1), this.box(e))) { this.set(e, 0x23, 4); this.sounds.push(-0x10f); this.make(0x54, e.x, e.y, p.z - 20, { ai: 'blaze', flip: true, mix: 1 }); } else if ((!p.atk || p.anim !== 'release' || this.stat.charge <= 0x64) && e.cnt-- < 0) { e.cnt = rand(30) + 30; this.sfx(0x110, e); } if (e.st === 0x43) this.struck(e); return;
      case 0x23: if (e.i === 10) e.z = p.z - 16; if (this.pairStep(e)) { this.reached = true; b.over = 30; this.set(e, 0x25, 12); } return;
      case 0x25: this.pairStep(e); return;
    }
    if (p.state === 'ride') return;
    if (this.touch(e, 2)) this.hurt(5, e); else if (!(this.tick & 3) && this.box(e, 1) && wall()) { this.effect(e.x - 32, e.y - this.box(e, 1)[1] / 8, e.z - 16, 0x27); this.shake = 6; this.sfx(0x24); this.rammed = e; /* 10072178: actor 9 hurts him in the next tick */ }
    this.struck(e); // blows only make a sound
  },
  // ---- slabs: walking surface 32 above the anchor (actor 0x46 and like, 1000fa00) and rock walls of Forest (1000a010, 1000a490) ----
  slabHit() { // 1000fa00: Hercules has landed on it from a ground pound, less than 64 from its middle
    for (const s of this.ents) if (s.slab !== undefined) { s.top = s.slab; /* its surface follows the picture a tick later */ if (s.slab === 3 && !s.gone && (--s.rest < 0 || (this.spotNow(s) || [0, 0])[1] < -16)) { this.sfx(s.noise[4], s); s.gone = true; } } // what is left of it goes 31 ticks later, or when it is above the picture
    const p = this.p, s = p.on; if (!this.pounded || !s || !(s.slab < 3) || s.gone || Math.abs(Math.floor(s.x - p.x / F)) >= 64) return; s.slab++; s.frame = s.stages[Math.min(s.slab, s.stages.length - 1)]; if (s.noise[s.slab]) this.sfx(s.noise[s.slab], s);
    this.effect(p.x >> 16, p.y >> 16, p.z, 0x27); this.late((p.x >> 16) + rand(64) - 32, (p.y >> 16) - rand(32), p.z - 16, rand(10) + 5); this.crumbs(s, 32); if (s.slab < 3) return; s.rest = 30;
    this.crumbs(s, 48, true); for (const q of s.parts || []) if (q.type === 0x4023) this.fx.push(Object.assign(q, { ai: 'slabPiece', a: 0 }, [{ dir: true, near: false, sx: 2, sz: 8, my: [0, 0x480, 0x2000, 0x1000] }, { sx: 6, sz: 0, my: [0, 0x600, 0x2000, 0x2000] }, { dir: false, sx: 0, sz: -12, my: [0, 0x400, 0x1000, 0x1000] }][q.word & 3], q.word === 1 ? { mx: null } : { mx: [0, 2, 1 / 16, 0] })); else if (q.type === 0x2027) this.late(q.x, q.y, q.z, q.word | 0);
    for (const q of this.fx) if (q.ai === 'slabPiece') { const [, m, g, r] = q.my, v = some(m, 512); q.my = [v / 4, v, (g + rand(r)) / F, 0]; q.up = false; }
  },
};
Object.assign(Play.prototype, more);
if (node) { module.exports = { Play, overlap }; require('./props.js'); require('./powers.js'); require('./hero.js'); require('./scenes.js'); require('./bits.js'); }
})(this);
