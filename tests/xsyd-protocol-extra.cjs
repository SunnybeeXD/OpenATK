const { test } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
require("../xsyd/protocol.js");
const X = global.XSYD;
const R = X.req;
const K = X.keys;

async function session(opts) {
  const dev = new X.DemoDevice(opts);
  const drv = new X.Driver(dev, { timeout: 200 });
  await drv.open();
  drv.writes = true;
  return { dev, drv };
}

const pad = b => X.frame(b);
const ev = (down, delay, code) => ({ down, delay, code });

test("macro requests build the vendor bytes", () => {
  assert.deepEqual(R.macroInfo().b, [2, 14, 0]);
  assert.deepEqual(R.macroHead(3).b, [7, 1, 3]);
  assert.deepEqual(R.macroHeadSet(3, { actNum: 2, repNum: 5, mode: 1 }).b, [7, 2, 3, 1, 2, 0, 5, 0, 1]);
  assert.deepEqual(R.macroHeadSet(3, { actNum: 2, repNum: 5, mode: 4 }).b, [7, 2, 3, 1, 2, 0, 255, 255, 4]);
  assert.deepEqual(R.macroHeadSet(3, { actNum: 300, repNum: 9999, mode: 3 }).b, [7, 2, 3, 1, 44, 1, 15, 39, 3]);
  assert.throws(() => R.macroHeadSet(3, { actNum: 1, repNum: 0, mode: 0 }));
  assert.throws(() => R.macroHeadSet(3, { actNum: 1, repNum: 10000, mode: 0 }));
  assert.throws(() => R.macroHeadSet(3, { actNum: 1, repNum: 1, mode: 6 }));
  assert.throws(() => R.macroHead(256));
  assert.deepEqual(R.macroPage(3, 1).b, [7, 3, 3, 1]);
  assert.deepEqual(R.macroPageSet(3, 0, [ev(true, 10, 4)]).b, [7, 4, 3, 0, 4, 0, 10, 128]);
  assert.deepEqual(R.macroPageSet(3, 2, [ev(false, 32767, 0xF500)]).b, [7, 4, 3, 2, 0, 0xF5, 255, 127]);
  assert.deepEqual(R.macroPageSet(0, 0, [ev(false, 0, 500), ev(true, 1, 501), ev(false, 2, 502), ev(true, 3, 503)]).b.slice(4).filter((_, i) => i % 4 === 0), [229, 228, 230, 231]);
  assert.throws(() => R.macroPageSet(3, 0, [ev(true, 32768, 4)]), /Delay/);
  assert.throws(() => R.macroPageSet(3, 0, [ev(true, -1, 4)]));
  assert.throws(() => R.macroPageSet(3, 0, []));
  assert.throws(() => R.macroPageSet(3, 0, Array.from({ length: 16 }, () => ev(true, 1, 4))));
  assert.throws(() => R.macroPageSet(3, 0, [{ down: 1, delay: 1, code: 4 }]));
  assert.equal(X.MACRO_MODES.length, 6);
  assert.deepEqual(X.MACRO_MODES.map(m => m.hold), [false, false, false, false, true, true]);
});

test("macro events survive an encode and decode round trip", () => {
  const events = [ev(true, 0, 4), ev(false, 32767, 0xF50F), ev(true, 1234, 0xFFFF), ev(false, 0, 0)];
  const set = R.macroPageSet(7, 3, events).b;
  const reply = pad(set);
  reply[1] = 3;
  const got = R.macroPage(7, 3).parse(reply);
  assert.equal(got.length, 15);
  assert.deepEqual(got.slice(0, 4), events);
  assert.throws(() => R.macroPage(7, 2).parse(reply), /Macro page/);
});

