#!/bin/bash
# plays key files with both versions, 8 at a time, and shows the first difference of each: tools/compare.sh FILES
one() { k=$1; b=${k%.key}; [ -s $b.js ] && [ $b.js -nt $k ] && [ -z "$(find js tools/trace.js -newer $b.js)" ] || node tools/trace.js $k > $b.js 2>&1; target/release/trace $k > $b.rs 2>&1
  n=$(cmp $b.js $b.rs 2>&1 | grep -o 'line [0-9]*' | cut -c6-); if [ -z "$n" ] && cmp -s $b.js $b.rs; then echo "same $(wc -l < $b.js) $k"; else echo "DIFF at ${n:-end} of $(wc -l < $b.js) $k"; [ -n "$n" ] && { sed -n ${n}p $b.js | cut -c1-330; sed -n ${n},$((n+1))p $b.rs | cut -c1-330; }; fi; }
export -f one; printf '%s\n' "$@" | xargs -P ${P:-8} -I{} bash -c 'one {}'
