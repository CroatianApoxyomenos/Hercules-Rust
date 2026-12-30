#!/bin/sh
# the running levels against the JavaScript version, each line of stdin = LEVEL DIFFICULTY SEED TICKS FLAGS CHECKPOINT [KEYS], eight at a time: sh tools/cmprun.sh <list
mkdir -p out; one() { n=$(echo "$*" | tr ' /' '__'); node tools/runtrace.js "$@" >out/J$n 2>out/je$n; target/release/runtrace "$@" >out/R$n 2>out/re$n; a=$(wc -l <out/J$n); b=$(wc -l <out/R$n); if cmp -s out/J$n out/R$n && [ ! -s out/je$n ] && [ ! -s out/re$n ]; then echo "same $a : $*"; rm -f out/J$n out/R$n out/je$n out/re$n; else echo "DIFFERENT $a $b first $(cmp out/J$n out/R$n 2>&1 | sed 's/.*line //') : $* $(head -c 200 out/je$n) $(head -c 300 out/re$n)"; fi; }
if [ $# -gt 0 ]; then one "$@"; else xargs -P 8 -L 1 sh "$0"; fi
