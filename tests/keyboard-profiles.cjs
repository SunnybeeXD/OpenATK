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
  vm.runInContext(src+'\nglobalThis.api={Keyboard};',context);
  return context.api;
}
const api=load();
function fixture({slot=0,name='EDGE 60HE ULTIMATE'}={}){
  const sent=[];
  const dev={oninputreport:null,
    async sendReport(id,buf){
      const b=Array.from(buf);sent.push(b);
      const r=b.slice();
      if(b[1]===0x96&&b[2]===0x23){if(b[0]===3)slot=b[3];else r[3]=slot;}
      setTimeout(()=>dev.oninputreport({data:new DataView(new Uint8Array(r).buffer)}),0);
    }};
  return {kb:new api.Keyboard(dev,{n:name,m:[5,14]}),sent};
}
const hex=b=>b.slice(0,5).map(v=>v.toString(16).padStart(2,'0')).join(' ');

test('read parses the active slot and sends the exact bytes',async()=>{
  const {kb,sent}=fixture({slot:2});
  assert.equal(await kb.profileGet(),2);
  assert.equal(sent[0].length,32);
  assert.equal(hex(sent[0]),'02 96 23 00 00');
});
test('switch sends the exact bytes and no restart frame',async()=>{
  const {kb,sent}=fixture();
  await kb.profileSet(3);
  assert.equal(hex(sent[0]),'03 96 23 03 00');
  assert.equal(sent.length,1);
  assert.equal(await kb.profileGet(),3);
});
test('a malformed reply is rejected',async()=>{
  const {kb}=fixture();
  kb.getCustom=async()=>[2,0x96,0x24,1];
  await assert.rejects(kb.profileGet());
  kb.getCustom=async()=>[2,0x95,0x23,1];
  await assert.rejects(kb.profileGet());
  kb.getCustom=async()=>[3,0x96,0x23,1];
  await assert.rejects(kb.profileGet());
});
test('slot count is 3 for the listed names and 4 otherwise',()=>{
  for(const n of ['ATK68 RX','ATK x QK Hex80','Hex80 V2','ATK x QK Hex80 Babysbreath'])
    assert.equal(fixture({name:n}).kb.profileSlots(),3,n);
  assert.equal(fixture({name:'ATK RS6'}).kb.profileSlots(),4);
  assert.equal(new api.Keyboard({oninputreport:null},undefined).profileSlots(),4);
});
test('an out-of-range slot value is rejected',async()=>{
  await assert.rejects(fixture({slot:3,name:'Hex80 V2'}).kb.profileGet());
  await assert.rejects(fixture({slot:4}).kb.profileGet());
  assert.equal(await fixture({slot:3}).kb.profileGet(),3);
});
