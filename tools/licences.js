// Writes THIRD-PARTY-LICENSES.txt: the licence texts of all libraries in the Windows program.  node tools/licences.js
const fs = require('fs'), path = require('path'), { execFileSync } = require('child_process');
const meta = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', 'x86_64-pc-windows-gnu'], { maxBuffer: 1 << 28 }));
const texts = new Map(), list = []; // text -> libraries that carry it
for (const p of meta.packages.filter(p => p.source).sort((a, b) => a.name.localeCompare(b.name))) {
  const name = `${p.name} ${p.version}`, dir = path.dirname(p.manifest_path), files = fs.readdirSync(dir).filter(f => /^(licen[cs]e|copying|copyright|notice)/i.test(f) && fs.statSync(path.join(dir, f)).isFile());
  list.push(`${name}: ${p.license}${p.repository ? `, ${p.repository}` : ''}${files.length ? '' : `\n    (its package holds no licence text; authors: ${p.authors.map(a => a.replace(/ *<.*>/, '')).join(', ') || 'see its repository'})`}`);
  for (const f of files) { const t = fs.readFileSync(path.join(dir, f), 'utf8').replace(/\r/g, '').trim(); texts.set(t, [...(texts.get(t) || []), `${name} (${f})`]); }
}
if (!list.length || !texts.size) throw Error('no libraries found');
const line = '='.repeat(78);
fs.writeFileSync(path.join(__dirname, '../THIRD-PARTY-LICENSES.txt'), `Libraries in hercules.exe\n\n${list.join('\n')}\n\nThe texts they come with follow. Where a library may be used under one of several\nlicences, any of them applies. Libraries without a text of their own are under the\nstandard MIT and Apache 2.0 texts found below.\n\n${[...texts].map(([t, n]) => `${line}\n${n.join('\n')}\n${line}\n\n${t}\n`).join('\n')}`);
console.log(`${list.length} libraries, ${texts.size} texts`);
