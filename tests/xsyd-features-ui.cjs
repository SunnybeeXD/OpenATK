const { test } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
require("../xsyd/protocol.js");
require("../xsyd/protocol3.js");
const X = global.XSYD;
const V = global.XSYD3;
const page = fs.readFileSync(path.join(__dirname, "../xsyd/index.html"), "utf8");

test("the page loads both drivers and picks by device, with a v3 demo", () => {
  assert.match(page, /<script src="protocol\.js"><\/script>\s*<script src="protocol3\.js"><\/script>/);
  assert.match(page, /XSYD3\.isV3\(dev\)/);
  assert.match(page, /new XSYD3\.DemoDevice/);
  assert.match(page, /typeof R\[n\] === "function"/);
  assert.match(page, /\["Protocol", S\.v3 \? "v3" : "v2"\]/);
});

test("the page assigns full code groups and every new tab has its panel", () => {
  assert.match(page, /K\.fullGroups/);
  assert.match(page, /K\.canAssign\(code, true\)/);
  for (const id of ["macros", "calItem", "liveItem", "paintItem", "capsItem", "dcItem", "padItem", "hapItem", "screenItem", "voiceItem", "resetItem"]) assert.match(page, new RegExp(`id="${id}"`), id);
  assert.match(page, /data-tab="macros"/);
  assert.equal(page.includes(String.fromCharCode(8212)), false);
  assert.equal(/^\s*\/\/|\/\*[^"]*\*\/|<!--/m.test(page), false);
});

test("full codes are assignable only with the flag", () => {
  for (const code of [0xF100, 0xF200, 0xF300, 0xF403, 0xF50F, 0xC800]) {
    assert.equal(X.keys.canAssign(code), false, String(code));
    assert.equal(X.keys.canAssign(code, true), true, String(code));
  }
  const all = Object.values(X.keys.fullGroups).flat();
  assert.ok(all.includes(0xF500) && all.includes(0xF50F) && all.includes(0xF200));
  assert.ok(all.every(c => X.keys.canAssign(c, true)));
});

test("v3 per key colours read and write the whole matrix", async () => {
  const dev = new V.DemoDevice();
  const drv = new V.Driver(dev, { timeout: 200 });
  await drv.open();
  drv.writes = true;
  const R = V.req;
  const a = Array.from({ length: 15 }, (_, i) => ({ r: 10 + i, g: 0, b: 255, custom: true }));
  const b = Array.from({ length: 3 }, () => ({ r: 1, g: 2, b: 3, custom: true }));
  await drv.run(R.keyColorSet(0, 1, a));
  await drv.run(R.keyColorSet(0, 3, b));
  assert.deepEqual(await drv.run(R.keyColorGet(0, 1)), a);
  assert.deepEqual((await drv.run(R.keyColorGet(0, 3))).slice(0, 3), b);
  assert.equal((await drv.run(R.keyColorGet(0, 0)))[0].custom, false);
  const stream = new V.Stream();
  const writes = dev.sent.flatMap(r => stream.push(r)).filter(f => f.main === 4 && f.sub === 4);
  assert.equal(writes.length, 2);
  for (const f of writes) {
    assert.equal(f.payload.length, 7 + 126 * 4);
    assert.deepEqual(Array.from(f.payload.slice(1, 7)), [0, 0, 0, 0, 126, 0]);
  }
  assert.equal(dev.colors[0].slice(15 * 4, 15 * 4 + 4).join(), [255, 0, 10, 0].join());
  await assert.rejects(() => drv.run(R.keyColorSet(0, 9, a)), /past the end/);
});
