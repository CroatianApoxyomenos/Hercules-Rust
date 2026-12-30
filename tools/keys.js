// makes key files for the comparison. Recorded runs: node tools/keys.js run LEVEL out/x.key ; random keys from a random place: node tools/keys.js fuzz LEVEL SEED TICKS out/x.key [CHECKPOINT]
// file: level, difficulty, checkpoint, flags (1 = a start place follows, 2 = powers, health and sword charge given every 150 ticks: GIFTS=1, 4 = little health once the boss is beaten, 8 = all powers stay full: tools/bot.js), x, y, z (i32), then 16 bits per tick as in Keys::from_bits
const fs=require('fs'),z=require('zlib'),H=require('../js/herc.js'),[,,mode,l,a,b,c,cp]=process.argv;
const put=(f,l,d,cp,at,keys)=>{const o=Buffer.alloc(16+keys.length*2);o[0]=l;o[1]=d;o[2]=cp;o[3]=(at?1:0)|(process.env.GIFTS?2:0);(at||[0,0,0]).forEach((v,i)=>o.writeInt32LE(v,4+i*4));keys.forEach((k,i)=>o.writeUInt16LE(k,16+i*2));fs.writeFileSync(f,o)};
if(mode==='run'){const r=JSON.parse(fs.readFileSync(__dirname+'/../js/runs.json'));put(a,+l,0,0,null,[...z.inflateRawSync(Buffer.from(r[l],'base64')),...Array(80).fill(0)])}
else{let s=(+a*7919+1)&0x7fffffff;const R=m=>{s=(Math.imul(s,1103515245)+12345)&0x7fffffff;return Math.floor((s>>8)%65536/65536*m)};for(let i=0;i<9;i++)R(2);
 const m=new H.GameMap(new H.Archive(fs.readFileSync(__dirname+'/../payload/HERCULES.FS')).get('O:\\'+H.LEVELS[l]+'\\MAP_PSX.BIN')),P=m.areas[0].place,q=P.length?P[R(P.length)]:{x:500,y:500},at=+a%4&&+l<6?[q.x+R(200)-100,q.y-R(80),R(3)*128]:null,keys=[];let dir=0,act=0,hold=0;
 for(let i=0;i<+b;i++){if(--hold<0){hold=4+R(60);const d=R(10);dir=[2,2,2,2,1,1,4,8,0,2][d]|(R(6)?0:R(2)?4:8)}for(let n=0;n<8;n++){const w=[14,16,16,40,300,400,300,300][n],bit=16<<n;if(act&bit?!R(n===3?40:6):!R(w))act^=bit}keys.push(dir|act&~0x200)}
 put(c,+l,+a%3,+cp||(+a%7===6?1+R(3):0),at,keys)}