test("per key colour requests build the vendor bytes", () => {
  assert.deepEqual(R.keyColorGet(1, 2).b, [5, 3, 1, 2]);
  assert.deepEqual(R.keyColorSet(0, 1, [{ r: 1, g: 2, b: 3, custom: true }, { r: 4, g: 5, b: 6, custom: false }]).b, [5, 4, 0, 1, 3, 2, 1, 255, 6, 5, 4, 0]);
  assert.deepEqual(R.capsColorSet([1, 2, 3]).b, [5, 6, 3, 2, 1]);
  assert.throws(() => R.capsColorSet([1, 2]));
  assert.throws(() => R.keyColorSet(0, 0, []));
  assert.throws(() => R.keyColorSet(0, 0, Array.from({ length: 16 }, () => ({ r: 0, g: 0, b: 0 }))));
  assert.throws(() => R.keyColorSet(6, 0, [{ r: 0, g: 0, b: 0 }]));
  assert.throws(() => R.keyColorSet(0, 0, [{ r: 256, g: 0, b: 0 }]));
  const got = R.keyColorGet(0, 0).parse(pad([5, 3, 0, 0, 3, 2, 1, 255, 6, 5, 4, 0]));
  assert.equal(got.length, 15);
  assert.deepEqual(got.slice(0, 2), [{ r: 1, g: 2, b: 3, custom: true }, { r: 4, g: 5, b: 6, custom: false }]);
});

test("double colour requests build the vendor bytes", () => {
  assert.deepEqual(R.dcInfo().b, [2, 18, 0]);
  assert.deepEqual(R.dcGet(1, "base").b, [19, 1, 1, 0]);
  assert.deepEqual(R.dcGet(1, "palette").b, [19, 1, 1, 1]);
  assert.deepEqual(R.dcSet(0, "base", { open: 3, mode: 5, speed: 50, backward: true }).b, [19, 2, 0, 0, 3, 5, 50, 1]);
  const pal = Array.from({ length: 8 }, (_, i) => ({ r: i, g: i + 1, b: i + 2, a: 255 }));
  assert.deepEqual(R.dcSet(0, "palette", pal).b.slice(0, 12), [19, 2, 0, 1, 2, 1, 0, 255, 3, 2, 1, 255]);
  assert.deepEqual(R.dcSet(0, "correction", { r: 10, g: 20, b: 30 }).b, [19, 2, 0, 2, 10, 20, 30]);
  assert.deepEqual(R.dcSet(2, "brightness", 40).b, [19, 2, 2, 3, 40]);
  assert.deepEqual(R.dcSet(0, "index", 7).b, [19, 2, 0, 4, 7]);
  assert.deepEqual(R.dcFrameGet(1, 3).b, [19, 3, 1, 3]);
  assert.deepEqual(R.dcFrameSet(1, 3, [{ r: 1, g: 2, b: 3, a: 4 }]).b, [19, 4, 1, 3, 3, 2, 1, 4]);
  assert.deepEqual(R.dcDirect(1, 3, [{ r: 1, g: 2, b: 3, a: 4 }]).b, [19, 5, 1, 3, 3, 2, 1, 4]);
  assert.deepEqual(R.dcCapsSet({ r: 1, g: 2, b: 3, a: 4 }).b, [19, 6, 3, 2, 1, 4]);
  assert.deepEqual(R.dcEnabledGet().b, [19, 7, 1]);
  assert.deepEqual(R.dcEnabledSet(true).b, [19, 7, 0, 1]);
  assert.throws(() => R.dcGet(0, "nope"));
  assert.throws(() => R.dcGet(7, "base"));
  assert.throws(() => R.dcSet(0, "base", { open: 4, mode: 0, speed: 0, backward: false }));
  assert.throws(() => R.dcSet(0, "base", { open: 0, mode: 0, speed: 101, backward: false }));
  assert.throws(() => R.dcSet(0, "palette", pal.slice(1)));
  assert.throws(() => R.dcFrameSet(0, 0, Array.from({ length: 16 }, () => ({ r: 0, g: 0, b: 0, a: 0 }))));
  assert.throws(() => R.dcInfo().parse(pad([2, 18, 0, 2])));
  assert.equal(R.dcInfo().parse(pad([2, 18, 0, 1])), true);
});

