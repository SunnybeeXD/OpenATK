const { test } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
require("../venom/protocol.js");
require("../venom/layouts.js");
const V = global.VENOM;
const L = global.VENOM_LAYOUTS;
const R = V.req;
const read = p => fs.readFileSync(path.join(__dirname, "..", p), "utf8");
const hub = read("index.html");
const page = read("venom/index.html");

async function session() {
  const dev = new V.DemoDevice();
  const drv = new V.Driver(dev, { timeout: 200 });
  await drv.open();
  drv.writes = true;
  return { dev, drv };
}

test("only the config collection is claimed, never the bootloader", () => {
  assert.deepEqual(V.FILTERS, [{ vendorId: 0x534B, usagePage: 0xFF53, usage: 0x61 }]);
  const cfg = { vendorId: 0x534B, collections: [{ usagePage: 0xFF53, usage: 0x61, outputReports: [{}] }] };
  const boot = { vendorId: 0x534B, collections: [{ usagePage: 0xFF53, usage: 0x62, outputReports: [{}] }] };
  assert.equal(V.pickCommand([boot, cfg]), cfg);
  assert.equal(V.pickCommand([boot]), null);
  const src = read("venom/protocol.js");
  assert.ok(!/0xef\b/i.test(src));
  assert.ok(!/0x62\b/.test(src));
});

test("frames are 64 bytes and bad input is refused", () => {
  const f = V.frame([2]);
  assert.equal(f.length, 64);
  assert.throws(() => V.frame([256]));
  assert.throws(() => V.frame(new Array(65).fill(0)));
});

test("per-key writes are big endian with a key count", () => {
  assert.deepEqual(R.actuationSet(300, [1, 2]).b, [0xa0, 1, 44, 2, 1, 2]);
  assert.deepEqual(R.rtModeSet(2, [5]).b, [0xa3, 0, 2, 1, 5]);
  assert.throws(() => R.actuationSet(10, [1, 2, 3, 4, 5, 6, 7, 8, 9]));
  assert.throws(() => R.actuationSet(10, [1, 1]));
  assert.throws(() => R.switchSet(99, [1]));
  assert.deepEqual(R.keySet(1, 30, { type: 1, code: 0x5221, set: 0 }).b.slice(0, 9), [0x57, 1, 1, 0, 0x21, 0x52, 0, 0, 30]);
  assert.throws(() => R.keySet(0, 1, { type: 10, code: 0, set: 0 }));
  assert.deepEqual(R.profileRename(2, "ab").b, [0x10, 1, 2, 2, 0xfd, 97, 98]);
  assert.throws(() => R.profileRename(0, "x".repeat(31)));
});

test("SOCD frames pair both keys and decode back", () => {
  const f = V.socdFrames(4, 7, "first", true).map(q => q.b);
  assert.deepEqual(f, [[0xac, 0, 7, 1, 4], [0xac, 0, 4, 1, 7], [0xad, 0, 4 | 0xc0, 1, 4], [0xad, 0, 5 | 0xc0, 1, 7]]);
  assert.equal(V.socdChoice(4 | 0xc0, 5 | 0xc0), "first");
  assert.equal(V.socdChoice(0, 0), "off");
  assert.throws(() => V.socdFrames(3, 3, "last", false));
});

test("limits follow units per mm and switch travel", () => {
  const l = V.limits({ perMm: 20, minRaw: 0, fine: false }, 3.4);
  assert.deepEqual(l.act, [2, 66]);
  assert.deepEqual(l.rt, [2, 40]);
  assert.deepEqual(l.dead, [0, 10]);
  assert.equal(V.limits({ perMm: 100, fine: true }, 4).act[0], 6);
});

test("layouts have sane widths and no overlaps", () => {
  const width = k => Math.max(...k.map(x => x.x + x.w));
  assert.equal(width(V.visibleKeys(L[0x3301] || L["3301"], 0)) > 14, true);
  for (const [pid, lay] of Object.entries(L)) {
    for (const o of [0, 1, 2]) {
      const keys = V.visibleKeys(lay, o);
      assert.ok(keys.length > 30, pid);
      keys.forEach(a => keys.forEach(b => {
        if (a !== b && a.y === b.y) assert.ok(a.x + a.w <= b.x + 1e-6 || b.x + b.w <= a.x + 1e-6, `${pid} overlap ${a.key}/${b.key}`);
      }));
    }
  }
});

test("demo round trips writes", async () => {
  const { drv } = await session();
  const info = await drv.run(R.info());
  assert.ok(info.perMm > 0);
  await drv.run(R.actuationSet(40, [3, 4]));
  const act = await V.readChunks(drv, c => R.actuation(c));
  assert.equal(act[3], 40);
  assert.equal(act[4], 40);
  await drv.run(R.keySet(0, 10, { type: 1, code: 41, set: 0 }));
  const codes = await drv.run(R.keyCode(0, 0));
  assert.equal(codes[10], 41);
  await drv.run(R.profileRename(1, "Valorant"));
  assert.equal(await drv.run(R.profileName(1)), "Valorant");
  await drv.close();
});

test("writes are refused until turned on", async () => {
  const dev = new V.DemoDevice();
  const drv = new V.Driver(dev, { timeout: 200 });
  await drv.open();
  await assert.rejects(drv.run(R.actuationSet(40, [1])), /turned off/);
  await drv.close();
});

test("hub lists Venom and offers it in the keyboard picker", () => {
  assert.match(hub, /brand\('venom', 'Venom', \[\{ vendorId: 0x534B, usagePage: 0xFF53, usage: 0x61 \}\]\)/);
  assert.match(hub, /venom: 'assets\/venom\/keyboard\.svg'/);
  assert.match(hub, /\['xsyd', 'venom'\]/);
  assert.ok(fs.existsSync(path.join(__dirname, "../assets/venom/keyboard.svg")));
});

test("page is wired for embed, demo and CSP like the other pages", () => {
  assert.match(page, /Content-Security-Policy/);
  assert.match(page, /protocol\.js/);
  assert.match(page, /layouts\.js/);
  assert.match(page, /embed/);
  assert.match(page, /demo/);
});

test("new files have no em dashes and protocol code has no comments", () => {
  for (const f of ["venom/index.html", "venom/protocol.js", "venom/layouts.js", "docs/venom-protocol.md", "assets/venom/keyboard.svg"]) {
    assert.ok(!read(f).includes("\u2014"), f);
  }
  for (const f of ["venom/protocol.js", "venom/layouts.js"]) {
    assert.ok(!/^\s*\/\/|\/\*/m.test(read(f)), f);
  }
});
