const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const html=fs.readFileSync(path.join(__dirname,'../mouse/index.html'),'utf8');
const grab=name=>JSON.parse(new RegExp('const '+name+' = (\\{.*?\\});\\n','s').exec(html)[1]);
const REGISTRY=grab('REGISTRY'),SKINS=grab('SKINS'),NO_UI=grab('NO_UI');
const setOf=key=>SKINS.sets[key.includes(':')?SKINS.cid[key]:SKINS.pid[key]].map(x=>x.slice(0,1).concat(x[2]));
test('0x1372 is the ATK Flux 9 with its Black Gold skin',()=>{
  assert.deepEqual(REGISTRY.pids['1372'],['ATK Flux 9','bmuM']);
  assert.deepEqual(REGISTRY.cid['bm:1,35'],['ATK Flux 9','uM']);
  for(const k of ['1372','bm:1,35'])assert.deepEqual(setOf(k),[['Black Gold','Oflux9/black-gold.webp']],k);
});
test('the Flux 9 hides the DPI light and click debounce like ATK',()=>{
  assert.equal(NO_UI['bm:1,35'],'ld');
});
test('0x12f7 is the ATK ARC 01 ULTIMATE+ with five skins',()=>{
  assert.deepEqual(REGISTRY.pids['12f7'],['ATK ARC 01 ULTIMATE+','cxuM']);
  assert.deepEqual(REGISTRY.cid['cx:1,80'],['ATK ARC 01 ULTIMATE+','uM']);
  const names=['Bordeaux Red','Clear Sky Blue','Night Purple','Flame Silver','Cloud Smoke Pink'];
  const files=['red','blue','purple','silver','pink'];
  for(const k of ['12f7','cx:1,80'])assert.deepEqual(setOf(k),names.map((n,i)=>[n,`Oarc01/${files[i]}.webp`]),k);
});
test('the electromagnetic switch is only offered for cid/mid 1,35',()=>{
  assert.match(html,/BM_HALL_CIDMID = new Set\(\['1,35'\]\)/);
});