test("calibration, live rows and reset build the vendor bytes", () => {
  assert.deepEqual(R.calibrate(true).b, [2, 6, 0]);
  assert.deepEqual(R.calibrate(false).b, [2, 6, 1]);
  assert.throws(() => R.calibrate(1));
  assert.deepEqual(R.liveRow(2, 3).b, [4, 3, 2, 3]);
  assert.throws(() => R.liveRow(4, 0));
  assert.throws(() => R.liveRow(0, 6));
  assert.deepEqual(R.liveRow(0, 1).parse(pad([4, 3, 0, 1, 1, 0, 2, 1])).slice(0, 2), [1, 258]);
  assert.throws(() => R.liveRow(0, 1).parse(pad([4, 3, 1, 1])), /Live row/);
  assert.equal(X.RESET_SCOPES.length, 8);
  assert.equal(X.RESET_SCOPES[0], "Everything");
  for (let i = 0; i < 8; i++) assert.deepEqual(R.reset(i).b, [2, 1, i]);
  assert.throws(() => R.reset(8));
  assert.throws(() => R.reset(-1));
});

test("SOCDV2 and SOCD4 layouts follow the vendor builder", () => {
  const v2 = h => R.higherSet(1, 2, { mode: 10, row2: 3, col2: 4, row3: 5, col3: 6, kcs: [10, 11, 12], delay: 7, ...h }).map(q => q.b);
  assert.deepEqual(v2({ socd: 1 }), [
    [6, 2, 1, 2, 10, 3, 4, 5, 6, 10, 0, 11, 0, 12, 0, 7, 0, 1],
    [6, 2, 3, 4, 10, 1, 2, 5, 6, 11, 0, 10, 0, 12, 0, 7, 0, 2],
    [6, 2, 5, 6, 10, 1, 2, 3, 4, 12, 0, 10, 0, 11, 0, 7, 0, 2],
  ]);
  assert.deepEqual(v2({ socd: 2 }), [
    [6, 2, 1, 2, 10, 3, 4, 5, 6, 10, 0, 11, 0, 12, 0, 7, 0, 2],
    [6, 2, 3, 4, 10, 1, 2, 5, 6, 11, 0, 10, 0, 12, 0, 7, 0, 1],
    [6, 2, 5, 6, 10, 3, 4, 1, 2, 12, 0, 11, 0, 10, 0, 7, 0, 2],
  ]);
  assert.deepEqual(v2({ socd: 3 }).map(b => b[17]), [3, 3, 3]);
  assert.deepEqual(v2({ socd: 0 }).map(b => b[17]), [0, 0, 0]);
  assert.throws(() => v2({ socd: 4 }));
  assert.throws(() => v2({ row3: 1, col3: 2, socd: 0 }), /different/);
  const m = [{ row: 1, col: 2, kc: 4 }, { row: 3, col: 4, kc: 5 }, { row: 5, col: 6, kc: 6 }];
  assert.deepEqual(R.higherSet(1, 2, { mode: 15, socd: 2, members: m }).map(q => q.b), [
    [6, 2, 1, 2, 15, 2, 3, 1, 2, 4, 0, 3, 4, 5, 0, 5, 6, 6, 0, 0, 0, 0, 0],
    [6, 2, 3, 4, 15, 2, 3, 1, 2, 4, 0, 3, 4, 5, 0, 5, 6, 6, 0, 0, 0, 0, 0],
    [6, 2, 5, 6, 15, 2, 3, 1, 2, 4, 0, 3, 4, 5, 0, 5, 6, 6, 0, 0, 0, 0, 0],
  ]);
  assert.throws(() => R.higherSet(1, 2, { mode: 15, socd: 0, members: m.slice(0, 1) }));
  assert.throws(() => R.higherSet(0, 0, { mode: 15, socd: 0, members: m }), /selected key/);
  assert.throws(() => R.higherSet(1, 2, { mode: 15, socd: 0, members: [m[0], { row: 1, col: 2, kc: 5 }] }), /different/);
  assert.throws(() => R.higherSet(1, 2, { mode: 15, socd: 0, members: [m[0], { row: 3, col: 4, kc: 3 }] }));
  assert.throws(() => R.higherSet(1, 2, { mode: 11 }));
  assert.equal(X.HIGHER.length, 10);
  assert.deepEqual(R.higherSet(1, 2, { mode: 3, kcs: [4, 5], time: 200 }).map(q => q.b), [[6, 2, 1, 2, 3, 4, 0, 5, 0, 200, 0]]);
});

