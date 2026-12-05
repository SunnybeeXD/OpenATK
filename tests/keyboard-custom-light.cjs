const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const vm=require('node:vm');
const html=fs.readFileSync(path.join(__dirname,'../keyboard/index.html'),'utf8');
const stub=new Proxy(function(){},{get:(t,k)=>k===Symbol.toPrimitive?()=>'':stub,apply:()=>stub,set:()=>true});
function load(){
  const src=html.slice(html.indexOf('const VID = 0x373B;'),html.indexOf('let kb = null;'));
  const context=vm.createContext({Uint8Array,DataView,setTimeout,clearTimeout,Promise,Math,Number,Array,Map,Set,URLSearchParams,$:()=>stub,document:stub,console,navigator:{},location:{search:''}});
  vm.runInContext(src+'\nglobalThis.api={Keyboard,CL};',context);
  return context.api;
}
const api=load();
function fixture({R=5,C=14,ver=2.15,short=false}={}){
  const sent=[];
  const store=new Uint8Array(R*C*3).map((_,i)=>i&255);
  const dev={oninputreport:null,
    async sendReport(id,buf){
      const b=Array.from(buf);sent.push({id,b});
      let r=b.slice();
      const o=(b[2]*C+b[3])*3;
      if(b[0]===33)for(let k=0;k<b[4]*3;k++)r[5+k]=store[o+k];
      if(b[0]===32)for(let k=0;k<b[4]*3;k++)store[o+k]=b[5+k];
      if(short)r=r.slice(0,32);
      setTimeout(()=>dev.oninputreport({data:new DataView(new Uint8Array(r).buffer)}),0);
    }};
  const kb=new api.Keyboard(dev,{m:[R,C]});
  kb.ver=ver;
  return {kb,sent,store};
}
const hex=b=>b.slice(0,12).map(v=>v.toString(16).padStart(2,'0')).join(' ');

test('get frame bytes',async()=>{
  const {kb,sent}=fixture();
  const c=await kb.clGet(2,3,4);
  assert.equal(sent[0].id,0);
  assert.equal(sent[0].b.length,384);
  assert.equal(hex(sent[0].b),'21 00 02 03 04 00 00 00 00 00 00 00');
  assert.equal(c.length,12);
  assert.equal(c[0],(2*14+3)*3&255);
});
test('set frame bytes',async()=>{
  const {kb,sent,store}=fixture();
  const rgb=new Uint8Array(70*3);
  rgb.set([255,0,128,1,2,3],0);
  await kb.clWrite(rgb);
  assert.equal(sent.length,1);
  assert.equal(sent[0].b.length,384);
  assert.equal(hex(sent[0].b),'20 00 00 00 46 ff 00 80 01 02 03 00');
  assert.deepEqual(Array.from(store.slice(0,6)),[255,0,128,1,2,3]);
});
test('writes and reads above 126 keys are chunked',async()=>{
  const f=fixture({R:10,C:16});
  await f.kb.clWrite(new Uint8Array(160*3).fill(7));
  assert.equal(f.sent.length,2);
  assert.equal(hex(f.sent[0].b),'20 00 00 00 7e 07 07 07 07 07 07 07');
  assert.equal(hex(f.sent[1].b),'20 00 07 0e 22 07 07 07 07 07 07 07');
  const rd=await f.kb.clRead();
  assert.equal(rd.length,160*3);
  assert.ok(rd.every(v=>v===7));
  assert.deepEqual(f.sent.slice(2).map(x=>x.b[4]),[126,34]);
});
test('wrong colour count rejected before sending',async()=>{
  const {kb,sent}=fixture();
  await assert.rejects(kb.clWrite(new Uint8Array(3)),/wrong number/);
  assert.equal(sent.length,0);
});
test('probe passes on a good reply and firmware 2.1 or later',async()=>{
  assert.equal(await fixture().kb.clProbe(),true);
  assert.equal(await fixture({ver:2.1}).kb.clProbe(),true);
});
test('malformed reply hides it',async()=>{
  assert.equal(await fixture({short:true}).kb.clProbe(),false);
});
test('firmware below 2.1 hides it and sends nothing',async()=>{
  const f=fixture({ver:2.05});
  assert.equal(await f.kb.clProbe(),false);
  assert.equal(f.sent.length,0);
  const g=fixture({ver:null});
  assert.equal(await g.kb.clProbe(),false);
  assert.equal(g.sent.length,0);
});
