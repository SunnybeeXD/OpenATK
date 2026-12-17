const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const html = fs.readFileSync(path.join(__dirname, '../mouse/index.html'), 'utf8');
const section = (a, b) => { const i = html.indexOf(a), j = html.indexOf(b, i); assert.ok(i >= 0 && j > i, a); return html.slice(i, j); };
function load(){
  const ctx = vm.createContext({ Transport: class {}, NO_UI: {}, CompxDriver: class {} });
  vm.runInContext(section('const SENSOR_MODES =', '/* Sensor rotation')
    + section('const sum =', '\n')
    + '\n' + section('const BM_CMD =', 'let drv = null;')
    + '\nlet lastS = null;\nglobalThis.api = { SENSOR_MODES, SHARD_SYNC, BitmouseDriver, BM_CMD, BM_FRAMESYNC_CIDMID, sensorModesFor, setS(v){ lastS = v; } };', ctx);
  return ctx.api;
}
const plain = v => JSON.parse(JSON.stringify(v));
function mouse(api, { feat = 4 | 128, cid = '1,21', state = 0 } = {}){
  const d = new api.BitmouseDriver({}, false), sent = [];
  d.t.send = async (command, frame) => {
    sent.push([command, ...frame.slice(2, 3), frame[6], ...frame.slice(7, 7 + frame[6])]);
    const r = new Uint8Array(63);
    if (command === 190){ if (frame[7] === 1) state = frame[8]; r.set([frame[7], state, 1], 6); }
    return r;
  };
  return { d, sent };
}
const only190 = sent => sent.filter(f => f[0] === 190).map(f => f.slice(1));

test('the gate set holds 1,21 and bit 128 is frame sync', () => {
  const api = load();
  assert.deepEqual([...api.BM_FRAMESYNC_CIDMID], ['1,21']);
  assert.equal(api.BM_CMD.FrameSync, 190);
});

test('get and set frames match ATK (3/1/[0] and 5/3/[1,en,1])', async () => {
  const api = load(), { d, sent } = mouse(api);
  assert.equal(await d.readFrameSync(), false);
  await d.setFrameSync(true);
  await d.setFrameSync(false);
  assert.deepEqual(sent,
    [[190,3,1,0], [190,5,3,1,1,1], [190,5,3,1,0,1]]);
});

test('the Shard Sync button exists only when frameSync was read', () => {
  const api = load();
  api.setS({ cidMid: '1,21' });
  assert.deepEqual(plain(api.sensorModesFor({})).map(m => m[0]), [0, 4, 5]);
  api.setS({ cidMid: '1,21', frameSync: { on: false } });
  assert.deepEqual(plain(api.sensorModesFor({})).map(m => m[0]), [0, 4, 5, 100]);
});

test('selecting Shard Sync sends only cmd 190 on; leaving it sends off before the mode', async () => {
  const api = load(), { d, sent } = mouse(api);
  await d.readFrameSync(); sent.length = 0;
  await d.setFrameSync(true);
  assert.deepEqual(only190(sent), [[5,3,1,1,1]]);
  assert.equal(sent.length, 1);
  sent.length = 0;
  await d.setSensorMode(4);
  assert.deepEqual(sent.map(f => f[0]), [190, api.BM_CMD.SetSensorModel]);
  assert.deepEqual(only190(sent), [[5,3,1,0,1]]);
  sent.length = 0;
  await d.setSensorMode(5); await d.setSensorMode(0);
  assert.deepEqual(sent.map(f => f[0]), [api.BM_CMD.SetSensorModel, api.BM_CMD.SetSensorModel]);
});

test('page wiring: gate, selected state follows frameSync, unsupported mice are skipped', () => {
  assert.match(html, /feat & BM_FEATURE_FRAMESYNC && BM_FRAMESYNC_CIDMID\.has\(s\.cidMid\)/);
  assert.match(html, /mark\('#segSensorMode', s\.frameSync\?\.on \? SHARD_SYNC\[0\] : s\.sensorMode \?\? NaN\)/);
  assert.match(html, /Shard Sync' : 'Competitive Max'\} is not available/);
});