test("gamepad and haptic requests build the vendor bytes", () => {
  assert.deepEqual(R.handleGet().b, [16, 1]);
  assert.deepEqual(R.handleSet(0).b, [16, 2, 0]);
  assert.deepEqual(R.handleSet(1).b, [16, 2, 1]);
  assert.deepEqual(R.handleSet(2).b, [16, 2, 2]);
  assert.deepEqual(R.handleCompatSet(true).b, [16, 2, 1, 1]);
  assert.throws(() => R.handleSet(3));
  const r = pad([16, 1, 0x83, 2, 0x34, 0x12, 0x78, 0x56, 0x21, 0x43, 0x65, 0x87]);
  r[16] = 1;
  assert.deepEqual(R.handleGet().parse(r), { xbox: true, normal: true, enabled: true, mode: 2, xVid: 0x1234, xPid: 0x5678, nVid: 0x4321, nPid: 0x8765, compat: true });
  assert.deepEqual(R.hapticGet().b, [15, 8, 0]);
  assert.deepEqual(R.hapticSet().b, [15, 8, 2]);
  assert.deepEqual(R.hapticGet().parse(pad([15, 8, 0, 1, 2, 3, 4])), { status: [1, 2, 3, 4], enabled: false });
});

test("screen requests and frame streams follow the vendor page", () => {
  assert.deepEqual(R.displayInfo().b, [12, 1]);
  assert.deepEqual(R.displayInfo().parse(pad([12, 1, 1, 2])), { type: 1, gifNum: 2, width: 240, height: 135 });
  assert.throws(() => R.displayInfo().parse(pad([12, 1, 9, 2])));
  assert.deepEqual(R.displayClear(1, 2, 1000).b, [12, 4, 1, 2, 232, 3, 0, 0]);
  assert.throws(() => R.displayClear(0, 0, 1000));
  assert.throws(() => R.displayClear(0, 1, 0));
  assert.deepEqual(R.displayBoot(1).b, [12, 5, 1]);
  assert.throws(() => R.displayClear(0, 1, 5).parse(pad([12, 4, 0, 255])));
  assert.equal(X.screenMax(0, 1), 75);
  assert.equal(X.screenMax(3, 1), 64);
  assert.equal(X.screenMax(9, 9), 20);
  const rgba = Uint8Array.from([255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255]);
  const [f] = X.screenFrames([rgba], 2, 2);
  assert.equal(f.length, 4096);
  assert.deepEqual(Array.from(f.slice(0, 8)), [0xF8, 0x00, 0x00, 0x1F, 0x07, 0xE0, 0xFF, 0xFF]);
  assert.ok(f.slice(8).every(x => x === 255));
  assert.throws(() => X.screenFrames([rgba.slice(1)], 2, 2));
  assert.throws(() => X.screenFrames([], 2, 2));
  const big = X.screenFrames([new Uint8Array(160 * 50 * 4)], 160, 50)[0];
  assert.equal(big.length, 16384);
  assert.equal(big[16000], 255);
  assert.equal(big[15999], 0);
  const chunks = X.screenChunks([f, f]);
  assert.equal(chunks.length, 148);
  assert.deepEqual(chunks[0].b.slice(0, 8), [12, 3, 0, 0, 0, 0, 0, 0]);
  assert.deepEqual(chunks[0].b.slice(8, 12), [0xF8, 0x00, 0x00, 0x1F]);
  assert.equal(chunks[0].b.length, 64);
  assert.deepEqual(chunks[1].b.slice(2, 8), [56, 0, 0, 0, 0, 0]);
  assert.deepEqual(chunks[73].b.slice(2, 8), [248, 15, 0, 0, 8, 0]);
  assert.deepEqual(chunks[74].b.slice(2, 8), [0, 16, 0, 0, 0, 0]);
  assert.deepEqual(chunks[147].b.slice(2, 8), [248, 31, 0, 0, 8, 0]);
  assert.throws(() => X.screenChunks([new Uint8Array(100)]));
});

