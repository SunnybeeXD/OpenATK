const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const html=fs.readFileSync(path.join(__dirname,'../mouse/index.html'),'utf8');
const REGISTRY=JSON.parse(/const REGISTRY = (\{.*?\});\n/s.exec(html)[1]);
const rows=[
  ['11b1','cxX',112,'Flow 5'],['11b4','cxX',113,'Flow 7'],['11a4','cxB7',108,'ATK Y9 PRO MAX'],
  ['1083','cxX',62,'ATK V1 PRO MAX'],['1081','cxX',61,'ATK V1 Ultimate'],['1074','cxX',58,'ATK S1 PRO MAX'],
  ['1075','cxX',59,'ATK Zero Extreme'],['10fe','cxX',75,'ATK Y9 Ultimate'],['1118','cxX',86,'ATK A9 Ultimate'],
];
test('older Compx mice known only to ATK Hub v2 are registered',()=>{
  for(const [pid,code,mid,name] of rows){
    assert.deepEqual(REGISTRY.pids[pid],[name,code],pid);
    assert.equal(REGISTRY.cid['cx:2,'+mid][0],name,pid);
    if(mid!==108)assert.equal(REGISTRY.cid['cx:2,'+mid][1],'X',pid);
  }
  assert.deepEqual(REGISTRY.cid['cx:2,108'],['ATK Y9 PRO MAX','B7']);
});
test('every cid key is well formed',()=>{
  for(const k of Object.keys(REGISTRY.cid))assert.match(k,/^(cx|bm):\d+,\d+$/,k);
});
