const { test } = require("node:test");
const assert = require("node:assert/strict");
require("../xsyd/protocol3.js");
const X = global.XSYD3;
const R = X.req;

const hex = a => Array.from(a).map(b => b.toString(16).padStart(2, "0")).join(" ");

async function session(opts) {
  const dev = new X.DemoDevice(opts);
  const events = [];
  const drv = new X.Driver(dev, { timeout: 200, onEvent: f => events.push(f) });
  await drv.open();
  drv.writes = true;
  return { dev, drv, events };
}

test("CRC-32 matches the standard check value and the frame keeps the low 16 bits", () => {
  assert.equal(X.crc32(Buffer.from("123456789")), 0xCBF43926);
  const f = X.frame([1, 1]);
  assert.equal(f[4] | (f[5] << 8), X.crc32(f.slice(6)) & 0xFFFF);
  assert.equal(f[4] | (f[5] << 8), 0x07F7);
});

test("ProtocolVersion frame and report match the documented bytes", () => {
  const f = X.frame(R.protocol().b);
  assert.equal(hex(f), "aa 55 00 00 f7 07 01 03 01 01");
  const reports = X.chunk(f);
  assert.equal(reports.length, 1);
  assert.equal(reports[0].length, 64);
  assert.equal(hex(reports[0].slice(0, 12)), "0a 00 aa 55 00 00 f7 07 01 03 01 01");
  assert.equal(hex(X.frame(R.keyGet(0, 0, 0).b)), "aa 55 03 00 2a fc 01 03 06 03 00 00 00");
  assert.throws(() => X.frame([1]));
  assert.throws(() => X.frame([1, 256]));
});

test("frames longer than 62 bytes are split into length prefixed reports", () => {
  const f = X.frame([6, 2, ...new Array(120).fill(7)]);
  const reports = X.chunk(f);
  assert.equal(f.length, 130);
  assert.equal(reports.length, 3);
  assert.deepEqual(reports.map(r => r[0] | (r[1] << 8)), [62, 62, 6]);
  assert.ok(reports.every(r => r.length === 64));
  const back = Uint8Array.from(reports.flatMap(r => Array.from(r.slice(2, 2 + (r[0] | (r[1] << 8))))));
  assert.deepEqual(back, f);
});

test("the stream joins frames across reports and drops frames with a bad CRC", () => {
  const good = X.frame([6, 3, 1, 2, 3, ...new Array(100).fill(9)], { src: 3, dst: 1 });
  const bad = Uint8Array.from(good);
  bad[20] ^= 1;
  const next = X.frame([1, 1, 4, 3, 2, 1], { src: 3, dst: 1 });
  const s = new X.Stream();
  const reports = [...X.chunk(good), ...X.chunk(bad), ...X.chunk(next)];
  const got = reports.flatMap(r => s.push(r));
  assert.equal(got.length, 2);
  assert.deepEqual([got[0].main, got[0].sub, got[0].src, got[0].dst], [6, 3, 3, 1]);
  assert.equal(got[0].payload.length, 103);
  assert.deepEqual(Array.from(got[1].payload), [4, 3, 2, 1]);
});

test("isV3 matches listed vendor and product ids only", () => {
  const f = X.FILTERS[0];
  assert.ok(X.FILTERS.length > 200);
  assert.ok(X.isV3({ vendorId: f.vendorId, productId: f.productId }));
  assert.ok(!X.isV3({ vendorId: 0x1234, productId: 0x5678 }));
  assert.ok(!X.isV3(null));
  assert.ok(X.isV3(new X.DemoDevice()));
});

