// Films of the game CD as AVI files (Motion JPEG, 16-bit sound), which every video editor reads: node tools/films.js Hercules.img films
// The CD image must have raw sectors of 2352 bytes (.img or .bin). Written after Movie_* of HERCULES.EXE (004021e0, 00402530, 004037a0).
const fs = require('fs'), path = require('path'), W = require('worker_threads');
const NAMES = { 1: 'logo-disney', 2: 'logo-eurocom', 3: 'title', 4: 'lost-training-gauntlet', 6: 'lost-thebes-medusa', 7: 'lost-cyclops', 8: 'lost-forest-titans', 9: 'game-over', 10: 'lost-torment-vortex', 11: 'muses', 12: 'after-forest', 13: 'after-thebes', 14: 'after-hydra', 15: 'end-hard', 16: 'after-torment', 17: 'after-medusa', 18: 'before-training', 19: 'after-cyclops', 20: 'lost-hydra', 21: 'continue-yes', 22: 'continue-question', 25: 'after-titans', 27: 'end-medium' };

// ---- the CD: ISO 9660 ----
class Cd {
  constructor(file) { this.fd = fs.openSync(file, 'r'); const v = this.read(16, 2048); if (v.toString('latin1', 1, 6) !== 'CD001') throw Error(file + ' is not a CD image with raw sectors'); this.root = [v.readUInt32LE(158), v.readUInt32LE(166)]; }
  read(at, size) { const n = Math.ceil(size / 2048), raw = Buffer.alloc(n * 2352), out = Buffer.alloc(n * 2048); if (fs.readSync(this.fd, raw, 0, raw.length, at * 2352) < raw.length) throw Error('the CD image is cut off'); for (let i = 0; i < n; i++) raw.copy(out, i * 2048, i * 2352 + 16, i * 2352 + 2064); return out.subarray(0, size); }
  list([at, size]) { const d = this.read(at, size), r = new Map(); for (let q = 0; q < size;) { const l = d[q]; if (!l) { q = (q >> 11) + 1 << 11; continue; } r.set(d.toString('latin1', q + 33, q + 33 + d[q + 32]).replace(/;\d+$/, '').toUpperCase(), [d.readUInt32LE(q + 2), d.readUInt32LE(q + 10)]); q += l; } return r; }
  films() { const data = this.list(this.root).get('DATA'), r = {}; if (data) for (const [n, at] of this.list(data)) { const m = n.match(/^(\d+)\.ETV$/); if (m) r[+m[1]] = at; } return r; }
}

// ---- RNC ProPack, method 2 ----
const LEN = { '00': 4, '10': 5, '010': 6, '011': 7, '110': 8, '111': 9 }, DIST = { '0': 0, '110': 1, '1000': 2, '1001': 3, '10101': 4, '10111': 5, '11101': 6, '11111': 7, '101000': 8, '101001': 9, '101100': 10, '101101': 11, '111000': 12, '111001': 13, '111100': 14, '111101': 15 };
function unpack(b, o) { // two pictures (film 11, 152nd; film 15, 1143rd) fail their check sums on the CD itself; the game does not look at those
  if (b.toString('latin1', o, o + 3) !== 'RNC' || b[o + 3] !== 2) throw Error('unknown packing'); const out = Buffer.alloc(b.readUInt32BE(o + 4)); let p = o + 18, n = 0, v = 0, c = 0;
  const bit = () => { if (!c) { v = b[p++]; c = 8; } return v >> --c & 1; }, code = T => { let s = ''; while (s.length < 7) { s += bit(); if (s in T) return T[s]; } throw Error('bad code'); }, far = () => code(DIST) * 256 + b[p++] + 1, copy = (d, l) => { while (l--) { out[n] = out[n - d]; n++; } };
  bit(); bit(); while (n <= out.length) {
    if (!bit()) out[n++] = b[p++]; else if (!bit()) { const l = code(LEN); if (l < 9) copy(far(), l); else { let k = 0; for (let i = 4; i--;) k = k * 2 + bit(); for (k = k * 4 + 12; k--;) out[n++] = b[p++]; } }
    else if (!bit()) copy(b[p++] + 1, 2); else if (!bit()) copy(far(), 3); else { const l = b[p++]; if (l) copy(far(), l + 8); else if (!bit()) break; }
  }
  if (n !== out.length) throw Error('bad picture'); return out;
}

