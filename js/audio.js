// Sound for the whole game: 24 voices, sound banks, speech and the CD music calls. Rules are those of Sfx_Play and Sfx_Update (ENG1.DLL) and of the sound layer of HERCULES.EXE.
// A sound event is a number, or [number, place]. Upper bits of the number: 0x800 follow the place every tick, 0x1000 fade twice as fast with depth, 0x2000 half as fast, 0x4000 placed at the start, 0x8000 goes on when the thing that made it is gone. 0x10000 (only here): the flags are really none, do not look them up.
// The music is not in the game files: MUSIC.MUS only names stretches of audio track 2 of the game CD. They play when the user supplies that track.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', H = node ? require('./herc.js') : root.Herc, TICK = 0.033, VOICES = 24;
const SONIX = l => [2, 8, 10].includes(l) ? 0x1003853c + l * 24 : 0x1005a6a4 + l * 24, DIRS = 0x100516a0; // per level: bytes [-1, music volume, effect volume,] [-2, reverb,] music bank, effect banks, -1 (LoadLevelSonix)
const OPTIONS = 12, TALLY = 38, NESSUS = 37; // bank numbers used by TITLE.DLL and by Sfx_SwapBank (1000e670)
// how the original calls place each sound, for callers that give only its number. All others: 0x6000
const FLAGS = new Map(); for (const [f, ids] of [[0, '24 25 110 2a2 334 335 336'], [0x2800, '8a 8b 8c 92 93 9a 9b a2 a5 a6 216 284 2a3'], [0x4000, '12 1e 1f 20 29 40 44 49 4a 4b 4c 55 56 5b 5c 6f 276'], [0x4800, '52 53 54 63 64 2cb'], [0x5000, '140 148 14e 196 197 198 199 1a0 1a1 1c9 1ce 1d5 1d9'], [0x5800, '67 c5 c6 c7 c8 c9 141 142 149 14a 14f 184 185 186 187 18c 18d 18e 18f 193 194 195 1ca 1cb'], [0x6800, 'e1 e2 e3 243 244 245 249 24a 24b 24c 24d 24e'], [0x800, 'ca ce cf'], [0xc000, '3b 3c 3d 3e 3f 5a 150 2ca'], [0xd000, '70 71 cd d0 151 152 1c0 1dd 1de 1df 1e0 1e1 1e2 1e3 1e4 1e7 1e8 1e9'], [0xe000, 'dd de e0 e6 e7 242 25b 25c 25d 25e 264 265 9e a4 a7 a9 205 206 207 215 21b 21c 21d 21e 281 285 286 287 288 28e 291 2a4 2a5 2a6 2a8']]) for (const i of ids.split(' ')) FLAGS.set(parseInt(i, 16), f);
const lim = (v, a, b) => Math.max(a, Math.min(b, v)), DB = Array.from({ length: 16384 }, (_, i) => i ? Math.trunc(lim(1650 * Math.log10(i / 16384), -10000, 0) - 200) : -10000); // DSound_Init: hundredths of a decibel
function gains(l, r) { // Voice_CalcVolume: the louder side sets the volume, the squared difference the balance
  l = l & 0x3fff; r = r & 0x3fff; const m = Math.max(l, r), q = l && r ? Math.min(10000, (r - l) ** 2 * 10000 / m ** 2) : 10000, pan = Math.trunc(l > r ? -q : q), g = v => 10 ** (v / 2000);
  return [g(DB[m] - Math.max(0, pan)), g(DB[m] + Math.min(0, pan))];
}
function pan(sx, sz, f) { // 10006da0: left and right 0..127 from screen column and depth (160 = the lane of play)
  const d = sx - 160; let l = 0, r = 0; if (d < -19) { l = 140 - sx; r = 2 * l; } else if (d > 19) { l = 2 * d - 40; r = sx - 180; }
  let z = sz * 2 - 320; if (f & 0x1000) z *= 2; if (f & 0x2000) z >>= 1; z = lim(2048 - z, 0, 2048); return [l, r].map(v => lim(127 - Math.trunc(lim(v, -640, 640) / 5), 0, 127) * z >> 11);
}
function place(g, e) { // screen column and half the depth of a thing, or null when it is not drawn (100320d0)
  if (g.hear) return g.hear(e); const r = g.r, p = g.p, me = e === p, x = me ? p.x >> 16 : e.x, y = me ? p.y >> 16 : e.y; let q = null;
  if (r && r.cam && r.sec !== undefined) { if (r.ring) q = r.project(null, x, y, e.z); else { const A = r.m.areas[0], at = (v, n) => Math.max(0, Math.min(n - 1, v)), c = at(x >> 6, A.w), n = r.nodeAt(c, at((e.z + 64) >> 7, A.rows), at(y >> 6, A.h)); q = r.project(n, x - n.base * 64, y, e.z); } }
  else q = [160 + x - g.cam.x, 0, 320 + e.z - p.z]; // before the first picture
  return q && q[2] >> 1 && q[2] >> 1 < 0x480 ? [q[0] | 0, q[2] >> 1] : null;
}

