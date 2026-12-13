# Venom (SharpKB firmware) keyboard protocol

Read from the public venom.how web driver. Not yet tested on a real keyboard.

## Transport

- WebHID, vendor `0x534B`, usage page `0xFF53`.
- Usage `0x61` is the config interface. Usage `0x62` is the bootloader and is never opened here.
- 64-byte output reports, report ID 0. The reply echoes the command in byte 0, or `0xFF` as a bare acknowledgement.
- One request at a time. The official driver waits 2 s and retries once.
- Unsolicited `0x30` means the active profile changed on the keyboard.

## Device info

| Cmd | Reply |
|---|---|
| `02` | r1 flags (`&2` calibration, `&4` 1K mode, `&8` fine actuation), r2 minimum raw actuation, r3 + r6<<8 travel, r4 + r7<<8 units per mm (default 20), r8 switch table version, r9..r12 feature bits (mouse, RGB) |
| `E3` | firmware r1 + r2<<8 |
| `DE` | USB speed: 0 full, 1 high, 2 low |
| `E0 n` | serial number part n |

## Profiles

- `40` get active profile, `50 p` switch to profile p (0..3).
- `10 0 p` read name: `[10, 0, p, len, len^FF, utf8...]`. `10 1 p len len^FF bytes` writes it, 30 bytes max.
- `46` profile link mask, `D9 0` layout options (bits pick alternate keys in the layout).

## Keymap

- `41 / 42 / 43 layer chunk` read key type, key code, key setting. 16 little-endian u16 values per chunk, 8 chunks (128 keys), 4 layers.
- `57 layer typeLo typeHi codeLo codeHi setLo setHi key 0 ...` writes one key.
- Key types: 1 normal, 2 tap hold (code is tap, setting is hold), 3 grave escape, 4 OKS (setting is the key sent on release), 10 DKS, 240 profile, 241 special.

## Per-key analog settings

Reads take a chunk index and return 16 values per chunk.

| Read | Write | Meaning |
|---|---|---|
| `90` | `A0` | actuation |
| `91` | `A1` | rapid trigger release |
| `92` | `A2` | rapid trigger press |
| `93` | `A3` | rapid trigger mode: 0 off, 1 on, 2 continuous |
| `94` | `A4` | deadzone |
| `97` | `A7` | second actuation |
| `9F` | `AF` | switch type |
| `9C` | `AC` | SOCD partner |
| `9D` | `AD` | SOCD mode |

Value writes are big endian: `[cmd, hi, lo, count, keys...]`, up to 8 keys. Mode and switch writes are `[cmd, 0, value, count, keys...]`. SOCD partner is `[AC, 0, partner, 1, key]`.

SOCD modes (low 6 bits; `0xC0` adds the bottom-out flag): 1 deeper press wins, 2 last input, 3 cancel both, 4 and 5 give priority to one key of the pair.

Raw values are in units per mm from `02`. Limits used by the official driver:

- actuation: max(minRaw, ceil(0.1 mm, or 0.06 mm with fine actuation)) up to switch travel minus 0.1 mm
- rapid trigger: 2 units up to 2 mm
- deadzone: 0 up to half a millimetre

## Lighting

- `20` indicator colour (r, g, b at bytes 3..5), `21 0 p` profile colour, `22` global brightness 0..20.
- `23 0 slot` read an effect slot (2 main, 1 and 0 layer lighting, 4 underglow): blue, green, red, random, effect, speed 0..20, brightness 0..255, direction.
- `28` dim timeout and `29` off timeout, u32 in units of 5 ms (minutes * 60 * 200).

## Settings

| Cmd | Meaning |
|---|---|
| `D5` | auto calibration |
| `D8` | NKRO |
| `DA` | locks: 1 left Win, 2 right Win, 4 Alt+F4, 8 Alt+Tab |
| `DB` | disable OKS |
| `E6` | 1000 Hz mode |
| `DC` | tap hold: `DC 1 v` hold on next key, `DC 2 lo hi` duration 100..1000 ms |
| `E4` | focus keys: `E4 1 v` enable, `E4 0 0 1 n 0 k 0 ...` key list |
| `D6 0` | reset calibration |
| `EE FF FF` | factory reset |

The bootloader command is deliberately left out.