test("voice requests and the WAV header check follow the vendor page", () => {
  const head = X.wavHeader(1, 16000, 16, 4);
  assert.equal(head.length, 44);
  assert.deepEqual(Array.from(head.slice(0, 12)), [82, 73, 70, 70, 40, 0, 0, 0, 87, 65, 86, 69]);
  assert.deepEqual(Array.from(head.slice(24, 36)), [128, 62, 0, 0, 0, 125, 0, 0, 2, 0, 16, 0]);
  const wav = Uint8Array.from([...head, 1, 2, 3, 4]);
  assert.deepEqual(X.wavCheck(wav, { samplingRate: 16000, samplingDepth: 16 }), { channels: 1, rate: 16000, bits: 16, dataBytes: 4 });
  assert.throws(() => X.wavCheck(wav, { samplingRate: 8000, samplingDepth: 16 }), /keyboard wants/);
  assert.throws(() => X.wavCheck(wav.slice(0, 40)));
  assert.throws(() => X.wavCheck(wav.slice(0, 46)), /sizes/);
  const bad = wav.slice();
  bad[0] = 88;
  assert.throws(() => X.wavCheck(bad), /not a WAV/);
  assert.throws(() => X.wavHeader(1, 16000, 24, 4));
  assert.equal(X.wavHeader(2, 8000, 12, 0)[32], 4);
  assert.deepEqual(R.voiceParams().b, [14, 1]);
  assert.deepEqual(R.voiceInfo(2).b, [14, 6, 2]);
  assert.deepEqual(R.voiceStart(3, 100, head).b.slice(0, 8), [14, 3, 3, 255, 100, 0, 0, 0]);
  assert.equal(R.voiceStart(3, 100, head).b.length, 52);
  assert.throws(() => R.voiceStart(3, 100, head.slice(1)));
  assert.throws(() => R.voiceStart(255, 100, head));
  assert.deepEqual(R.voiceData(44, [1, 2, 3]).b, [14, 4, 44, 0, 0, 0, 1, 2, 3]);
  assert.throws(() => R.voiceData(44, new Array(59).fill(0)));
  assert.deepEqual(R.voiceStop(3, 100, "ab").b, [14, 5, 3, 255, 100, 0, 0, 0, 97, 98]);
  assert.throws(() => R.voiceStop(3, 100, "x".repeat(37)));
  assert.deepEqual(R.voiceKeySet(4, 80, 2).b, [14, 13, 4, 0, 80, 2]);
  assert.deepEqual(R.voiceKeyGet(258).b, [14, 15, 2, 1]);
  assert.deepEqual(R.voiceVolume(50).b, [14, 11, 2, 50]);
  assert.deepEqual(R.voicePlay(2).b, [14, 11, 1, 2]);
  assert.deepEqual(R.voiceHalt().b, [14, 11, 0, 0]);
  assert.deepEqual(R.voiceDelete(2).b, [14, 12, 4, 2, 255, 255]);
  assert.deepEqual(R.voiceUnmap(4).b, [14, 12, 3, 255, 4, 0]);
  assert.throws(() => R.voiceKeySet(4, 101, 2));
  assert.throws(() => R.voiceStart(0, 100, head).parse(pad([14, 3, 253])), /Parameter error/);
  const chunks = X.voiceChunks(Uint8Array.from({ length: 44 + 120 }, (_, i) => i));
  assert.deepEqual(chunks.map(c => c.b.length - 6), [58, 58, 4]);
  assert.deepEqual(chunks.map(c => c.b[2]), [44, 102, 160]);
});

