const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const root = path.join(__dirname, '..');
const read = f => fs.readFileSync(path.join(root, f), 'utf8');
const page = read('devices.html');
const scripts = [...page.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(m => m[1]);
assert.strictEqual(scripts.length, 1);
const ctx = vm.createContext({});
vm.runInContext(scripts[0] + '\n;this.api = { parseRegistry, groupMice, groupKeyboards, filterRows };', ctx);
const api = ctx.api;

const mouseReg = api.parseRegistry(read('mouse/index.html'));
const kbReg = api.parseRegistry(read('keyboard/index.html'));
const mice = api.groupMice(mouseReg);
const kbs = api.groupKeyboards(kbReg);

test('real registries parse', () => {
  assert.ok(Object.keys(mouseReg.pids).length > 300);
  assert.ok(Object.keys(kbReg).length > 100);
});

test('every PID appears in exactly one group', () => {
  for (const [reg, rows] of [[Object.keys(mouseReg.pids), mice], [Object.keys(kbReg), kbs]]) {
    const seen = rows.flatMap(r => r.pids);
    assert.strictEqual(seen.length, reg.length);
    assert.deepStrictEqual([...seen].sort(), [...reg].sort());
    assert.strictEqual(new Set(rows.map(r => r.name)).size, rows.length);
  }
});

test('families and layouts are filled in', () => {
  assert.ok(mice.every(r => /^(COMPX|BITMOUSE)(, (COMPX|BITMOUSE))?$/.test(r.info)));
  assert.ok(kbs.every(r => r.info === '' || /^\d+ x \d+/.test(r.info)));
  assert.ok(kbs.some(r => r.info));
});

test('pid search works with and without 0x, any case', () => {
  const pid = Object.keys(mouseReg.pids).find(p => /[a-f]/.test(p));
  const name = mouseReg.pids[pid][0];
  for (const q of [pid, '0x' + pid, '0X' + pid.toUpperCase(), pid.toUpperCase()]) {
    assert.ok(api.filterRows(mice, q).some(r => r.name === name && r.pids.includes(pid)), q);
  }
  const kpid = Object.keys(kbReg)[0];
  assert.ok(api.filterRows(kbs, '0x' + kpid).some(r => r.pids.includes(kpid)));
});

test('name search is case insensitive', () => {
  const name = mice[0].name;
  const a = api.filterRows(mice, name.toUpperCase());
  const b = api.filterRows(mice, name.toLowerCase());
  assert.ok(a.length > 0);
  assert.deepStrictEqual(a, b);
  assert.ok(a.some(r => r.name === name));
  assert.strictEqual(api.filterRows(mice, 'no such device zzz').length, 0);
  assert.strictEqual(api.filterRows(mice, '').length, mice.length);
});

test('confirmed names exist in tested.html and in the registry', () => {
  const list = JSON.parse(/<script type="application\/json" id="confirmed">(.*?)<\/script>/s.exec(page)[1]);
  const tested = read('tested.html');
  const section = tested.slice(tested.indexOf('Confirmed on hardware'), tested.indexOf('Should work, not yet confirmed'));
  const registryNames = new Set(mice.map(r => r.name.toLowerCase()));
  assert.ok(list.length > 0);
  for (const n of list) {
    assert.ok(section.includes(n), n);
    assert.ok(registryNames.has(n.toLowerCase()), n);
  }
});
