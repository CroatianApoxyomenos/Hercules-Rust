// node extract.js HERCULES.FS OUTDIR   writes every archive file, plus PNG (sprites, map textures, screens) and WAV versions
const fs = require('fs'), P = require('path'), H = require('./herc.js'), names = require('./names.json');
const T = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; });
const crc = b => { let c = ~0; for (const x of b) c = T[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0; };
function png(w, h, px, rgb, clear) { // 8-bit palette image; clear = colour 0 transparent
  const raw = Buffer.alloc((w + 1) * h); for (let y = 0; y < h; y++) raw.set(px.subarray(y * w, y * w + w), y * (w + 1) + 1);
  const ch = (t, d) => { const b = Buffer.concat([Buffer.alloc(4), Buffer.from(t), d, Buffer.alloc(4)]); b.writeUInt32BE(d.length, 0); b.writeUInt32BE(crc(b.subarray(4, -4)), b.length - 4); return b; };
  const i = Buffer.alloc(13); i.writeUInt32BE(w, 0); i.writeUInt32BE(h, 4); i[8] = 8; i[9] = 3;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), ch('IHDR', i), ch('PLTE', Buffer.from(rgb)), ...(clear ? [ch('tRNS', Buffer.from([0]))] : []), ch('IDAT', require('zlib').deflateSync(raw, { level: 3 })), ch('IEND', Buffer.alloc(0))]);
}
function wav({ rate, pcm }) { const b = Buffer.alloc(44 + pcm.length * 2); b.write('RIFF', 0); b.writeUInt32LE(b.length - 8, 4); b.write('WAVEfmt ', 8); b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(1, 22); b.writeUInt32LE(rate, 24); b.writeUInt32LE(rate * 2, 28); b.writeUInt16LE(2, 32); b.writeUInt16LE(16, 34); b.write('data', 36); b.writeUInt32LE(pcm.length * 2, 40); Buffer.from(pcm.buffer).copy(b, 44); return b; }
function sheet(bank) { // all frames of a bank on a grid, each cell centred on the sprite's anchor
  let x0 = 0, y0 = 0, x1 = 1, y1 = 1; const fr = []; for (let i = 1; i <= bank.count; i++) { const f = bank.frame(i); if (!f) continue; fr.push(f); for (const t of f.tiles) { x0 = Math.min(x0, t.x); y0 = Math.min(y0, t.y); x1 = Math.max(x1, t.x + t.w); y1 = Math.max(y1, t.y + t.h); } }
  if (!fr.length) return null; const cw = x1 - x0, chh = y1 - y0, cols = Math.max(1, Math.min(fr.length, Math.floor(2048 / cw))), w = cols * cw, h = Math.ceil(fr.length / cols) * chh, px = new Uint8Array(w * h);
  fr.forEach((f, n) => { const X = (n % cols) * cw - x0, Y = Math.floor(n / cols) * chh - y0; for (const t of f.tiles) if (t.tex) for (let y = 0; y < t.h; y++) for (let x = 0; x < t.w; x++) { const c = t.tex.px[(y + t.v) * t.tex.w + x + t.u]; if (c) px[(Y + t.y + y) * w + X + t.x + x] = c; } }); return { w, h, px };
}
module.exports = { sheet, wav, png };
if (require.main === module) {
  const [src, out] = process.argv.slice(2); if (!src || !out) { console.error('Usage: node extract.js HERCULES.FS OUTDIR'); process.exit(1); }
  const ar = new H.Archive(fs.readFileSync(src)), pal = new H.Palette(ar.get('O:\\FOREST\\MAP_PSX.CIF')), count = {}, failed = []; // sprites use colours shared by all levels
  ar.files.forEach((u8, i) => {
    const rel = names[i] ? names[i].replace(/^M:\\/, '').split('\\').join('/') : `unnamed/${i}.bin`, f = P.join(out, rel), save = (n, b) => fs.writeFileSync(n, b), done = k => count[k] = (count[k] || 0) + 1;
    fs.mkdirSync(P.dirname(f), { recursive: true }); save(f, u8); done('files');
    try {
      if (/\.ESF$/.test(rel)) { save(f + '.wav', wav(H.decodeSound(u8))); done('sounds'); }
      else if (/ANIMPSX\.BIN$/.test(rel) && u8.length > 8) { const s = sheet(new H.Bank(u8)); if (s) { save(f + '.png', png(s.w, s.h, s.px, pal.rgb, true)); done('sprite sheets'); } }
      else if (/\.TGA$/.test(rel) && u8.length === 82706) { const c = Buffer.alloc(768); for (let k = 0; k < 256; k++) for (let j = 0; j < 3; j++) c[k * 3 + j] = u8[0x12 + k * 3 + 2 - j]; save(f + '.png', png(320, 256, u8.subarray(0x312), c)); done('screens'); }
      else if (/MAP_PSX\.BIN$/.test(rel) && Buffer.from(u8.subarray(0, 4)).toString() === 'i2.5') { const m = new H.GameMap(u8), c = new H.Palette(ar.get(names[i].replace(/BIN$/, 'CIF'))).rgb, o = m.v.getUint32(0x14, true) + 0x14; save(f + '.png', png(1536, 512, u8.subarray(o & ~3, (o & ~3) + 1536 * 512), c)); done('level textures'); }
      else if (/MAP_PSX\.BIN$/.test(rel) && Buffer.from(u8.subarray(0, 4)).toString() === 'i1.a') { const v = new DataView(u8.buffer, u8.byteOffset, u8.byteLength), c = new H.Palette(ar.get(names[i].replace(/BIN$/, 'CIF'))).rgb; for (const [k, w, h, ext] of [[0x18, 1536, 512, ''], [0x1c, 512, 256, '.2']]) { const o = k + v.getUint32(k, true) & ~3; save(f + ext + '.png', png(w, h, u8.subarray(o, o + w * h), c)); } done('level textures'); }
    } catch (e) { failed.push(rel + ': ' + e.message); }
  });
  console.log(count, failed.length ? failed : 'no failures');
}