class Sound {
  // out: { start(wave, loop, left, right) -> handle, set(handle, left, right), stop(handle), music(from, to) or music(null) }, all optional work of the player below
  constructor(arc, eng1, out) { this.arc = arc; this.eng = eng1; this.out = out; this.waves = new Map(); this.master = 0x69; this.loud = 0x3fff; this.stereo = true; this.option = [0x100, 0x100]; this.ticks = 0; this.on = true; this.musicOn = true; this.clear(); }
  clear() { if (this.v) this.stopAll(); this.v = new Array(VOICES).fill(null); this.rec = Array.from({ length: VOICES }, () => ({ e: null, f: 0, keep: [0, 0] })); this.last = 0; this.tones = new Map(); this.next = new Map(); this.song = null; this.talk = null; this.seen = new WeakSet(); this.was = false; this.held = false; }
  dir(bank) { return 'M:\\LANGUAGE\\SONIX' + this.eng.str(this.eng.u32(DIRS + bank * 8)).slice(2); }
  bank(bank, tones = this.tones) { const p = this.dir(bank) + 'SFX.SFX'; if (!this.arc.has(p)) return; const b = this.arc.get(p); for (let i = 0; i < 128; i++) { const n = b[0x44 + i * 2] | b[0x45 + i * 2] << 8; if (n) tones.set(n, { vol: b[0x144 + i], bank }); } }
  songs(bank) { const p = this.dir(bank) + 'MUSIC.MUS'; if (!this.arc.has(p)) return []; const b = this.arc.get(p), v = new DataView(b.buffer, b.byteOffset, b.byteLength), sec = o => { const w = v.getUint32(o, true); return { track: w >>> 24, at: (w >> 16 & 255) * 60 + (w >> 8 & 255) }; }; return [0, 1, 2, 3, 4].map(i => { const o = v.getUint32(8 + i * 4, true), a = sec(o), z = sec(o + 4); return { track: a.track, from: a.at, to: z.at }; }); } // 5 pairs of 0, second, minute, track
  loadLevel(tables, level) { // LoadLevelSonix 004016b0
    this.clear(); let a = tables.u32(SONIX(level)), s = () => (tables.byte(a++) << 24) >> 24, c = s(); this.vol = [128, 128]; if (c === -1) { this.vol = [s(), s()]; c = s(); } if (c === -2) { s(); c = s(); } this.list = this.songs(c); while ((c = s()) !== -1) if (c !== 99) this.bank(c);
  }
  loadTitle(tally) { this.clear(); this.vol = [0x55, 0x6e]; this.list = this.songs(OPTIONS); this.bank(tally ? TALLY : 25); } // 10016470, 100164b0
  swap() { for (const [n, t] of this.tones) if (t.bank === 16) this.tones.delete(n); this.v.forEach((v, i) => { if (v && !this.tones.has(v.id)) this.off(i); }); this.bank(17); this.list = this.songs(NESSUS); this.music(0); } // 1000e8d0, 1000ed40: Forest's bank and music make way for those of Nessus
  get sfxVol() { return this.option[1] * this.vol[1] >> 8; }
  wave(id) { let w = this.waves.get(id); if (w === undefined) { const p = 'Q:\\PC_' + id + '.ESF'; w = null; if (this.arc.has(p)) { w = H.decodeSound(this.arc.get(p)); w.id = id; w.ticks = Math.ceil(w.pcm.length / w.rate / TICK); } this.waves.set(id, w); } return w; }

