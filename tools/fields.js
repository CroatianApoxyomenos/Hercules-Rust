// types that the fields of things, Hercules, the level and its state take while the recorded runs play
const fs=require('fs'),z=require('zlib'),H=require('../js/herc.js'),G=require('../js/engine.js'),P=require('../js/vortex.js'),D=__dirname+'/../payload/',l=+process.argv[2],B=['left','right','up','down','jump','punch','sword','charge'];
const ar=new H.Archive(fs.readFileSync(D+'HERCULES.FS')),t=new G.Tables(fs.readFileSync(D+'ENG1.DLL'));let s=12345;Math.random=()=>{s=(Math.imul(s,1103515245)+12345)&0x7fffffff;return(s>>8)%65536/65536};const T={};
const ty=v=>v===undefined?'undef':v===null?'null':typeof v==='number'?Number.isInteger(v)?'int':'frac':Array.isArray(v)?'['+[...new Set(v.map(ty))].join('/').slice(0,30)+']'+v.length:typeof v==='string'?"'"+v+"'":typeof v==='object'?v.constructor.name:typeof v;
const see=(k,o)=>{const m=T[k]=T[k]||{};for(const f in o){if(typeof o[f]==='function')continue;(m[f]=m[f]||new Set).size<12&&m[f].add(ty(o[f]))}};
const runs=JSON.parse(fs.readFileSync(__dirname+'/../js/runs.json')),g=new P.Play(ar,t,l),bytes=runs[l]?z.inflateRawSync(Buffer.from(runs[l],'base64')):Array.from({length:4000},(_,i)=>(i*7919>>5)%256);let q=0;
for(const c of bytes){const k={};B.forEach((n,j)=>{k[n]=c>>j&1;if(j>3)k[n+'Pressed']=k[n]&&!(q>>j&1)?1:0});q=c;g.update(k);see('PLAY',g);see('P',g.p);see('STAT',g.stat);for(const e of g.ents)see('ENT',e);for(const n of['hy','md','vt','tt','boss','coach','hit'])if(g[n])see(n,g[n])}
for(const k in T)console.log('## '+k+'\n'+Object.entries(T[k]).map(([f,s])=>f+':'+[...s].join('|')).sort().join('  '));
