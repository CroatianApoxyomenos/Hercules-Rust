#!/bin/bash
# lists the shapes drawn over one spot in both versions: tools/spot.sh FILE TICK X Y. Changes js/herc.js and src/render.rs for a moment and puts them back
export NEAR=1; cp js/herc.js out/herc.bak; cp src/render.rs out/render.bak; L=$(grep -n 'let y = PY\[t\]; if (y1 - y' js/herc.js | cut -d: -f1); R=$(grep -n 'let (top, end) = (top as i64' src/render.rs | cut -d: -f1)
sed -i "${L}s/\$/ if (global.LOGP \&\& x0 <= $3 \&\& x1 > $3 \&\& PY[t] <= $4 \&\& y1 > $4) console.error(JSON.stringify([P.map(p => p.slice(0, 2).map(Math.floor)), U, bl, fog, light]));/" js/herc.js
sed -i "${R}s/\$/ if std::env::var(\"LOGP\").is_ok() \&\& x0 <= $3 \&\& x1 > $3 \&\& y[t] <= $4 \&\& y1 > $4 { eprintln!(\"{p:?} {uv:?} {mix} {fog} {light}\"); }/" src/render.rs
sed 's/const px=g.draw();if(i===want/global.LOGP=i===want;const px=g.draw();if(i===want/' tools/trace.js > tools/trace_log.js; cargo build --release 2>&1 | grep -E "^error" -A8
node tools/trace_log.js $1 $2 2>out/l.js >/dev/null & LOGP=1 target/release/trace $1 $2 2>out/l.rs >/dev/null & wait; cp out/herc.bak js/herc.js; cp out/render.bak src/render.rs; rm tools/trace_log.js
echo JS; cat out/l.js; echo RS; tail -$(($(wc -l < out/l.js)+2)) out/l.rs
