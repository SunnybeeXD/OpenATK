const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const html=fs.readFileSync(path.join(__dirname,'../keyboard/index.html'),'utf8');
const REGISTRY=JSON.parse(/const REGISTRY = (\{.*?\});\n/s.exec(html)[1]);
const groups=[
  [['1140','1141','1142','11a2','1170','1171','1172','11a3'],{n:'ATK60 RX',m:[5,14],l:4}],
  [['1167','10f9'],{n:'ATK EDGE75',m:[6,15],l:4}],
];
test('older ATK Hub v2 PIDs reuse the matrix of their model',()=>{
  for(const [pids,v] of groups)for(const pid of pids)assert.deepEqual(REGISTRY[pid],v,pid);
});
test('Hybrid Shaft firmware gate still keys on ATK EDGE75',()=>{
  assert.match(html,/const SW_MIN_FW = \{[^}]*'ATK EDGE75'/);
});