test("builders reject out of range values", () => {
  assert.throws(() => R.rateSet(7));
  assert.throws(() => R.systemSet(2));
  assert.throws(() => R.keyGet(0, 6, 0));
  assert.throws(() => R.keySet(0, 0, 0, 0x10000));
  assert.throws(() => R.configRename(0, ""));
  assert.throws(() => R.configRename(0, "x".repeat(33)));
  assert.throws(() => R.perfSet(0, 0, { mode: 3 }));
  assert.throws(() => R.perfSet(0, 0, { mode: 0, normalPress: 1, rtFirstTouch: 1, rtPress: 1, rtRelease: 1, pressDead: 1, releaseDead: 1, axis: 1, axisV2Id: 0, axisRangeMax: 0, axisCoefficient: 0 }));
  assert.throws(() => R.macroPageSet(0, 0, new Array(16).fill({ down: true, delay: 1, code: 4 })));
  assert.throws(() => R.macroPageSet(0, 0, [{ down: true, delay: 40000, code: 4 }]));
  assert.throws(() => R.calibrate(1));
  assert.throws(() => R.higherSet(0, 0, { mode: 8 }));
  assert.equal(X.HIGHER.length, 8);
});

test("writes are refused until they are turned on", async () => {
  const { drv } = await session();
  drv.writes = false;
  await assert.rejects(drv.run(R.keySet(0, 0, 0, 4)), /turned off/);
  await assert.rejects(drv.run(R.configSet(1)), /turned off/);
  assert.equal(await drv.run(R.keyGet(0, 0, 0)), 4);
});

test("device info, features and a missing reply", async () => {
  const { dev, drv } = await session();
  assert.deepEqual(await drv.run(R.protocol()), { main: 1, sub: 2, hardware: 3, software: 4 });
  const info = await drv.run(R.info());
  assert.equal(info.type, 1);
  assert.equal(info.app, "1.2.3.4");
  assert.equal(info.build, "202501011200");
  assert.equal(info.serial, "0102030405060708090A0B0C0D0E");
  assert.equal((await drv.run(R.features())).switches.magnetic, true);
  dev.respond = () => null;
  await assert.rejects(drv.run(R.protocol()), /No reply/);
});

test("unsolicited frames go to onEvent", async () => {
  const { dev, drv, events } = await session();
  dev.emit(5, 3, [1, 2, 1]);
  await new Promise(r => setTimeout(r, 10));
  assert.equal(events.length, 1);
  assert.deepEqual([events[0].main, events[0].sub, Array.from(events[0].payload)], [5, 3, [1, 2, 1]]);
});

test("key codes and layout round trip through the demo keyboard", async () => {
  const { drv } = await session();
  assert.equal(await drv.run(R.keySet(1, 2, 3, 0x1234)), 0x1234);
  assert.equal(await drv.run(R.keyGet(1, 2, 3)), 0x1234);
  const row = await drv.run(R.layoutRow(1, 2));
  assert.equal(row.length, 21);
  assert.equal(row[3], 0x1234);
  const style = await drv.run(R.layoutStyle(2));
  assert.deepEqual(style[3], { row: 2, col: 3, ratio: 1 });
  const codes = row.slice();
  codes[0] = 9;
  await drv.run(R.layoutRowSet(1, 2, codes));
  assert.equal(await drv.run(R.keyGet(1, 2, 0)), 9);
});

test("performance writes send zero for normalRelease and read back", async () => {
  const { drv, dev } = await session();
  const cur = await drv.run(R.perfGet(1, 2));
  assert.equal(cur.normalRelease, 1500);
  const q = R.perfSet(1, 2, { ...cur, mode: 1, rtPress: 321, normalPress: 1700 });
  assert.deepEqual(q.b.slice(0, 5 + 2), [8, 2, 1, 2, 1, 0xA4, 0x06]);
  assert.deepEqual(q.b.slice(7, 9), [0, 0]);
  const back = await drv.run(q);
  assert.equal(back.rtPress, 321);
  assert.equal(back.normalPress, 1700);
  assert.equal(back.normalRelease, 0);
  assert.equal(dev.key(1, 2).mode, 1);
  assert.deepEqual(await drv.run(R.perfGet(1, 2)), back);
  assert.equal((await drv.run(R.liveRow(1, 2))).length, 21);
  assert.deepEqual(await drv.run(R.rtAccuracy()), { min: 0.001, step: 0.001 });
  assert.equal(await drv.run(R.rtPrecision()), 0.001);
  await drv.run(R.calibrate(true));
  assert.equal(dev.calibrating, true);
});

