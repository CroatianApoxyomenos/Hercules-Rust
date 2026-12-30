#!/bin/sh
# menus and sound against the JavaScript version: sh tools/menucmp.sh NAME... (walks) or sh tools/menucmp.sh -r FROM TO [TICKS] (random keys). 6 at once
one() { rm -f out/$1.in out/$1.js out/$1.rs; node tools/menutrace.js $1 $2 $3 2>out/$1.err; c=$?; [ $c = 0 ] && [ -s out/$1.js ] || { echo "$1: FAILED, node ended with $c and no output"; return; }; target/release/menutrace < out/$1.in > out/$1.rs 2>>out/$1.err; echo "$1: js $(wc -l <out/$1.js) rust $(wc -l <out/$1.rs) different $(diff out/$1.js out/$1.rs | grep -c '^<') $(head -c 300 out/$1.err)"; }
mkdir -p out; n=0; go() { one "$@" & n=$((n+1)); [ $((n%6)) = 0 ] && wait; }
if [ "$1" = -r ]; then i=$2; while [ $i -le $3 ]; do go r$i $i $4; i=$((i+1)); done; else for w in "$@"; do go $w; done; fi; wait