test("special keycodes come from the vendor table", () => {
  assert.equal(K.describe(0xF500), "Macro 0");
  assert.equal(K.describe(0xF50F), "Macro 15");
  assert.equal(K.describe(0xF300), "Lighting effect");
  assert.equal(K.describe(0xF312), "Deco 1 brightness up");
  assert.equal(K.describe(0xF338), "Deco 3 direction");
  assert.equal(K.describe(0xF403), "Bluetooth 1");
  assert.equal(K.describe(0xF407), "Battery level");
  assert.equal(K.describe(0xF101), "Fn1");
  assert.equal(K.describe(0xF209), "Lock Win key");
  assert.equal(K.describe(0x5310), "Xbox A");
  assert.equal(K.describe(0xC008), "Classic button 4");
  assert.equal(K.describe(0xD305), "Classic DIR_DOWN");
  assert.equal(K.describe(0x1815), "Win+R");
  assert.equal(K.describe(0x218A), "Mail");
  assert.equal(K.describe(0x88), "Intl 2 (kana)");
  assert.equal(K.classify(0xC800), "gamepad");
  assert.equal(K.classify(0xF500), "macro");
  assert.equal(K.classify(0xF403), "wireless");
  assert.equal(K.describe(500), "Right Shift");
  assert.equal(K.describe(503), "Right Win");
  assert.equal(K.canAssign(0xF500), false);
  assert.equal(K.canAssign(0xF500, true), true);
  assert.equal(K.canAssign(0xF50F, true), true);
  assert.equal(K.canAssign(0xF510, true), false);
  for (const code of [0xF200, 0xF201, 0xF203, 0xF101, 0xF300, 0xC800, 0xF403, 0xF338, 0x5208]) assert.equal(K.canAssign(code, true), true, String(code));
  for (const code of [0xF204, 0xF339, 0xF408, 3, 0x10000, -1, 1.5]) assert.equal(K.canAssign(code, true), false, String(code));
  assert.equal(K.canAssign(500), true);
  assert.equal(K.fullGroups.Macros.length, 16);
  assert.equal(K.fullGroups.Lighting.length, 36);
  assert.equal(K.fullGroups.Gamepad.length, 58);
  assert.ok(K.fullGroups.Letters.length === 26);
  assert.equal(K.groups.Macros, undefined);
  assert.equal(R.keySet(0, 1, 2, 500).b[5], 229);
  assert.equal(R.keySet(0, 1, 2, 503).b[5], 231);
  assert.deepEqual(R.keySet(0, 1, 2, 0xF500).b, [3, 4, 0, 1, 2, 0, 0xF5]);
});

test("vendor keycode names all resolve", () => {
  const file = path.join(__dirname, "..", "xsyd", "protocol.js");
  const text = fs.readFileSync(file, "utf8");
  assert.equal(/\/\/|\/\*/.test(text), false);
  assert.equal(text.includes(String.fromCharCode(8212)), false);
  const all = Object.values(K.fullGroups).flat();
  for (const code of all) assert.notEqual(K.classify(code), "other", String(code));
  for (const code of all) assert.equal(K.canAssign(code, true), true, String(code));
});

