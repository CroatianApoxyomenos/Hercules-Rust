// lets a simple player fight a boss (levels 6, 7, 11) with the JavaScript version and writes its keys for tools/trace.js: node tools/bot.js LEVEL SEED TICKS out/x.key [FLAGS]
// Same start and random numbers as trace.js; the seed gives the difficulty (seed % 3) and how the player waits, aims and errs. FLAGS: 4 and 8 as in keys.js, 32 = restless, runs to and fro, 16 (with 8) = always in the armour that nothing hurts.
const fs=require('fs'),H=require('../js/herc.js'),G=require('../js/engine.js'),{Play}=require('../js/vortex.js'),D=__dirname+'/../payload/',[,,l,seed,max,file,flags=0]=process.argv,hard=+seed%3;
let s=12345,z=(+seed*7919+1)&0x7fffffff;Math.random=()=>{s=(Math.imul(s,1103515245)+12345)&0x7fffffff;return(s>>8)%65536/65536};const R=m=>{z=(Math.imul(z,1103515245)+12345)&0x7fffffff;return Math.floor((z>>8)%65536/65536*m)};for(let i=0;i<9;i++)R(2);
const g=new Play(new H.Archive(fs.readFileSync(D+'HERCULES.FS')),new G.Tables(fs.readFileSync(D+'ENG1.DLL')),+l,hard),N=['left','right','up','down','jump','punch','sword','charge','weapon','start','prev','next'];g.stat.lives=9;
const idle=R(60),gap=80+R(20),when=32+R(5),err=[0,0,40,15][R(4)],fist=R(3)===0,keys=[],log=[];let sw=0,was=0,over=0,last=-1,deaths=0;
const bot={
 6(k,x){const h=g.hy,a=h.necks.filter(n=>n&&n.st===4&&n.t<0x38).sort((p,q)=>q.t-p.t)[0]; // stand to the right of the bite, strike as the neck comes down
  if(a){const d=x-a.aim;if(a.t<27&&Math.abs(d-gap)>8)k[d<gap?'right':'left']=1;else if(!g.p.left&&a.t<when)k.left=1;else if(a.t>=when&&a.t<0x34&&!sw){k[fist?'punch':'sword']=1;sw=14}}
  else{const n=h.necks.filter(n=>n&&n.st===3);if(n.length&&!n.some(n=>g.inReach(n)))k[x<(n[0].x0+n[0].x1)/2?'right':'left']=1}},
 7(k,x){const M=g.md,by=(a,b)=>Math.abs(a.x-x)-Math.abs(b.x-x),q=M.posts.filter(q=>q.st<7).sort(by)[0],foe=g.ents.filter(e=>e.ai==='bones'&&!e.gone).sort(by)[0],food=g.stat.health<90&&!M.beams&&g.ents.filter(e=>e.item===0x13&&!e.gone&&Math.abs(e.x-x)<160).sort(by)[0]; // stand before a pillar, then before its mirror
  if(foe&&Math.abs(foe.x-x)<110&&!(M.beams&&q&&Math.abs(q.x-x)>12)){const l=foe.x<x;if(!!g.p.left!==l)k[l?'left':'right']=1;else if(!sw){k[fist&&R(2)?'punch':'sword']=1;sw=12}}
  else{const to=food||q;if(to&&Math.abs(to.x-x)>12)k[to.x<x?'left':'right']=1;else if(g.ents.some(e=>e.ai==='snakes'&&e.st&&Math.abs(e.x-x)<130))k[R(2)?'jump':'down']=1}},
 11(k,x,y){const p=g.p,L=g.vt.lord,dx=L.x-x,dy=L.y-y,air=['jump','fall'].includes(p.state),a=Math.abs(dx);if(g.vt.won)return;if(a>60||(dx<0)!==!!p.left)k[dx>0?'right':'left']=1; // walk to Hades and hit him
  if(a<200&&dy<-60&&!air&&!(was>>4&1)||air&&p.vy<0&&dy<-30)k.jump=1;if(a<100&&Math.abs(dy)<110&&!(was>>6&1))k.sword=1;if(fist&&a>150&&R(30)===0)k.weapon=1}}[l];
for(let t=0;t<+max&&over<40;t++){const k={};if(g.stat.over)over++;if(t>=idle&&!g.stat.over){bot(k,g.p.x>>16,g.p.y>>16);if(sw)sw--;if(flags&32&&g.level===7&&t%900<600){for(const n of N)k[n]=0;k[t%120<60?'left':'right']=1;if(t%37<9)k.jump=1}if(flags&8){if(flags&16?g.p.weapon!==4:!g.p.weapon||!R(200))k.weapon=was>>8&1?0:1;if(!R(60))k.sword=1}if(err&&!R(err))k[N[R(9)]]=1}
 const b=N.reduce((v,n,j)=>v|(k[n]?1<<j:0),0);N.forEach((n,j)=>{k[n]=b>>j&1;k[n+'Pressed']=b&~was&1<<j?1:0});was=b;keys.push(b);if(flags&8)g.stat.ammo.fill(99,1);if(flags&4&&g.saved&&g.stat.health>5)g.stat.health=5;g.update(k);g.draw();g.sounds=[];g.speech=0;g.fade=0;
 const n=+l===6?g.hy.heads:+l===7?g.md.hits:g.vt.lord.hp;if(n!==last){last=n;log.push(n)}if(g.stat.deaths!==deaths){deaths=g.stat.deaths;log.push('dead')}}
const o=Buffer.alloc(16+keys.length*2);o[0]=+l;o[1]=hard;o[3]=flags&12;keys.forEach((b,i)=>o.writeUInt16LE(b,16+i*2));fs.writeFileSync(file,o);
console.log(file,'difficulty',hard,'ticks',keys.length,g.stat.over||'not over','lives',g.stat.lives,log.slice(-14).join(' '));
