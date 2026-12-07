const { test } = require("node:test");
const assert = require("node:assert/strict");
require("../xsyd/protocol.js");
const X = global.XSYD;
const R = X.req;

async function session() {
  const dev = new X.DemoDevice();
  const drv = new X.Driver(dev, { timeout: 200 });
  await drv.open();
  drv.writes = true;
  return { dev, drv };
}

test("lighting requests build the documented bytes", () => {
  assert.deepEqual(R.lightAreas().b, [2, 8, 0]);
  assert.deepEqual(R.lightGet(1).b, [5, 1, 1, 0]);
  assert.deepEqual(R.lightPaletteGet(0).b, [5, 1, 0, 1]);
  assert.deepEqual(R.lightFixGet(0).b, [5, 1, 0, 2]);
  assert.deepEqual(R.lightSet(0, { open: 1, mode: 4, luminance: 50, speed: 20, backward: true, color: 2 }).b, [5, 2, 0, 0, 1, 4, 50, 20, 1, 2]);
  assert.deepEqual(R.lightFixSet(0, { r: 1, g: 2, b: 3 }).b, [5, 2, 0, 2, 1, 2, 3]);
  const pal = Array.from({ length: 8 }, (_, i) => ({ r: i, g: i + 1, b: i + 2, h: 0 }));
  assert.deepEqual(R.lightPaletteSet(0, pal).b.slice(0, 8), [5, 2, 0, 1, 2, 1, 0, 0]);
  assert.deepEqual(R.lightSleepSet(10).b, [2, 13, 0, 10, 0]);
  assert.deepEqual(R.shakeSet(true).b, [2, 16, 0, 1]);
  assert.deepEqual(R.sleepSet(60, 300).b, [13, 2, 60, 0, 0, 0, 44, 1, 0, 0]);
});

test("lighting values are range checked", () => {
  assert.throws(() => R.lightSet(0, { open: 4, mode: 0, luminance: 0, speed: 0, backward: false, color: 0 }));
  assert.throws(() => R.lightSet(0, { open: 1, mode: 0, luminance: 101, speed: 0, backward: false, color: 0 }));
  assert.throws(() => R.lightSet(0, { open: 1, mode: 0, luminance: 0, speed: 0, backward: false, color: 8 }));
  assert.throws(() => R.lightPaletteSet(0, []));
  assert.throws(() => R.lightGet(6));
});

test("lighting round trips through the demo keyboard", async () => {
  const { drv } = await session();
  const areas = await drv.run(R.lightAreas());
  assert.equal(areas.length, 2);
  await drv.run(R.lightSet(0, { open: 1, mode: 5, luminance: 70, speed: 20, backward: true, color: 3 }));
  assert.deepEqual(await drv.run(R.lightGet(0)), { area: 0, open: 1, mode: 5, luminance: 70, speed: 20, backward: true, color: 3 });
  const pal = await drv.run(R.lightPaletteGet(0));
  pal[2] = { r: 1, g: 2, b: 3, h: 0 };
  await drv.run(R.lightPaletteSet(0, pal));
  assert.deepEqual((await drv.run(R.lightPaletteGet(0)))[2], { r: 1, g: 2, b: 3, h: 0 });
  await drv.run(R.lightFixSet(0, { r: 9, g: 8, b: 7 }));
  assert.deepEqual(await drv.run(R.lightFixGet(0)), { r: 9, g: 8, b: 7 });
  await drv.run(R.lightSleepSet(45));
  assert.equal(await drv.run(R.lightSleepGet()), 45);
  await drv.run(R.shakeSet(true));
  assert.equal(await drv.run(R.shakeGet()), true);
  await drv.run(R.sleepSet(120, 3600));
  assert.deepEqual(await drv.run(R.sleepGet()), { shallow: 120, deep: 3600 });
});

test("lighting writes are refused while changes are off", async () => {
  const { drv } = await session();
  drv.writes = false;
  await assert.rejects(drv.run(R.lightSet(0, { open: 1, mode: 0, luminance: 1, speed: 1, backward: false, color: 0 })), /turned off/);
});