  // ---- voices (0040f940, 0040fbf0) ----
  key(id, free) { // free: without a bank. a wave has four buffers used in turn; one that still plays goes on instead of starting again
    if (!this.on || !free && !this.tones.has(id)) return -1; const w = this.wave(id); if (!w) return -1; let i = this.last; do { i = (i + 1) % VOICES; if (!this.v[i]) break; if (i === this.last) return -1; } while (true); this.last = i;
    const n = this.next.get(id) || 0; this.next.set(id, n + 1 & 3); const same = this.v.find(o => o && o.id === id && o.copy === n), r = this.rec[i]; if (r.e && (r.e.gone || r.e.asleep)) r.e = null;
    /* the record of a voice (0x40 bytes at 100721e0) outlives the sound: speech, which has none of its own, is led by what sounded there before it */ this.rec[i] = this.v[i] = { e: r.e, f: r.f, age: r.age, tone: r.tone, p: r.p, keep: r.keep, id, copy: n, w, h: same ? same.h : null, left: same ? same.left : w.loop ? Infinity : w.ticks, l: 0, r: 0 }; return i;
  }
  raw(i, l, r) { const v = this.v[i]; v.l = l; v.r = r; const g = gains(l * this.loud >> 14, r * this.loud >> 14); if (v.h === null) { v.h = this.out ? this.out.start(v.w, !!v.w.loop, g[0], g[1]) : 0; } else if (this.out) this.out.set(v.h, g[0], g[1]); v.gain = g; }
  set(i, l, r) { this.raw(i, this.master * l >> 7, this.master * r >> 7); } // SsUtSetVVol
  off(i) { const v = this.v[i]; if (!v) return; v.e = null; if (v.id === 0x338) return; this.v = this.v.map(o => o && o.id === v.id && o.copy === v.copy ? null : o); if (this.out) this.out.stop(v.h); } // two voices with the same buffer end together
  stopAll() { for (let i = 0; i < VOICES; i++) this.off(i); }
  // ---- Sfx_Play 10006da0 ----
  play(id, e, g, from = e) { // from: where it is heard first, before it moves over to e (100075e3)
    const f = id & 0xf800, n = id & 0x7ff, t = this.tones.get(n); if (!t || f && !e) return -1; const at = f & 0x4000 ? place(g, from) : null; if (f & 0x4000 && (!at || !g.hear && g.ents && !g.r.ring && !this.seen.has(from) && g.ents.includes(from))) return -1; // +0x68: what has not been drawn once is not heard
    if (this.v.filter(v => v && v.id === n && v.heard).length > 5) return -1; const vol = this.sfxVol; let p = [0, 0], q;
    if (at) { p = this.held ? [0, 0] : pan(at[0], at[1], f); q = this.stereo ? p.map(x => x * vol >> 7) : [(p[0] + p[1]) * vol >> 8, (p[0] + p[1]) * vol >> 8]; } else { if (!(f & 0x800)) p = [vol * 127 >> 7, vol * 127 >> 7]; q = p; }
    const i = this.key(n); if (i < 0) return -1; this.set(i, ...q.map(x => ((x * t.vol) ** 2 >> 14) * 129 >> 7)); if (at) this.v[i].keep = p.map(x => ((x * t.vol) ** 2 >> 14) * 129 >> 7); Object.assign(this.v[i], { e: e || null, f: f & ~0x4000, age: 0, tone: t.vol, p }); return i;
  }
  // ---- Sfx_Update 1000666b, once a tick after the picture ----
  tick(g, paused) {
    this.ticks++; const vol = this.sfxVol; if (this.song && this.ticks >= this.song.end) this.cd(); if (this.talk && --this.talk.left < 0) this.talk = null; // 00409cd0: a finished stretch starts again
    for (let i = 0; i < VOICES; i++) {
      const v = this.v[i]; if (!v) continue; if (--v.left < 0) { this.v[i] = null; continue; } v.heard = true;
      if (v.e && (v.e.gone || v.e.asleep)) { if (!(v.f & 0x8000)) { this.off(i); continue; } v.e = null; } // RemoveFxLinks_a 10007cde
      if (!v.e) { if (!paused) { if (this.cut) this.set(i, ...v.keep); if (!v.speech) v.keep = [v.l, v.r]; } else { if (!this.was) this.set(i, 0, 0); this.cut = true; } continue; }
      if (!(v.f & 0x800)) { if (paused) this.set(i, 0, 0); continue; } if (v.age < 2) { v.age++; continue; }
      const at = place(g, v.e); if (!at || !at[1]) { if (paused) this.set(i, 0, 0); continue; } const p = pan(at[0], at[1], v.f); v.p = paused ? [0, 0] : v.p.map((o, k) => o + (p[k] - o >> 1));
      const q = v.p.map(x => ((v.tone * x) ** 2 >> 14) * 129 >> 7); v.keep = q; if (this.stereo) this.set(i, q[0] * vol >> 7, q[1] * vol >> 7); else this.set(i, (q[0] + q[1]) * vol >> 8, (q[0] + q[1]) * vol >> 8);
    }
    this.was = this.held = !!paused; if (!paused) this.cut = false;
  }
  // ---- speech 00401dd0: one at a time, only when its sound bank is loaded, always in the middle at 8000 of 16384 ----
  speak(id, free) { /* the original never loads the lines of the password screen and the tally, although their files are there: Meg is mute in it. Here they are heard */ if (this.talk) return false; const i = this.key(id, free); if (i < 0) return false; this.v[i].speech = true; this.raw(i, 8000, 8000); this.talk = { id, left: this.v[i].w.ticks + ({ 1002: 44, 1039: 46 }[id] || (id > 1107 ? 13 : 0)) }; return true; } // the original counts down a length from HERCULES.EXE 004352b8 instead: scripts/speechlen.js. Lines 1000 to 1021 are only heard on the password screen, which counts for itself (HOLD in menu.js); 1024 and 1027 are held 10 and 5 ticks longer, which no caller notices
  hush() { if (!this.talk) return; const id = this.talk.id; this.talk = null; this.v.forEach((v, i) => { if (v && v.id === id) this.off(i); }); }
  // ---- music 004017d0, 00409e60 ----
  music(n) { this.stopMusic(); const s = n >= 0 && this.list && this.list[n]; if (!s || !(this.option[0] * this.vol[0] >> 8)) return; this.song = { ...s, n }; this.cd(); }
  cd(done = 0) { const s = this.song; if (!s) return; s.end = this.ticks + Math.round((s.to - s.from) / TICK) - done; s.plays = (s.plays || 0) + 1; if (this.musicOn && this.out && s.track && s.to > s.from) this.out.music(s.from + done * TICK, s.to); }
  setMusic(on) { if (on === this.musicOn) return; this.musicOn = on; const s = this.song; if (!s) return; if (on) this.cd(this.ticks - s.end + Math.round((s.to - s.from) / TICK)); else if (this.out) this.out.music(null); } // 00409db0, 00409f60: its clock runs on in the silence
  stopMusic() { this.song = null; if (this.out) this.out.music(null); }
  // ---- one call after every game tick; game is a level or the menu flow ----
  step(game) {
    const g = game.p ? game : game.play || null, now = g || game.screen;
    if (now !== this.now) { const level = !!g; if (level) { this.loadLevel(g.t, g.level); this.music(0); } else { this.loadTitle(now.constructor.name === 'Tally'); this.music(now.music); } this.now = now; this.deaths = g ? g.stat.deaths : 0; this.nessus = false; }
    const c = game.screen, leaves = !g && c && c.out !== undefined; this.master = leaves ? Math.max(0, this.master - 1) : !game.fading ? 0x69 : Math.max(0, this.master - (game.quick ? 8 : 4)); // Snd_SetFade 00401b90: out by 4 a tick (by 1 when a title screen is left, by 8 at the end of the Titans), back at once; heard in new sounds and in those that follow a thing
    if (g && g.stat.deaths !== this.deaths) { this.deaths = g.stat.deaths; this.hush(); this.stopAll(); } // Level_Reset after ClearAllSoundFx; the music goes on
    if (this.nessus === 1) { this.nessus = 2; this.swap(); } if (g && g.level === 3 && g.arena && !this.nessus) this.nessus = 1; // the bank goes at the start of the next tick
    for (const s of game.sounds) { const [id, e, from] = Array.isArray(s) ? s : [s, null]; if (id < 0) this.v.forEach((v, i) => { if (v && (id === -0x800 || v.id === (-id & 0x7ff)) && (!e || v.e === e)) this.off(i); }); else this.play(e && !(id & 0x1f800) ? id | (FLAGS.has(id) ? FLAGS.get(id) : 0x6000) : id, e, g || now, from); } game.sounds = []; if (g && g.ents) for (const e of g.ents) this.seen.add(e); // the running levels keep no such list
    if (game.speech) { if (game.speech < 0 || !g) this.hush(); if (game.speech > 0 || game.speech < -1) this.speak(Math.abs(game.speech), !g); /* -1 = silence, other negatives cut off the old one */ game.speech = 0; } this.tick(g, g ? g.paused : false);
  }
}

