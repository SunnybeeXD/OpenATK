# XSYD keyboard protocol (from the xsyd.top web driver)

Source: the public JavaScript of https://xsyd.top (the "星闪悦动" web driver, v2 bundle). Read from the shipped
bundle only. Nothing here has been tested against a device. Items marked (inferred) come from how the driver
parses replies, not from a capture.

## Transport

- WebHID, usage `1`, usage pages `0xFFB0` (65456) and `0xFF80` (65408).
- Requests: `device.sendReport(0, frame)`. Report ID 0, 64 bytes, zero padded. There is no checksum at this layer.
- Replies: `inputreport` events. The driver queues them and hands the next one to the waiting request, with retries.
- The device filter list (vendor and product IDs) is not in the bundle. The /connect route uses the same main bundle.
  The catalog is fetched from an API, AES decrypted client side, and keyed by `vid-pid` with a usage page and usage per
  entry. Use the capture page to read it from a real session instead. OpenATK matches on the HID collection
  (usage 1 on `0xFFB0` or `0xFF80`) and does not keep a model list.

## Frame

```
byte 0   category
byte 1   command
byte 2+  arguments
```

Replies mirror this (inferred): byte 0 category, byte 1 command, then the data. Offsets below are the ones the
driver uses when it parses a reply.

All multi-byte numbers are little endian unless marked.

## Categories

| id | name |
|----|------|
| 1 | Device |
| 2 | Global |
| 3 | LayoutAndKey |
| 4 | Performance |
| 5 | Lighting |
| 6 | HigherKey |
| 7 | Macro |
| 8 | FirmwareUpgrade |
| 10 | CustomCommand |
| 12 | Displayer |
| 13 | ThreeMode |
| 14 | Voice |
| 15 | Touch |
| 16 | Handle |
| 17 | ThreeD |
| 19 | DoubleColorLighting |

## Device (1)

| request | reply |
|---------|-------|
| `[1, 1]` protocol | `[2]` main, `[3]` sub, `[4]` hardware, `[5]` software version |
| `[1, 2]` device info | `[2]` type, `[3]` subtype, `[4..7]` board ID big endian, `[8..11]` app version, `[12..15]` PCB version, `[16]` run mode, `[17..28]` serial, `[29..40]` build timestamp (ASCII) |
| `[1, 3]` features | `[2]` switch type bits: 1 mechanical, 2 magnetic, 4 optical, 8 inductive, 16 magnetic 3D. `[3]` connection bits: 1 USB, 2 2.4G, 4 BLE, 8 USB3. `[4]` bit 1 RGB, bit 2 knob. `[5]` bit 1 small screen, 2 full screen, 4 haptic, 8 voice playback, 16 voice recognition, 32 gamepad, 64 dot matrix |

## Global (2)

Frame: `[2, command, action, value?]`. Action: `0` read list, `1` read, `2` write. Reply value is at byte 3.

| command | name | notes |
|---------|------|-------|
| 1 | ResetFactory | argument is a scope: 0 all, 1 calibration, 2 performance, 3 lighting, 4 layout, 5 higher key, 6 macro, 7 axis |
| 2 | SaveParam | same scopes, plus 15 for high polling rate reset |
| 3 | ConfigSwitch | `[2,3,0]` reply byte 3 is the slot count, `[2,3,1]` reads the current slot, `[2,3,2,i]` selects slot i (0 to 3 is config 1 to 4). `[2,3,3,i]` reads the name of config i (reply bytes `[4..35]`, UTF-8). `[2,3,4,i,...utf8]` sets it, 32 bytes max |
| 4 | SystemSetting | value 0 Windows, 1 Mac |
| 5 | ReportRateSetting | value 0 8 kHz, 1 4 kHz, 2 2 kHz, 3 1 kHz, 4 500 Hz, 5 250 Hz, 6 125 Hz. Action 0 returns the list the board supports: byte 3 is the count, then that many values |
| 6 | CalibrationSetting | `[2,6,0]` start, `[2,6,1]` stop, reply byte 3 echoes the value. While calibrating the driver polls `[4,3,sub,row]` (see Performance) |
| 7 | AxisLibraryQuery | `[2,7,0]`, reply byte 3 is the count, then that many 16 bit axis IDs from byte 4. An empty list means a "v2" board |
| 8 | EffectAreaQuery | lighting areas |
| 9 | ModifyDefaultAxis | `[2,9,0,value]` sets, `[2,9,1]` reads, value at byte 3. One byte, so it cannot be a 16 bit id. Whether it is a position in the axis list is not confirmed, and the set reply is not parsed by the driver |
| 10 | DoubleLightingQuery | |
| 11 | SpecialLightingQuery | |
| 12 | RtPrecisionQuery | `[2,12,0]`, reply byte 3 divided by 1000 is the minimum rapid trigger step in mm |
| 13 | SleepTimeQuery | |
| 14 | MacroSpaceInfoQuery | `[2,14,0]`, reply byte 3 macro slot count, bytes `[4..5]` total action capacity across all slots. The vendor app assumes 16 slots when it does not ask |
| 16 | ShakeOptimizationSwitch | anti-shake, open or close |
| 18 | USBModeSetting and DoubleColorLightingQuery | the vendor enum gives both the value 18. USB mode uses byte 2 values 1 to 3 (status, stored mode, set) and is not implemented here. The double colour support query is `[2,18,0]`, reply `[2]` 0, `[3]` 1 when supported. Which of the two the firmware really answers is not in the code |

