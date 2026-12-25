# Hardware tests

Results on real keyboards. Everything not listed here is known from static analysis only.

## GMMK PRO ISO, 320F:5046, firmware 0007, hardware revision 1

| Date | Test | Result |
|---|---|---|
| 2026-12-22 | udev rule `70-unglorious.rules` | only interface 02 is opened for the user, 00 and 01 stay closed |
| 2026-12-22 | `light static -c FF8000`: frames `0x01`, `0x07`, `0x02`, `0x01` with 550/100/100/550 ms waits, 256-byte feature reports | all accepted; keys and side lights turned steady orange |
| 2026-12-22 | typing, knob and Fn after the change | normal |
| 2026-12-22 | unplugged and plugged in again | the effect is kept, so it is stored in the keyboard |
| 2026-12-22 | `light wave-1` after static orange, without a colour option | accepted; stays orange, because the stored single colour is sent again. Multicolour needs `-c multi` (not tested yet) |
| 2026-12-22 | `light -b 40` | works |
| 2026-12-22 | `paint 0000FF esc w a s d` while Wave 1 is active | works; the key colours show on top of the effect |
| 2026-12-22 | `read`: requests `0x81`, then `0x87`, with a marker in byte 4 | works; active slot, effect, brightness 40 % and key colours on match what was written before |
| 2026-12-22 | latency in the `0x87` answer | 255 in all nine slots, although 16 was sent in slot 1/1. 0007 ignores the latency from the host, like 0009 |
| 2026-12-22 | effects found in the slots that were never written by us | 1/2 wave-1, 1/3 wave-2, 2/1 spiral, 2/2 acid, 2/3 breathing, 3/1 static, 3/2 ripple, 3/3 trace, all at 100 % |
| 2026-12-22 | `backup`: all pages of `0x81`, `0x83`, `0x84`, `0x85`, `0x86`, `0x87`, `0x88` | 305 valid answers in 4.6 s, no error, keyboard stays normal |
| 2026-12-22 | `bind capslock ctrl` in slot 1/1: `0x03`, then one `0x01`, 550 ms each | works; read-back shows only this key changed; typing test positive (Caps Lock acts as Ctrl, no upper case lock, other keys normal) |
| 2026-12-22 | `unbind capslock` | works; a second backup has the same 304 distinct answers as the one taken before the test |
| 2026-12-22 | first start of `unglorious-gui` on the real keyboard | reads only; a backup after it equals the one from before |
| 2026-12-22 | brightness 40 % to 80 % in the app, slot 1/1: `0x07`, then `0x01`, without `0x02` | works; one byte differs in the whole read-back (brightness 8 to 16 in the `0x87` record); the look was checked by eye |
| 2026-12-22 | macro `hallo` (10 events, 50 ms, once) on F9 in slot 1/1 from the app: `0x04`, `0x05`, `0x03`, `0x01` | works; played correctly on the keyboard; the read-back shows only F9, the repeat modes of slot 1/1 and macro 1 changed, all events as sent |
| 2026-12-25 | `bind capslock ctrl+c` in slot 1/1 | works; copies the selected text, Ctrl does not stay pressed, no upper case lock; the read-back shows only this key changed |
| 2026-12-25 | `bind capslock media:play-pause` in slot 1/1 | works; pauses and goes on; the read-back shows only this key changed |
| 2026-12-25 | `unbind capslock` after both | works; a new backup has the same answers as the one from before |
| 2026-12-25 | `bind encoder media:play-pause` in slot 1/1 | works; pressing the knob pauses and goes on, turning it still changes the volume |
| 2026-12-25 | `bind capslock ctrl+shift+t` in slot 1/1 | works; two modifiers in one combination reach the browser, neither stays pressed |
| 2026-12-25 | `bind f8 mouse:back` in slot 1/1 | works; the browser goes back one page |
| 2026-12-25 | `unbind encoder capslock f8` | works; a new backup has the same answers as the one from before |
| 2026-12-25 | `light -c multi` with Wave 1 active in slot 1/1 | works; the wave runs in several colours, also on the side lights; the key colours stay on top, brightness and speed look the same; the read-back is unchanged, because the keyboard does not return the colour |
| 2026-12-25 | macro on F9 set to "While held" (`0x0000`) in the app | works; repeats while F9 is held and ends after the release. Not noted: whether the running pass is finished |
| 2026-12-25 | the same macro set to "Until pressed again" (`0xFFFF`) | works; one short press starts it, a second one stops it. So the table of the vendor application is the wrong way round on 0007 too |
| 2026-12-25 | the same macro set back to "Once" | a new backup has the same answers as the one from before all tests of this day |
| 2026-12-25 | `restore` with a backup that is equal to the keyboard | finds nothing to do and writes nothing |
| 2026-12-25 | `bind f8 mouse:back` in slot 1/1, then `restore`: `0x03`, then `0x01` | works; it names only the key functions of slot 1/1; a new backup has the same answers as the one from before; F8 and the macro on F9 work, the wave keeps its colours and speed |
| 2026-12-25 | brightness, the colour of W and the macro on F9 changed in slot 1/1, slot 2/1 selected, then one `restore`, which sends a single `0x01` at the end | works; it names exactly these four changes; a new backup has the same answers as the one from before; macro, colours, brightness, typing and knob are normal, the wave keeps its colours and speed |