// ---- ETV: header of 0x348 bytes, then for every second its sound and its pictures ----
function* pictures(b) {
  const u = i => b.readUInt32LE(i); if (u(0) !== 0xa565445) throw Error('not an ETV film'); const [w, h, count, fps, ch, rate, bits] = [4, 8, 12, 16, 20, 24, 28].map(u), second = ch * rate * bits / 8; yield { w, h, count, fps, ch, rate, bits };
  let q = 840, end = 840, sound, pal, near, seed = 1, o = 0; const pic = new Uint8Array(w * h), old = new Uint8Array(w * h), five = () => (seed = Math.imul(seed, 1103515245) + 12345 & 0x7fffffff, (seed >> 16) % 5 - 2), off = Array.from({ length: 47 }, () => five() * w + five());
  for (let i = 0; i < count; i++) {
    if (i % fps === 0) { q = end; end += u(40 + i / fps * 4); sound = b.subarray(q, q + second); q += second; } const size = u(q); let d = q + 5; if (b[q + 4]) { pal = b.subarray(d, d + 768); near = b.subarray(d + 768, d + 0x2300); d += 0x2300; } const s = unpack(b, d + 4); q += size;
    let k = w * h >> 6; const mode = (x, y) => s[(x >> 4) + (w >> 4) * (y >> 2)] >> (x >> 1 & 6) & 3; // squares of 4x4: 0 = 16 dots, 2 = one colour, else as before
    for (let y = 0; y < h; y += 4) for (let x = 0; x < w; x += 4) { const m = mode(x, y); if (m === 0 || m === 2) for (let j = 0; j < 4; j++) for (let l = 0; l < 4; l++) { const at = (y + j) * w + x + l; pic[at] = old[at] = m ? s[k] : s[k++]; } if (m === 2) k++; }
    for (let y = 4; y < h - 4; y += 4) for (let x = 4; x < w - 4; x += 4) if (mode(x, y) === 2) for (let j = 0; j < 4; j++) for (let l = 0; l < 4; l++) { if (++o > 46) o = 0; const at = (y + j) * w + x + l, c = old[at + off[o]]; if (near[pic[at] * 32 + (c >> 3)] >> (c & 7) & 1) pic[at] = c; } // plain squares take dots of like colour from around them
    const rgb = Buffer.alloc(w * h * 3); for (let j = 0; j < pic.length; j++) pal.copy(rgb, j * 3, pic[j] * 3, pic[j] * 3 + 3); yield { rgb, sound: sound.subarray(second / fps * (i % fps), second / fps * (i % fps + 1)) };
  }
}

// ---- JPEG, baseline, no colour thinned out ----
const ZIG = [0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63];
const QUANT = [16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113, 92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99].map(v => Math.max(1, Math.floor((v * 12 + 50) / 100))); // quality 94
const DC = [[0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]], AC = [[0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d], [...Buffer.from('01020300041105122131410613516107227114328191a1082342b1c11552d1f02433627282090a161718191a25262728292a3435363738393a434445464748494a535455565758595a636465666768696a737475767778797a838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9fa', 'hex')]];
const codes = ([n, s]) => { const r = []; let c = 0, k = 0; n.forEach((m, l) => { while (m--) r[s[k++]] = [c++, l + 1]; c <<= 1; }); return r; }, DCC = codes(DC), ACC = codes(AC), COS = Float64Array.from({ length: 64 }, (_, i) => (i >> 3 ? 0.5 : Math.SQRT1_2 / 2) * Math.cos((2 * (i & 7) + 1) * (i >> 3) * Math.PI / 16));
const part = (m, ...d) => { const b = Buffer.concat(d.map(x => Buffer.from(x))), h = Buffer.from([0xff, m, 0, 0]); h.writeUInt16BE(b.length + 2, 2); return Buffer.concat([h, b]); };
function jpeg(rgb, w, h) {
  const out = Buffer.alloc(w * h * 4 + 4096); let n = Buffer.concat([Buffer.from([0xff, 0xd8]), part(0xe0, 'JFIF\0', [1, 1, 0, 0, 1, 0, 1, 0, 0]), part(0xdb, [0], ZIG.map(z => QUANT[z])), part(0xc0, [8, h >> 8, h & 255, w >> 8, w & 255, 3, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0]), part(0xc4, [0], ...DC), part(0xc4, [16], ...AC), part(0xda, [3, 1, 0, 2, 0, 3, 0, 0, 63, 0])]).copy(out), v = 0, c = 0;
  const put = ([x, l]) => { v = v << l | x; c += l; while (c > 7) { const b = v >> (c -= 8) & 255; out[n++] = b; if (b === 255) out[n++] = 0; } v &= (1 << c) - 1; }, num = (x, l) => l && put([x < 0 ? x + (1 << l) - 1 : x, l]), len = x => 32 - Math.clz32(Math.abs(x)), last = [0, 0, 0], s = new Float64Array(64), t = new Float64Array(64), z = new Int32Array(64);
  for (let y = 0; y < h; y += 8) for (let x = 0; x < w; x += 8) for (let k = 0; k < 3; k++) {
    for (let j = 0; j < 64; j++) { const p = (Math.min(h - 1, y + (j >> 3)) * w + Math.min(w - 1, x + (j & 7))) * 3, r = rgb[p], g = rgb[p + 1], b = rgb[p + 2]; s[j] = k === 0 ? 0.299 * r + 0.587 * g + 0.114 * b - 128 : k === 1 ? -0.168736 * r - 0.331264 * g + 0.5 * b : 0.5 * r - 0.418688 * g - 0.081312 * b; }
    for (let j = 0; j < 8; j++) for (let f = 0; f < 8; f++) { let a = 0; for (let i = 0; i < 8; i++) a += s[j * 8 + i] * COS[f * 8 + i]; t[j * 8 + f] = a; }
    for (let j = 0; j < 64; j++) { const at = ZIG[j], f = at >> 3; let a = 0; for (let i = 0; i < 8; i++) a += t[i * 8 + (at & 7)] * COS[f * 8 + i]; z[j] = Math.round(a / QUANT[at]); }
    const d = z[0] - last[k]; last[k] = z[0]; put(DCC[len(d)]); num(d, len(d)); let run = 0, end = 63; while (end && !z[end]) end--;
    for (let j = 1; j <= end; j++) { if (!z[j]) { run++; continue; } while (run > 15) { put(ACC[0xf0]); run -= 16; } const l = len(z[j]); put(ACC[run << 4 | l]); num(z[j], l); run = 0; } if (end < 63) put(ACC[0]);
  }
  put([127, 7]); out[n++] = 0xff; out[n++] = 0xd9; return Buffer.from(out.subarray(0, n));
}

