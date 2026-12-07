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
function fixture({wire=0}={}){
  const sent=[];
  const dev={oninputreport:null,
    async sendReport(id,buf){
      const b=Array.from(buf);sent.push(b);
      const r=b.slice();
      if(b[1]===0x96&&b[2]===0x29){if(b[0]===3)wire=b[3];else r[3]=wire;}
      setTimeout(()=>dev.oninputreport({data:new DataView(new Uint8Array(r).buffer)}),0);
    }};
  return {kb:new api.Keyboard(dev,{m:[5,14]}),sent};
}
const hex=b=>b.slice(0,5).map(v=>v.toString(16).padStart(2,'0')).join(' ');

test('auto calibration read: wire 0 is enabled, wire 1 is disabled',async()=>{
  let f=fixture({wire:0});
  assert.equal(await f.kb.calGetAuto(),true);
  assert.equal(hex(f.sent[0]),'02 96 29 00 00');
  f=fixture({wire:1});
  assert.equal(await f.kb.calGetAuto(),false);
});
test('auto calibration set sends the exact bytes',async()=>{
  const {kb,sent}=fixture();
  await kb.calSetAuto(true);
  await kb.calSetAuto(false);
  assert.equal(hex(sent[0]),'03 96 29 00 00');
  assert.equal(hex(sent[1]),'03 96 29 01 00');
  assert.equal(sent[0].length,32);
});
test('start and finish send the exact bytes',async()=>{
  const {kb,sent}=fixture();
  await kb.calStart();
  await kb.calFinish();
  assert.equal(hex(sent[0]),'03 96 18 00 00');
  assert.equal(hex(sent[1]),'03 96 19 00 00');
});
test('malformed reply is rejected so the section stays hidden',async()=>{
  await assert.rejects(fixture({wire:2}).kb.calGetAuto(),/unexpected auto calibration reply/);
  await assert.rejects(fixture({wire:7}).kb.calGetAuto(),/unexpected auto calibration reply/);
});
test('page hides the section and logs when unsupported',()=>{
  assert.match(html,/calibration is not supported by this keyboard/);
  assert.match(html,/id="calItem"/);
});
