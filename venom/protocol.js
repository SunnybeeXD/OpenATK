(function (root) {
  "use strict";

  const VID = 0x534B;
  const PAGE = 0xFF53;
  const USAGE = 0x61;
  const FILTERS = [{ vendorId: VID, usagePage: PAGE, usage: USAGE }];
  const isMatch = c => c.usagePage === PAGE && c.usage === USAGE;
  const hasCollection = d => !!d && d.vendorId === VID && (d.collections || []).some(isMatch);
  function pickCommand(list) {
    const found = (list || []).filter(hasCollection);
    return found.find(d => d.collections.some(c => isMatch(c) && (c.outputReports || []).length)) || found[0] || null;
  }

  const KEYS = 128;
  const LAYERS = 4;
  const PROFILES = 4;
  const CHUNKS = 8;
  const NAME_MAX = 30;

  const RT_MODES = ["Off", "Rapid trigger", "Continuous"];
  const SOCD_MODES = [["off", "Off"], ["last", "Last input wins"], ["first", "First key wins"], ["second", "Second key wins"], ["cancel", "Cancel both"], ["depth", "Deeper press wins (A-SOCD)"]];
  const SOCD_CODE = { last: [2, 2], first: [4, 5], second: [5, 4], cancel: [3, 3], depth: [1, 1] };
  function socdChoice(a, b) {
    const m = a & 0x3f, n = b & 0x3f;
    if (!m) return "off";
    const hit = Object.entries(SOCD_CODE).find(([, v]) => v[0] === m && v[1] === n);
    return hit ? hit[0] : "other";
  }
  function socdFrames(a, b, choice, bottom) {
    if (a === b) throw new Error("Pick two different keys");
    if (choice === "off") return [req.socdPartnerSet(0, a), req.socdPartnerSet(0, b), req.socdModeSet(0, [a, b])];
    const code = SOCD_CODE[choice];
    if (!code) throw new Error("Unknown SOCD mode");
    const f = bottom ? 0xc0 : 0;
    const out = [req.socdPartnerSet(b, a), req.socdPartnerSet(a, b)];
    if (code[0] === code[1]) out.push(req.socdModeSet(code[0] | f, [a, b]));
    else out.push(req.socdModeSet(code[0] | f, [a]), req.socdModeSet(code[1] | f, [b]));
    return out;
  }

  const SWITCHES = [
    [3, "Raw HE", 34, 72, 0], [4, "Lucifer", 37, 72, 0], [2, "Raptor", 40, 72, 0], [8, "Raptor v2", 34, 80, 0],
    [5, "Duhuk", 33, 72, 0], [1, "Jade", 35, 72, 0], [6, "Jade Max", 35, 72, 0], [0, "Gateron", 41, 72, 0],
    [7, "Raeds", 39, 72, 0], [9, "Freya Silent", 38, 83, 0], [10, "Peach Silent", 35, 0, 2], [11, "Wooting Tikken", 40, 0, 2],
    ...[30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42].map(t => [t, `Generic ${(t / 10).toFixed(1)} mm`, t, 72, 0]),
  ];
  const switchInfo = id => {
    const s = SWITCHES.find(x => x[0] === id);
    return s ? { id, name: s[1], travel: s[2] / 10, minFw: s[3], swVer: s[4] } : { id, name: `Unknown (${id})`, travel: 4.1, minFw: 0, swVer: 0 };
  };

  const EFFECTS = {
    0: ["None", ""], 1: ["Gradient", "bsrcd"], 2: ["Wave horizontal", "bsrcd"], 3: ["Wave vertical", "bsrcd"], 4: ["Wave crossing", "bsrcd"],
    5: ["Spiral", "bsrcd"], 6: ["Fade", "bsrcd"], 7: ["Wave center", "bsrcd"], 9: ["Star light", "bsc"], 31: ["Single colour", "bc"],
    32: ["Custom colour (layer)", "b"], 51: ["RT reactive", "b"], 52: ["Reactive", "bsrcd"], 53: ["Key depth", "bc"], 54: ["Multi keys depth", "bc"],
    55: ["Ripple", "bsrcd"], 81: ["Layer reactive", "bc"], 240: ["Dynamic lighting", ""], 255: ["Off", ""],
  };
  const UNDERGLOW = { 0: ["Follow main", ""], 1: ["Single colour", "bc"], 2: ["Gradient", "bsrcd"], 3: ["Spiral", "bsrcd"], 255: ["Off", ""] };
  const LIGHT_SLOTS = [
    { slot: 2, name: "Main lighting", list: [0, 1, 2, 3, 4, 5, 6, 7, 9, 31, 51, 52, 53, 54, 55, 81, 240, 255], table: EFFECTS },
    { slot: 1, name: "Lighting 1", list: [0, 32, 51, 52, 53, 54, 55, 81], table: EFFECTS },
    { slot: 0, name: "Lighting 2", list: [0, 32, 51, 52, 53, 54, 55, 81], table: EFFECTS },
    { slot: 4, name: "Underglow", list: [0, 1, 2, 3, 255], table: UNDERGLOW },
  ];

  const GROUPS = [
    ["Keys", [["Esc", 1, 41, 0], ["F1", 1, 58, 0], ["F2", 1, 59, 0], ["F3", 1, 60, 0], ["F4", 1, 61, 0], ["F5", 1, 62, 0], ["F6", 1, 63, 0], ["F7", 1, 64, 0], ["F8", 1, 65, 0], ["F9", 1, 66, 0], ["F10", 1, 67, 0], ["F11", 1, 68, 0], ["F12", 1, 69, 0], ["None", 1, 0, 0, "Nothing"], ["Pass", 1, 1, 0, "Pass-through"], ["PrtScr", 1, 70, 0, "PrintScreen"], ["ScrLck", 1, 71, 0, "Scroll Lock"], ["Pause", 1, 72, 0, "Pause Break"], ["~ `", 1, 53, 0], ["1", 1, 30, 0], ["2", 1, 31, 0], ["3", 1, 32, 0], ["4", 1, 33, 0], ["5", 1, 34, 0], ["6", 1, 35, 0], ["7", 1, 36, 0], ["8", 1, 37, 0], ["9", 1, 38, 0], ["0", 1, 39, 0], ["-", 1, 45, 0], ["=", 1, 46, 0], ["Backspace", 1, 42, 0], ["Insert", 1, 73, 0], ["Home", 1, 74, 0], ["PgUp", 1, 75, 0], ["Tab", 1, 43, 0], ["Q", 1, 20, 0], ["W", 1, 26, 0], ["E", 1, 8, 0], ["R", 1, 21, 0], ["T", 1, 23, 0], ["Y", 1, 28, 0], ["U", 1, 24, 0], ["I", 1, 12, 0], ["O", 1, 18, 0], ["P", 1, 19, 0], ["[", 1, 47, 0], ["]", 1, 48, 0], ["\\", 1, 49, 0, "Backslash"], ["Delete", 1, 76, 0], ["End", 1, 77, 0], ["PgDn", 1, 78, 0], ["Caps", 1, 57, 0], ["A", 1, 4, 0], ["S", 1, 22, 0], ["D", 1, 7, 0], ["F", 1, 9, 0], ["G", 1, 10, 0], ["H", 1, 11, 0], ["J", 1, 13, 0], ["K", 1, 14, 0], ["L", 1, 15, 0], [";", 1, 51, 0], ["'", 1, 52, 0], ["Enter", 1, 40, 0], ["L-Shift", 1, 225, 0, "Left Shift"], ["Z", 1, 29, 0], ["X", 1, 27, 0], ["C", 1, 6, 0], ["V", 1, 25, 0], ["B", 1, 5, 0], ["N", 1, 17, 0], ["M", 1, 16, 0], [",", 1, 54, 0], [".", 1, 55, 0], ["/", 1, 56, 0], ["R-Shift", 1, 229, 0, "Right Shift"], ["Up", 1, 82, 0], ["L-Ctrl", 1, 224, 0, "Left Control"], ["L-Win", 1, 227, 0, "Left Win(Command)"], ["L-Alt", 1, 226, 0, "Left Alt(Options)"], ["Space", 1, 44, 0], ["R-Alt", 1, 230, 0, "Right Alt(Options)"], ["R-Win", 1, 231, 0, "Right Win(Command)"], ["Menu", 1, 101, 0], ["R-Ctrl", 1, 228, 0, "Right Control"], ["Left", 1, 80, 0], ["Down", 1, 81, 0], ["Right", 1, 79, 0]]],
    ["Numpad and more", [["Num Lock", 1, 83, 0, "Numpad Lock"], ["Num /", 1, 84, 0, "Numpad Divide"], ["Num *", 1, 85, 0, "Numpad Multiply"], ["Num -", 1, 86, 0, "Numpad Minus"], ["ISO \\", 1, 100, 0, "ISO Backslash"], ["ISO #", 1, 50, 0], ["JP \\", 1, 135, 0, "JP Backslash"], ["Ime On", 1, 144, 0], ["Ime Off", 1, 145, 0], ["Lang 3", 1, 146, 0], ["Num 7", 1, 95, 0, "Numpad 7"], ["Num 8", 1, 96, 0, "Numpad 8"], ["Num 9", 1, 97, 0, "Numpad 9"], ["Num +", 1, 87, 0, "Numpad Plus"], ["Int 1", 1, 135, 0], ["Kana", 1, 136, 0, "JP Katakana ↔ Hiragana ↔ Rōmaji"], ["Int 3", 1, 137, 0], ["変換", 1, 138, 0], ["無変換", 1, 139, 0], ["Int 6", 1, 140, 0], ["Num 4", 1, 92, 0, "Numpad 4"], ["Num 5", 1, 93, 0, "Numpad 5"], ["Num 6", 1, 94, 0, "Numpad 6"], ["Num =", 1, 103, 0, "Numpad Equal"], ["F13", 1, 104, 0], ["F14", 1, 105, 0], ["F15", 1, 106, 0], ["F16", 1, 107, 0], ["F17", 1, 108, 0], ["F18", 1, 109, 0], ["Num 1", 1, 89, 0, "Numpad 1"], ["Num 2", 1, 90, 0, "Numpad 2"], ["Num 3", 1, 91, 0, "Numpad 3"], ["Num Enter", 1, 88, 0, "Numpad Enter"], ["F19", 1, 110, 0], ["F20", 1, 111, 0], ["F21", 1, 112, 0], ["F22", 1, 113, 0], ["F23", 1, 114, 0], ["F24", 1, 115, 0], ["Num 0", 1, 98, 0, "Numpad 0"], ["Num .", 1, 99, 0, "Numpad Decimal"], ["Esc ~", 3, 41, 53, "Esc when hold nothing, ` when hold GUI, ~ when hold shift"]]],
    ["Media", [["Mute", 1, 168, 0, "Audio Mute"], ["Vol -", 1, 170, 0, "Audio Volume Down"], ["Vol +", 1, 169, 0, "Audio Volume Up"], ["Next", 1, 171, 0, "Next Track"], ["Prev", 1, 172, 0, "Previous Track"], ["Stop", 1, 173, 0], ["Play", 1, 174, 0, "Play Pause"], ["Media Select", 1, 175, 0], ["Media Eject", 1, 176, 0], ["Mail", 1, 177, 0], ["Calc", 1, 178, 0, "Calculator"], ["Comp", 1, 179, 0, "My Computer"], ["Search Web", 1, 180, 0, "Web Search"], ["Home Web", 1, 181, 0, "Web Home"], ["Prev Web", 1, 182, 0, "Web Back"], ["Next Web", 1, 183, 0, "Web Forward"], ["Stop Web", 1, 184, 0, "Web Stop"], ["Refresh Web", 1, 185, 0, "Web Refresh"], ["Bookmark Web", 1, 186, 0, "Web Bookmark"], ["PC Bright-", 1, 190, 0, "Decrease Brightness"], ["PC Bright+", 1, 189, 0, "Increase Brightness"], ["Mission Control", 1, 193, 0], ["MacOS Launch", 1, 194, 0, "MacOS Launchpad"], ["System Power", 1, 165, 0], ["System Sleep", 1, 166, 0], ["System Wake", 1, 167, 0]]],
    ["Layers", [["Pass", 1, 1, 0, "Pass-through"], ["MO(1)", 1, 21025, 0, "Turn on Layer 1 when holding"], ["MO(2)", 1, 21026, 0, "Turn on Layer 2 when holding"], ["MO(3)", 1, 21027, 0, "Turn on Layer 3 when holding"], ["DF(0)", 1, 21056, 0, "Set Layer 0 as default layer"], ["DF(1)", 1, 21057, 0, "Set Layer 1 as default layer"], ["DF(2)", 1, 21058, 0, "Set Layer 2 as default layer"], ["DF(3)", 1, 21059, 0, "Set Layer 3 as default layer"], ["TG(0)", 1, 21088, 0, "Toggle Layer 0 on/off"], ["TG(1)", 1, 21089, 0, "Toggle Layer 1 on/off"], ["TG(2)", 1, 21090, 0, "Toggle Layer 2 on/off"], ["TG(3)", 1, 21091, 0, "Toggle Layer 3 on/off"]]],
    ["Mouse", [["Mouse 1", 1, 209, 0, "Mouse button 1"], ["Mouse 2", 1, 210, 0, "Mouse button 2"], ["Mouse 3", 1, 211, 0, "Mouse button 3"], ["Mouse 4", 1, 212, 0, "Mouse button 4"], ["Mouse 5", 1, 213, 0, "Mouse button 5"]]],
    ["Macros", [["M0", 1, 30464, 0, "Macro 0"], ["M1", 1, 30465, 0, "Macro 1"], ["M2", 1, 30466, 0, "Macro 2"], ["M3", 1, 30467, 0, "Macro 3"], ["M4", 1, 30468, 0, "Macro 4"], ["M5", 1, 30469, 0, "Macro 5"], ["M6", 1, 30470, 0, "Macro 6"], ["M7", 1, 30471, 0, "Macro 7"], ["M8", 1, 30472, 0, "Macro 8"], ["M9", 1, 30473, 0, "Macro 9"], ["M10", 1, 30474, 0, "Macro 10"], ["M11", 1, 30475, 0, "Macro 11"], ["M12", 1, 30476, 0, "Macro 12"], ["M13", 1, 30477, 0, "Macro 13"], ["M14", 1, 30478, 0, "Macro 14"], ["M15", 1, 30479, 0, "Macro 15"]]],
    ["Special", [["Profile 1", 240, 0, 0], ["Profile 2", 240, 1, 0], ["Profile 3", 240, 2, 0], ["Profile 4", 240, 3, 0], ["NKRO OFF", 1, 28689, 0], ["NKRO ON", 1, 28690, 0], ["NKRO Toggle", 1, 28691, 0], ["L-Win Lock", 241, 257, 0], ["R-Win Lock", 241, 258, 0], ["LR-Win Lock", 241, 259, 0], ["Alt-F4 Lock", 241, 260, 0], ["Alt-Tab Lock", 241, 261, 0], ["OKS Toggle", 241, 513, 0], ["Recalibrate", 241, 1025, 0], ["RGB -", 241, 1537, 0], ["RGB +", 241, 1538, 0], ["RGB Sleep", 241, 1539, 0], ["RGB ON/OFF", 241, 1540, 0]]],
    ["OKS pairs", [["A / OKS D", 4, 4, 7, "A key, When release Tap D"], ["D / OKS A", 4, 7, 4, "D key, When release Tap A"], ["W / OKS S", 4, 26, 22, "W key, When release Tap S"], ["S / OKS W", 4, 22, 26, "S key, When release Tap W"], ["Up / OKS Down", 4, 82, 81, "Up key, When release Tap Down"], ["Down / OKS Up", 4, 81, 82, "Down key, When release Tap Up"], ["Left / OKS Right", 4, 80, 79, "Left key, When release Tap Right"], ["Right / OKS Left", 4, 79, 80, "Right key, When release Tap Left"]]],
  ];
  const KEYTYPE = { normal: 1, graveEsc: 3, tapHold: 2, oks: 4, dks: 10, profile: 240, special: 241 };
  const labelIndex = new Map();
  GROUPS.forEach(([, items]) => items.forEach(([l, t, c, s, tip]) => {
    const k = `${t}:${c}:${s}`;
    if (!labelIndex.has(k)) labelIndex.set(k, { label: l, title: tip || l });
  }));
  const codeName = new Map();
  GROUPS.slice(0, 4).forEach(([, items]) => items.forEach(([l, t, c]) => { if (t === 1 && !codeName.has(c)) codeName.set(c, l); }));
  const hex4 = n => "0x" + n.toString(16).toUpperCase().padStart(4, "0");
  const nameOf = code => codeName.get(code) || hex4(code);
  function describe(m) {
    if (!m) return { label: "?", title: "Not read" };
    const hit = labelIndex.get(`${m.type}:${m.code}:${m.set}`) || (m.type === 1 ? labelIndex.get(`1:${m.code}:0`) : null);
    if (hit) return hit;
    if (m.type === KEYTYPE.tapHold) return { label: `TH ${nameOf(m.code)}`, title: `Tap hold: tap ${nameOf(m.code)}, hold ${nameOf(m.set)}` };
    if (m.type === KEYTYPE.oks) return { label: `OKS ${nameOf(m.code)}`, title: `OKS: press ${nameOf(m.code)}, on release ${nameOf(m.set)}` };
    if (m.type === KEYTYPE.dks) return { label: "DKS", title: "Dynamic keystroke, set in the Venom driver" };
    if (m.type === 1) return { label: hex4(m.code), title: `Key code ${hex4(m.code)}` };
    return { label: `T${m.type}`, title: `Type ${m.type}, code ${hex4(m.code)}, setting ${hex4(m.set)}` };
  }

  class ReplyError extends Error {
    constructor(message, reply) {
      super(message);
      this.name = "ReplyError";
      this.reply = reply || null;
    }
  }

  function frame(bytes) {
    if (!Array.isArray(bytes) || !bytes.length || bytes.length > 64 || bytes.some(b => !Number.isInteger(b) || b < 0 || b > 255)) throw new Error("Bad frame");
    const f = new Uint8Array(64);
    f.set(bytes);
    return f;
  }

  function int(v, min, max, name) {
    if (!Number.isInteger(v) || v < min || v > max) throw new Error(`${name} must be a whole number from ${min} to ${max}`);
    return v;
  }
  const u16 = (r, i) => r[i] | (r[i + 1] << 8);
  const u32 = (r, i) => (r[i] | (r[i + 1] << 8) | (r[i + 2] << 16) | (r[i + 3] << 24)) >>> 0;
  const bit = v => (v ? 1 : 0);
  const rgb = v => {
    if (!Array.isArray(v) || v.length !== 3) throw new Error("Colour must be three values");
    return v.map((x, i) => int(x, 0, 255, "RGB"[i]));
  };
  function keyList(keys) {
    if (!Array.isArray(keys) || !keys.length || keys.length > 8) throw new Error("Write 1 to 8 keys at a time");
    keys.forEach(k => int(k, 0, KEYS - 1, "Key index"));
    if (new Set(keys).size !== keys.length) throw new Error("Duplicate key in the list");
    return keys;
  }
  function chunkRead(cmd, a, chunk, sixteen) {
    int(chunk, 0, CHUNKS - 1, "Chunk");
    return {
      b: [cmd, a, chunk],
      parse: r => {
        if (r[2] === 0xff) throw new ReplyError(`The keyboard refused ${cmd.toString(16)} chunk ${chunk}`, r);
        if (r[1] !== a || r[2] !== chunk) throw new ReplyError(`Reply is for chunk ${r[1]}/${r[2]}, asked for ${a}/${chunk}`, r);
        return Array.from({ length: 16 }, (_, i) => (sixteen ? u16(r, 3 + 2 * i) : r[3 + 2 * i]));
      },
    };
  }
  const setting = (cmd, name, parse) => ({
    get: () => ({ b: [cmd, 0], parse: parse || (r => r[2]) }),
    set: v => ({ b: [cmd, 1, int(v, 0, 255, name)], write: true }),
  });

  const req = {
    info: () => ({
      b: [0x02],
      parse: r => ({
        minRaw: r[2],
        travelRaw: r[3] | (r[6] << 8),
        perMm: r[4] | (r[7] << 8),
        calibration: !!(r[1] & 2),
        oneK: !!(r[1] & 4),
        fine: !!(r[1] & 8),
        swVer: r[8],
        mouse: !!(r[9] & 1),
        lightA: !!(r[10] & 1),
        rgb: !!(r[11] & 1),
        lightB: !!(r[11] & 2),
        lightC: !!(r[12] & 1),
      }),
    }),
    firmware: () => ({ b: [0xe3], parse: r => r[1] | (r[2] << 8) }),
    usbSpeed: () => ({ b: [0xde], parse: r => ({ 0: "Full speed (1000 Hz)", 1: "High speed (8000 Hz)", 2: "Low speed (125 Hz)" })[r[1]] || "Unknown" }),
    serialPart: part => ({
      b: [0xe0, int(part, 0, 1, "Serial part")],
      parse: r => {
        if (r[1] !== part) throw new ReplyError("Serial reply is for the wrong part", r);
        const n = Math.min(r[2], 32);
        return { part, bytes: Array.from(r.slice(4, 4 + n)), total: part === 1 ? r[3] : null };
      },
    }),
    profileGet: () => ({ b: [0x40], parse: r => r[1] }),
    layoutOpts: () => ({ b: [0xd9, 0], parse: r => r[2] }),
    profileSet: p => ({
      b: [0x50, int(p, 0, PROFILES - 1, "Profile")], write: true,
      parse: r => {
        if (r[0] === 0x50 && r[1] !== p) throw new ReplyError(`The keyboard switched to profile ${r[1] + 1}, not ${p + 1}`, r);
        return p;
      },
    }),
    profileName: p => ({
      b: [0x10, 0, int(p, 0, PROFILES - 1, "Profile")],
      parse: r => {
        if (r[2] !== p) throw new ReplyError("Name reply is for the wrong profile", r);
        const n = r[3];
        if ((n ^ 0xff) !== r[4] || n > NAME_MAX || n === 0) return "";
        try { return new TextDecoder("utf-8", { fatal: true }).decode(r.slice(5, 5 + n)); } catch { return ""; }
      },
    }),
    profileRename: (p, text) => {
      int(p, 0, PROFILES - 1, "Profile");
      const bytes = Array.from(new TextEncoder().encode(String(text)));
      if (!bytes.length || bytes.length > NAME_MAX) throw new Error(`Name must be 1 to ${NAME_MAX} bytes`);
      return { b: [0x10, 1, p, bytes.length, bytes.length ^ 0xff, ...bytes], write: true };
    },
    keyType: (layer, chunk) => chunkRead(0x41, int(layer, 0, LAYERS - 1, "Layer"), chunk, true),
    keyCode: (layer, chunk) => chunkRead(0x42, int(layer, 0, LAYERS - 1, "Layer"), chunk, true),
    keySetting: (layer, chunk) => chunkRead(0x43, int(layer, 0, LAYERS - 1, "Layer"), chunk, true),
    actuation: chunk => chunkRead(0x90, 0, chunk, true),
    rtRelease: chunk => chunkRead(0x91, 0, chunk, true),
    rtPress: chunk => chunkRead(0x92, 0, chunk, true),
    rtMode: chunk => chunkRead(0x93, 0, chunk, true),
    deadzone: chunk => chunkRead(0x94, 0, chunk, true),
    socdPartner: chunk => chunkRead(0x9c, 0, chunk, false),
    socdMode: chunk => chunkRead(0x9d, 0, chunk, false),
    switchType: chunk => chunkRead(0x9f, 0, chunk, false),
    keySet: (layer, key, m) => {
      int(layer, 0, LAYERS - 1, "Layer");
      int(key, 0, KEYS - 1, "Key index");
      const t = int(m.type, 0, 0xffff, "Key type"), c = int(m.code, 0, 0xffff, "Key code"), s = int(m.set, 0, 0xffff, "Key setting");
      if (t === KEYTYPE.dks) throw new Error("DKS keys are not written from this page");
      return { b: [0x57, layer, t & 255, t >> 8, c & 255, c >> 8, s & 255, s >> 8, key, 0, 0, 0, 0, 0, 0, 0, 0, 0], write: true };
    },
    actuationSet: (raw, keys) => ({ b: [0xa0, int(raw, 1, 0xffff, "Actuation") >> 8, raw & 255, keyList(keys).length, ...keys], write: true }),
    rtReleaseSet: (raw, keys) => ({ b: [0xa1, int(raw, 1, 0xffff, "Release") >> 8, raw & 255, keyList(keys).length, ...keys], write: true }),
    rtPressSet: (raw, keys) => ({ b: [0xa2, int(raw, 1, 0xffff, "Press") >> 8, raw & 255, keyList(keys).length, ...keys], write: true }),
    rtModeSet: (mode, keys) => ({ b: [0xa3, 0, int(mode, 0, 2, "Rapid trigger mode"), keyList(keys).length, ...keys], write: true }),
    deadzoneSet: (raw, keys) => ({ b: [0xa4, int(raw, 0, 0xffff, "Deadzone") >> 8, raw & 255, keyList(keys).length, ...keys], write: true }),
    switchSet: (id, keys) => {
      if (!SWITCHES.some(s => s[0] === id)) throw new Error("Unknown switch");
      return { b: [0xaf, 0, id, keyList(keys).length, ...keys], write: true };
    },
    socdPartnerSet: (partner, key) => ({ b: [0xac, 0, int(partner, 0, KEYS - 1, "Partner"), 1, int(key, 0, KEYS - 1, "Key")], write: true }),
    socdModeSet: (mode, keys) => ({ b: [0xad, 0, int(mode, 0, 255, "SOCD mode"), keyList(keys).length, ...keys], write: true }),
    indicatorGet: () => ({ b: [0x20, 0], parse: r => [r[3], r[4], r[5]] }),
    indicatorSet: c => ({ b: [0x20, 1, 0, ...rgb(c)], write: true }),
    profileColorGet: p => ({
      b: [0x21, 0, int(p, 0, PROFILES - 1, "Profile")],
      parse: r => {
        if (r[2] !== p) throw new ReplyError("Colour reply is for the wrong profile", r);
        return [r[3], r[4], r[5]];
      },
    }),
    profileColorSet: (p, c) => ({ b: [0x21, 1, int(p, 0, PROFILES - 1, "Profile"), ...rgb(c)], write: true }),
    brightnessGet: () => ({ b: [0x22, 0], parse: r => r[2] }),
    brightnessSet: v => ({ b: [0x22, 1, int(v, 0, 20, "Brightness")], write: true }),
    lightGet: slot => ({
      b: [0x23, 0, int(slot, 0, 4, "Lighting slot")],
      parse: r => {
        if (r[2] !== slot) throw new ReplyError("Lighting reply is for the wrong slot", r);
        return { color: [r[5], r[4], r[3]], custom: r[6], effect: r[7], speed: r[8], brightness: r[9], direction: r[10] };
      },
    }),
    lightSet: (slot, L) => {
      int(slot, 0, 4, "Lighting slot");
      const [rr, gg, bb] = rgb(L.color);
      return { b: [0x23, 1, slot, bb, gg, rr, bit(L.custom), int(L.effect, 0, 255, "Effect"), int(L.speed, 0, 20, "Speed"), int(L.brightness, 0, 255, "Brightness"), bit(L.direction)], write: true };
    },
    sleepDimGet: () => ({ b: [0x28], parse: r => Math.round(u32(r, 2) / 200 / 60) }),
    sleepOffGet: () => ({ b: [0x29], parse: r => Math.round(u32(r, 2) / 200 / 60) }),
    sleepDimSet: m => { const t = int(m, 0, 30, "Minutes") * 60 * 200; return { b: [0x28, 1, t & 255, (t >> 8) & 255, (t >> 16) & 255, (t >>> 24) & 255], write: true }; },
    sleepOffSet: m => { const t = int(m, 0, 30, "Minutes") * 60 * 200; return { b: [0x29, 1, t & 255, (t >> 8) & 255, (t >> 16) & 255, (t >>> 24) & 255], write: true }; },
    autoCal: setting(0xd5, "Auto calibration"),
    nkro: setting(0xd8, "NKRO"),
    locks: setting(0xda, "Locks"),
    noOks: setting(0xdb, "Disable OKS"),
    oneK: setting(0xe6, "1000 Hz mode"),
    tapHoldGet: () => ({ b: [0xdc, 0], parse: r => ({ holdNext: r[2], ms: r[4] | (r[5] << 8) }) }),
    holdNextSet: v => ({ b: [0xdc, 1, bit(v)], write: true }),
    tapHoldMsSet: ms => {
      int(ms, 100, 1000, "Tap hold duration");
      return { b: [0xdc, 2, ms & 255, ms >> 8], write: true };
    },
    focusGet: () => ({
      b: [0xe4, 0],
      parse: r => {
        const n = Math.min(r[4], 10);
        return { on: !!r[2], keys: Array.from({ length: n }, (_, i) => r[6 + 2 * i]).filter(k => k < KEYS) };
      },
    }),
    focusOnSet: v => ({ b: [0xe4, 1, bit(v)], write: true }),
    focusKeysSet: keys => {
      if (!Array.isArray(keys) || keys.length > 10) throw new Error("Pick up to 10 focus keys");
      keys.forEach(k => int(k, 0, KEYS - 1, "Key index"));
      const b = [0xe4, 0, 0, 1, keys.length, 0];
      keys.forEach(k => b.push(k, 0));
      return { b, write: true };
    },
    recalibrate: () => ({ b: [0xd6, 0], write: true }),
    factoryReset: () => ({ b: [0xee, 0xff, 0xff], write: true }),
  };

  class Driver {
    constructor(device, opts = {}) {
      this.dev = device;
      this.timeout = opts.timeout || 2000;
      this.onLog = opts.onLog || (() => {});
      this.onEvent = opts.onEvent || (() => {});
      this.writes = false;
      this.closed = false;
      this.waiter = null;
      this.chain = Promise.resolve();
      this.sentWrites = 0;
      this.onReport = e => {
        const r = new Uint8Array(e.data.buffer, e.data.byteOffset, e.data.byteLength).slice();
        this.onLog("rx", r);
        const w = this.waiter;
        if (w && (r[0] === w.cmd || r[0] === 0xff)) {
          this.waiter = null;
          clearTimeout(w.timer);
          w.resolve(r);
        } else if (r[0]) this.onEvent(r);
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

    once(f, cmd) {
      return new Promise((resolve, reject) => {
        const timer = setTimeout(() => {
          this.waiter = null;
          reject(new Error("No reply from the keyboard"));
        }, this.timeout);
        this.waiter = { cmd, resolve, reject, timer };
        this.onLog("tx", f);
        this.dev.sendReport(0, f).catch(e => {
          if (this.waiter && this.waiter.timer === timer) {
            clearTimeout(timer);
            this.waiter = null;
          }
          reject(e);
        });
      });
    }

    run(q) {
      const go = async () => {
        if (this.closed) throw new Error("Device closed");
        if (q.write && !this.writes) throw new Error("Changes are turned off");
        const f = frame(q.b);
        if (q.write) this.sentWrites++;
        let r;
        try {
          r = await this.once(f, q.b[0]);
        } catch (e) {
          if (q.write || this.closed || e.message !== "No reply from the keyboard") throw e;
          r = await this.once(f, q.b[0]);
        }
        if (r[0] === 0xff) {
          if (q.parse) throw new ReplyError("The keyboard answered with a bare acknowledgement", r);
          return null;
        }
        return q.parse ? q.parse(r) : r;
      };
      const p = this.chain.then(go);
      this.chain = p.catch(() => {});
      return p;
    }
  }

  async function readChunks(drv, make) {
    const out = [];
    for (let c = 0; c < CHUNKS; c++) out.push(...(await drv.run(make(c))));
    return out;
  }

  const toRaw = (mm, perMm) => Math.round(mm * perMm);
  const toMm = (raw, perMm) => raw / perMm;
  function limits(info, travelMm) {
    const p = info.perMm || 20;
    const minAct = Math.max(info.minRaw || 0, Math.ceil((info.fine ? 0.06 : 0.1) * p));
    return {
      step: 1 / p,
      act: [minAct, Math.round((travelMm - 0.1) * p)],
      rt: [2, 2 * p],
      dead: [0, Math.floor(p / 2)],
    };
  }

  function visibleKeys(layout, opts) {
    if (!layout) return [];
    const hide = new Set();
    Object.entries(layout.alt || {}).forEach(([b, v]) => (((opts || 0) & Number(b)) ? v.on : v.off).forEach(k => hide.add(k)));
    const out = [];
    let y = -1;
    layout.rows.forEach(([dy, keys]) => {
      y += 1 + dy;
      let x = 0;
      keys.forEach(([key, w, dx]) => {
        x += dx || 0;
        if (hide.has(key)) return;
        out.push({ key, x, y, w, h: 1 });
        x += w;
      });
    });
    return out;
  }

  class DemoDevice {
    constructor(opts = {}) {
      this.vendorId = VID;
      this.productId = 0x3301;
      this.productName = "Simulated Venom keyboard";
      this.collections = [{ usagePage: PAGE, usage: USAGE, inputReports: [{ reportId: 0 }], outputReports: [{ reportId: 0 }], featureReports: [] }];
      this.opened = false;
      this.listeners = new Set();
      this.sent = [];
      this.delay = opts.delay || 0;
      this.mute = opts.mute || null;
      this.perMm = 20;
      this.profile = 0;
      this.names = ["Default", "", "FPS", ""];
      const L = (root.VENOM_LAYOUTS || {})[0x3301];
      const keys = L ? visibleKeys(L, 0).map(k => k.key) : Array.from({ length: 87 }, (_, i) => i);
      const base = GROUPS[0][1].filter(x => x[1] === 1 && x[2] > 1).map(x => x[2]);
      this.map = Array.from({ length: LAYERS }, (_, l) => Array.from({ length: KEYS }, (_, k) => {
        const i = keys.indexOf(k);
        return { type: 1, code: l === 0 ? (i >= 0 ? base[i % base.length] : 0) : 1, set: 0 };
      }));
      this.act = new Array(KEYS).fill(30);
      this.rel = new Array(KEYS).fill(10);
      this.press = new Array(KEYS).fill(10);
      this.mode = new Array(KEYS).fill(0);
      this.dead = new Array(KEYS).fill(0);
      this.sw = new Array(KEYS).fill(3);
      this.socdP = new Array(KEYS).fill(0);
      this.socdM = new Array(KEYS).fill(0);
      this.indicator = [255, 0, 0];
      this.pcolor = [[0, 0, 255], [0, 255, 0], [255, 0, 255], [255, 255, 0]];
      this.bright = 12;
      this.light = { 0: [255, 255, 255, 0, 0, 10, 255, 0], 1: [255, 255, 255, 0, 0, 10, 255, 0], 2: [0, 160, 255, 1, 2, 10, 200, 0], 4: [255, 255, 255, 0, 0, 10, 255, 0] };
      this.dim = 3;
      this.off = 5;
      this.cfg = { 0xd5: 1, 0xd8: 1, 0xda: 0, 0xdb: 0, 0xe6: 0 };
      this.holdNext = 0;
      this.holdMs = 200;
      this.focus = { on: 0, keys: [] };
    }

    async open() { this.opened = true; }
    async close() { this.opened = false; }
    addEventListener(t, fn) { if (t === "inputreport") this.listeners.add(fn); }
    removeEventListener(t, fn) { if (t === "inputreport") this.listeners.delete(fn); }

    async sendReport(id, data) {
      if (!this.opened) throw new Error("Device is not open");
      const q = Uint8Array.from(data);
      this.sent.push(q);
      const r = this.reply(q);
      if (!r || (this.mute && this.mute(q))) return;
      setTimeout(() => {
        const ev = { data: new DataView(r.buffer) };
        this.listeners.forEach(fn => fn(ev));
      }, this.delay);
    }

    reply(q) {
      const r = new Uint8Array(64);
      const c = q[0];
      r[0] = c;
      const chunk = (arr, wide) => {
        r[1] = q[1];
        r[2] = q[2];
        for (let i = 0; i < 16; i++) {
          const v = arr[q[2] * 16 + i] || 0;
          r[3 + 2 * i] = v & 255;
          if (wide) r[4 + 2 * i] = v >> 8;
        }
      };
      const keys = () => Array.from(q.slice(4, 4 + q[3]));
      const be = () => (q[1] << 8) | q[2];
      switch (c) {
        case 0x02: r.set([0x0a, 2, 82, this.perMm, 0, 0, 0, 2, 1, 1, 1, 1], 1); break;
        case 0xe3: r[1] = 130; break;
        case 0xde: r[1] = 1; break;
        case 0xe0: {
          const s = new TextEncoder().encode("DEMO-0001");
          r[1] = q[1];
          const part = s.slice(q[1] * 32, q[1] * 32 + 32);
          r[2] = part.length;
          r[3] = s.length;
          r.set(part, 4);
          break;
        }
        case 0x40: case 0x50:
          if (c === 0x50) this.profile = q[1] & 3;
          r[1] = this.profile;
          break;
        case 0x10: {
          const p = q[2] & 3;
          if (q[1] === 1) this.names[p] = new TextDecoder().decode(q.slice(5, 5 + q[3]));
          const b = new TextEncoder().encode(this.names[p]);
          r.set([0, p, b.length, b.length ^ 0xff, ...b], 1);
          break;
        }
        case 0x41: case 0x42: case 0x43: {
          const f = { 0x41: "type", 0x42: "code", 0x43: "set" }[c];
          chunk(this.map[q[1] & 3].map(m => m[f]), true);
          break;
        }
        case 0x57: this.map[q[1] & 3][q[8]] = { type: q[2] | (q[3] << 8), code: q[4] | (q[5] << 8), set: q[6] | (q[7] << 8) }; r[1] = q[1]; break;
        case 0x90: chunk(this.act, true); break;
        case 0x91: chunk(this.rel, true); break;
        case 0x92: chunk(this.press, true); break;
        case 0x93: chunk(this.mode, true); break;
        case 0x94: chunk(this.dead, true); break;
        case 0x9c: chunk(this.socdP, false); break;
        case 0x9d: chunk(this.socdM, false); break;
        case 0x9f: chunk(this.sw, false); break;
        case 0xa0: keys().forEach(k => { this.act[k] = be(); }); break;
        case 0xa1: keys().forEach(k => { this.rel[k] = be(); }); break;
        case 0xa2: keys().forEach(k => { this.press[k] = be(); }); break;
        case 0xa3: keys().forEach(k => { this.mode[k] = q[2]; }); break;
        case 0xa4: keys().forEach(k => { this.dead[k] = be(); }); break;
        case 0xaf: keys().forEach(k => { this.sw[k] = q[2]; }); break;
        case 0xac: this.socdP[q[4]] = q[2]; break;
        case 0xad: keys().forEach(k => { this.socdM[k] = q[2]; }); break;
        case 0x20:
          if (q[1] === 1) this.indicator = [q[3], q[4], q[5]];
          r.set([0, 0, ...this.indicator], 1);
          break;
        case 0x21: {
          const p = q[2] & 3;
          if (q[1] === 1) this.pcolor[p] = [q[3], q[4], q[5]];
          r.set([0, p, ...this.pcolor[p]], 1);
          break;
        }
        case 0x22: if (q[1] === 1) this.bright = q[2]; r[2] = this.bright; break;
        case 0x23: {
          const s = q[2];
          if (!(s in this.light)) return null;
          if (q[1] === 1) this.light[s] = Array.from(q.slice(3, 11));
          r.set([q[1], s, ...this.light[s]], 1);
          break;
        }
        case 0x28: case 0x29: {
          const k = c === 0x28 ? "dim" : "off";
          if (q[1] === 1) this[k] = u32(q, 2) / 200 / 60;
          const t = this[k] * 60 * 200;
          r.set([t & 255, (t >> 8) & 255, (t >> 16) & 255, t >>> 24], 2);
          break;
        }
        case 0xd5: case 0xd8: case 0xda: case 0xdb: case 0xe6:
          if (q[1] === 1) this.cfg[c] = q[2];
          r[2] = this.cfg[c];
          break;
        case 0xdc:
          if (q[1] === 1) this.holdNext = q[2];
          if (q[1] === 2) this.holdMs = q[2] | (q[3] << 8);
          r.set([this.holdNext, 0, this.holdMs & 255, this.holdMs >> 8], 2);
          break;
        case 0xe4:
          if (q[1] === 1) this.focus.on = q[2];
          if (q[1] === 0 && q[3] === 1) this.focus.keys = Array.from({ length: Math.min(q[4], 10) }, (_, i) => q[6 + 2 * i]);
          r[2] = this.focus.on;
          r[4] = this.focus.keys.length;
          this.focus.keys.forEach((k, i) => { r[6 + 2 * i] = k; });
          break;
        case 0xd6: case 0xee: break;
        default: return null;
      }
      return r;
    }
  }

  root.VENOM = {
    VID, PAGE, USAGE, FILTERS, hasCollection, pickCommand, KEYS, LAYERS, PROFILES, CHUNKS, NAME_MAX, RT_MODES, SOCD_MODES, SOCD_CODE, socdChoice, socdFrames,
    SWITCHES, switchInfo, EFFECTS, UNDERGLOW, LIGHT_SLOTS, GROUPS, KEYTYPE, describe, nameOf, hex4, ReplyError, frame, req, Driver,
    readChunks, toRaw, toMm, limits, visibleKeys, DemoDevice,
  };
})(typeof globalThis !== "undefined" ? globalThis : window);
