const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const html=fs.readFileSync(path.join(__dirname,'../mouse/index.html'),'utf8');
const grab=name=>JSON.parse(new RegExp('const '+name+' = (\\{.*?\\});\\n','s').exec(html)[1]);
const REGISTRY=grab('REGISTRY'),SKINS=grab('SKINS'),NO_UI=grab('NO_UI');
const setOf=key=>SKINS.sets[key.includes(':')?SKINS.cid[key]:SKINS.pid[key]]?.map(x=>x.slice(0,1).concat(x[2]));
test('0x1387 is the ATK Flux 9 EX with the Flux 9 skin and hides light and debounce',()=>{
  assert.deepEqual(REGISTRY.pids['1387'],['ATK Flux 9 EX','bmuM']);
  assert.deepEqual(REGISTRY.cid['bm:1,42'],['ATK Flux 9 EX','uM']);
  for(const k of ['1387','bm:1,42'])assert.deepEqual(setOf(k),[['Black Gold','Oflux9/black-gold.webp']],k);
  assert.equal(NO_UI['bm:1,42'],'ld');
});
test('the electromagnetic switch is offered for cid/mid 1,35 and 1,42',()=>{
  assert.match(html,/BM_HALL_CIDMID = new Set\(\['1,35','1,42'\]\)/);
});
test('the new V3 NK mice share the V3 skins and hide light, far distance, angle and Max',()=>{
  const v3=[['Black','Ov3/black.webp'],['White','Ov3/white.webp']];
  for(const [pid,cid,name] of [['1383','bm:2,51','VXE V3 Silent NK'],['1384','bm:2,52','VXE V3 Pro Tact NK']]){
    assert.deepEqual(REGISTRY.pids[pid],[name,'bmX']);
    assert.deepEqual(REGISTRY.cid[cid],[name,'X']);
    for(const k of [pid,cid])assert.deepEqual(setOf(k),v3,k);
    assert.equal(NO_UI[cid],'lfam');
  }
});
test('0x135e is the VXE V3 Pro NK with the purple skin',()=>{
  assert.deepEqual(REGISTRY.pids['135e'],['VXE V3 Pro NK','bmX']);
  assert.deepEqual(REGISTRY.cid['bm:2,46'],['VXE V3 Pro NK','X']);
  for(const k of ['135e','bm:2,46'])assert.deepEqual(setOf(k).map(x=>x[0]),['Black','White','Purple'],k);
  assert.equal(NO_UI['bm:2,46'],'lfam');
});
test('the generic new mice are named ATK Mouse without skins',()=>{
  assert.deepEqual(REGISTRY.pids['137f'],['ATK Mouse','bmuM']);
  assert.deepEqual(REGISTRY.cid['bm:1,40'],['ATK Mouse','uM']);
  assert.deepEqual(REGISTRY.pids['1391'],['ATK Mouse','cxuM']);
  assert.deepEqual(REGISTRY.cid['cx:1,95'],['ATK Mouse','uM']);
  assert.equal(NO_UI['bm:1,40'],'l');
  assert.equal(NO_UI['cx:1,95'],'l');
  assert.equal(setOf('137f'),undefined);
  assert.equal(setOf('cx:1,95'),undefined);
});
test('0x128f lost its plus and 0x133d now hides far distance',()=>{
  assert.equal(REGISTRY.pids['128f'][0],'ATK A9 ULTRA MAX 2.0');
  assert.equal(REGISTRY.cid['bm:1,7'][0],'ATK A9 ULTRA MAX 2.0');
  assert.equal(NO_UI['bm:2,36'],'lf');
});