// ---- AVI ----
const u32 = (...v) => { const b = Buffer.alloc(v.length * 4); v.forEach((x, i) => b.writeUInt32LE(x >>> 0, i * 4)); return b; }, u16 = (...v) => { const b = Buffer.alloc(v.length * 2); v.forEach((x, i) => b.writeUInt16LE(x, i * 2)); return b; }, id = s => Buffer.from(s, 'latin1');
const chunk = (n, ...d) => { const b = Buffer.concat(d); return Buffer.concat([id(n), u32(b.length), b, Buffer.alloc(b.length & 1)]); }, list = (n, ...d) => chunk('LIST', id(n), ...d);
function avi(b) {
  const it = pictures(b), { w, h, count, fps, ch, rate, bits } = it.next().value, one = ch * bits / 8, movi = [], index = []; let at = 4, big = 0, snd = 0; const add = (n, d) => { const c = chunk(n, d); index.push(id(n), u32(16, at, d.length)); at += c.length; movi.push(c); };
  for (const p of it) { const j = jpeg(p.rgb, w, h); big = Math.max(big, j.length); snd += p.sound.length; add('00dc', j); add('01wb', p.sound); }
  const head = list('hdrl', chunk('avih', u32(Math.round(1e6 / fps), big * fps + rate * one, 0, 0x110, count, 0, 2, big, w, h, 0, 0, 0, 0)),
    list('strl', chunk('strh', id('vidsMJPG'), u32(0, 0, 0, 1, fps, 0, count, big, 0xffffffff, 0), u16(0, 0, w, h)), chunk('strf', u32(40, w, h), u16(1, 24), id('MJPG'), u32(w * h * 3, 0, 0, 0, 0))),
    list('strl', chunk('strh', id('auds'), u32(0, 0, 0, 0, one, rate * one, 0, snd / one, rate * one, 0xffffffff, one), u16(0, 0, 0, 0)), chunk('strf', u16(1, ch), u32(rate, rate * one), u16(one, bits))));
  return chunk('RIFF', id('AVI '), head, list('movi', ...movi), chunk('idx1', ...index));
}

if (W.isMainThread) {
  const [,, img, dir] = process.argv; if (!dir) { console.error('node tools/films.js Hercules.img OUTPUT_FOLDER'); process.exit(1); } fs.mkdirSync(dir, { recursive: true }); const films = Object.entries(new Cd(img).films()).sort((a, b) => a[1][1] - b[1][1]); if (!films.length) throw Error('no films (DATA/*.ETV) on this CD');
  const next = w => { const f = films.pop(); if (!f) return w.terminate(); w.postMessage([f[0], f[1], path.join(dir, String(f[0]).padStart(2, '0') + '-' + (NAMES[f[0]] || 'film') + '.avi')]); }; // the longest first
  for (let i = Math.min(6, films.length); i--;) { const w = new W.Worker(__filename, { workerData: img }); w.on('message', m => { console.log(m); next(w); }); w.on('error', e => { console.error(e.message); process.exitCode = 1; }); next(w); }
} else { const cd = new Cd(W.workerData); W.parentPort.on('message', ([n, at, out]) => { if (fs.existsSync(out)) { W.parentPort.postMessage(out + ' is there already, left alone'); return; } const a = avi(cd.read(...at)); fs.writeFileSync(out, a); W.parentPort.postMessage(`${out}: ${(a.length / 1e6).toFixed(1)} MB`); }); }
