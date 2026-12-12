# XSYD keyboard protocol, v3 (from the xsyd.top web driver)

Source: the public JavaScript of the "keyboardv3" web driver on https://xsyd.top (the shipped bundle only). Nothing here has
been tested on hardware. Items marked (guess) come from how the driver parses or builds frames, not from a capture. The
driver is `xsyd/protocol3.js` (`XSYD3`), with a simulated keyboard in `XSYD3.DemoDevice`. Firmware update is left out on
purpose.

v3 is a different protocol from [v2](xsyd-keyboard-protocol.md): framed and checksummed, with its own command numbers.

## Transport

- WebHID, usage `1`, usage pages `0xFFB0` and `0xFF80`. `XSYD3.FILTERS` lists the 235 distinct vendor id, product id,
  usage page and usage tuples the driver accepts. `XSYD3.isV3(device)` matches on vendor id and product id.
- Output reports: report ID 0, 64 bytes, zero padded.
- Input reports: the first 2 bytes of every report are dropped and the rest is appended to a byte stream (guess: they are
  the chunk length, and WebHID gives no report ID byte for ID 0).
- One request in flight at a time. Timeout 1000 ms, no retry. Writes that fail with a closed or not allowed device are
  retried once by the vendor app after it rescans devices; OpenATK does not.

## Frame

```
offset  size  field
0       2     AA 55
2       2     payload length (u16 LE)
4       2     checksum: low 16 bits of CRC-32 over bytes 6 to the end (u16 LE)
6       1     source id, 1
7       1     destination id, 3
8       1     main command (category)
9       1     sub command
10      n     payload
```

CRC-32 is the standard one: reflected polynomial `0xEDB88320`, initial value and final XOR `0xFFFFFFFF`. The check value
of `"123456789"` is `0xCBF43926`. Only the low 16 bits are stored.

Example: ProtocolVersion is `aa 55 00 00 f7 07 01 03 01 01`.

### Chunking

A frame is cut into pieces of at most 62 bytes. Each piece goes in its own 64 byte report with a u16 LE piece length in
front, zero padded. The last piece carries its own length (a last piece of exactly 62 bytes is labelled 62). The example
above is sent as `0a 00 aa 55 00 00 f7 07 01 03 01 01 00 ...`.

### Receiving

Scan the stream for `AA 55`, read the 10 byte header, wait for `length` payload bytes (more than 4096 means resync one
byte on), and check the CRC. A frame with a bad CRC is dropped whole. Source and destination ids are not checked.

The vendor driver takes the first valid frame after a request as the reply, without comparing command bytes. OpenATK
matches replies on main and sub command and sends everything else (unsolicited frames) to `onEvent`. If a board answers
with different command bytes, requests will time out (guess: they match).

Replies that come in several frames (config names) are joined until complete. Writes marked "no reply" are sent and not
waited for.

Offsets below are payload offsets: byte 0 is the byte right after the 10 byte header. Numbers are little endian. Travel
values are millimetres times 1000.

## Categories

| id | name |
|----|------|
| 1 | Device |
| 2 | Upload (firmware, not used here) |
| 3 | Custom (defined, never called) |
| 4 | Lighting |
| 5 | Global |
| 6 | LayoutAndKey |
| 7 | Macro |
| 8 | Performance |
| 9 | HigherKey |

## Device (1)

| request | reply |
|---------|-------|
| `[1,1]` protocol | `[0]` main, `[1]` sub, `[2]` hardware, `[3]` software |
| `[1,2]` device info | `[0]` type (1 keyboard), `[1]` subtype, `[2..5]` board ID, `[6..9]` app version, `[10..13]` PCB version, `[14]` run mode, `[15..28]` serial, `[29..40]` build timestamp (ASCII). The vendor joins the serial bytes as decimal numbers; OpenATK shows them as hex |
| `[1,3]` ability | `[0]` switch type (0 mechanical, 1 magnetic, 2 optical, 3 inductive, 4 3D magnetic), `[1]` connection (0 USB, 1 2.4G, 2 BLE), `[2]` base function bits (guess: 1 RGB, 2 knob), `[3]` extended function index (0 small screen, 1 full screen, 2 haptic, 3 voice playback, 4 voice recognition, 5 gamepad, 6 dot matrix) |

## Global (5)

Reads send `[0]` as the first payload byte, writes send `[1]`. Replies repeat that byte at offset 0.