test("report rate, system, sleep and default switch", async () => {
  const { drv } = await session();
  assert.deepEqual(await drv.run(R.rateList()), [0, 1, 3, 4, 5, 6]);
  assert.equal(await drv.run(R.rateGet()), 3);
  assert.equal(await drv.run(R.rateSet(4)), 4);
  assert.equal(await drv.run(R.rateGet()), 4);
  await assert.rejects(drv.run(R.rateSet(2)), /does not support/);
  assert.equal(await drv.run(R.systemSet(1)), 1);
  assert.equal(await drv.run(R.systemGet()), 1);
  assert.equal(await drv.run(R.lightSleepSet(20)), 20);
  assert.equal(await drv.run(R.lightSleepGet()), 20);
  assert.deepEqual(await drv.run(R.axisList()), [17, 18, 35]);
  assert.equal(await drv.run(R.axisDefaultSet(2)), 2);
  assert.equal(await drv.run(R.axisDefaultGet()), 2);
  assert.deepEqual(await drv.run(R.axisDefaultParams(5, 3400, 7)), { axisV2Id: 5, axisRangeMax: 3400, axisCoefficient: 7 });
});

test("config names come from a multi frame reply and renaming keeps the others", async () => {
  const { drv, dev } = await session();
  assert.equal(await drv.run(R.configCount()), 4);
  assert.equal(await drv.run(R.configGet()), 0);
  assert.equal(await drv.run(R.configName(1)), "FPS");
  assert.equal(await drv.run(R.configName(3)), "Game");
  const before = dev.sent.length;
  await drv.run(R.configRename(1, "Работа"));
  assert.ok(dev.sent.length > before);
  assert.equal(await drv.run(R.configName(1)), "Работа");
  assert.equal(await drv.run(R.configName(2)), "Typing");
  assert.equal(await drv.run(R.configSet(2)), 2);
  assert.equal(await drv.run(R.configGet()), 2);
  await assert.rejects(drv.run(R.configSet(7)), /not on this keyboard/);
});

test("macro head and pages round trip", async () => {
  const { drv } = await session();
  assert.deepEqual(await drv.run(R.macroInfo()), { count: 16, capacity: 960 });
  assert.deepEqual(await drv.run(R.macroHead(3)), { id: 3, valid: false, actNum: 0, repNum: 1, mode: 0 });
  const head = { valid: true, actNum: 2, repNum: 5, mode: 1 };
  assert.deepEqual(await drv.run(R.macroHeadSet(3, head)), { id: 3, ...head });
  assert.deepEqual(await drv.run(R.macroHead(3)), { id: 3, ...head });
  const events = [{ down: true, delay: 100, code: 4 }, { down: false, delay: 32767, code: 0xF500 }];
  const q = R.macroPageSet(3, 1, events);
  assert.deepEqual(q.b.slice(0, 8), [7, 4, 3, 1, 4, 0, 100, 0x80]);
  const page = await drv.run(q);
  assert.equal(page.length, 15);
  assert.deepEqual(page.slice(0, 2), events);
  assert.deepEqual(page[2], { down: false, delay: 0, code: 0 });
  assert.deepEqual(await drv.run(R.macroPage(3, 1)), page);
  assert.deepEqual((await drv.run(R.macroPage(3, 0)))[0], { down: false, delay: 0, code: 0 });
});