test("the simulated keyboard answers every new request", async () => {
  const { dev, drv } = await session({ dc: true });
  assert.deepEqual(await drv.run(R.macroInfo()), { count: 16, capacity: 1000 });
  assert.equal((await drv.run(R.macroHead(2))).valid, false);
  await drv.run(R.macroHeadSet(2, { actNum: 3, repNum: 7, mode: 2 }));
  assert.deepEqual(await drv.run(R.macroHead(2)), { id: 2, valid: true, actNum: 3, repNum: 7, mode: 2 });
  await drv.run(R.macroHeadSet(2, { actNum: 3, repNum: 7, mode: 5 }));
  assert.equal((await drv.run(R.macroHead(2))).repNum, 65535);
  const events = [ev(true, 5, 4), ev(false, 32767, 4), ev(true, 0, 500)];
  await drv.run(R.macroPageSet(2, 1, events));
  const page = await drv.run(R.macroPage(2, 1));
  assert.deepEqual(page.slice(0, 3), [ev(true, 5, 4), ev(false, 32767, 4), ev(true, 0, 229)]);
  assert.deepEqual(page[14], ev(false, 0, 0));
  assert.deepEqual((await drv.run(R.macroPage(2, 0)))[0], ev(false, 0, 0));

  const keys = Array.from({ length: 15 }, (_, i) => ({ r: i, g: 2 * i, b: 255 - i, custom: i % 2 === 0 }));
  await drv.run(R.keyColorSet(0, 1, keys));
  assert.deepEqual(await drv.run(R.keyColorGet(0, 1)), keys);
  assert.deepEqual((await drv.run(R.keyColorGet(0, 0)))[0], { r: 0, g: 0, b: 0, custom: false });
  await drv.run(R.capsColorSet([9, 8, 7]));
  assert.deepEqual(dev.caps, [9, 8, 7]);

  assert.equal(await drv.run(R.dcInfo()), true);
  assert.deepEqual(await drv.run(R.dcSet(0, "base", { open: 3, mode: 5, speed: 50, backward: true })), { open: 3, mode: 5, speed: 50, backward: true });
  assert.deepEqual(await drv.run(R.dcGet(0, "base")), { open: 3, mode: 5, speed: 50, backward: true });
  const pal = Array.from({ length: 8 }, (_, i) => ({ r: i, g: i + 1, b: i + 2, a: 255 - i }));
  assert.deepEqual(await drv.run(R.dcSet(1, "palette", pal)), pal);
  assert.deepEqual(await drv.run(R.dcSet(1, "correction", { r: 10, g: 20, b: 30 })), { r: 10, g: 20, b: 30 });
  assert.equal(await drv.run(R.dcSet(1, "brightness", 40)), 40);
  assert.equal(await drv.run(R.dcSet(1, "index", 6)), 6);
  const px = { r: 1, g: 2, b: 3, a: 4 };
  assert.deepEqual((await drv.run(R.dcFrameSet(1, 3, [px])))[0], px);
  assert.deepEqual((await drv.run(R.dcFrameGet(1, 3)))[0], px);
  assert.deepEqual((await drv.run(R.dcFrameGet(1, 4)))[0], { r: 0, g: 0, b: 0, a: 0 });
  assert.deepEqual((await drv.run(R.dcDirect(0, 0, [px, px])))[1], px);
  assert.deepEqual(await drv.run(R.dcCapsSet(px)), px);
  assert.equal(await drv.run(R.dcEnabledGet()), false);
  assert.equal(await drv.run(R.dcEnabledSet(true)), true);
  assert.equal(await drv.run(R.dcEnabledGet()), true);
  assert.equal(await (async () => { const s = await session(); return s.drv.run(R.dcInfo()); })(), false);

  assert.equal(await drv.run(R.calibrate(true)), 0);
  assert.equal(dev.calibrating, true);
  assert.equal(await drv.run(R.calibrate(false)), 1);
  assert.equal(dev.calibrating, false);
  const row = await drv.run(R.liveRow(1, 2));
  assert.equal(row.length, X.COLS);
  assert.deepEqual(row.slice(0, 2), [2200, 2201]);
  assert.equal(await drv.run(R.reset(3)), 3);
  assert.deepEqual(dev.resets, [3]);

  assert.equal((await drv.run(R.handleGet())).enabled, false);
  await drv.run(R.handleSet(2));
  assert.deepEqual(await drv.run(R.handleGet()), { xbox: true, normal: true, enabled: true, mode: 2, xVid: 0x1234, xPid: 0x5678, nVid: 0x4321, nPid: 0x8765, compat: false });
  await drv.run(R.handleCompatSet(true));
  assert.equal((await drv.run(R.handleGet())).compat, true);
  await drv.run(R.handleSet(0));
  assert.equal((await drv.run(R.handleGet())).enabled, false);
  assert.equal((await drv.run(R.hapticGet())).enabled, true);
  await drv.run(R.hapticSet());
  assert.equal((await drv.run(R.hapticGet())).enabled, false);

  assert.deepEqual(await drv.run(R.displayInfo()), { type: 0, gifNum: 1, width: 320, height: 172 });
  assert.equal(await drv.run(R.displayClear(0, 1, 320 * 172 * 2)), true);
  const stream = X.screenFrames([new Uint8Array(2 * 2 * 4)], 2, 2);
  for (const q of X.screenChunks(stream)) await drv.run(q);
  await drv.run(R.displayBoot(0));
  assert.equal(dev.screen.slot, 0);
  assert.equal(dev.screen.bytes, 110080);
  assert.equal(dev.screen.chunks.length, 74);
  assert.equal(dev.screen.chunks[73].size, 8);
  assert.equal(dev.boot, 0);

  const wav = Uint8Array.from([...X.wavHeader(1, 16000, 16, 100), ...Array.from({ length: 100 }, (_, i) => i + 1)]);
  assert.deepEqual(await drv.run(R.voiceStart(1, wav.length, wav.subarray(0, 44))), { busy: false, number: 1, size: 144 });
  for (const q of X.voiceChunks(wav)) await drv.run(q);
  assert.deepEqual(await drv.run(R.voiceStop(1, wav.length, "hi")), { number: 1, size: 144, name: "hi" });
  assert.deepEqual(await drv.run(R.voiceInfo(1)), { number: 1, size: 144, name: "hi" });
  assert.deepEqual(await drv.run(R.voiceInfo(2)), { number: 2, size: 0, name: "" });
  assert.deepEqual(Array.from(dev.voices.get(1).data.slice(44)), Array.from(wav.slice(44)));
  assert.equal((await drv.run(R.voiceParams())).samplingRate, 16000);
  assert.equal((await drv.run(R.voiceTrumpets())).col1, 2);
  await drv.run(R.voiceKeySet(4, 80, 1));
  assert.deepEqual(await drv.run(R.voiceKeyGet(0)), { code: 4, volume: 80, number: 1 });
  await assert.rejects(drv.run(R.voiceKeyGet(5)), /Index not found/);
  await drv.run(R.voiceVolume(30));
  await drv.run(R.voicePlay(1));
  assert.equal(dev.volume, 30);
  assert.equal(dev.playing, 1);
  await drv.run(R.voiceHalt());
  assert.equal(dev.playing, null);
  await drv.run(R.voiceUnmap(4));
  await assert.rejects(drv.run(R.voiceKeyGet(0)), /Index not found/);
  await drv.run(R.voiceDelete(1));
  assert.equal((await drv.run(R.voiceInfo(1))).name, "");
});

