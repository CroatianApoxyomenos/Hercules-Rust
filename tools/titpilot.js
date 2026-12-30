// the pilot of titbot.js: flies nine short paths ahead in mind, takes the one that keeps clear of what hurts and gets nearest to its goal; returns the keys for this tick
const F = 65536, HURT = new Set([50, 61, 65, 82, 83, 87, 91, 92, 93]), last = new WeakMap(), O = { n: 16, hit: 60, pad: 12, goal: 1, foeX: 90, lo: 25, hi: 105, dy: 40, lead: 5, spyX: 50, ...JSON.parse(process.env.PILOT || "{}") };
module.exports.steer = (g, t) => {
  const p = g.p, T = g.tt, x = p.x / F, y = p.y / F, k = { left: 0, right: 0, up: 0, down: 0 }; if (p.state === 'dead') return k;
  const bad = [], me = [-28, -28, -14, 26, 26, 14];
  for (const e of g.ents) {
    if (e.gone || !HURT.has(e.type) || e.st === 0x23 || e.sx !== undefined) continue; const o = last.get(e), dx = o && o.t === t - 1 ? e.x - o.x : 0, dy = o && o.t === t - 1 ? e.y - o.y : 0, dz = o && o.t === t - 1 ? e.z - o.z : 0; last.set(e, { x: e.x, y: e.y, z: e.z, t });
    if (Math.abs(e.x - x) > 340 || Math.abs(e.y - y) > 300) continue; const b = g.box(e); if (b) bad.push({ e, b, dx, dy, dz, soft: e.type === 93 && e.st !== 0x22 }); // the spy only hurts in its dive
  }
  const foe = bad.filter(q => (q.soft || q.e.type === 92) && Math.abs(q.e.z + q.dz * 8 - p.z) < 60 && q.e.x > x - 10 && q.e.x < x + 260).sort((a, b) => a.e.x - b.e.x)[0];
  const good = g.ents.filter(e => !e.gone && (e.pick !== undefined || e.check !== undefined || e.type === 69 || e.type >= 44 && e.type <= 48 && e.st === 0x35) && e.x > x - 40 && e.x < x + 240).sort((a, b) => a.x - b.x)[0];
  let ax = T.x - 60, ay = (g.curve(0, x) + g.curve(1, x) - 64) / 2; if (foe) { ay = foe.e.y + foe.dy * 6 + 10; ax = foe.soft ? foe.e.x - O.spyX : Math.min(ax, foe.e.x - O.foeX); } if (good && !(foe && foe.soft) && !(foe && foe.e.x - x < 110)) { ax = Math.max(T.x - 100, Math.min(T.x + 130, good.x)); ay = good.y + 12; }
  let best = 1e9, pick = [0, 0];
  for (const h of [0, -1, 1]) for (const v of [0, -1, 1]) {
    let vx = p.vx / F, vy = p.vy / F, X = x, Y = y, cost = 0;
    for (let n = 1; n <= O.n; n++) {
      if (v > 0 && vy < 7.5) vy += 2; if (v < 0 && vy > -7.5) vy -= 2; if (vy < 0 ? v >= 0 : v <= 0) vy = Math.sign(vy) * Math.max(0, Math.abs(vy) - 1);
      if (h > 0 && vx < T.speed + 7.5) vx += 2; if (h < 0 && vx > T.speed - 7.5) vx -= 2; if (vx > T.speed ? h <= 0 : h >= 0) vx = vx > T.speed ? Math.max(T.speed, vx - 1) : Math.min(T.speed, vx + 1);
      X = Math.max(T.x + T.speed * n - 112, Math.min(T.x + T.speed * n + 160, X + vx)); Y = Math.max(g.curve(0, X), Math.min(g.curve(1, X) - 64, Y + vy));
      for (const q of bad) { if (q.soft) continue; const b = q.b, o = O.pad; if (X + me[3] + o > b[0] + q.dx * n && X + me[0] - o < b[3] + q.dx * n && Y + me[4] + o > b[1] + q.dy * n && Y + me[1] - o < b[4] + q.dy * n && p.z + me[5] > b[2] + q.dz * n - 8 && p.z + me[2] < b[5] + q.dz * n + 8) cost += O.hit * (O.n + 4 - n) / O.n; }
      if (n === 8 || n === O.n && !(foe && foe.soft)) cost += (Math.abs(X - ax - T.speed * n) * .4 + Math.abs(Y - ay)) * O.goal / 8;
    }
    if (cost < best) { best = cost; pick = [h, v]; }
  }
  if (pick[0]) k[pick[0] > 0 ? 'right' : 'left'] = 1; if (pick[1]) k[pick[1] > 0 ? 'down' : 'up'] = 1;
  if (good && good.type === 69 && !T.speed) k.right = 1; // over the step before Zeus
  if (p.weapon === 0) k.sword = +bad.some(q => { if (q.e.type === 93 && !q.soft) return false; const d = q.e.x + (q.dx - T.speed) * O.lead - x, h = q.e.y + q.dy * O.lead - y; return d > O.lo && d < O.hi && Math.abs(h) < O.dy && Math.abs(q.e.z + q.dz * O.lead - p.z) < 60; }) && p.state === 'fly' ? 1 : 0;
  else if (foe) k.sword = 1; const w = [1, 2].find(i => g.stat.ammo[i]); if (foe && w && p.weapon !== w && !(t % 4)) k.weapon = 1; return k;
};