| request | reply |
|---------|-------|
| `[5,1]` factory reset | none. No scope byte |
| `[5,2,0]` configs | see below |
| `[5,2,1,total,index,...names]` set configs | reply as read (guess) |
| `[5,3,0]` system | `[1]` total, `[2]` 0 Windows, 1 Mac |
| `[5,3,1,total,type]` set system | `[1]` is 0 on success |
| `[5,4,0]` report rate | `[1]` count n, `[2..3]` current rate in Hz, then n supported rates in Hz from `[4]` (8000, 4000, 2000, 1000, 500, 250, 125) |
| `[5,4,1,index]` set report rate | `[1]` echo. The byte is the index into the supported list (the vendor UI passes the list position) |
| `[5,5,0]` sleep time | `[1..2]` sleepTime1, `[3..4]` sleepTime2 (u16). The vendor UI only edits sleepTime1, in minutes, 0 meaning never. The unit is not stated in the code |
| `[5,5,1,s1,s2]` set sleep time | same layout |

Configs: the reply is one or more frames. Drop the first 13 payload bytes of the first frame and the first 2 bytes of each
later frame (guess: headers), join them, and read `[0]` total, `[1]` current index, then one 32 byte NUL padded UTF-8 name
per config from `[2]`. The read is complete once `2 + total * 32` bytes are in.

The set sends `[1, total, current index]` and then the names. The vendor code appends the names with no padding and no
length (guess: a bug, or the board only reads the index). OpenATK pads each name to 32 bytes, the same slot size as the
read; this is a deliberate difference. There is no separate select command: selecting a config is a set with a new index.
Renaming is also a set, which no vendor screen calls.

## LayoutAndKey (6)

Keycodes are 16 bit. The grid is 6 rows by 21 columns and 4 layers.

| request | reply |
|---------|-------|
| `[6,1,layer]` get layout | `[1..]` 126 keycodes, row by row. `[0]` is ignored |
| `[6,2,layer,row,...21 codes]` set layout row | the vendor parses it as the full grid (guess: wrong for a short reply) |
| `[6,3,layer,row,col]` get key | `[0..2]` echo, `[3..4]` keycode |
| `[6,4,layer,row,col,code]` set key | same as get |
| `[6,5]` get layout style | 126 entries of u16 from `[0]`: bits 15 to 11 row times 4, bits 10 to 4 column times 4, bits 3 to 0 size (12 knob, 13 to 15 screen) |
| `[6,6,system<<4 or fn]` default layout | the vendor reads byte pairs, takes the second byte of each as a keycode, fills 5 rows of 21 from the first 42 pairs, and reads `system` and `fn` from byte 84. This does not fit the other layout replies (guess: unreliable) |

Keycode meanings are the same as v2 (guess: the v3 bundle carries its own table, which has the same ranges; combos are
`0x1000 + (modifiers << 8) + usage`).

## Performance (8)

| request | reply |
|---------|-------|
| `[8,1,row,col]` get | `[2]` mode, `[3..4]` normal press, `[5..6]` normal release, `[7..8]` RT first touch, `[9..10]` RT press, `[11..12]` RT release, `[13..14]` press dead zone, `[15..16]` release dead zone, `[17]` switch type, `[18]` calibrated, `[19..20]` switch id, `[21..22]` switch max travel, `[23..24]` switch coefficient |
| `[8,2,row,col,mode,press,0,0,first,rtPress,rtRelease,pressDead,releaseDead,type,calibrate,id,max,coef]` set | as get |
| `[8,3,type,row]` live data | `[0]` type, `[1]` row, then u16 values from `[2]`. Type 0 ADC, 1 route (travel), 2 calibration state, 3 key status (never called) |
| `[8,6,0]` or `[8,6,1]` calibration | 0 starts, 1 stops. The reply is not parsed |
| `[8,7,0]` switch library | `[1]` count n, n u16 switch ids from `[2]` |
| `[8,9,1]` default switch | `[1]` index |
| `[8,9,0,index]` set default switch | `[1]` index |
| `[8,9,0,id,max,coef]` set default switch by parameters | `[1..2]` id, `[3..4]` max travel, `[5..6]` coefficient |
| `[8,12,0]` RT accuracy | `[1]` minimum step, `[2]` step (one byte each, divide by 1000 for mm) |

Quirks the vendor driver has, which OpenATK repeats because the board expects them:

- The set always writes 0 in the normal release slot, so normal release travel cannot be changed.
- The vendor store forces `calibrate` to 0 on every set, which re-opens the "please calibrate" prompt. OpenATK sends the
  0 too.
- The vendor refuses a set when switch id, max travel and coefficient are all zero. OpenATK does the same.
- Modes: 0 normal, 1 rapid trigger (the vendor UI sends 0 and 1 only; 2 is a v2 value, guess).

## HigherKey (9)

Read `[9,1,row,col,0]`, reply `[0]` row, `[1]` col, `[2]` mode then the fields. Write `[9,2,row,col,mode,...fields]`. Modes:
0 None, 1 DKS, 2 MPT, 3 MT, 4 TGL, 5 END, 6 SOCD, 7 RS. v2 modes 8 and 9 are not in v3. A reply with another mode is read
as None.

