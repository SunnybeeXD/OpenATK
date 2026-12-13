(function (root) {
  "use strict";

  const FILTERS = [
    [7334, 17699, 65456, 1], [7334, 14083, 65456, 1], [7334, 12295, 65456, 1], [7334, 2104, 65456, 1], [7334, 17413, 65456, 1], [7334, 11274, 65456, 1],
    [7334, 17410, 65456, 1], [7334, 6664, 65456, 1], [7334, 15361, 65456, 1], [7334, 2100, 65456, 1], [7334, 259, 65456, 1], [7334, 14337, 65456, 1],
    [7334, 17409, 65456, 1], [7334, 12289, 65456, 1], [7334, 5380, 65456, 1], [7334, 12291, 65456, 1], [7334, 1330, 65456, 1], [7334, 17156, 65456, 1],
    [7334, 5384, 65456, 1], [7334, 17155, 65456, 1], [7334, 14082, 65456, 1], [7334, 17673, 65456, 1], [14502, 10450, 65456, 1], [14502, 10461, 65456, 1],
    [14502, 10012, 65456, 1], [14502, 10465, 65456, 1], [7334, 2596, 65456, 1], [7334, 14611, 65456, 1], [7334, 7203, 65456, 1], [7334, 6930, 65456, 1],
    [7334, 25345, 65456, 1], [7334, 24577, 65456, 1], [7334, 5383, 65456, 1], [7334, 17696, 65456, 1], [7334, 24833, 65456, 1], [7334, 2321, 65456, 1],
    [7334, 19466, 65456, 1], [7334, 7200, 65456, 1], [7334, 26369, 65456, 1], [7334, 23554, 65456, 1], [7334, 22788, 65456, 1], [7334, 6667, 65456, 1],
    [7334, 22786, 65456, 1], [7334, 15628, 65456, 1], [7334, 7201, 65456, 1], [7334, 19203, 65456, 1], [7334, 19204, 65456, 1], [14502, 10017, 65456, 1],
    [7334, 19462, 65456, 1], [7334, 11283, 65456, 1], [7334, 11284, 65456, 1], [6790, 65153, 65456, 1], [14621, 8194, 65456, 1], [7334, 12296, 65456, 1],
    [7334, 23553, 65456, 1], [7334, 14610, 65456, 1], [7334, 4620, 65456, 1], [7334, 6932, 65456, 1], [7334, 22787, 65456, 1], [7334, 22785, 65456, 1],
    [14108, 53251, 65456, 1], [7334, 7199, 65456, 1], [7334, 14612, 65456, 1], [7334, 9220, 65456, 1], [7334, 23041, 65456, 1], [7334, 2313, 65456, 1],
    [7334, 15626, 65456, 1], [7334, 11279, 65456, 1], [7334, 15625, 65456, 1], [7334, 11282, 65456, 1], [7334, 11277, 65456, 1], [7334, 11278, 65456, 1],
    [7334, 6921, 65456, 1], [14342, 10017, 65456, 1], [7334, 2122, 65456, 1], [7334, 59137, 65456, 1], [7334, 21510, 65456, 1], [7334, 6931, 65456, 1],
    [7334, 22017, 65456, 1], [7334, 6917, 65456, 1], [7334, 10754, 65456, 1], [7334, 13572, 65456, 1], [7334, 13573, 65456, 1], [7334, 2595, 65456, 1],
    [7334, 22273, 65456, 1], [7334, 2311, 65456, 1], [7334, 5386, 65456, 1], [7334, 15624, 65456, 1], [7334, 2319, 65456, 1], [7334, 22529, 65456, 1],
    [7334, 2317, 65456, 1], [7334, 21509, 65456, 1], [7334, 2318, 65456, 1], [7334, 7195, 65456, 1], [7334, 17697, 65456, 1], [7334, 15627, 65456, 1],
    [7334, 2123, 65456, 1], [7334, 2124, 65456, 1], [7334, 13574, 65456, 1], [7334, 14598, 65456, 1], [7334, 2312, 65456, 1], [7334, 7194, 65456, 1],
    [7334, 14593, 65456, 1], [7334, 7684, 65456, 1], [7334, 14597, 65456, 1], [7334, 21761, 65456, 1], [7334, 1335, 65456, 1], [7334, 1033, 65456, 1],
    [7334, 6927, 65456, 1], [7334, 14603, 65456, 1], [7334, 7193, 65456, 1], [7334, 14604, 65456, 1], [7334, 6929, 65456, 1], [7334, 17679, 65456, 1],
    [7334, 2107, 65456, 1], [7334, 7192, 65456, 1], [7334, 17682, 65456, 1], [7334, 6666, 65456, 1], [7334, 2120, 65456, 1], [7334, 7180, 65456, 1],
    [7334, 19460, 65456, 1], [7334, 17680, 65456, 1], [7334, 17681, 65456, 1], [7334, 17683, 65456, 1], [7334, 17684, 65456, 1], [7334, 17685, 65456, 1],
    [7334, 17686, 65456, 1], [7334, 17687, 65456, 1], [7334, 17688, 65456, 1], [7334, 17690, 65456, 1], [7334, 17691, 65456, 1], [7334, 17693, 65456, 1],
    [7334, 17694, 65456, 1], [7334, 2121, 65456, 1], [7334, 19458, 65456, 1], [7334, 1325, 65456, 1], [7334, 14605, 65456, 1], [7334, 2316, 65456, 1],
    [7334, 1332, 65456, 1], [7334, 18434, 65456, 1], [7334, 9219, 65456, 1], [7334, 19713, 65456, 1], [7334, 18179, 65456, 1], [7334, 20481, 65456, 1],
    [7334, 20482, 65456, 1], [7334, 7189, 65456, 1], [7334, 7187, 65456, 1], [7334, 7185, 65456, 1], [14502, 10462, 65456, 1], [7334, 11273, 65456, 1],
    [7334, 17689, 65456, 1], [7334, 7188, 65456, 1], [7334, 17692, 65456, 1], [7334, 14852, 65456, 1], [7334, 12294, 65456, 1], [7334, 13571, 65456, 1],
    [7334, 1333, 65456, 1], [7334, 7184, 65456, 1], [7334, 7683, 65456, 1], [7334, 11275, 65456, 1], [7334, 2147, 65456, 1], [7334, 11272, 65456, 1],
    [7334, 53250, 65456, 1], [7334, 7183, 65456, 1], [7334, 261, 65456, 1], [7334, 10459, 65456, 1], [7334, 779, 65456, 1], [7334, 5382, 65456, 1],
    [7334, 17672, 65456, 1], [7334, 11276, 65456, 1], [7334, 17675, 65456, 1], [7334, 53249, 65456, 1], [7334, 12290, 65456, 1], [7334, 7172, 65456, 1],
    [7334, 7178, 65456, 1], [7334, 2309, 65456, 1], [7334, 2310, 65456, 1], [7334, 10450, 65456, 1], [7334, 10449, 65456, 1], [7334, 10448, 65456, 1],
    [7334, 2110, 65456, 1], [7334, 1321, 65456, 1], [7334, 14081, 65456, 1], [7334, 260, 65456, 1], [7334, 1319, 65456, 1], [7334, 15873, 65456, 1],
    [7334, 16897, 65456, 1], [7334, 16642, 65456, 1], [7334, 16385, 65456, 1], [7334, 9475, 65456, 1], [7334, 9473, 65456, 1], [7334, 7939, 65456, 1],
    [7334, 2570, 65456, 1], [7334, 2068, 65456, 1], [7334, 1297, 65456, 1], [7334, 20737, 65456, 1], [7334, 19457, 65456, 1], [7334, 14599, 65456, 1],
    [7334, 19459, 65456, 1], [7334, 7425, 65456, 1], [7334, 1323, 65456, 1], [7334, 19969, 65456, 1], [7334, 6405, 65456, 1], [7334, 1327, 65456, 1],
    [7334, 1322, 65456, 1], [7334, 21249, 65456, 1], [14502, 10014, 65456, 1], [7334, 16130, 65456, 1], [7334, 19713, 65408, 1], [7334, 20225, 65408, 1],
    [7334, 21506, 65408, 1], [7334, 5382, 65408, 1], [6790, 33536, 65408, 1], [6790, 33536, 65456, 1], [7334, 21506, 65456, 1], [7334, 20225, 65456, 1],
    [7334, 17670, 65456, 1], [7334, 17671, 65456, 1], [7334, 17674, 65456, 1], [7334, 17676, 65456, 1], [7334, 17677, 65456, 1], [7334, 17678, 65456, 1],
    [7334, 17695, 65456, 1], [12771, 4896, 65456, 1], [7334, 30465, 65456, 1], [7334, 4151, 65456, 1], [15522, 4151, 65456, 1], [15522, 30465, 65456, 1],
    [15522, 22320, 65456, 1], [15522, 14622, 65456, 1], [15522, 29441, 65456, 1], [15522, 19713, 65456, 1], [15522, 2604, 65456, 1], [15522, 2605, 65456, 1],
    [7334, 12308, 65456, 1],
  ].map(([vendorId, productId, usagePage, usage]) => ({ vendorId, productId, usagePage, usage }));
  const isV3 = d => !!d && FILTERS.some(f => f.vendorId === d.vendorId && f.productId === d.productId);

  const LAYERS = 4;
  const ROWS = 6;
  const COLS = 21;
  const RATE_HZ = [8000, 4000, 2000, 1000, 500, 250, 125];
  const HIGHER = ["None", "DKS", "MPT", "MT", "TGL", "END", "SOCD", "RS"];

  class ReplyError extends Error {
    constructor(message, reply) {
      super(message);
      this.name = "ReplyError";
      this.reply = reply || null;
    }
  }

  const hex2 = n => n.toString(16).padStart(2, "0");
  const hex4 = n => "0x" + n.toString(16).toUpperCase().padStart(4, "0");
  const u16 = (r, i) => r[i] | (r[i + 1] << 8);
  const put16 = v => [v & 255, (v >> 8) & 255];
  const u32 = (r, i) => (r[i] | (r[i + 1] << 8) | (r[i + 2] << 16) | (r[i + 3] << 24)) >>> 0;
  const put32 = v => [v & 255, (v >>> 8) & 255, (v >>> 16) & 255, (v >>> 24) & 255];
  const text = (r, a, z) => new TextDecoder("utf-8").decode(Uint8Array.from(Array.from(r.slice(a, z)).filter(x => x !== 0))).trim();

  function int(v, min, max, name) {
    if (!Number.isInteger(v) || v < min || v > max) throw new Error(`${name} must be a whole number from ${min} to ${max}`);
    return v;
  }

  const say = (what, got, want) => new ReplyError(`${what}: device said ${got}, expected ${want}`);
  const echo = (r, want, what) => {
    if (want.some((v, i) => r[i] !== v)) throw say(what, Array.from(r.slice(0, want.length)).join("/"), want.join("/"));
  };

  const TABLE = Uint32Array.from({ length: 256 }, (_, n) => {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xEDB88320 ^ (c >>> 1) : c >>> 1;
    return c >>> 0;
  });

  function crc32(bytes) {
    let c = 0xFFFFFFFF;
    for (const b of bytes) c = TABLE[(c ^ b) & 255] ^ (c >>> 8);
    return (c ^ 0xFFFFFFFF) >>> 0;
  }

  function frame(b, o = {}) {
    if (!Array.isArray(b) || b.length < 2 || b.length > 4098 || b.some(x => !Number.isInteger(x) || x < 0 || x > 255)) throw new Error("Bad frame");
    const body = [o.src === undefined ? 1 : o.src, o.dst === undefined ? 3 : o.dst, ...b];
    return Uint8Array.from([0xAA, 0x55, ...put16(b.length - 2), ...put16(crc32(body) & 0xFFFF), ...body]);
  }

  function chunk(f) {
    const out = [];
    for (let i = 0; i < f.length; i += 62) {
      const part = f.slice(i, i + 62);
      const r = new Uint8Array(64);
      r.set(put16(part.length));
      r.set(part, 2);
      out.push(r);
    }
    return out;
  }

  class Stream {
    constructor() {
      this.buf = [];
    }

    push(report) {
      const out = [];
      for (const x of Array.from(report).slice(2)) this.buf.push(x);
      for (;;) {
        const i = this.buf.findIndex((x, n) => x === 0xAA && this.buf[n + 1] === 0x55);
        if (i < 0) {
          this.buf = this.buf[this.buf.length - 1] === 0xAA ? [0xAA] : [];
          break;
        }
        if (i > 0) this.buf.splice(0, i);
        if (this.buf.length < 10) break;
        const len = u16(this.buf, 2);
        if (len > 4096) {
          this.buf.splice(0, 1);
          continue;
        }
        if (this.buf.length < 10 + len) break;
        const f = this.buf.splice(0, 10 + len);
        if ((crc32(f.slice(6)) & 0xFFFF) === u16(f, 4)) out.push({ src: f[6], dst: f[7], main: f[8], sub: f[9], payload: Uint8Array.from(f.slice(10)) });
      }
      return out;
    }
  }

  const get = (b, need, parse) => ({ b, need, parse });
  const set = (b, need, parse) => ({ b, need, parse, write: true });
  const same = r => r;
  const flags = (names, v) => Object.fromEntries(names.map((k, i) => [k, v === i]));

  const cfgJoin = ps => ps.flatMap((p, i) => Array.from(p.slice(i ? 2 : 13)));
  const cfgDone = ps => {
    const m = cfgJoin(ps);
    return m.length >= 2 && m.length >= 2 + m[0] * 32;
  };
  const cfgParse = ps => {
    const m = cfgJoin(ps);
    if (m[0] > 16) throw new ReplyError(`Config count ${m[0]} is out of range`, Uint8Array.from(m));
    return { total: m[0], current: m[1], names: Array.from({ length: m[0] }, (_, i) => text(m, 2 + 32 * i, 34 + 32 * i)) };
  };
  const cfgGet = () => ({ b: [5, 2, 0], need: 0, many: cfgDone, parse: cfgParse });
  const cfgPut = (names, idx) => ({
    b: [5, 2, 1, names.length, idx, ...names.flatMap(n => {
      const e = Array.from(new TextEncoder().encode(n)).slice(0, 32);
      return e.concat(new Array(32 - e.length).fill(0));
    })],
    need: 0, write: true, parse: same,
  });

  const rateRead = r => {
    const n = r[1];
    if (n > 16 || 4 + 2 * n > r.length) throw new ReplyError(`Rate list claims ${n} entries`, r);
    return { current: u16(r, 2), list: Array.from({ length: n }, (_, i) => u16(r, 4 + 2 * i)) };
  };
  const rateGet = () => get([5, 4, 0], 4, rateRead);
  const sleepGet = () => get([5, 5, 0], 5, r => [u16(r, 1), u16(r, 3)]);
  const sysGet = () => get([5, 3, 0], 3, r => ({ total: r[1], type: r[2] }));

  const parsePerf = r => {
    if (r[2] > 2) throw new ReplyError(`Unknown trigger mode ${r[2]}`, r);
    return {
      mode: r[2], normalPress: u16(r, 3), normalRelease: u16(r, 5), rtFirstTouch: u16(r, 7), rtPress: u16(r, 9), rtRelease: u16(r, 11),
      pressDead: u16(r, 13), releaseDead: u16(r, 15), axis: r[17], calibrate: r[18], axisV2Id: u16(r, 19), axisRangeMax: u16(r, 21), axisCoefficient: u16(r, 23),
    };
  };

  const lightRaw = area => get([4, 2, area, 0], 43, same);
  const lightEdit = (area, edit) => ({
    write: true,
    steps: async x => {
      const c = Array.from(await x(lightRaw(area)));
      edit(c);
      return x({ b: [4, 2, area, 1, ...c.slice(2, 43)], need: 0, write: true, parse: same });
    },
  });
  const rgb = (r, o) => ({ r: r[o + 2], g: r[o + 1], b: r[o], h: r[o + 3] });
  const bgr = (c, name) => [int(c.b, 0, 255, `${name} blue`), int(c.g, 0, 255, `${name} green`), int(c.r, 0, 255, `${name} red`), 0];

  const parseHead = r => ({ id: r[0], valid: r[1] === 1, actNum: u16(r, 2), repNum: u16(r, 4), mode: r[6] });
  const parsePage = r => Array.from({ length: Math.min(15, (r.length - 2) >> 2) }, (_, i) => {
    const v = u32(r, 2 + 4 * i);
    return { down: !!(v >>> 31), delay: (v >>> 16) & 0x7FFF, code: v & 0xFFFF };
  });

  async function colorMatrix(x, area) {
    const info = (await x(req.lightAreas())).find(a => a.index === area);
    if (!info) throw new Error(`Lighting area ${area} is not on this keyboard`);
    const len = info.rows * info.cols;
    const r = await x(get([4, 3, area, 0, 0, 0, 0, ...put16(len)], 7, same));
    const list = Array.from({ length: Math.min(len, (r.length - 7) >> 2) }, (_, i) => {
      const o = 7 + 4 * i;
      return { r: r[o + 2], g: r[o + 1], b: r[o], custom: !!(r[o] | r[o + 1] | r[o + 2]) };
    });
    return { list };
  }

  const req = {
    protocol: () => get([1, 1], 4, r => ({ main: r[0], sub: r[1], hardware: r[2], software: r[3] })),
    info: () => get([1, 2], 41, r => ({
      type: r[0], subtype: r[1], boardId: u32(r, 2),
      app: Array.from(r.slice(6, 10)).join("."),
      pcb: Array.from(r.slice(10, 14)).join("-"),
      runMode: r[14],
      serial: Array.from(r.slice(15, 29)).map(hex2).join("").toUpperCase(),
      build: text(r, 29, 41),
    })),
    features: () => get([1, 3], 4, r => ({
      switches: flags(["mechanical", "magnetic", "optical", "inductive", "magnetic3D"], r[0]),
      connections: { usb: r[1] === 0, g24: r[1] === 1, ble: r[1] === 2, usb3: false },
      basic: { rgb: !!(r[2] & 1), knob: !!(r[2] & 2) },
      extended: flags(["smallScreen", "fullScreen", "haptic", "voicePlayback", "voiceRecognition", "gamepad", "dotMatrix"], r[3]),
    })),
    rateList: () => get([5, 4, 0], 4, r => rateRead(r).list.map(h => RATE_HZ.indexOf(h)).filter(c => c >= 0)),
    rateGet: () => get([5, 4, 0], 4, r => {
      const c = RATE_HZ.indexOf(rateRead(r).current);
      if (c < 0) throw new ReplyError(`Unknown report rate ${u16(r, 2)} Hz`, r);
      return c;
    }),
    rateSet: v => {
      int(v, 0, 6, "Report rate");
      return {
        write: true,
        steps: async x => {
          const i = (await x(rateGet())).list.indexOf(RATE_HZ[v]);
          if (i < 0) throw new Error("The keyboard does not support that report rate");
          await x(set([5, 4, 1, i], 2, same));
          return v;
        },
      };
    },
    systemGet: () => get([5, 3, 0], 3, r => {
      if (r[2] > 1) throw new ReplyError(`Unknown system code ${r[2]}`, r);
      return r[2];
    }),
    systemSet: v => {
      int(v, 0, 1, "System");
      return {
        write: true,
        steps: async x => {
          const s = await x(sysGet());
          await x(set([5, 3, 1, s.total, v], 2, r => {
            if (r[1] !== 0) throw new ReplyError("The keyboard refused the system change", r);
            return r;
          }));
          return v;
        },
      };
    },
    configCount: () => ({
      ...cfgGet(),
      parse: ps => {
        const c = cfgParse(ps);
        if (c.total < 1 || c.total > 10) throw new ReplyError(`Config count ${c.total} is out of range`);
        return c.total;
      },
    }),
    configGet: () => ({ ...cfgGet(), parse: ps => cfgParse(ps).current }),
    configSet: i => {
      int(i, 0, 9, "Config slot");
      return {
        write: true,
        steps: async x => {
          const c = await x(cfgGet());
          if (i >= c.total) throw new Error(`Config slot ${i} is not on this keyboard`);
          await x(cfgPut(c.names, i));
          return i;
        },
      };
    },
    configName: i => {
      int(i, 0, 9, "Config slot");
      return { ...cfgGet(), parse: ps => cfgParse(ps).names[i] || "" };
    },
    configRename: (i, name) => {
      int(i, 0, 9, "Config slot");
      const bytes = Array.from(new TextEncoder().encode(String(name)));
      if (!bytes.length) throw new Error("The name cannot be empty");
      if (bytes.length > 32) throw new Error("The name is longer than 32 bytes");
      if (bytes.some(b => b < 32 || b === 127)) throw new Error("The name has control characters");
      return {
        write: true,
        steps: async x => {
          const c = await x(cfgGet());
          if (i >= c.total) throw new Error(`Config slot ${i} is not on this keyboard`);
          const names = c.names.slice();
          names[i] = String(name);
          await x(cfgPut(names, c.current));
          return { ...c, names };
        },
      };
    },
    axisList: () => get([8, 7, 0], 2, r => {
      const n = r[1];
      if (2 + 2 * n > r.length) throw new ReplyError(`Axis list claims ${n} entries`, r);
      return Array.from({ length: n }, (_, i) => u16(r, 2 + 2 * i));
    }),
    axisDefaultGet: () => get([8, 9, 1], 2, r => r[1]),
    axisDefaultSet: v => {
      int(v, 0, 255, "Default axis");
      return set([8, 9, 0, v], 2, r => {
        if (r[1] !== v) throw say("Default axis", r[1], v);
        return r[1];
      });
    },
    axisDefaultParams: (id, max, coefficient) => {
      int(id, 0, 0xFFFF, "Switch id");
      int(max, 0, 0xFFFF, "Switch travel");
      int(coefficient, 0, 0xFFFF, "Switch coefficient");
      return set([8, 9, 0, ...put16(id), ...put16(max), ...put16(coefficient)], 7, r => ({ axisV2Id: u16(r, 1), axisRangeMax: u16(r, 3), axisCoefficient: u16(r, 5) }));
    },
    rtPrecision: () => get([8, 12, 0], 3, r => (r[1] ? r[1] / 1000 : null)),
    rtAccuracy: () => get([8, 12, 0], 3, r => ({ min: r[1] / 1000, step: r[2] / 1000 })),
    layoutStyle: row => {
      int(row, 0, ROWS - 1, "Row");
      return get([6, 5], 2 * ROWS * COLS, r => Array.from({ length: COLS }, (_, a) => {
        const o = u16(r, 2 * (row * COLS + a));
        return { row: ((o >> 11) & 31) / 4, col: ((o >> 4) & 127) / 4, ratio: o & 15 };
      }));
    },
    layoutRow: (layer, row) => {
      int(layer, 0, LAYERS - 1, "Layer");
      int(row, 0, ROWS - 1, "Row");
      return get([6, 1, layer], 1 + 2 * ROWS * COLS, r => Array.from({ length: COLS }, (_, i) => u16(r, 1 + 2 * (row * COLS + i))));
    },
    layoutRowSet: (layer, row, codes) => {
      int(layer, 0, LAYERS - 1, "Layer");
      int(row, 0, ROWS - 1, "Row");
      if (!Array.isArray(codes) || codes.length !== COLS) throw new Error(`A row needs ${COLS} key codes`);
      return set([6, 2, layer, row, ...codes.flatMap(c => put16(int(c, 0, 0xFFFF, "Key code")))], 0, same);
    },
    layoutDefault: (system, fn) => {
      int(system, 0, 1, "System");
      int(fn, 0, LAYERS - 1, "Layer");
      return get([6, 6, (system << 4) | fn], 85, r => {
        const pairs = Array.from({ length: r.length >> 1 }, (_, i) => ({ layer: r[2 * i], keycode: r[2 * i + 1] }));
        return { fn: r[84] & 15, system: r[84] >> 4, layout: Array.from({ length: 5 }, (_, a) => Array.from({ length: COLS }, (_, b) => pairs[a * COLS + b]).filter(Boolean).map(p => p.keycode)) };
      });
    },
    keyGet: (layer, row, col) => {
      int(layer, 0, LAYERS - 1, "Layer");
      int(row, 0, ROWS - 1, "Row");
      int(col, 0, COLS - 1, "Column");
      return get([6, 3, layer, row, col], 5, r => {
        echo(r, [layer, row, col], "Key");
        return u16(r, 3);
      });
    },
    keySet: (layer, row, col, code) => {
      int(layer, 0, LAYERS - 1, "Layer");
      int(row, 0, ROWS - 1, "Row");
      int(col, 0, COLS - 1, "Column");
      int(code, 0, 0xFFFF, "Key code");
      return set([6, 4, layer, row, col, ...put16(code)], 5, r => {
        echo(r, [layer, row, col], "Key");
        if (u16(r, 3) !== code) throw say("Key code", hex4(u16(r, 3)), hex4(code));
        return code;
      });
    },
    perfGet: (row, col) => {
      int(row, 0, ROWS - 1, "Row");
      int(col, 0, COLS - 1, "Column");
      return get([8, 1, row, col], 25, parsePerf);
    },
    perfSet: (row, col, p) => {
      int(row, 0, ROWS - 1, "Row");
      int(col, 0, COLS - 1, "Column");
      int(p.mode, 0, 2, "Mode");
      const t = ["normalPress", "rtFirstTouch", "rtPress", "rtRelease", "pressDead", "releaseDead"];
      for (const k of t) int(p[k], 0, 0xFFFF, k);
      int(p.axis, 0, 255, "axis");
      int(p.axisV2Id, 0, 0xFFFF, "axisV2Id");
      int(p.axisRangeMax, 0, 0xFFFF, "axisRangeMax");
      int(p.axisCoefficient, 0, 0xFFFF, "axisCoefficient");
      if (!p.axisV2Id && !p.axisRangeMax && !p.axisCoefficient) throw new Error("The switch parameters are all zero");
      return set([8, 2, row, col, p.mode, ...put16(p.normalPress), 0, 0, ...t.slice(1).flatMap(k => put16(p[k])), p.axis, 0, ...put16(p.axisV2Id), ...put16(p.axisRangeMax), ...put16(p.axisCoefficient)], 25, r => {
        const got = parsePerf(r);
        for (const k of ["mode", ...t, "axis", "axisV2Id", "axisRangeMax", "axisCoefficient"]) if (got[k] !== p[k]) throw say(`Key ${row}/${col} ${k}`, got[k], p[k]);
        return got;
      });
    },
    liveRow: (sub, row) => {
      int(sub, 0, 3, "Data type");
      int(row, 0, ROWS - 1, "Row");
      return get([8, 3, sub, row], 2, r => {
        echo(r, [sub, row], "Live data");
        return Array.from({ length: (r.length - 2) >> 1 }, (_, i) => u16(r, 2 + 2 * i));
      });
    },
    calibrate: start => {
      if (typeof start !== "boolean") throw new Error("Calibration needs true or false");
      return set([8, 6, start ? 0 : 1], 0, same);
    },
    lightAreas: () => get([4, 1], 1, r => {
      const n = r[0];
      if (n > 15 || 1 + 7 * n > r.length) throw new ReplyError(`Lighting area list claims ${n} entries`, r);
      return Array.from({ length: n }, (_, i) => ({ index: r[1 + 7 * i], format: r[2 + 7 * i], rows: u16(r, 3 + 7 * i), cols: u16(r, 5 + 7 * i), count: r[7 + 7 * i] }));
    }),
    lightDouble: () => get([4, 5, 1], 1, r => r[0] !== 0),
    lightSpecial: () => get([4, 5, 1], 2, r => r[1] || 1),
    lightGet: area => {
      int(area, 0, 5, "Lighting area");
      return get([4, 2, area, 0], 43, r => ({ area: r[0], open: r[2], mode: r[3], luminance: r[4], speed: r[5], backward: r[6] === 1, direction: r[6], color: r[10] }));
    },
    lightSet: (area, p) => {
      int(area, 0, 5, "Lighting area");
      int(p.open, 0, 3, "Lighting switch");
      int(p.mode, 0, 255, "Effect");
      int(p.luminance, 0, 100, "Brightness");
      int(p.speed, 0, 100, "Speed");
      int(p.color, 0, 7, "Colour slot");
      if (p.direction !== undefined) int(p.direction, 0, 3, "Direction");
      return lightEdit(area, c => {
        c[2] = p.open;
        c[3] = p.mode;
        c[4] = p.luminance;
        c[5] = p.speed;
        c[6] = p.direction !== undefined ? p.direction : (c[6] === 1) === !!p.backward ? c[6] : p.backward ? 1 : 0;
        c[10] = p.color;
      });
    },
    lightPaletteGet: area => {
      int(area, 0, 5, "Lighting area");
      return get([4, 2, area, 0], 43, r => Array.from({ length: 8 }, (_, i) => rgb(r, 11 + 4 * i)));
    },
    lightPaletteSet: (area, list) => {
      int(area, 0, 5, "Lighting area");
      if (!Array.isArray(list) || list.length !== 8) throw new Error("The palette needs 8 colours");
      const bytes = list.flatMap(c => bgr(c, "Palette"));
      return lightEdit(area, c => c.splice(11, 32, ...bytes));
    },
    lightFixGet: area => {
      int(area, 0, 5, "Lighting area");
      return get([4, 2, area, 0], 43, r => ({ r: r[7], g: r[8], b: r[9] }));
    },
    lightFixSet: (area, c) => {
      int(area, 0, 5, "Lighting area");
      const v = [int(c.r, 0, 100, "Red"), int(c.g, 0, 100, "Green"), int(c.b, 0, 100, "Blue")];
      return lightEdit(area, d => d.splice(7, 3, ...v));
    },
    lightSleepGet: () => get([5, 5, 0], 5, r => u16(r, 1)),
    lightSleepSet: min => {
      int(min, 0, 0xFFFF, "Lighting sleep");
      return {
        write: true,
        steps: async x => {
          const s = await x(sleepGet());
          await x(set([5, 5, 1, ...put16(min), ...put16(s[1])], 5, same));
          return min;
        },
      };
    },
    lightIndicatorGet: () => get([4, 5, 2, 0], 15, r => ({
      caps: !!(r[2] & 1), win: !!(r[2] & 2), num: !!(r[2] & 4),
      colors: [0, 1, 2].map(i => rgb(r, 3 + 4 * i)),
    })),
    lightIndicatorSet: p => {
      if (!Array.isArray(p.colors) || p.colors.length !== 3) throw new Error("The indicators need 3 colours");
      return set([4, 5, 2, 1, (p.caps ? 1 : 0) | (p.win ? 2 : 0) | (p.num ? 4 : 0), ...p.colors.flatMap(c => bgr(c, "Indicator"))], 0, same);
    },
    lightFnGet: () => get([4, 5, 3, 0], 6, r => ({ row: u16(r, 0), col: u16(r, 2), len: u16(r, 4), data: Array.from(r.slice(6)) })),
    lightFnSet: p => {
      int(p.row, 0, 0xFFFF, "Row");
      int(p.col, 0, 0xFFFF, "Column");
      int(p.len, 0, 0xFFFF, "Length");
      if (!Array.isArray(p.data) || p.data.some(b => !Number.isInteger(b) || b < 0 || b > 255)) throw new Error("The colour data must be bytes");
      return set([4, 5, 3, 1, ...put16(p.row), ...put16(p.col), ...put16(p.len), ...p.data], 0, same);
    },
    keyColorGet: (area, block) => {
      int(area, 0, 5, "Lighting area");
      int(block, 0, 0xFFFF / 15 | 0, "Block");
      return {
        steps: async x => (await colorMatrix(x, area)).list.slice(block * 15, block * 15 + 15),
      };
    },
    keyColorSet: (area, block, list) => {
      int(area, 0, 5, "Lighting area");
      int(block, 0, 0xFFFF / 15 | 0, "Block");
      if (!Array.isArray(list) || list.length < 1 || list.length > 15) throw new Error("A block holds 1 to 15 colours");
      list.forEach(c => bgr(c, "Key"));
      return {
        write: true,
        steps: async x => {
          const { list: all } = await colorMatrix(x, area);
          if (block * 15 + list.length > all.length) throw new Error(`Block ${block} is past the end of the ${all.length} key matrix`);
          const next = all.slice();
          list.forEach((c, i) => { next[block * 15 + i] = c; });
          const data = next.flatMap(c => (c.custom ? bgr(c, "Key") : [0, 0, 0, 0]));
          await x({ b: [4, 4, area, 0, 0, 0, 0, ...put16(next.length), ...data], need: 0, write: true, send: true, parse: () => list });
          return list;
        },
      };
    },
    higherGet: (row, col) => {
      int(row, 0, ROWS - 1, "Row");
      int(col, 0, COLS - 1, "Column");
      return get([9, 1, row, col, 0], 3, r => {
        echo(r, [row, col], "Advanced key");
        return parseHigher(r);
      });
    },
    higherSet: (row, col, h) => {
      int(row, 0, ROWS - 1, "Row");
      int(col, 0, COLS - 1, "Column");
      return packHigher(row, col, h).map(b => set(b, 0, same));
    },
    macroInfo: () => ({ local: true, parse: () => ({ count: 16, capacity: 960 }) }),
    macroHead: id => {
      int(id, 0, 255, "Macro");
      return get([7, 1, id], 7, r => {
        echo(r, [id], "Macro");
        return parseHead(r);
      });
    },
    macroHeadSet: (id, h) => {
      int(id, 0, 255, "Macro");
      int(h.actNum, 0, 0xFFFF, "Action count");
      int(h.repNum, 0, 0xFFFF, "Repeat count");
      int(h.mode, 0, 255, "Macro mode");
      return set([7, 2, id, h.valid ? 1 : 0, ...put16(h.actNum), ...put16(h.repNum), h.mode], 7, r => {
        echo(r, [id], "Macro");
        return parseHead(r);
      });
    },
    macroPage: (id, page) => {
      int(id, 0, 255, "Macro");
      int(page, 0, 255, "Page");
      return get([7, 3, id, page], 2, r => {
        echo(r, [id, page], "Macro page");
        return parsePage(r);
      });
    },
    macroPageSet: (id, page, events) => {
      int(id, 0, 255, "Macro");
      int(page, 0, 255, "Page");
      if (!Array.isArray(events) || events.length > 15) throw new Error("A page holds at most 15 actions");
      const bytes = events.flatMap(e => put32((((e.down ? 1 : 0) << 31) | (int(e.delay, 0, 32767, "Delay") << 16) | int(e.code, 0, 0xFFFF, "Key code")) >>> 0));
      return set([7, 4, id, page, ...bytes], 2, r => {
        echo(r, [id, page], "Macro page");
        return parsePage(r);
      });
    },
    reset: () => ({ b: [5, 1], need: 0, write: true, send: true, parse: () => true }),
  };

  function parseHigher(r) {
    const mode = r[2] < HIGHER.length ? r[2] : 0;
    const out = { mode, name: HIGHER[mode] };
    const k = i => u16(r, i);
    if (mode === 1) Object.assign(out, { kcs: [k(3), k(5), k(7), k(9)], trps: [r[11], r[12], r[13], r[14]], dbs: [k(15), k(17)] });
    else if (mode === 2) Object.assign(out, { kcs: [k(3), k(5), k(7)], dbs: [k(9), k(11), k(13)] });
    else if (mode === 3) Object.assign(out, { kcs: [k(3), k(5)], time: k(7) });
    else if (mode === 4) Object.assign(out, { kc: k(3), time: k(5) });
    else if (mode === 5) Object.assign(out, { kcs: [k(3), k(5)], delay: k(7) });
    else if (mode === 6) Object.assign(out, { row2: r[3], col2: r[4], kcs: [k(5), k(7)], delay: k(9), socd: r[11] });
    else if (mode === 7) Object.assign(out, { row2: r[3], col2: r[4], kcs: [k(5), k(7)], delay: k(9) });
    return out;
  }

  function packHigher(row, col, h) {
    const mode = h.mode;
    int(mode, 0, HIGHER.length - 1, "Mode");
    const head = (rr, cc) => [9, 2, rr, cc, mode];
    const kc = (v, n) => put16(int(v, 0, 0xFFFF, n));
    const u = (v, n) => put16(int(v, 0, 0xFFFF, n));
    const b = (v, n) => int(v, 0, 255, n);
    const list = (a, n, len) => {
      if (!Array.isArray(a) || a.length !== len) throw new Error(`${n} needs ${len} values`);
      return a;
    };
    if (mode === 0) return [head(row, col)];
    if (mode === 1) {
      const kcs = list(h.kcs, "Keys", 4), tr = list(h.trps, "Trigger points", 4), db = list(h.dbs, "Dead bands", 2);
      return [[...head(row, col), ...kcs.flatMap(v => kc(v, "Key")), ...tr.map(v => b(v, "Trigger point")), ...db.flatMap(v => u(v, "Dead band"))]];
    }
    if (mode === 2) {
      const kcs = list(h.kcs, "Keys", 3), db = list(h.dbs, "Dead bands", 3);
      return [[...head(row, col), ...kcs.flatMap(v => kc(v, "Key")), ...db.flatMap(v => u(v, "Dead band"))]];
    }
    if (mode === 3) return [[...head(row, col), ...list(h.kcs, "Keys", 2).flatMap(v => kc(v, "Key")), ...u(h.time, "Time")]];
    if (mode === 4) return [[...head(row, col), ...kc(h.kc, "Key"), ...u(h.time, "Time")]];
    if (mode === 5) return [[...head(row, col), ...list(h.kcs, "Keys", 2).flatMap(v => kc(v, "Key")), ...u(h.delay, "Delay")]];
    const r2 = b(h.row2, "Second row"), c2 = b(h.col2, "Second column");
    if (r2 === row && c2 === col) throw new Error("The second key must be a different key");
    const [a, z] = list(h.kcs, "Keys", 2);
    const tail = [...u(h.delay, "Delay")];
    if (mode === 7) return [[...head(row, col), r2, c2, ...kc(a, "Key"), ...kc(z, "Key"), ...tail], [...head(r2, c2), row, col, ...kc(z, "Key"), ...kc(a, "Key"), ...tail]];
    int(h.socd, 0, 3, "SOCD mode");
    const pair = [[0, 0], [1, 2], [2, 1], [3, 3]][h.socd];
    return [[...head(row, col), r2, c2, ...kc(a, "Key"), ...kc(z, "Key"), ...tail, pair[0]], [...head(r2, c2), row, col, ...kc(z, "Key"), ...kc(a, "Key"), ...tail, pair[1]]];
  }

  class Driver {
    constructor(device, opts = {}) {
      this.dev = device;
      this.timeout = opts.timeout || 1000;
      this.onLog = opts.onLog || (() => {});
      this.onEvent = opts.onEvent || (() => {});
      this.writes = false;
      this.closed = false;
      this.waiter = null;
      this.chain = Promise.resolve();
      this.sentCount = 0;
      this.stream = new Stream();
      this.onReport = e => {
        const r = new Uint8Array(e.data.buffer, e.data.byteOffset, e.data.byteLength).slice();
        this.onLog("rx", r);
        for (const f of this.stream.push(r)) {
          const w = this.waiter;
          if (w && f.main === w.q.b[0] && f.sub === w.q.b[1]) {
            w.frames.push(f.payload);
            clearTimeout(w.timer);
            if (!w.q.many || w.q.many(w.frames)) {
              this.waiter = null;
              w.resolve(w.frames);
            } else w.timer = setTimeout(w.fail, this.timeout);
          } else this.onEvent(f);
        }
      };
    }

    async open() {
      if (!this.dev.opened) await this.dev.open();
      this.dev.addEventListener("inputreport", this.onReport);
    }

    async close() {
      this.closed = true;
      this.dev.removeEventListener("inputreport", this.onReport);
      if (this.waiter) {
        const w = this.waiter;
        this.waiter = null;
        clearTimeout(w.timer);
        w.reject(new Error("Device closed"));
      }
      if (this.dev.opened) await this.dev.close();
    }

    next(q) {
      return new Promise((resolve, reject) => {
        const w = { q, frames: [], resolve, reject };
        w.fail = () => {
          this.waiter = null;
          reject(new Error("No reply from the keyboard"));
        };
        w.timer = setTimeout(w.fail, this.timeout);
        this.waiter = w;
      });
    }

    async exec(q) {
      if (this.closed) throw new Error("Device closed");
      if (q.write && !this.writes) throw new Error("Changes are turned off");
      if (q.local) return q.parse();
      const f = frame(q.b);
      this.onLog("tx", f);
      this.sentCount++;
      const wait = q.send ? null : this.next(q);
      try {
        for (const r of chunk(f)) await this.dev.sendReport(0, r);
      } catch (e) {
        if (this.waiter) {
          clearTimeout(this.waiter.timer);
          this.waiter = null;
        }
        if (wait) wait.catch(() => {});
        throw e;
      }
      if (!wait) return q.parse();
      const ps = await wait;
      if (!q.many && ps[0].length < q.need) throw new ReplyError(`Reply is ${ps[0].length} bytes, expected at least ${q.need}`, ps[0]);
      return q.parse(q.many ? ps : ps[0]);
    }

    run(q) {
      const go = async () => {
        if (!q.steps) return this.exec(q);
        if (this.closed) throw new Error("Device closed");
        if (q.write && !this.writes) throw new Error("Changes are turned off");
        return q.steps(x => this.exec(x));
      };
      const p = this.chain.then(go);
      this.chain = p.catch(() => {});
      return p;
    }
  }

  class DemoDevice {
    constructor(opts = {}) {
      this.vendorId = FILTERS[0].vendorId;
      this.productId = FILTERS[0].productId;
      this.productName = "Simulated XSYD v3 keyboard";
      this.collections = [{ usagePage: 0xFFB0, usage: 1, inputReports: [{ reportId: 0 }], outputReports: [{ reportId: 0 }], featureReports: [] }];
      this.opened = false;
      this.listeners = new Set();
      this.sent = [];
      this.delay = opts.delay || 0;
      this.double = !!opts.double;
      this.rx = new Stream();
      this.reset();
    }

    reset() {
      this.rates = [8000, 4000, 1000, 500, 250, 125];
      this.rate = 1000;
      this.system = 0;
      this.cfg = 0;
      this.names = ["Default", "FPS", "Typing", "Game"];
      this.codes = [0, 1, 2, 3].map(l => Array.from({ length: ROWS }, (_, r) => Array.from({ length: COLS }, (_, c) => (l === 0 && c < 15 ? 4 + ((r * 15 + c) % 26) : 0))));
      this.perf = new Map();
      this.axes = [17, 18, 35];
      this.defaultAxis = 0;
      this.areas = [{ index: 0, format: 0, rows: 6, cols: 21, total: 12 }, { index: 1, format: 0, rows: 1, cols: 8, total: 6 }];
      const palette = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0], [0, 255, 255], [255, 0, 255], [255, 255, 255], [255, 128, 0]].flatMap(([r, g, b]) => [b, g, r, 0]);
      this.light = this.areas.map(() => [1, 2, 60, 40, 0, 100, 100, 100, 0, ...palette]);
      this.colors = this.areas.map(a => new Uint8Array(a.rows * a.cols * 4));
      this.indicator = [7, 0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0, 0];
      this.fnColor = { row: 0, col: 0, len: 0, data: [] };
      this.sleep = [10, 30];
      this.heads = new Map();
      this.pages = new Map();
      this.higher = new Map();
      this.calibrating = false;
    }

    addEventListener(t, f) { if (t === "inputreport") this.listeners.add(f); }
    removeEventListener(t, f) { this.listeners.delete(f); }
    async open() { this.opened = true; }
    async close() { this.opened = false; }

    async sendReport(id, data) {
      if (!this.opened) throw new Error("The device is closed");
      if (id !== 0 || data.length !== 64) throw new Error("Bad report");
      this.sent.push(Uint8Array.from(data));
      for (const f of this.rx.push(Uint8Array.from(data))) {
        const out = this.respond(f.main, f.sub, Array.from(f.payload));
        if (out) this.deliver(out.flatMap(p => chunk(frame([f.main, f.sub, ...p], { src: 3, dst: 1 }))));
      }
    }

    deliver(reports) {
      setTimeout(() => {
        for (const r of reports) {
          const ev = { reportId: 0, data: new DataView(r.buffer) };
          for (const f of [...this.listeners]) f(ev);
        }
      }, this.delay);
    }

    emit(main, sub, payload) {
      this.deliver(chunk(frame([main, sub, ...payload], { src: 3, dst: 1 })));
    }

    key(row, col) {
      const id = row * COLS + col;
      if (!this.perf.has(id)) this.perf.set(id, { mode: 0, normalPress: 1500, normalRelease: 1500, rtFirstTouch: 1200, rtPress: 300, rtRelease: 300, pressDead: 100, releaseDead: 100, axis: 1, calibrate: 1, axisV2Id: 0x0102, axisRangeMax: 3400, axisCoefficient: 1000 });
      return this.perf.get(id);
    }

    config(whole) {
      const data = [this.names.length, this.cfg, ...this.names.flatMap(n => {
        const e = Array.from(new TextEncoder().encode(n));
        return e.concat(new Array(32 - e.length).fill(0));
      })];
      if (whole) return [[...new Array(13).fill(0), ...data]];
      const out = [[...new Array(13).fill(0), ...data.slice(0, 100)]];
      for (let i = 100; i < data.length; i += 100) out.push([0, 0, ...data.slice(i, i + 100)]);
      return out;
    }

    respond(m, s, p) {
      const k = m * 256 + s;
      const grid = l => [l, ...this.codes[l].flatMap(row => row.flatMap(put16))];
      if (k === 0x0101) return [[1, 2, 3, 4]];
      if (k === 0x0102) return [[1, 0, ...put32(0x1A2B3C4D), 1, 2, 3, 4, 1, 0, 0, 2, 1, ...Array.from({ length: 14 }, (_, i) => i + 1), ...new TextEncoder().encode("202501011200")]];
      if (k === 0x0103) return [[1, 0, 1, 255]];
      if (k === 0x0504) {
        if (p[0] === 1 && p[1] < this.rates.length) this.rate = this.rates[p[1]];
        return [p[0] === 1 ? [1, p[1]] : [0, this.rates.length, ...put16(this.rate), ...this.rates.flatMap(put16)]];
      }
      if (k === 0x0503) {
        if (p[0] === 1 && p[2] < 2) this.system = p[2];
        return [p[0] === 1 ? [1, 0] : [0, 2, this.system]];
      }
      if (k === 0x0502) {
        if (p[0] !== 1) return this.config(false);
        this.names = Array.from({ length: p[1] }, (_, i) => text(p, 3 + 32 * i, 35 + 32 * i));
        this.cfg = p[2];
        return this.config(true);
      }
      if (k === 0x0601) return [grid(p[0])];
      if (k === 0x0602) {
        this.codes[p[0]][p[1]] = Array.from({ length: COLS }, (_, i) => u16(p, 2 + 2 * i));
        return [grid(p[0])];
      }
      if (k === 0x0603 || k === 0x0604) {
        if (k === 0x0604) this.codes[p[0]][p[1]][p[2]] = u16(p, 3);
        return [[p[0], p[1], p[2], ...put16(this.codes[p[0]][p[1]][p[2]])]];
      }
      if (k === 0x0605) return [Array.from({ length: ROWS * COLS }, (_, i) => (i % COLS < 15 ? ((((i / COLS) | 0) * 4) << 11) | (((i % COLS) * 4) << 4) | 1 : 0)).flatMap(put16)];
      if (k === 0x0606) return [[...Array.from({ length: 42 }, (_, i) => [0, 4 + (i % 26)]).flat(), p[0]]];
      if (k === 0x0801 || k === 0x0802) {
        const v = this.key(p[0], p[1]);
        if (k === 0x0802) {
          v.mode = p[2];
          ["normalPress", "normalRelease", "rtFirstTouch", "rtPress", "rtRelease", "pressDead", "releaseDead"].forEach((n, i) => { v[n] = u16(p, 3 + 2 * i); });
          v.axis = p[17];
          v.calibrate = p[18];
          [v.axisV2Id, v.axisRangeMax, v.axisCoefficient] = [u16(p, 19), u16(p, 21), u16(p, 23)];
        }
        return [[p[0], p[1], v.mode, ...["normalPress", "normalRelease", "rtFirstTouch", "rtPress", "rtRelease", "pressDead", "releaseDead"].flatMap(n => put16(v[n])), v.axis, v.calibrate, ...put16(v.axisV2Id), ...put16(v.axisRangeMax), ...put16(v.axisCoefficient)]];
      }
      if (k === 0x0803) return [[p[0], p[1], ...Array.from({ length: COLS }, (_, c) => (p[0] + 1) * 100 + p[1] * COLS + c).flatMap(put16)]];
      if (k === 0x0806) {
        this.calibrating = p[0] === 0;
        return [[p[0]]];
      }
      if (k === 0x0807) return [[0, this.axes.length, ...this.axes.flatMap(put16)]];
      if (k === 0x0809) {
        if (p[0] === 0 && p.length === 2) this.defaultAxis = p[1];
        return [p[0] === 0 && p.length > 2 ? [0, ...p.slice(1)] : [0, this.defaultAxis]];
      }
      if (k === 0x080C) return [[0, 1, 1]];
      if (k === 0x0401) return [[this.areas.length, ...this.areas.flatMap(a => [a.index, a.format, ...put16(a.rows), ...put16(a.cols), a.total])]];
      if (k === 0x0405) {
        if (p[0] === 1) return [[this.double ? 1 : 0, 1]];
        if (p[0] === 2) {
          if (p[1] === 1) this.indicator = p.slice(2, 15);
          return [[2, p[1], ...this.indicator]];
        }
        if (p[1] === 1) {
          this.fnColor = { row: u16(p, 2), col: u16(p, 4), len: u16(p, 6), data: p.slice(8) };
          return [[3, 1, 0, 0]];
        }
        return [[...put16(this.fnColor.row), ...put16(this.fnColor.col), ...put16(this.fnColor.len), ...this.fnColor.data]];
      }
      if (k === 0x0402) {
        if (p[0] >= this.areas.length) return null;
        if (p[1] === 1) this.light[p[0]] = p.slice(2, 43);
        return [[p[0], p[1], ...this.light[p[0]]]];
      }
      if (k === 0x0403 || k === 0x0404) {
        if (p[0] >= this.areas.length) return null;
        const c = this.colors[p[0]];
        const start = u16(p, 3) * 4;
        if (k === 0x0404) {
          c.set(p.slice(7).slice(0, Math.max(0, c.length - start)), start);
          return null;
        }
        return [[...p.slice(0, 7), ...c.slice(start, start + u16(p, 5) * 4)]];
      }
      if (k === 0x0505) {
        if (p[0] === 1) this.sleep = [u16(p, 1), u16(p, 3)];
        return [[p[0], ...this.sleep.flatMap(put16)]];
      }
      if (k === 0x0701 || k === 0x0702) {
        if (k === 0x0702) this.heads.set(p[0], { valid: p[1], act: u16(p, 2), rep: u16(p, 4), mode: p[6] });
        const h = this.heads.get(p[0]) || { valid: 0, act: 0, rep: 1, mode: 0 };
        return [[p[0], h.valid, ...put16(h.act), ...put16(h.rep), h.mode]];
      }
      if (k === 0x0703 || k === 0x0704) {
        const id = `${p[0]}:${p[1]}`;
        if (k === 0x0704) this.pages.set(id, Array.from({ length: 60 }, (_, i) => p.slice(2)[i] || 0));
        return [[p[0], p[1], ...(this.pages.get(id) || new Array(60).fill(0))]];
      }
      if (k === 0x0901) return [this.higher.get(`${p[0]},${p[1]}`) || [p[0], p[1], 0]];
      if (k === 0x0902) {
        this.higher.set(`${p[0]},${p[1]}`, p);
        return [p];
      }
      if (k === 0x0501) this.reset();
      return null;
    }
  }

  root.XSYD3 = { FILTERS, isV3, HIGHER, RATE_HZ, LAYERS, ROWS, COLS, ReplyError, crc32, frame, chunk, Stream, req, Driver, DemoDevice };
})(typeof globalThis !== "undefined" ? globalThis : window);
