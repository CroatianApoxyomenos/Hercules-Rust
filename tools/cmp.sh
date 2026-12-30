#!/bin/sh
# the renderer against the JavaScript version, all levels: sh tools/cmp.sh [COUNT]
n=${1:-1500}; mkdir -p out
for l in 1 3 5 6 7 9 11; do (node tools/scene.js $l $n > out/j$l 2>out/je$l; target/release/scene $l $n > out/r$l 2>out/re$l; echo "level $l: js $(wc -l <out/j$l) rust $(wc -l <out/r$l) different $(diff out/j$l out/r$l | grep -c '^<') $(head -c 300 out/je$l) $(tail -2 out/re$l | cut -c1-200)") & done; wait