test("advanced SOCDV2 and SOCD4 keys round trip on the simulated keyboard", async () => {
  const { drv } = await session();
  for (const q of R.higherSet(1, 2, { mode: 10, row2: 3, col2: 4, row3: 5, col3: 6, kcs: [10, 11, 12], delay: 7, socd: 2 })) await drv.run(q);
  assert.deepEqual(await drv.run(R.higherGet(1, 2)), { mode: 10, name: "SOCDV2", row2: 3, col2: 4, row3: 5, col3: 6, kcs: [10, 11, 12], delay: 7, socd: 2 });
  assert.deepEqual((await drv.run(R.higherGet(5, 6))).kcs, [12, 11, 10]);
  const m = [{ row: 1, col: 2, kc: 4 }, { row: 3, col: 4, kc: 5 }, { row: 5, col: 6, kc: 6 }, { row: 0, col: 1, kc: 7 }];
  for (const q of R.higherSet(1, 2, { mode: 15, socd: 3, members: m })) await drv.run(q);
  assert.deepEqual(await drv.run(R.higherGet(1, 2)), { mode: 15, name: "SOCD4", socd: 3, members: m });
  for (const q of R.higherSet(1, 2, { mode: 15, socd: 1, members: m.slice(0, 2) })) await drv.run(q);
  assert.deepEqual((await drv.run(R.higherGet(3, 4))).members, m.slice(0, 2));
});
