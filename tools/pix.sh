#!/bin/bash
# where the pictures of one tick differ: tools/pix.sh FILE TICK
export NEAR=1; node tools/trace.js $1 $2 out/p.js.px >/dev/null & target/release/trace $1 $2 out/p.rs.px >/dev/null; wait
node -e 'const f=require("fs"),a=f.readFileSync("out/p.js.px"),b=f.readFileSync("out/p.rs.px"),n=a.length/76800;let c=0,r=[999,999,0,0],s=[];for(let i=0;i<a.length;i++)if(a[i]!==b[i]){c++;const q=i/n|0,x=q%320,y=q/320|0;r=[Math.min(r[0],x),Math.min(r[1],y),Math.max(r[2],x),Math.max(r[3],y)];if(s.length<12)s.push([x,y,a[i],b[i]].join("/"))}console.log(a.length,b.length,"differ",c,"box",r.join(),"x/y/js/rs",s.join(" "))'
