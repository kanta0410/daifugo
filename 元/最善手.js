(()=>{
const WB=/*wasm*/"",ACC=/*検査*/null;
const $=s=>document.querySelector(s),root=$("#bt"),RK="3 4 5 6 7 8 9 10 J Q K A 2 Jo".split(" "),SU="♠♥♦♣",WHO=["","次の人","向かい","前の人"];
const RU=[["8切り",1],["しばり",1],["11バック",1],["スペ3返し",1],["7渡し",1],["10捨て",1],["反則上がり",1],["革命",1]];
const rk=i=>i>51?13:i>>2,bits=a=>a.reduce((x,i)=>x|1n<<BigInt(i),0n),red=s=>s==1||s==2;
/* hand・field.c は [札の番号, マークを知っているか]。番号 = 数字×4+マーク、52と53がジョーカー */
const fresh=ru=>({hand:[],field:{c:[],prev:[],base:null,mine:false},seen:[],known:[],lock:0,lk:false,rev:false,back:false,cnt:null,out:[0,0,0,0],pas:[0,0,0,0],last:0,mePas:false,mode:"hand",give:null,other:false,done:"",ru:ru||RU.map(r=>r[1]).concat(2)});
let S=fresh(),H=[],suit=-1,ten=false,sel=0,res=null,job=0,msg="";
try{const t=JSON.parse(localStorage.getItem("saizen1"));if(t&&t.hand&&t.ru)S=t}catch(e){}
const save=()=>{try{localStorage.setItem("saizen1",JSON.stringify(S))}catch(e){}};
const act=f=>{H.push(JSON.stringify(S));if(H.length>200)H.shift();msg="";sel=0;f();save();draw();think()};
const ids=()=>S.hand.map(x=>x[0]),fids=()=>S.field.c.map(x=>x[0]);
const busy=()=>new Set([...ids(),...fids(),...S.seen,...S.known]);
const deckN=()=>52+S.ru[8],auto=r=>[0,1,2,3].map(k=>(r*3+1+k)%4).sort((a,b)=>r?0:(a==0)-(b==0));
const err=t=>{S=JSON.parse(H.pop());msg=t};
const pop=x=>x?(x&1)+pop(x>>1):0,need=()=>S.lk&&pop(S.lock)<Math.max(1,Math.min(4,S.field.c.length));
/* 数字(とマーク)から、空いている札を1枚選ぶ */
function take(r,s,from){
 if(r==13){for(let i=52;i<52+S.ru[8];i++)if(!busy().has(i))return i;const k=from&&S.known.find(i=>i>51);if(k!=null&&k!==false){S.known=S.known.filter(i=>i!=k);return k}return -1}
 if(from){const k=S.known.find(i=>rk(i)==r&&(s<0||i%4==s));if(k!=null){S.known=S.known.filter(i=>i!=k);return k}}
 const b=busy();
 if(s<0){const f=auto(r).find(k=>!b.has(r*4+k));return f==null?-1:r*4+f}
 const id=r*4+s;if(!b.has(id))return id;
 const own=S.hand.concat(S.field.c).find(x=>x[0]==id&&!x[1]),f=auto(r).find(k=>!b.has(r*4+k));
 if(f==null)return -1;if(own){own[0]=r*4+f;return id}
 const q=S.seen.indexOf(id);if(q>=0){S.seen[q]=r*4+f;return id}return -1}
/* しばり中: マークを聞いていない手札は、しばりのマークではない物として扱う */
function unlock(){if(!S.lock)return;for(const x of S.hand)if(!x[1]&&x[0]<52&&S.lock>>x[0]%4&1){const r=rk(x[0]),b=busy(),f=[0,1,2,3].find(k=>!(S.lock>>k&1)&&!b.has(r*4+k));if(f!=null)x[0]=r*4+f}}
/* 場の札から、革命・11バック・しばりを計算し直す */
function effects(){const F=S.field,b=F.base,c=F.c;if(!b)return;const r=(c.find(x=>x[0]<52)||[52])[0];
 S.rev=b.rev!=(S.ru[7]&&c.length>=4);S.back=b.back!=(S.ru[2]&&rk(r)==8);S.lk=b.lk;S.lock=b.lock;
 const m=a=>a.map(x=>x[0]%4).sort().join(""),p=F.prev,all=a=>a.every(x=>x[1]&&x[0]<52);
 if(S.ru[1]&&!b.lk&&c.length&&c.length==p.length&&all(c)&&all(p)&&m(c)==m(p)){S.lk=true;S.lock=c.reduce((x,y)=>x|1<<y[0]%4,0)}unlock()}
const base=()=>({rev:S.rev,back:S.back,lk:S.lk,lock:S.lock});
function flush(){S.seen.push(...fids());S.field={c:[],prev:[],base:null,mine:false};S.back=false;S.lk=false;S.lock=0;S.pas=[0,0,0,0];S.mePas=false;S.last=0;S.give=null;S.other=false}
const next=()=>[1,2,3].find(q=>!S.out[q])||1;
/* だれが出したかの見当。違う時は「相手の残り枚数」で直せる */
function guess(){let q=S.field.mine||!S.last?0:S.last;for(let k=0;k<4;k++){q=(q+1)%4;if(q==0){if(!S.mePas&&S.last&&!S.field.mine)S.mePas=true;continue}if(!S.out[q]&&!S.pas[q])return q}return next()}
function put(r){
 const s=r==13?-1:suit;
 if(S.done)return;
 if(S.give){const x=pickHand(r,s);x?act(()=>handOver(x[0])):(msg="その札は手札にありません。",draw());return}
 act(()=>{
  if(S.mode=="hand"&&S.other){const x=S.hand.find(y=>rk(y[0])==r&&!S.pick.includes(y[0])&&(s<0||y[0]%4==s));if(!x)return err("その札は手札にありません。");S.pick.push(x[0]);return}
  if(S.mode!="field"){const i=take(r,s);if(i<0)return err(RK[r]+" はもう全部入っています。");S.mode=="hand"?S.hand.push([i,s>=0||r==13]):S.seen.push(i);if(S.mode=="hand")unlock();return}
  const F=S.field,n=F.c.length,fr=(F.c.find(x=>x[0]<52)||[52])[0];
  const full=F.prev.length&&n==F.prev.length,isNew=n&&(F.mine||!(r<13&&fr<52&&rk(fr)==r||!full&&(r==13||fr>51&&r!=0)));
  if(!n||isNew){const q=S.mePas||F.mine||S.last?guess():0;const f0={c:[],prev:F.c,base:base(),mine:false};S.seen.push(...fids());S.field=f0;S.last=q}
  const i=take(r,s,S.last==0||S.last==next());if(i<0)return err(RK[r]+" はもう全部入っています。");
  S.field.c.push([i,s>=0||r==13]);if(S.cnt&&S.last)S.cnt[S.last]=Math.max(0,S.cnt[S.last]-1);if(S.field.prev.length&&S.field.c.length>S.field.prev.length)Object.assign(S.field,{prev:[],base:{...S.field.base,back:false,lk:false,lock:0}});effects()});
 if(S.mode!="hand"||matchMedia("(pointer:fine)").matches)suit=-1;drawPad()}
const pickHand=(r,s)=>S.hand.find(x=>rk(x[0])==r&&(s<0||x[0]%4==s));
const lone=a=>a.length==1&&a[0]==0;
const foul=(a,rev)=>S.ru[6]&&(a.some(i=>i>51||S.ru[0]&&rk(i)==5||rk(i)==(rev?0:12))||S.ru[3]&&lone(a));
/* 自分が a(札の番号)を出した */
function play(a){act(()=>{
 const cs=S.hand.filter(x=>a.includes(x[0])),prev=S.field.c,sp=S.ru[3]&&prev.length==1&&prev[0][0]>51&&lone(a),fl=foul(a,S.rev),r=rk(a.find(i=>i<52)??52);
 S.hand=S.hand.filter(x=>!a.includes(x[0]));S.seen.push(...fids());S.field={c:cs,prev,base:base(),mine:true};S.last=0;S.other=false;S.mode="field";effects();
 if(!S.hand.length){S.done=fl?"foul":"win";return}
 if(r==4&&S.ru[4]||r==7&&S.ru[5]){S.give={k:r==4?1:2,left:a.length,fl};return}
 if(r==5&&S.ru[0]||sp)flush()})}
function handOver(i){const g=S.give;S.hand=S.hand.filter(x=>x[0]!=i);if(g.k==1){S.known.push(i);if(S.cnt)S.cnt[next()]++}else S.seen.push(i);if(--g.left<=0||!S.hand.length)S.give=null;if(!S.hand.length)S.done=g.fl?"foul":"win"}
function flags(k){act(()=>{const b=S.field.base;if(k=="lk"){S.lk=!S.lk;S.lock=0;if(S.lk){const c=S.field.c.filter(x=>x[0]<52);if(c.length&&c.every(x=>x[1]))S.lock=c.reduce((x,y)=>x|1<<y[0]%4,0)}if(b){b.lk=S.lk;b.lock=S.lock}unlock()}else{S[k]=!S[k];if(b)b[k]=!b[k]}})}
const est=()=>{const o=S.out[1]|S.out[2]<<1|S.out[3]<<2,e=W?W.est3(S.hand.length,S.seen.length+fids().length+(2-S.ru[8]),o):0;return[0,e&255,e>>8&255,e>>16&255]};
function counts(){const room=54-(2-S.ru[8])-S.hand.length-S.seen.length-fids().length,c=S.cnt?S.cnt.map((x,q)=>S.out[q]?0:Math.max(1,x)):est();if(S.known.length)c[next()]=Math.max(c[next()],S.known.length);let t=c[1]+c[2]+c[3];while(t>room&&t>0){const k=c.indexOf(Math.max(c[1],c[2],c[3]),1);c[k]--;t--}return c}

/* ---- 計算。使えれば裏の計算係を何人か、だめならこの画面の中で少しずつ ---- */
let W=null,pool=[],bytes=null;
const wsrc=`let E;onmessage=async e=>{const d=e.data;if(d.b){E=(await WebAssembly.instantiate(d.b,{})).instance.exports;postMessage({up:1});return}
if(d.a){d.a[16]=d.seed;d.k=E.begin(...d.a)}if(d.keep!=null)E.keep(d.keep);const t=performance.now();let p,n=0;do{p=E.step(d.w);n+=d.w}while(performance.now()-t<d.ms);const k=new Float64Array(E.memory.buffer,p,1)[0];postMessage({q:d.q,o:new Float64Array(E.memory.buffer,p,2+k*5+k*k).slice()})}`;
async function boot(){bytes=Uint8Array.from(atob(WB),c=>c.charCodeAt(0));W=(await WebAssembly.instantiate(bytes,{})).instance.exports;
 try{const u=URL.createObjectURL(new Blob([wsrc],{type:"text/javascript"})),n=Math.max(1,Math.min(4,(navigator.hardwareConcurrency||2)-1));
  for(let i=0;i<n;i++){const w=new Worker(u);w.onerror=()=>{pool=pool.filter(x=>x!=w)};w.onmessage=e=>{if(e.data.up)pool.push(w);else if(e.data.q==w.q)w.cb(e.data)};w.postMessage({b:bytes})}}catch(e){}}
let seq=0;
const ask=(w,d)=>new Promise(f=>{if(w.cb)w.cb(null);d.q=w.q=++seq;w.cb=f;w.postMessage(d)});
const MS=1200;
function args(){const g=S.give,sk=S.field.c.every(x=>x[1]||x[0]>51),c=counts(),m=p=>p.reduce((x,v,q)=>v?x|1<<q:x,0);
 const r=S.ru.slice(0,8).reduce((x,v,i)=>v?x|1<<i:x,0)|S.ru[8]<<8;
 return[bits(ids()),bits(S.seen),bits(fids()),bits(S.known),+sk,S.lk&&S.lock?S.lock:0,+S.rev,+S.back,c[1],c[2],c[3],g?g.k:0,g?g.left:0,m(S.pas),g?0:S.last,r,1]}
function read(list){const k=list[0][0],a=[],X=new Float64Array(k*k);for(const o of list)for(let i=0;i<k*k;i++)X[i]+=o[2+k*5+i];
 for(let i=0;i<k;i++){const z=2+i*5,c=[];for(let j=0;j<54;j++)if(Math.floor(j<32?list[0][z]/2**j:list[0][z+1]/2**(j-32))%2)c.push(j);let n=0,s=0,f=0;for(const o of list){n+=o[z+2];s+=o[z+3];f+=o[z+4]}a.push({i,c,n,m:s/n,f:f/n})}
 const top=Math.max(...a.map(x=>x.n));a.forEach(x=>x.on=x.n>=top*.999);a.sort((x,y)=>y.on-x.on||x.m-y.m);if(list[0][1]){const q=a.findIndex(x=>x.i==0);a.unshift(...a.splice(q,1));a[0].sure=true}
 const b=a[0];a.forEach(x=>{if(x==b)return;const n=Math.min(x.n,b.n),v=(X[x.i*k+x.i]+X[b.i*k+b.i]-2*X[x.i*k+b.i])/n-(x.m-b.m)**2;x.d=x.m-b.m;x.se=Math.sqrt(Math.max(v,1e-4)/n)});return{a,k,total:a.reduce((s,x)=>s+x.n,0)}}
const waiting=()=>S.done||!S.hand.length||S.other||!S.give&&(S.field.mine||S.mePas||cutBy());
const cutBy=()=>{const c=S.field.c;if(!c.length||S.field.mine)return"";const r=rk((c.find(x=>x[0]<52)||[52])[0]);return S.ru[0]&&r==5?"8":S.ru[3]&&c.length==1&&c[0][0]==0&&S.field.prev.length==1&&S.field.prev[0][0]>51?"3":""};
async function think(){
 const me=++job;res=null;if(!W||waiting()||need()){paint();return}
 paint();await new Promise(r=>setTimeout(r,S.mode=="hand"&&!S.give?260:30));if(me!=job)return;
 const A=args(),k=W.begin(...A);if(k<0){res={bad:1};paint();return}
 const quick=()=>{const p=W.step(k>1?3:80),n=new Float64Array(W.memory.buffer,p,1)[0];return new Float64Array(W.memory.buffer,p,2+n*5+n*n).slice()};
 let o=quick();res=read([o]);if(k==1||o[1]){res.end=true;paint();return}paint();
 const t0=performance.now();
 if(pool.length){const ws=[...pool];let keep=null;
  const step=async(ms,first)=>{const r=(await Promise.all(ws.map((w,i)=>ask(w,{a:first?A:null,seed:101+i*7919,keep,w:4,ms})))).filter(Boolean);if(me!=job||!r.length)return false;res=read(r.map(x=>x.o));paint();return true};
  if(!await step(180,1)||!await step(MS*.35-180))return;keep=res.a.slice(0,4).reduce((x,c)=>x|1<<c.i,0);
  if(!await step(MS*.3)||!await step(MS*.35))return}
 else{let cut=false;while(performance.now()-t0<MS){const t=performance.now();let p;do{p=W.step(2)}while(performance.now()-t<24);const n=k;o=new Float64Array(W.memory.buffer,p,2+n*5+n*n).slice();res=read([o]);if(!cut&&performance.now()-t0>MS*.35){W.keep(res.a.slice(0,4).reduce((x,c)=>x|1<<c.i,0));cut=true}paint();await new Promise(r=>setTimeout(r));if(me!=job)return}}
 res.end=true;res.ms=performance.now()-t0;paint()}

/* ---- 画面 ---- */
const cdx=(i,k)=>i>51?`<span class="cd j">Jo</span>`:`<span class="cd${k&&red(i%4)?" h":""}">${k?SU[i%4]:""}${RK[rk(i)]}</span>`;
const isK=i=>{const x=S.hand.find(y=>y[0]==i);return x&&x[1]};
const show=a=>a.map(i=>cdx(i,isK(i))).join("");
const txt=a=>a.map(i=>(i<52&&isK(i)?SU[i%4]:"")+RK[rk(i)]).join(" ");
function why(b){const a=b.c,g=S.give,r=a.length?rk(a.find(i=>i<52)??52):0,F=S.field.c,same=S.hand.filter(x=>rk(x[0])==r).length,pw=S.rev?12-r:r;
 if(g)return a.length?(same==1&&r<13?"1枚だけの札を手放すと、早く上がれます。":"いらない札を手放すと、早く上がれます。"):"手元に残した方が、上がりやすくなります。";
 if(res.k==1&&!a.length)return"出せる札がありません。";
 if(b.sure)return"相手が何を持っていても、ここから全部出しきれます。";
 if(a.length==S.hand.length&&foul(a,S.rev))return"これで上がると反則ですが、ほかの手はもっと悪いです。";
 if(!a.length)return"出せますが、後で親を取る時のために残す方が得です。";
 if(a.length>=4&&S.ru[7])return S.rev?"革命返し。強さが元に戻ります。":"革命。残りの札は、強さが逆の方が勝ちやすいです。";
 if(F.length==1&&F[0][0]>51&&lone(a))return"ジョーカー1枚には♠3で勝てます。続けて自分から出せます。";
 if(r==5&&S.ru[0])return"場が流れて、続けて自分から出せます。";if(r==4&&S.ru[4])return"いらない弱い札を、次の人に渡せます。";if(r==7&&S.ru[5])return"いらない弱い札を捨てられます。";
 if(r==8&&S.ru[2])return"強さが逆になり、相手が返しにくくなります。";if(a.some(i=>i>51))return"ジョーカーを使ってでも、親を取って出しきる場面です。";
 if(F.length)return same>a.length?"組を崩しても、返す方がパスより得です。":"無理なく返せる札です。";if(a.length>1)return`まとめて${a.length}枚減ります。`;
 if(pw>=10)return"強い札で親を守りながら減らします。";if(pw>=3)return"1枚だけの真ん中の札。もっと弱い札は7や10で手放すのを待ちます。";return"弱い1枚を、自分から出せる時に片づけます。"}
const passT=()=>S.give?(S.give.k==1?"渡さない":"捨てない"):"パス";
const name=b=>b.c.length?show(b.c):passT();
let prim=null;
function paint(){const e=$("#bt-ans"),done=(h,acts)=>{e.innerHTML=h+`<div class="ac">${acts.map((a,i)=>`<button data-a="${i}"${a[2]?' class="go"':""}>${a[0]}</button>`).join("")}</div>`;prim=(acts.find(a=>a[2])||[])[1]||null;e.querySelectorAll("[data-a]").forEach(b=>b.onclick=()=>acts[+b.dataset.a][1]())};
 const FL=["場が流れた",()=>act(flush)],n=S.hand.length;
 if(!W)return done("<p>計算の準備をしています。</p>",[]);
 if(S.done)return done(`<div class="bigc">${S.done=="win"?"上がり":"反則上がり"}</div><p>${S.done=="win"?"おつかれさまでした。":"最後の組に、上がれない札が入っていました。"}</p>`,[["新しい勝負",reset,1]]);
 if(!n)return done(`<p><b>ここに、出す札が出ます。</b></p><p>数字を押すだけで入ります。マークは、♠3 と、しばりの時だけで大丈夫です。</p><p class="s">例: キーボードなら 3 4 4 7 J 2 と打つ</p>`,[]);
 if(S.other){const p=S.pick||[];return done(`<p><b>出した札を押してください。</b></p><div class="bigc">${p.length?show(p):"&nbsp;"}</div>`,[...(p.length?[["この札を出した",()=>okOther(),1]]:[]),["やめる",()=>act(()=>{S.other=false;S.mode="field"})]])}
 const c=cutBy();
 if(!S.give&&c)return done(`<p><b>${c=="8"?"8が出たので、場が流れます。":"♠3がジョーカーに勝ちました。場が流れます。"}</b></p><p class="s">同じ組の札を入れ終わったら押してください。</p>`,[["場を流す",FL[1],1]]);
 if(!S.give&&S.field.mine)return done(`<p><b>相手の番です。</b></p><p>だれかが出したら、その札を押してください。みんなパスなら、場が流れて自分の番です。</p><p>場 ${S.field.c.map(x=>cdx(...x)).join("")}</p>`,[["みんなパス(場が流れた)",FL[1],1]]);
 if(!S.give&&S.mePas)return done(`<p><b>この場は休みです。</b></p><p>相手が出した札を押しておくと、次の答えが良くなります。</p><p>場 ${S.field.c.map(x=>cdx(...x)).join("")}</p>`,[["場が流れた",FL[1],1]]);
 if(need())return done("<p><b>しばりのマークを選んでください。</b></p><p>数字の下の ♠ ♥ ♦ ♣ を押します。場がペアなら2つ選びます。</p>",[]);
 if(!res)return done("<p>計算しています。</p>",[]);
 if(res.bad)return done("<p><b>札の数が合いません。</b></p><p>相手の残り枚数を減らすか、「1つ戻す」で直してください。</p>",[]);
 const L=res.a.slice(0,3),b=L[0],x=L[sel]||b,close=y=>y.d<1.96*y.se||y.d<.005,mx=Math.max(.1,...L.slice(1).map(y=>y.d)),bar=(d,z)=>`<span class="ba"><i style="width:${Math.min(49,Math.abs(d)/mx*49).toFixed(1)}%;${d<0?"right:calc(50% + 1px);background:var(--good)":"left:calc(50% + 1px);background:var(--bad)"}"></i></span>`;
 const row=(y,i)=>{let v,cl="",d=0;if(i==0){if(b.sure)v="必ず上がれる",cl="good";else if(!L[1])v="ほかに手が無い";else if(close(L[1]))v="2番目とほぼ同じ";else d=-L[1].d,v=`−${L[1].d.toFixed(2)}位 良い`,cl="good"}else if(b.sure)v="";else if(close(y))v="1番とほぼ同じ";else d=y.d,v=`＋${y.d.toFixed(2)}位 悪い`,cl="bad";
  return`<li><button data-s="${i}"${i==sel?' aria-current="true"':""}><span>${i+1}</span><span>${name(y)}</span><span class="v ${cl}">${v}</span>${d?bar(d):""}</button></li>`};
 const g=S.give,head=g?(g.k==1?`次の人に渡す札(あと${g.left}枚まで)`:`捨てる札(あと${g.left}枚まで)`):S.field.c.length?"あなたの番なら、これ":"自分から出すなら、これ";
 done(`<div class="s">${S.field.c.length&&!g?`<span class="fd">場 ${S.field.c.map(x=>cdx(...x)).join("")}</span>`:""}${head}${res.end?"":" … 計算中"}</div><div class="bigc">${name(b)}</div><p>${why(b)}</p><ul class="c3">${L.map(row).join("")}</ul><div class="s">このまま行くと平均 ${b.m.toFixed(1)}位くらい</div>`,
  g?[[x.c.length?(g.k==1?`${txt(x.c)} を渡した`:`${txt(x.c)} を捨てた`):passT(),()=>x.c.length?act(()=>handOver(x.c[0])):act(()=>S.give=null),1]]
  :[[x.c.length?`${txt(x.c)} を出した`:"パスした",()=>x.c.length?play(x.c):pass(),1],...(S.field.c.length&&x.c.length?[["パスした",pass]]:[]),["ほかの札を出した",other],...(S.field.c.length?[FL]:[])]);
 e.querySelectorAll("[data-s]").forEach(q=>q.onclick=()=>{sel=+q.dataset.s;paint()})}
const pass=()=>act(()=>{S.mePas=true;S.mode="field"}),other=()=>act(()=>{S.other=true;S.pick=[];S.mode="hand"}),reset=()=>act(()=>{S=fresh(S.ru)});
function okOther(){const p=S.pick,rs=new Set(p.filter(i=>i<52).map(rk));if(rs.size>1){msg="同じ数字の札だけにしてください。";return draw()}play(p)}
const pad=$("#bt-pad");RK.forEach((t,r)=>{const b=document.createElement("button");b.innerHTML=`${t}<i></i>`;b.setAttribute("aria-label",r==13?"ジョーカー":t);b.onclick=()=>put(r);pad.append(b)});
function drawPad(){const b=busy(),n=S.other||S.give?S.hand.map(x=>x[0]):null;[...pad.children].forEach((e,r)=>{const tot=r==13?S.ru[8]:4,h=S.hand.filter(x=>rk(x[0])==r).length;e.lastChild.textContent=h||"";e.disabled=n?!h:S.mode=="hand"&&[...b].filter(i=>rk(i)==r).length>=tot});
 const lk=need();$("#bt-su").innerHTML=lk?`<span>しばりのマーク</span>${[..."♠♥♦♣"].map((s,i)=>`<button data-l="${i}" class="${red(i)?"h":""}" aria-pressed="${!!(S.lock>>i&1)}">${s}</button>`).join("")}`:`<span>マーク</span><button class="no" data-u="-1" aria-pressed="${suit<0}">なし</button>${[..."♠♥♦♣"].map((s,i)=>`<button data-u="${i}" class="${red(i)?"h":""}" aria-pressed="${suit==i}">${s}</button>`).join("")}`;
 $("#bt-su").querySelectorAll("[data-u]").forEach(b=>b.onclick=()=>{suit=+b.dataset.u==suit?-1:+b.dataset.u;drawPad()});
 $("#bt-su").querySelectorAll("[data-l]").forEach(b=>b.onclick=()=>act(()=>{S.lock|=1<<+b.dataset.l;const f=S.field.base;if(f)f.lock=S.lock,f.lk=true;unlock()}))}
function draw(){root.classList.toggle("gm",S.mode!="hand"||S.other||!!S.give);root.querySelectorAll("[data-m]").forEach(b=>b.setAttribute("aria-pressed",b.dataset.m==S.mode));drawPad();
 const L=S.lk&&S.lock,ls=[0,1,2,3].filter(k=>S.lock>>k&1),hd=[...S.hand].sort((a,b)=>a[0]-b[0]);
 $("#bt-hint").textContent=msg||(S.give?(S.give.k==1?"渡した札を押してもかまいません。":"捨てた札を押してもかまいません。"):S.other?"手札から、出した札を押す。":L?`しばり中。下の手札で ${ls.map(k=>SU[k]).join("")} の札を押す。`:S.mode=="hand"?(S.hand.length?`${S.hand.length}枚。入れ終わったら「場の札」へ。`:"配られた札を全部押す。"):S.mode=="field"?"今、場に出ている札を押す。無ければそのまま。":"もう出た札を押す。省いてよい。");
 $("#bt-hand").innerHTML=hd.length?hd.map(x=>`<button class="cb${x[0]>51?" j":x[1]&&red(x[0]%4)?" h":""}" data-h="${x[0]}" aria-label="手札 ${x[0]>51?"ジョーカー":(x[1]?SU[x[0]%4]:"")+RK[rk(x[0])]}">${x[0]>51?"Jo":(x[1]?SU[x[0]%4]:"")+RK[rk(x[0])]}</button>`).join(""):'<span class="s">まだありません</span>';
 $("#bt-hand").querySelectorAll("[data-h]").forEach(b=>b.onclick=()=>{const i=+b.dataset.h,x=S.hand.find(y=>y[0]==i);
  if(S.other)return act(()=>{S.pick=S.pick.includes(i)?S.pick.filter(y=>y!=i):[...S.pick,i]});if(S.give)return act(()=>handOver(i));
  const to=s=>act(()=>{const y=S.hand.find(z=>z[0]==i);S.hand=S.hand.filter(z=>z!=y);const id=take(rk(i),s);S.hand.push(y);if(id<0&&s!=i%4)return err("そのマークの札は、もう入っています。");y[0]=id<0?i:id;y[1]=true});
  if(i<52&&L){if(x[1]&&ls.includes(i%4)){const nx=ls[ls.indexOf(i%4)+1];return nx!=null?to(nx):act(()=>{S.hand.find(z=>z[0]==i)[1]=false;unlock()})}return to(ls[0])}
  if(i<52&&suit>=0)return to(suit);if(S.mode=="hand")act(()=>{S.hand=S.hand.filter(z=>z[0]!=i)});else{msg="手札を直す時は、上の「手札」に切りかえてから押す。";draw()}});
 const F=S.field.c;$("#bt-field").innerHTML=F.length?F.map(x=>`<button class="cb${x[0]>51?" j":x[1]&&red(x[0]%4)?" h":""}" data-f="${x[0]}" aria-label="場の札を消す">${x[0]>51?"Jo":(x[1]?SU[x[0]%4]:"")+RK[rk(x[0])]}</button>`).join("")+(F.some(x=>x[0]>51)&&F.some(x=>x[0]<52)&&!S.field.mine&&!S.field.prev.length?'<button id="bt-sj" style="font-size:14px;min-height:36px">Joは別の人が出した</button>':""):'<span class="s">空(自分から出す)</span>';
 $("#bt-field").querySelectorAll("[data-f]").forEach(b=>b.onclick=()=>{if(S.field.mine)return;act(()=>{S.field.c=S.field.c.filter(x=>x[0]!=+b.dataset.f);if(S.cnt&&S.last)S.cnt[S.last]++;effects();if(!S.field.c.length){const p=S.field.prev;S.seen=S.seen.filter(i=>!p.some(x=>x[0]==i));S.field={c:p,prev:[],base:null,mine:false}}})});
 const sj=$("#bt-sj");if(sj)sj.onclick=()=>act(()=>{const c=S.field.c,n=c.filter(x=>x[0]<52);S.field.c=n;effects();const b=base();S.seen.push(...n.map(x=>x[0]));S.field={c:c.filter(x=>x[0]>51),prev:n,base:b,mine:false}});
 $("#bt-flag").innerHTML=[["rev","革命中"],["back","11バック中"],["lk","しばり"+(S.lock?" "+ls.map(k=>SU[k]).join(""):"")]].map(([k,t])=>`<button data-k="${k}" aria-pressed="${!!S[k]}" style="min-height:40px;font-size:14px;margin:0 4px 4px 0">${t}</button>`).join("");
 $("#bt-flag").querySelectorAll("[data-k]").forEach(b=>b.onclick=()=>flags(b.dataset.k));
 const c=counts();$("#bt-pl").innerHTML=[1,2,3].map(q=>`<div class="pl"><span>${WHO[q]}</span><span class="ct"><button data-c="${q},-1" aria-label="${WHO[q]}を1枚減らす">−</button><b>${S.out[q]?"0":S.cnt?c[q]:"約"+c[q]}枚</b><button data-c="${q},1" aria-label="${WHO[q]}を1枚増やす">＋</button></span><span class="sm"><button data-w="${q}" aria-pressed="${S.last==q}">場の札を出した</button><button data-p="${q}" aria-pressed="${!!S.pas[q]}">パス</button><button data-o="${q}" aria-pressed="${!!S.out[q]}">上がった</button></span></div>`).join("")+'<p class="s">「約」は、3人が同じくらい持っていると見た見積もりです。上がった人と、残り3枚以下の人だけでも入れると、答えが良くなります。</p>';
 $("#bt-pl").querySelectorAll("button").forEach(b=>b.onclick=()=>act(()=>{const d=b.dataset;if(d.c){const[q,v]=d.c.split(",").map(Number),n=counts();n[q]=Math.max(1,Math.min(26,n[q]+v));S.cnt=n;S.out[q]=0}else if(d.w)S.last=S.last==+d.w?0:+d.w;else if(d.p)S.pas[+d.p]^=1;else{const q=+d.o;if(!S.out[q]&&S.out.reduce((x,y)=>x+y,0)>=2)return err("残りが1人になったら終わりです。");S.out[q]^=1;if(S.cnt&&!S.out[q])S.cnt[q]=1}}));
 $("#bt-ru").innerHTML=RU.map((r,i)=>`<label><input type="checkbox" data-r="${i}"${S.ru[i]?" checked":""}>${r[0]}</label>`).join("")+`<label><input type="checkbox" data-r="8"${S.ru[8]==2?" checked":""}>ジョーカー2枚(外すと1枚)</label>`;
 $("#bt-ru").querySelectorAll("[data-r]").forEach(b=>b.onchange=()=>act(()=>{const i=+b.dataset.r;if(i==8){if(S.ru[8]==2&&busy().has(53)){return err("ジョーカーがもう2枚入っています。")}S.ru[8]=S.ru[8]==2?1:2}else S.ru[i]=S.ru[i]?0:1}));
 paint()}
root.querySelectorAll("[data-m]").forEach(b=>b.onclick=()=>act(()=>{S.mode=b.dataset.m;S.other=false}));
const undo=()=>{if(H.length){S=JSON.parse(H.pop());msg="";sel=0;save();draw();think()}},hp=$("#bth");
$("#bt-undo").onclick=undo;$("#bt-new").onclick=reset;$("#bt-help").onclick=()=>hp.showModal();$("#bth-x").onclick=()=>hp.close();
root.addEventListener("pointerup",()=>setTimeout(()=>{const a=document.activeElement;if(a&&root.contains(a)&&a.tagName=="BUTTON")a.blur()}));
/* このページが見えている時だけ、キーを受け取る */
addEventListener("keydown",e=>{if(!root.offsetParent||e.ctrlKey||e.altKey||e.metaKey)return;
 let k=e.key;if(k=="Process"||k=="Unidentified")k=(e.code||"").replace(/^(Key|Digit|Numpad)/,"");k=k.length==1?k.normalize("NFKC").toUpperCase():k;const stop=()=>{e.preventDefault();e.stopImmediatePropagation()};
 if(k=="?"){stop();return hp.open?hp.close():hp.showModal()}if(hp.open){if(k!="Escape"&&k!="Tab"&&k!="Enter")stop();return}
 const a=document.activeElement,inB=a&&root.contains(a)&&/^(BUTTON|SUMMARY|INPUT)$/.test(a.tagName);
 if((k=="Enter"||k==" ")&&inB)return;
 if(k=="Enter"){stop();if(prim)prim();return}
 if(k==" "){stop();return act(()=>{S.mode=S.mode=="hand"?"field":"hand";S.other=false})}
 if(k=="ArrowDown"||k=="ArrowUp"){stop();if(res&&res.a){sel=Math.max(0,Math.min(Math.min(3,res.a.length)-1,sel+(k=="ArrowDown"?1:-1)));paint()}return}
 if(k=="Backspace"){stop();return undo()}
 if(k=="1"){stop();ten=true;return}const r=k=="0"?7:k=="X"?13:"3456789".includes(k)?+k-3:"JQKA2".includes(k)?8+"JQKA2".indexOf(k):-1;ten=false;
 if(k.length==1&&r>=0){stop();return put(r)}
 const s="SHDC".indexOf(k);if(k.length==1&&s>=0){stop();if(need())return act(()=>{S.lock|=1<<s;if(S.field.base){S.field.base.lock=S.lock;S.field.base.lk=true}unlock()});suit=suit==s?-1:s;return drawPad()}
 const f={P:()=>!waiting()&&!S.give&&S.field.c.length&&pass(),F:()=>act(flush),O:()=>!waiting()&&!S.give&&other(),R:()=>flags("rev"),B:()=>flags("back"),L:()=>flags("lk"),N:reset,V:()=>act(()=>{S.mode=S.mode=="seen"?"field":"seen"})}[k];if(f){stop();f()}});
const A=$("#bt-acc");A.innerHTML=ACC?`<p>1番の行は2番目と、2番目・3番目の行は1番と比べた平均順位の差です。青の「−」は良く、赤の「＋」は悪い。</p><p>${ACC.lead}</p><table><tr><th>入れた事・打ち方</th><th>同じ手を選んだ割合</th><th>順位の損(平均)</th></tr>${ACC.rows.map(r=>`<tr><td>${r.n}</td><td>${r.a}%</td><td>${r.l<0?"−":"＋"}${Math.abs(r.l).toFixed(3)}位 ±${r.e.toFixed(3)}</td></tr>`).join("")}</table>${ACC.notes.map(t=>`<p class="s">${t}</p>`).join("")}`:"<p>検査中です。</p>";
draw();boot().then(()=>{draw();think()}).catch(()=>{$("#bt-ans").innerHTML="<p>このブラウザでは計算が動きません。新しいブラウザで開いてください。</p>"});
window.SAIZEN={get S(){return S},get res(){return res},get pool(){return pool.length}};
})();
