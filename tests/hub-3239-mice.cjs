const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const html=fs.readFileSync(path.join(__dirname,'../mouse/index.html'),'utf8');
const grab=name=>JSON.parse(new RegExp('const '+name+' = (\\{.*?\\});\\n','s').exec(html)[1]);
const REGISTRY=grab('REGISTRY'),SKINS=grab('SKINS');
const setOf=key=>SKINS.sets[key.includes(':')?SKINS.cid[key]:SKINS.pid[key]]?.map(x=>x.slice(0,1).concat(x[2]));
test('0x1386 is a generic PAW3955 mouse with the Flux 9 Black Gold skin',()=>{
  assert.deepEqual(REGISTRY.pids['1386'],['ATK Mouse','bmuM']);
  assert.deepEqual(setOf('1386'),[['Black Gold','Oflux9/black-gold.webp']]);
});
test('the ATK A9 Air gains Night White and Phantom Orange without touching the shared A9 set',()=>{
  const want=[['Black','Oa9/black.webp'],['White','Oa9nearlink/white.webp'],['Night White','Oa9/night-white.webp'],['Phantom Orange','Oa9/phantom-orange.webp']];
  for(const k of ['1343','bm:1,26'])assert.deepEqual(setOf(k),want,k);
  assert.deepEqual(setOf('128f'),want.slice(0,2));
});
