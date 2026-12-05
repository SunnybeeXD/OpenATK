const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const vm=require('node:vm');
const html=fs.readFileSync(path.join(__dirname,'../keyboard/index.html'),'utf8');
const stub=new Proxy(function(){},{get:(t,k)=>k===Symbol.toPrimitive?()=>'':stub,apply:()=>stub,set:()=>true});
function load(){
  const src=html.slice(html.indexOf('const VID = 0x373B;'),html.indexOf('let kb = null;'));
  const context=vm.createContext({Uint8Array,DataView,TextEncoder,TextDecoder,setTimeout,clearTimeout,Promise,Math,Number,Array,Map,Set,URLSearchParams,$:()=>stub,document:stub,console,navigator:{},location:{search:''}});
  vm.runInContext(src+'\nglobalThis.api={Keyboard};',context);
  return context.api;
}
const api=load();
function fixture({bad=false}={}){
  const sent=[];
  const store=new Uint8Array(512);
  const dev={oninputreport:null,
    async sendReport(id,buf){
      const b=Array.from(buf);sent.push(b);
      const r=b.slice();
      if(b[1]===0x96&&b[2]===0x49){
        const off=(b[4]<<8)|b[5],len=b[6];
        r[8]=0;
        if(b[0]===3)store.set(b.slice(8,8+len),off);
        else for(let i=0;i<len;i++)r[9+i]=store[off+i];
        if(bad)r[2]=0x4A;
      }
      if(b[0]===0x06||(b[1]===0x96&&b[2]===0x49))setTimeout(()=>dev.oninputreport({data:new DataView(new Uint8Array(r).buffer)}),0);
    }};
  return {kb:new api.Keyboard(dev,{n:'EDGE 60HE ULTIMATE',m:[5,14]}),sent,store};
}
const hex=(b,n=8)=>b.slice(0,n).map(v=>v.toString(16).padStart(2,'0')).join(' ');

test('name read is NUL-terminated UTF-8 and uses 24 byte chunks',async()=>{
  const {kb,sent,store}=fixture();
  store.set(new TextEncoder().encode('Café €'),22+64);
  store.set([0x41,0x42],22+64+20);
  assert.equal(await kb.profileNameGet(1),'Café €');
  assert.equal(sent.length,3);
  assert.deepEqual(sent.map(b=>hex(b)),['02 96 49 21 00 56 18 00','02 96 49 21 00 6e 18 00','02 96 49 21 00 86 10 00']);
  assert.equal(await kb.profileNameGet(0),'');
});
test('name write sends exact chunked frames for a name over one chunk',async()=>{
  const {kb,sent,store}=fixture();
  const name='ABCDEFGHIJKLMNOP';
  await kb.profileNameSet(2,name);
  assert.equal(sent.length,3);
  assert.deepEqual(sent.map(b=>hex(b)),['03 96 49 21 00 96 18 00','03 96 49 21 00 ae 18 00','03 96 49 21 00 c6 10 00']);
  assert.equal(sent[0].length,32);
  assert.deepEqual(sent[0].slice(8,24),[...Buffer.from(name)]);
  assert.deepEqual(sent[0].slice(24,32),new Array(8).fill(0));
  assert.deepEqual([...store.slice(150,150+17)],[...Buffer.from(name),0]);
  assert.equal(await kb.profileNameGet(2),name);
});
test('storage rejects names over 64 bytes and the page limits names to 16 characters',async()=>{
  const {kb,sent}=fixture();
  await assert.rejects(kb.profileNameSet(0,'x'.repeat(65)));
  assert.equal(sent.length,0);
  assert.match(html,/NAME_MAX_CHARS = 16/);
  assert.match(html,/name\.length > NAME_MAX_CHARS/);
});
test('a malformed name reply throws and the page hides rename',async()=>{
  const {kb}=fixture({bad:true});
  await assert.rejects(kb.profileNameGet(0));
  assert.match(html,/\$\('#profRename'\)\.classList\.toggle\('hidden', !names\)/);
});
test('reset frames are the exact bytes',async()=>{
  const {kb,sent}=fixture();
  await kb.resetKeymap();
  assert.equal(sent[0].length,32);
  assert.ok(sent[0].every(v=>v===0||v===6));
  assert.equal(sent[0][0],6);
  await kb.resetDevice();
  assert.equal(hex(sent[1],4),'03 96 15 00');
  assert.equal(sent[1].length,32);
  assert.equal(sent.length,2);
});
test('each reset sits behind its own confirm',()=>{
  assert.match(html,/runReset\('Reset keymap'/);
  assert.match(html,/runReset\('Reset device'/);
  assert.match(html,/if \(!confirm\(`\$\{warn\}/);
});
