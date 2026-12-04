const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const html=fs.readFileSync(path.join(__dirname,'../mouse/index.html'),'utf8');
const REGISTRY=JSON.parse(/const REGISTRY = (\{.*?\});\n/s.exec(html)[1]);
const rows=[
  ['1325','ATK Mouse','1,29','uA'],['135a','ATK Mouse','1,31','uM'],
  ['137e','ATK PHANTOM ULTIMATE','1,36','uM'],['1385','ATK Mouse','1,38','uM'],
];
test('mice added in hub 3.2.35 are registered',()=>{
  for(const [pid,name,cid,code] of rows){
    assert.deepEqual(REGISTRY.pids[pid],[name,'bm'+code],pid);
    assert.deepEqual(REGISTRY.cid['bm:'+cid],[name,code],pid);
  }
});