| mode | fields from offset 3 |
|------|----------------------|
| DKS | 4 keycodes, 4 trigger point bytes, 2 dead bands (u16, travel times 1000) |
| MPT | 3 keycodes, 3 dead bands |
| MT | 2 keycodes, time (u16) |
| TGL | keycode, time |
| END | 2 keycodes, delay |
| SOCD | second row, second col, 2 keycodes, delay, priority byte |
| RS | second row, second col, 2 keycodes, delay |

SOCD and RS are written as two frames, one per key, with the keys and keycodes swapped. SOCD priority bytes: Cover 0 and 0,
Priority A 1 and 2, Priority B 2 and 1, Neutral 3 and 3. The units of the trigger point and time fields are not stated.

## Macro (7)

| request | reply |
|---------|-------|
| `[7,1,id]` get head | `[0]` id, `[1]` valid (1 yes), `[2..3]` action count, `[4..5]` repeat count, `[6]` mode |
| `[7,2,id,valid,count,repeat,mode]` set head | as get |
| `[7,3,id,page]` get page | `[0]` id, `[1]` page, then 15 actions of 4 bytes from `[2]` |
| `[7,4,id,page,...actions]` set page | as get |

An action is a u32: bit 31 key down (1) or up (0, from the UI labels), bits 30 to 16 delay (0 to 32767, unit ms from the UI),
bits 15 to 0 keycode. Pages are 15 actions; the vendor UI writes `ceil(count / 15)` pages. The slot count (16) and action
capacity (960) are defaults in the vendor store; no frame reads them.

Modes in the vendor UI: 0 to 3 repeat N times with different re-press behaviour, 4 and 5 repeat while held (the repeat count
is still sent).

## Lighting (4)

Colours in an area use a format code from the area list: 0 is 4 bytes `B G R 0`, 1 is `B G R`, 2 is RGB565, 3 is one byte of
luma. OpenATK reads and writes format 0 only.

| request | reply |
|---------|-------|
| `[4,1]` areas | `[0]` count n, then 7 byte entries from `[1]`: index, format, rows (u16), cols (u16), effect count |
| `[4,5,1]` special info | `[0]` 0 single or 1 double lighting, `[1]` space bar lighting |
| `[4,5,2,0]` indicators | `[2]` flags (1 caps, 2 win, 4 num), then 3 colours of 4 bytes from `[3]` |
| `[4,5,2,1,flags,...3 colours]` set indicators | ack at `[3]` is 0 |
| `[4,5,3,0]` Fn layer colour | row, col, length (u16 each), then data from `[6]` |
| `[4,5,3,1,row,col,len,...data]` set | ack at `[3]` is 0 |
| `[4,2,area,0]` effect | `[0]` area, `[1]` echo, `[2]` switch bits (single: 1 on. double: 2 up, 1 down), `[3]` effect, `[4]` brightness 0 to 100, `[5]` speed 0 to 100, `[6]` direction (0 left to right, 1 right to left, 2 top to bottom, 3 bottom to top), `[7..9]` R G B (0 to 100), `[10]` palette slot, `[11..42]` 8 palette colours |
| `[4,2,area,1,...41 bytes]` set effect | same layout from `[2]` |
| `[4,3,area,row,col,len]` read per key colours | `[0]` area, `[1..6]` echo, colours from `[7]` |
| `[4,4,area,row,col,len,...data]` per key colours | none |

For the special info, indicator and Fn layer replies the notes disagree with the matching code on whether the reply repeats
the sub request bytes; the offsets above follow the decoders (guess).

Per key colours: the vendor reads and writes the whole matrix in one frame (row 0, column 0, length = the area's
count). It has no custom flag; a key is "custom" when its colour is not black. OpenATK instead moves 15 keys at a time:
block n is keys `n * 15` to `n * 15 + 14`, sent as column `n * 15` and length 15 (guess: the board accepts a partial
range). Lighting sleep is not a lighting command; it is the global sleep time.

## What OpenATK exposes

`XSYD3.req` keeps the v2 method names and result shapes where a v3 equivalent exists, so a page can swap it in. Left out
because v3 has no matching frame: `defaultRow`, `shakeGet` and `shakeSet`, `sleepGet` and `sleepSet` (v2's two-value
sleep), `power`. New in v3: `macroInfo`, `macroHead`, `macroHeadSet`, `macroPage`, `macroPageSet`, `keyColorGet`,
`keyColorSet`, `calibrate`, `liveRow`, `reset`, `rtAccuracy`, `layoutRowSet`, `layoutDefault`, `axisDefaultParams`,
`lightIndicatorGet`, `lightIndicatorSet`, `lightFnGet`, `lightFnSet`.

## Open questions

1. Units of sleep time, trigger point bytes, macro delay and default switch travel.
2. What the 13 and 2 extra bytes in config replies are, and how a set splits names.
3. Whether devices echo command bytes in replies (OpenATK relies on it).
4. Whether a board accepts partial per key colour ranges.
5. Whether settings persist without a save command (v3 has none).