"Open web driver": `[10, 1, 1, 2, 0]`.

## Layout and keys (3)

Keycodes are 16 bit.

| request | reply |
|---------|-------|
| `[3, 1, layer, row]` get layout row | `[2]` layer, `[3]` row, `[4..]` 16 bit codes (21 keys max per row) |
| `[3, 2, layer, row, ...codes]` set layout row | |
| `[3, 3, layer, row, col]` get key code | `[2]` layer, `[3]` row, `[4]` col, `[5..6]` keycode |
| `[3, 4, layer, row, col, code]` set key code | |
| `[3, 5, row]` get layout style (command 5, GetKeyLayoutStyle) | 21 entries of 16 bit little endian from byte 3: bits 15 to 11 row times 4, bits 10 to 4 column times 4, bits 3 to 0 size code. Size 0 no key, 12 knob, 13 to 15 screen |
| `[3, 6, system << 4 or fn, row]` get default layout row | `[2]` is `system << 4 or fn`, `[3]` row, `[4..]` codes |

Layout styles: 0 104 key, 1 87, 2 99, 3 68, 4 75, 5 84.

The driver reads 6 rows of 21 columns and 4 layers (Fn0 to Fn3). A key with code 0 is not present. Size codes map to
key width and height in key units: 1 is 1x1, 2 is 1.25, 3 is 1.5, 4 is 1.75, 5 is 2, 6 is 2.25, 7 is 2.5, 8 is 2.75,
9 is 6.25, 10 is 1x2, 11 is the ISO enter shape, 15 is a screen.

### Keycodes (from the driver tables)

| range | meaning |
|-------|---------|
| `0x0000` | no key. `0x0001` pass-through to the layer below |
| `0x0004` to `0x0073`, `0x00E0` to `0x00E7` | USB HID keyboard usages (4 is A, 41 is Esc, 224 to 231 are the modifiers) |
| `0x1000 < v < 0x2000` | combo: `0x1000 + (modifiers << 8) + usage`, modifier bits 1 Ctrl, 2 Shift, 4 Alt, 8 Win. The driver's "system" keys are combos (`0x1329` is Ctrl+Shift+Esc, `0x1807` is Win+D) |
| `0x2000 + n` | media, n is a USB consumer usage (`0x20E9` volume up, `0x20CD` play or pause) |
| `0x4000` to `0x4BFF` | mouse: `0x4100` left, `0x4200` right, `0x4300` middle, `0x4400` forward, `0x4500` back, `0x4600` to `0x4900` move, `0x4A01` and `0x4B01` wheel |
| `0xF100` to `0xF103` | layer keys Fn0 to Fn3 (the driver also writes pass-through to the higher layers when one is set) |
| `0xF2xx` | control: `0xF200` factory reset, `0xF201` Windows layout, `0xF202` Mac layout, `0xF203` calibrate, `0xF205` to `0xF208` configs, `0xF209` lock Win key |
| `0xF3xx`, `0xF4xx`, `0xF5xx` | lighting, wireless mode, macro slots |