// ---- browser side: Web Audio for the voices, an <audio> element for the CD track ----
class Player {
  constructor() { this.ctx = new AudioContext(); this.all = this.ctx.createGain(); this.all.connect(this.ctx.destination); this.buf = new Map(); this.cd = null; this.want = null; }
  start(w, loop, l, r) {
    const c = this.ctx; let b = this.buf.get(w.id); if (!b) { b = c.createBuffer(1, w.pcm.length, w.rate); b.copyToChannel(Float32Array.from(w.pcm, v => v / 32768), 0); this.buf.set(w.id, b); }
    const s = c.createBufferSource(), L = c.createGain(), R = c.createGain(), m = c.createChannelMerger(2); L.gain.value = l; R.gain.value = r; s.buffer = b; s.loop = loop; s.connect(L).connect(m, 0, 0); s.connect(R).connect(m, 0, 1); m.connect(this.all); s.start(); return { s, L, R };
  }
  set(h, l, r) { h.L.gain.value = l; h.R.gain.value = r; }
  stop(h) { if (h) h.s.stop(); }
  track(file) { if (this.cd) this.cd.pause(); this.cd = new Audio(URL.createObjectURL(file)); if (this.want) this.music(...this.want); } // the whole of audio track 2, 34 minutes 20 seconds
  music(from, to) { this.want = from === null ? null : [from, to]; if (!this.cd) return; if (from === null) return this.cd.pause(); this.cd.ontimeupdate = () => { if (this.cd.currentTime >= to) this.cd.pause(); }; this.cd.currentTime = from; this.cd.play().catch(() => {}); }
  hold(on, away) { if (on) this.ctx.suspend(); else this.ctx.resume(); this.all.gain.value = away ? 0 : 1; if (this.cd) { if (away) this.cd.pause(); else if (this.want) this.cd.play().catch(() => {}); } }
}
const api = { Sound, Player, gains, pan, place, FLAGS }; if (node) module.exports = api; else root.HercAudio = api;
})(this);