test("lighting areas, effects, palette and per key colours", async () => {
  const { drv } = await session();
  const areas = await drv.run(R.lightAreas());
  assert.equal(areas.length, 2);
  assert.deepEqual(areas[1], { index: 1, format: 0, rows: 1, cols: 8, count: 6 });
  assert.equal(await drv.run(R.lightDouble()), false);
  const before = await drv.run(R.lightGet(0));
  await drv.run(R.lightSet(0, { open: 3, mode: 4, luminance: 50, speed: 20, backward: true, color: 2 }));
  const after = await drv.run(R.lightGet(0));
  assert.deepEqual([after.open, after.mode, after.luminance, after.speed, after.backward, after.color], [3, 4, 50, 20, true, 2]);
  assert.equal(before.area, after.area);
  const pal = await drv.run(R.lightPaletteGet(0));
  assert.deepEqual(pal[1], { r: 0, g: 255, b: 0, h: 0 });
  pal[1] = { r: 1, g: 2, b: 3, h: 0 };
  await drv.run(R.lightPaletteSet(0, pal));
  assert.deepEqual((await drv.run(R.lightPaletteGet(0)))[1], { r: 1, g: 2, b: 3, h: 0 });
  assert.equal((await drv.run(R.lightGet(0))).mode, 4);
  await drv.run(R.lightFixSet(0, { r: 10, g: 20, b: 30 }));
  assert.deepEqual(await drv.run(R.lightFixGet(0)), { r: 10, g: 20, b: 30 });
  const list = Array.from({ length: 15 }, (_, i) => ({ r: i, g: 0, b: 255, custom: i % 2 === 0 }));
  await drv.run(R.keyColorSet(0, 2, list));
  const got = await drv.run(R.keyColorGet(0, 2));
  assert.equal(got.length, 15);
  assert.deepEqual(got[2], { r: 2, g: 0, b: 255, custom: true });
  assert.deepEqual(got[1], { r: 0, g: 0, b: 0, custom: false });
  assert.deepEqual(await drv.run(R.keyColorGet(0, 0)), new Array(15).fill({ r: 0, g: 0, b: 0, custom: false }));
  const ind = { caps: true, win: false, num: true, colors: [{ r: 1, g: 2, b: 3 }, { r: 4, g: 5, b: 6 }, { r: 7, g: 8, b: 9 }] };
  await drv.run(R.lightIndicatorSet(ind));
  const back = await drv.run(R.lightIndicatorGet());
  assert.deepEqual([back.caps, back.win, back.num, back.colors[2].b], [true, false, true, 9]);
});

test("advanced keys round trip, including a two key pair", async () => {
  const { drv } = await session();
  assert.deepEqual(await drv.run(R.higherGet(1, 2)), { mode: 0, name: "None" });
  const dks = { mode: 1, kcs: [4, 5, 6, 7], trps: [1, 2, 3, 4], dbs: [500, 1500] };
  for (const q of R.higherSet(1, 2, dks)) await drv.run(q);
  assert.deepEqual(await drv.run(R.higherGet(1, 2)), { ...dks, name: "DKS" });
  const socd = { mode: 6, row2: 2, col2: 5, kcs: [4, 7], delay: 10, socd: 1 };
  const qs = R.higherSet(1, 3, socd);
  assert.equal(qs.length, 2);
  for (const q of qs) await drv.run(q);
  assert.deepEqual(await drv.run(R.higherGet(1, 3)), { ...socd, name: "SOCD" });
  const other = await drv.run(R.higherGet(2, 5));
  assert.equal(other.mode, 6);
  assert.equal(other.socd, 2);
  assert.deepEqual(other.kcs, [7, 4]);
  assert.throws(() => R.higherSet(1, 3, { ...socd, row2: 1, col2: 3 }));
});

test("reset sends no reply and restores the demo state", async () => {
  const { drv, dev } = await session();
  await drv.run(R.keySet(0, 0, 0, 99));
  await drv.run(R.reset());
  await new Promise(r => setTimeout(r, 5));
  assert.equal(await drv.run(R.keyGet(0, 0, 0)), 4);
  assert.ok(dev.sent.length >= 3);
});
