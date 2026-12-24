const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const html=fs.readFileSync(path.join(__dirname,'../mouse/index.html'),'utf8');
const grab=name=>JSON.parse(new RegExp('const '+name+' = (\\{.*?\\});\\n','s').exec(html)[1]);
const REGISTRY=grab('REGISTRY'),SKINS=grab('SKINS'),NO_UI=grab('NO_UI');
const setOf=key=>SKINS.sets[key.includes(':')?SKINS.cid[key]:SKINS.pid[key]]?.map(x=>x[0]);
test('0x1389 and 0x1399 are PAW3955 Zero-family mice with the Zero skins and no light controls',()=>{
  const zero=['Black','White','Blue','Pink','Purple Translucent','White Translucent'];
  for(const [pid,cid] of [['1389','bm:1,37'],['1399','bm:1,43']]){
    assert.deepEqual(REGISTRY.pids[pid],['ATK Mouse','bmuM']);
    assert.deepEqual(REGISTRY.cid[cid],['ATK Mouse','uM']);
    for(const k of [pid,cid])assert.deepEqual(setOf(k),zero,k);
    assert.equal(NO_UI[cid],'l');
  }
});
test('0x1383 is the VXE V3 Tact NK',()=>{
  assert.equal(REGISTRY.pids['1383'][0],'VXE V3 Tact NK');
  assert.equal(REGISTRY.cid['bm:2,51'][0],'VXE V3 Tact NK');
});
test('the frame sync mode is called Shark Sync',()=>{
  assert.match(html,/const SHARD_SYNC = \[100, 'Shark Sync \(Beta\)'\]/);
  assert.doesNotMatch(html,/Shard Sync/);
});