Fuller table (the vendor's picker, 293 entries). `canAssign(code)` still refuses everything except plain keys, combos,
media and mouse; `canAssign(code, true)` also accepts the entries below, and `keys.fullGroups` lists them for a picker.

| range | meaning |
|-------|---------|
| `0x0087` to `0x008B`, `0x0090` to `0x0092` | international and language keys (ro, kana, yen, henkan, muhenkan, Hangul, Hanja, Katakana) |
| `0xF209`, `0xF20A`, `0xF20C` | lock Win key, link key, Fn number key |
| `0xF300` to `0xF308` | lighting: effect, colour, brightness up and down, speed up and down, previous effect, on or off, direction |
| `0xF310` to `0xF318`, `0xF320` to `0xF328`, `0xF330` to `0xF338` | the same nine for decoration lights 1 to 3 |
| `0xF401` to `0xF407` | USB, 2.4G, Bluetooth 1 to 3, clear pairing, battery level |
| `0xF500` to `0xF50F` | macro slots 0 to 15 |
| `0x5201` to `0x5C02` | Xbox gamepad: direction pad, start, select, stick press, bumpers, menu, A B X Y, triggers, stick directions |
| `0xC001` to `0xD307` | classic gamepad: 12 buttons, axes (XL XR YU YD ZU ZD ZFR ZRR XFR XRR YFR YRR TH), E A R T, direction pad |

The vendor's macro recorder uses pseudo codes 500 to 503 for right Shift, Ctrl, Alt and Win. They are HID 229, 228, 230
and 231 on the wire and the driver never sends 500 to 503 (`keySet` and the macro encoder map them). The vendor names
for `0x218A`, `0x2194` and `0x2223` (Vol-, Mute, Vol+) disagree with their usage ids (mail, my computer, browser); the
driver follows the usage ids. The driver's `setKeyCode` does not call SaveParam afterwards.

## Performance, the magnetic switch settings (4)

Per key. Travel values are millimetres multiplied by 1000 (so 1.0 mm is 1000).

```
get:   [4, 1, row, col]
set:   [4, 2, row, col, mode,
        normalPress   u16,
        normalRelease u16,
        rtFirstTouch  u16,
        rtPress       u16,
        rtRelease     u16,
        pressDeadStroke   u16,
        releaseDeadStroke u16,
        axis, calibrate,
        axisV2Id u16, axisRangeMax u16, axisCoefficient u16]
```

Reply to get:

| byte | field |
|------|-------|
| 4 | mode |
| 5..6 | normalPress |
| 7..8 | normalRelease |
| 9..10 | rtFirstTouch |
| 11..12 | rtPress |
| 13..14 | rtRelease |
| 15..16 | pressDeadStroke |
| 17..18 | releaseDeadStroke |
| 19 | axis |
| 20 | calibrate |
| 21..22 | axisV2Id |
| 23..24 | axisRangeMax |
| 25..26 | axisCoefficient |

`mode` is 0 fixed point (uses normalPress), 1 rapid trigger, 2 interval rapid trigger (the driver's `Normal`, `RT` and `IntervalRT`). The driver writes `calibrate` as 0 on every set and edits one key at a time. Travel limits in the UI are the rapid trigger step from `[2,12,0]` up to the key's axis range (3.4 mm when none is known), and 0 to 1 mm for dead zones. The set reply uses the same layout as the get reply.

Key `[4, 1, row, col]` has no row or column echo documented, so OpenATK only checks category, command and length, plus that written fields come back as sent.

Live key data: `[4, 3, sub, row]` with sub 0 ADC, 1 route, 2 calibrate, 3 key status. Reply: `[2]` sub, `[3]` row, then 16 bit values from byte 4.

### Switch data (the vendor's Axis tab)

The per-key performance packet carries the switch. On v1 boards (non-empty axis list) the per-key `axis` byte is the
position in the board's own id list. On v2 boards (empty list) the key uses `axisV2Id`, `axisRangeMax` (micrometres,
3400 is 3.4 mm) and `axisCoefficient`. The vendor page fills these from a remote catalog (brands, names, ranges) that
is not in the bundle and is not reproduced here. After a switch change the driver writes `calibrate` as 0, and the keys
need the vendor calibration flow (`calibrate` 0 none, 1 calibrated, 2 in progress). The driver's v1 write sends only the
`axis` field changed. Wrong values mis-scale travel. OpenATK copies switch fields between keys, picks from the board's
list, and offers numeric entry on v2 boards, each as a read-modify-write that is read back.

Live rows, used while calibrating: `[4, 3, sub, row]` returns `[2]` sub, `[3]` row, then one u16 per column from byte 4.
Sub 0 is the raw ADC value, 1 the travel, 2 the calibration value, 3 the key status. The vendor polls them about every 10 ms
between `[2, 6, 0]` and `[2, 6, 1]`.

## Higher key modes (6)

Read `[6, 1, row, col, 0]`, write `[6, 2, row, col, mode, ...]`. Reply: `[2]` row, `[3]` column, `[4]` mode, then the fields.
Modes: 0 none, 1 DKS, 2 MPT, 3 MT, 4 TGL, 5 END, 6 SOCD, 7 RS, 8 MDS, 9 TURBO, 10 SOCDV2, 15 SOCD4. Keycodes and times are 16 bit little endian.
Row and column are the same grid as the layout (row 0 to 5, column 0 to 20).

| mode | fields from byte 5 |
|------|--------------------|
| DKS | 4 keycodes, 4 trigger point bytes, 2 dead bands (micrometres) |
| MPT | 3 keycodes, 3 depths (micrometres) |
| MT | tap keycode, hold keycode, time |
| TGL | keycode, time |
| END | 2 keycodes, delay |
| SOCD | `[5]` second row, `[6]` second column, 2 keycodes, delay, `[13]` priority (0 cover, 1 and 2 priority, 3 neutral) |
| RS | second row, second column, 2 keycodes, delay |
| MDS | `[5]` step count (0 to 10), delay, then 10 steps of row, column, keycode (4 bytes each, from byte 8) |
| TURBO | second row, second column, keycode, delay |
| SOCDV2 | `[5..8]` second and third key as row, column pairs, 3 keycodes from byte 9, delay `[15..16]`, `[17]` priority |
| SOCD4 | `[5]` priority, `[6]` member count (2 to 4, 0 reads as 4), then from byte 7 four slots of row, column, keycode (4 bytes each; unused slots are zero) |

SOCD and RS are written as a pair: the driver sends one packet for each key, with the second key and the keycodes swapped.
For SOCD the priority bytes of the two packets are `0,0` cover, `1,2` priority to the first key, `2,1` priority to the
second, `3,3` neutral. The driver never calls SaveParam after these writes. The unit of the time and delay fields is not
confirmed.

SOCDV2 (the vendor app needs protocol 1.3.0.0) sends three packets, one per key, each starting with that key's row and
column, then the other two positions, then the three keycodes in the same order, delay and a priority byte. The priority
bytes are `0,0,0` cover, `1,2,2` priority to the first, `2,1,2` priority to the second, `3,3,3` neutral. The third packet's
other keys and keycodes run (first, second) except with priority 2, where they run (second, first). SOCD4 sends one packet
per member with identical bodies: priority 0 cover, 1 first press, 2 lowest index, 3 neutral, the count, and the member
slots. SOCD4 keycodes are HID usages 4 to 255. The write acknowledgement of SOCD4 has `[4]` 255 when the firmware refuses.
The driver's `HIGHER` list still stops at mode 9 so existing pickers do not change; `HIGHER_EXTRA` names 10 and 15.

## Lighting (5)

Areas come from `[2, 8, 0]`: byte 3 is the count, then 4 bytes each from byte 4: index, effect count, rows, columns.
Area 0 is the keyboard, 1 to 5 are decoration areas. `[2, 10, 0]` byte 3 says the keyboard has two independently
switched halves, and `[2, 11, 0]` byte 3 indexes `[1, 3, 5]`.

Frame: `[5, read 1 or write 2, area, config, ...]`. Config 0 base, 1 palette, 2 colour correction.

| config | read reply | write payload |
|--------|-----------|---------------|
| 0 base | `[2]` area, `[4]` switch, `[5]` effect, `[6]` brightness 0 to 100, `[7]` speed 0 to 100, `[8]` direction (0 forward, 1 backward), `[9]` colour slot | the same six values |
| 1 palette | 8 colours from byte 4, 4 bytes each: blue, green, red, hue byte | the same 32 bytes |
| 2 correction | `[4]` red, `[5]` green, `[6]` blue | the same three |

The switch is 0 off, 1 on. On a two-half keyboard it is 0 off, 1 lower half, 2 upper half, 3 both. Effects are numbered
from 0 up to the area's effect count. The driver names them only "L1" and up. The vendor's effect enum starts at 1 with
gaps, so whether the base `[5]` byte is that enum is not confirmed.

Per-key colours: read `[5, 3, area, block]` (area 0 to 5) returns 15 keys from byte 4, 4 bytes each: blue, green, red,
flag. Write `[5, 4, area, block, 15 x (blue, green, red, flag)]`, flag 255 for a custom key, 0 when the effect drives it.
Keys are the area's grid flattened row by row, 15 per block. Caps indicator colour: `[5, 6, blue, green, red]`.
Direct drive `[5, 5, ...]` has the same layout as the write but the vendor page never calls it and has no reply parser;
the driver does not implement it.

Double colour lighting (category 19, boards with two independently lit halves): `[19, command, area, config|pack, ...]`.
Areas: 0 upper keyboard, 1 lower keyboard, 2 to 6 decoration 1 to 5. Colours are blue, green, red, alpha.

| request | notes |
|---------|-------|
| `[19, 1, area, config]` read, `[19, 2, area, config, ...]` write | config 0 base `[open, effect, speed 0 to 100, direction]` with open 0 off, 1 lower, 2 upper, 3 both; 1 palette 8 colours; 2 correction red, green, blue 0 to 100; 3 brightness 0 to 100; 4 colour index. The reply echoes `[2]` area, `[3]` config, payload from byte 4 |
| `[19, 3, area, pack]` | read 15 key colours from byte 4 |
| `[19, 4, area, pack, 1 to 15 colours]` | write custom key colours; `[19, 5, ...]` is the same layout as direct drive. Replies echo the request |
| `[19, 6, B, G, R, A]` | caps indicator colour, reply echoes it |
| `[19, 7, 1]` read, `[19, 7, 0, v]` write | enabled flag; the operation byte is 0 for write and 1 for read, the reverse of the other categories. Reply `[2]` operation, `[3]` 0 or 1 |

The vendor page does not call direct drive and the effect numbering of the double colour base is not confirmed.

Lighting sleep: `[2, 13, 1]` reads and `[2, 13, 0, lo, hi]` writes minutes, 0 meaning never. Anti-accidental touch is
`[2, 16, 1]` read and `[2, 16, 0, v]` write, 1 on.

## Power and connection (category 13)

| request | reply |
|---------|-------|
| `[13, 1]` basic info | `[2]` mode, `[3]` charging, `[4]` battery. Mode 0 USB, 1 2.4G, 2 to 4 Bluetooth 1 to 3 |
| `[13, 2, ...]` set sleep | shallow and deep sleep times as 32 bit values |
| `[13, 3]` get sleep | `[2..5]` shallow, `[6..9]` deep |

## Macros (7)

| request | reply |
|---------|-------|
| `[7, 1, id]` read header | `[2]` id, `[3]` valid (1), `[4..5]` action count, `[6..7]` repeat count, `[8]` mode |
| `[7, 2, id, valid, count u16, repeat u16, mode]` write header | echo |
| `[7, 3, id, page]` read events | `[2]` id, `[3]` page, 15 events from byte 4 |
| `[7, 4, id, page, events]` write events | echo |

`page` is a page index, not an offset: page n holds events 15n to 15n+14. The vendor writes the header first (valid 1)
and the pages after, and ignores events past the action count. An event is a 32 bit value: bit 31 down (1) or up (0),
bits 16 to 30 the delay in milliseconds, bits 0 to 15 the keycode (HID usage, or any code in the table above). The vendor
encoder refuses delays above 32767 but its editor accepts 32768; the driver caps at 32767. Modes: 0 to 3 click with
repeat, where a click while running is ignored, restarts, stops now or stops after the current run; 4 hold and repeat, stop
on release; 5 hold and repeat, finish the current run on release. Click modes carry the repeat count (1 to 9999); modes 4
and 5 send 65535. The meaning of valid 0 and the device's handling of events past the count are not in the code.

## Gamepad (16) and haptics (15)

| request | notes |
|---------|-------|
| `[16, 1]` read | `[2]` flags: bit 0 Xbox supported, bit 1 classic supported, bit 7 enabled. `[3]` mode, `[4..11]` Xbox and classic vendor and product ids (u16 each), `[16]` compatibility mode |
| `[16, 2, mode]` | 0 off, 1 Xbox, 2 classic. The page then reconnects the device |
| `[16, 2, 1, v]` | compatibility mode on (1) or off (0). With v 0 this is the same frame as `[16, 2, 1]`; the code does not say how the firmware tells them apart |
| `[15, 8, 0]` | read local haptic status: `[3..6]`, local haptics are on when `[3]` is 0 |
| `[15, 8, 2]` | toggle local haptics, reply `[3]` status |

The vendor's waveform upload, real-time play and function play commands (`[15, 1]` to `[15, 7]`) exist but no page calls
them and they are not implemented.

## Screen (12)

| request | notes |
|---------|-------|
| `[12, 1]` info | `[2]` type (0 320x172, 1 240x135, 2 296x240, 3 160x50), `[3]` image slot count. The vendor's own presence test reads byte 1, which is the command, so it cannot work |
| `[12, 4, slot, frames, bytesPerFrame u32]` clear | erases the slot before an upload, takes up to 30 s, reply `[3]` 255 is an error |
| `[12, 3, address u32, size u16, 56 bytes]` data | writes image data; address starts at 0 |
| `[12, 5, slot]` | choose the boot animation |

Frames are RGB565, high byte first, column by column (`(x * height + y) * 2`), then padded with 0xFF to a multiple of
4096 bytes. Each padded frame goes out in 56 byte chunks; the address advances by 56 per chunk, and on the last chunk of
a frame the size field holds the real length of that chunk (8 for a 4096 byte frame) and the address advances by that
length. Every other chunk has size 0, whose meaning is unknown. The vendor page limits a GIF to 75 or 37 frames on 320x172,
128 or 64 on 240x135, 58 or 29 on 296x240 and 64 on 160x50 (by slot count 1 or 2), else 20. `screenFrames` and
`screenChunks` build this stream; `[12, 3]` here is image data, not the display's firmware, which stays out of scope.
`[12, 2]` is not used by the page.

## Voice (14)

| request | reply |
|---------|-------|
| `[14, 1]` parameters | `[2]` speaker count, `[3]` sample depth, `[4..5]` sample rate, `[6..7]` key mapping capacity, `[8..9]` mappings in use, `[10]` highest voice index, `[11]` play depth |
| `[14, 2]` speaker positions | four u16: row 1, column 1, row 2, column 2 |
| `[14, 6, n]` voice info | `[2]` status, `[3]` number, `[4..7]` size, `[8..43]` name (all 255 is empty) |
| `[14, 3, n, 255, size u32, 44 byte WAV header]` start upload | `[2]` status (0, or 1 when an update is already running: stop it, then retry), `[3]` number, `[4..7]` size |
| `[14, 4, offset u32, up to 58 bytes]` data | `[2]` status, `[3..6]` offset, `[7..10]` received. Offsets start at 44 |
| `[14, 5, n, 255, size u32, name 36 bytes]` stop upload | `[2]` status, then number, size, name |
| `[14, 13, key u16, volume, n]` map a key | `[2]` status. Volume 0 to 100, the page defaults to 80 |
| `[14, 15, index u16]` read mapping by position | `[2]` status, `[4..5]` key, `[6]` volume, `[7]` voice number |
| `[14, 11, 2, volume]` then `[14, 11, 1, n]` play, `[14, 11, 0, 0]` stop | `[2]` status |
| `[14, 12, 4, n, 255, 255]` delete a voice, `[14, 12, 3, 255, key u16]` delete a mapping | `[2]` status |

Statuses: 0 success, 1 updating, 2 playing, 3 buffer almost full, 4 almost empty, 5 full, 249 tidying, 250 no space, 251
command rejected, 252 checksum, 253 parameter, 254 index not found, 255 peripheral fault. The page converts audio to
a plain PCM WAV at the keyboard's rate and depth (16, 12 or 8 bits; 12 bit uses two bytes per sample), 44 byte header,
10 MB limit, and sends the whole file, header included, as the size. `wavCheck` verifies that header layout and the size
limit. `[14, 14]` (read a mapping by key code) has a reply parser that disagrees with its request and is not used.
Delete all voices, delete all mappings, defragment, file readback and real-time play exist but no page calls them.

## Do not implement

Firmware upgrade (8): app to boot, flash, validate, boot to app. A bad flash can brick the board and none of it is
needed to configure it.