test("advanced key packets match the vendor layouts", () => {
  assert.deepEqual(R.higherGet(1, 2).b, [6, 1, 1, 2, 0]);
  assert.deepEqual(R.higherSet(1, 2, { mode: 3, kcs: [4, 5], time: 200 }).map(q => q.b), [[6, 2, 1, 2, 3, 4, 0, 5, 0, 200, 0]]);
  assert.deepEqual(R.higherSet(1, 2, { mode: 4, kc: 7, time: 300 }).map(q => q.b), [[6, 2, 1, 2, 4, 7, 0, 44, 1]]);
  assert.deepEqual(R.higherSet(1, 2, { mode: 5, kcs: [4, 5], delay: 9 }).map(q => q.b), [[6, 2, 1, 2, 5, 4, 0, 5, 0, 9, 0]]);
  assert.deepEqual(R.higherSet(1, 2, { mode: 9, row2: 3, col2: 4, kc: 6, delay: 2 }).map(q => q.b), [[6, 2, 1, 2, 9, 3, 4, 6, 0, 2, 0]]);
  assert.deepEqual(R.higherSet(1, 2, { mode: 0 }).map(q => q.b), [[6, 2, 1, 2, 0]]);
});

test("SOCD and RS write both keys as a pair", () => {
  const socd = R.higherSet(1, 2, { mode: 6, row2: 3, col2: 4, kcs: [10, 11], delay: 5, socd: 1 }).map(q => q.b);
  assert.deepEqual(socd, [[6, 2, 1, 2, 6, 3, 4, 10, 0, 11, 0, 5, 0, 1], [6, 2, 3, 4, 6, 1, 2, 11, 0, 10, 0, 5, 0, 2]]);
  const rs = R.higherSet(1, 2, { mode: 7, row2: 3, col2: 4, kcs: [10, 11], delay: 5 }).map(q => q.b);
  assert.deepEqual(rs, [[6, 2, 1, 2, 7, 3, 4, 10, 0, 11, 0, 5, 0], [6, 2, 3, 4, 7, 1, 2, 11, 0, 10, 0, 5, 0]]);
  assert.throws(() => R.higherSet(1, 2, { mode: 6, row2: 1, col2: 2, kcs: [1, 2], delay: 0, socd: 0 }), /different key/);
});

test("advanced keys round trip, including the paired second key", async () => {
  const { drv } = await session();
  for (const q of R.higherSet(1, 1, { mode: 6, row2: 2, col2: 3, kcs: [4, 5], delay: 10, socd: 2 })) await drv.run(q);
  const a = await drv.run(R.higherGet(1, 1));
  const b = await drv.run(R.higherGet(2, 3));
  assert.equal(a.name, "SOCD");
  assert.deepEqual([a.row2, a.col2, a.kcs, a.delay, a.socd], [2, 3, [4, 5], 10, 2]);
  assert.deepEqual([b.row2, b.col2, b.kcs, b.socd], [1, 1, [5, 4], 1]);
  for (const q of R.higherSet(0, 0, { mode: 1, kcs: [4, 5, 6, 7], trps: [10, 20, 30, 40], dbs: [100, 200] })) await drv.run(q);
  assert.deepEqual(await drv.run(R.higherGet(0, 0)), { mode: 1, name: "DKS", kcs: [4, 5, 6, 7], trps: [10, 20, 30, 40], dbs: [100, 200] });
  for (const q of R.higherSet(0, 1, { mode: 8, len: 2, delay: 5, steps: Array.from({ length: 10 }, (_, i) => ({ row2: i % 6, col2: i, kc: 4 + i })) })) await drv.run(q);
  const m = await drv.run(R.higherGet(0, 1));
  assert.equal(m.len, 2);
  assert.deepEqual(m.steps[9], { row2: 3, col2: 9, kc: 13 });
  assert.equal((await drv.run(R.higherGet(5, 5))).mode, 0);
});

test("advanced key replies for another key or a bad mode are refused", async () => {
  const { dev, drv } = await session();
  dev.fault = (q, r) => { r[2] = 9; return r; };
  await assert.rejects(drv.run(R.higherGet(1, 1)), /Advanced key/);
  dev.fault = (q, r) => { r[4] = 99; return r; };
  await assert.rejects(drv.run(R.higherGet(1, 1)), /Unknown advanced key mode/);
});
