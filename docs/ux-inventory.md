# UX inventory of the vendor application and v1 feature scope

Purpose: a functional description of what the Windows configuration software (version 2.1.25) lets users do, so that we can design our own interface. It is written in our own words. It contains no vendor code, images, colours, measurements or UI copy. Effect and option names appear only as technical identifiers.

## 0. Conventions

- `R:n` = `out/renderer-process/assets/index-33630edc.js`, line n. `M:n` = `out/main/index.js`, line n. `CSS` = `assets/index-e771b8c9.css`. All are in the unpacked application archive, which is not part of this repository.
- Everything was read statically. The application was never run and no device was touched. Statements about behaviour are what the code does on paper.
- **INFERRED** = conclusion drawn from code, not directly stated there. **UNKNOWN** = not determined. **I18N** = known only from the translation table, not traced to a live control.
- The bundle contains two generations of screens. The device route always opens the newer one (R:91292); the older set (R:91997-104230) is only reached when no device state is loaded (R:105359-105364). This document describes the newer one.
- Target hardware for v1: GMMK PRO, wired, ANSI and ISO.

## 1. Information architecture

### 1.1 Shell

| Area | Behaviour | Source |
|---|---|---|
| Window | Frameless, own title bar with minimise, maximise, close | M:72623-72650 |
| Close | Hides to tray; quitting is done from the tray menu (open, quit) | M:72915, M:74309 |
| Second start | Brings the existing window forward | M:74322 |
| Left rail | Home, one entry per connected device, app settings at the bottom. Devices still initialising are greyed out | R:59755 |
| Overview | One tile per device: name, render image, housing colour choice (cosmetic only), spinner while connecting | R:59511 |
| Device page | Header (back, name, battery, firmware state) and a tab row; content below | R:91292-91592 |
| App settings | Separate screen, see section 8 | R:104565 |
| RGB sync | Route exists with placeholder text only, not linked | R:59893 |
| Pairing | Route exists (R:104241, R:105366); no in-app link to it was found by searching navigation calls | INFERRED unreachable |

### 1.2 Tabs per device type (R:17362-17430, R:59060-59140)

| Device type | Tabs |
|---|---|
| Keyboard, mechanical (GMMK PRO, GMMK v2, GMMK 3, Numpad, GMBK) | Home, Performance, Lighting, Key binding |
| GMMK Eternal | as above plus General |
| Keyboard, Hall effect (GMMK 3 HE, PRO HE) | Home, Performance, Lighting, Key binding, Actuation, Advanced keys |
| Mouse, earlier generations | Home, Settings, Lighting (if lit), DPI, Key binding |
| Mouse, generation 3 | Home, Performance, Lighting, Key binding, Information; wireless also Dock while a dock is connected |
| Mousepad | Home, Lighting |
| Headset A2 | Home, Microphone, Lighting, Equaliser, General |
| Headset A5 | Home, Microphone, Equaliser, General |

### 1.3 Dialogs and overlays

| Dialog | Trigger | Source |
|---|---|---|
| Firmware update | Firmware pill in header | R:78118 |
| Macro editor | Macro category in key binding | R:71921 |
| Colour picker | Colour swatch in lighting | R:65879 |
| Advanced debounce | Mouse settings | R:79364-79930 |
| Switch calibration, deadzone, key picker | Hall effect keyboards | R:86277, R:86074, R:76876 |
| Volume risk confirmation, factory reset confirmation | Headsets | R:63838, I18N |
| Full-screen busy overlay | Profile reset | R:105120 |

### 1.4 GMMK PRO flow

```
Overview -> device -> Home          3 profile tiles, preview
                   -> Performance   polling rate, input latency (OS mode: no effect)
                   -> Lighting      whole-board effect | per-key colours
                   -> Key binding   layer 1-3 -> key -> category -> action
                                    macro editor (dialog)
```

## 2. Features: GMMK PRO

Base data: three profiles, three layers, wired only, side lights, 75 percent layout with knob (R:31659-31743). `n/a` = no such control.

| Feature | Control | Range | Step | Default | Unit | Scope | Source |
|---|---|---|---|---|---|---|---|
| Active profile | tile | 1-3 | 1 | 1 (INFERRED) | - | device | R:63088 |
| Reset profile | menu entry | - | - | - | - | active profile | R:63088 |
| Polling rate | dropdown | 125, 250, 500, 1000 | - | 1000 | Hz | stored per layer | R:17037, R:86564 |
| Input latency | dropdown | 2, 8, 16 | - | 16 | ms | stored per layer | R:17430 |
| OS mode | two-way switch | Windows, macOS | - | Windows | - | shown, but not sent or stored for this board (see below) | R:86792, M:46963 |
| Effect | paged grid | 18 entries, section 3 | - | value 0 (INFERRED) | - | profile | R:16449-16690 |
| Effect brightness | slider + number | 0-100 | 5 | 100 | % | profile | R:68289 |
| Effect speed | slider + number | 1-100 | 5 | 50 | % | profile | R:68289 |
| Colour mode | two-way switch | multicolour, one custom colour | - | multicolour (INFERRED) | - | profile | R:68086 |
| Custom colour | picker, HEX or RGB | 24 bit | - | - | - | profile | R:65879 |
| Per-key colour | click on key | 24 bit per key | - | off (INFERRED) | - | profile | R:68289 |
| Per-key brightness | slider + number | 0-100 | 5 | 100 (INFERRED) | % | all painted keys | R:68289 |
| Per-key breathing | switch | on, off | - | off | - | keys painted afterwards | R:68289 |
| Side lights | one unit in per-key mode | 24 bit | - | - | - | profile | R:28238 |
| Key binding | section 4 | - | - | factory layout | - | layer | R:73913 |
| Standby timer | not offered for this board | n/a | n/a | n/a | n/a | - | R:31659 |
| Knob sensitivity | not offered here; GMBK page has 1-10 step 1 | n/a | n/a | n/a | n/a | - | R:81623 |
| Windows-key lock | stored in state, no control in newer pages | n/a | n/a | off | n/a | - | R:26586 |

Scope inconsistency worth avoiding: input latency is stored per layer, but the save routine sends the same value once per layer slot, three times (M:60452 class, `setInputLatency`). Polling rate is sent without a layer. Our UI should present both as device or profile settings, not per layer, until the protocol notes prove otherwise.

The OS mode switch is a dead control on the GMMK PRO: the shared save routine writes only polling rate, latency and, where supported, standby (M:46944-46980). Only the Eternal handler (M:70826) and the GMBK handler (M:49465) use the value. INFERRED from static reading.

### 2.1 Other keyboards, additional controls

| Feature | Control | Range | Step | Default | Unit | Devices |
|---|---|---|---|---|---|---|
| Input latency 0 | dropdown | adds 0 | - | - | ms | GMMK 3 family (R:17435) |
| Standby timer | switch + slider | 1-30 | 1 | 7 | min | GMMK 3, Eternal, others with standby (R:86564, R:26580) |
| Console mode (6-key rollover) | switch | on, off | - | - | - | Eternal (R:86840) |
| Polling rate high | dropdown | up to 8000 | - | - | Hz | HE models (R:17051) |
| Zones instead of keys | zone list | 10 zones | - | - | - | GMBK |

## 3. Lighting

### 3.1 Keyboard effects

The number is the internal effect value in the UI data table, not necessarily the byte sent to the device. The final wire mapping belongs in the protocol notes.

| Value | Identifier | Brightness | Speed | Colour choice |
|---|---|---|---|---|
| 0 | GloriousMode | yes | yes | no |
| 1 | Wave 1 | yes | yes | yes |
| 2 | Breathing | yes | yes | custom only |
| 3 | Wave 2 | yes | yes | yes |
| 4 | Spiraling Wave | yes | yes | yes |
| 5 | Acid Mode | yes | yes | no |
| 6 | Static single colour | yes | no | yes |
| 7 | Ripple Graff | yes | yes | yes |
| 8 | Off | no | no | no |
| 9 | Pass Without Trace | yes | yes | yes |
| 10 | Fast Run Without Trace | yes | yes | yes |
| 11 | Matrix 2 | yes | yes | yes |
| 12 | Matrix 3 | yes | yes | yes |
| 13 | Rainbow | yes | yes | no |
| 14 | Heartbeat Sensor | yes | yes | shown, but data says unsupported |
| 15 | Digital Times | yes | yes | yes |
| 16 | Kamehameha | yes | yes | yes |
| 17 | Pingpong | yes | yes | yes |
| 18 | Surmount | hidden from the picker (R:64092) | - | - |

Sources: R:16449-16690, visibility rules R:68086-68288. No direction control is exposed, although an unused handler exists. Only one custom colour can be edited even where the data model allows several. Choosing Breathing replaces the stored colours with a preset set. What each effect looks like, and whether a reactive effect needs key presses, is UNKNOWN from code and must be seen on hardware before we name or preview effects ourselves.

### 3.2 Per-key mode

- Paint or erase tool, one click per key. No drag, no rectangle, no shift range found in this page (R:68289-69100).
- Quick groups: WASD, arrows, function row, modifiers, letters, digits, side lights, everything (R:28238). A badge group exists for boards that have one.
- Clear all, immediately and without a question.
- Optional overlay that shows the whole-board effect below the painted keys in the preview.
- The knob has no light and is left out of the picture (R:69115).

### 3.3 Colour picker

HEX and RGB entry, saturation and hue field, saved swatches. The first six swatches are fixed, further ones are added with a button and deleted by right click only. Swatches are global and stored at once (R:65879).

### 3.4 Other device types

| Type | Effects | Extra parameters |
|---|---|---|
| Mouse, earlier (R:16679) | off, static, two single-colour breathing variants, multi-breathing (5 colours), tail (6), rave (2), wave (7), brand default | separate brightness wired and wireless on some models |
| Mousepad (R:16883) | off, static, breathing, single-colour breathing, multi-breathing | 2 zones |
| GMBK (R:16851) | 5 entries, not itemised | 10 zones |
| Headset A2 | small set | brightness starts at 10 |

## 4. Key binding

### 4.1 Interaction

1. Choose a layer (three tabs; numbered on GMMK PRO, base and two Fn layers on GMMK 3). Changing the tab switches the layer on the device at once and rewrites its bindings (R:73913, M:46999).
2. Click a key in the picture. Keys are reachable by Tab and react to Space and Enter (R:66769).
3. Choose a category, then an action. A label appears on the picture.
4. Save to layer.

The panel does not show what the selected key does now. The picture shows labels of changed keys. The Fn key and the badge cannot be selected (R:31646).

### 4.2 Categories and actions

| Category | Actions | GMMK PRO | Runs without host software |
|---|---|---|---|
| Keyboard key | letters and digits, F1-F12, modifiers, symbols, navigation, numpad, lock keys; optional one modifier out of Shift, Ctrl, Alt, Meta | yes | yes, in firmware (M:46549) |
| Macro | one from the global library, with repeat mode | yes | yes, uploaded to the board |
| Media | open player, play/pause, next, previous, stop, mute, volume up, volume down | yes | yes, media key codes |
| System shortcut | mail, calculator, computer, file manager, browser home, refresh, back, forward, search | yes | yes, media key codes; file manager is Meta+E (M:46605) |
| Launch program | installed program list or file | yes | **no**: board reports key position, app starts the process (M:60452 event 247, M:47346) |
| Open website | address field | code exists, never offered because of a filter error (R:71108) | no |
| Mouse | left, right, middle, back, forward, wheel up, wheel down | yes | yes |
| Mouse, device functions | profile cycle, layer shift, DPI stage, DPI cycle, DPI shift, battery check, effect cycle | shown through the shared list (R:70086); effect on a keyboard UNKNOWN | mouse only |
| Knob rotation | switch application, light brightness, zoom, scrub video, scroll X and Y, mouse X and Y, off | **not reachable**, section 4.3 | yes on GMMK 3 |
| Default | restore the factory function | yes | yes |
| Disable | key does nothing | yes | yes |

No F13-F24, no combination of several modifiers, no press-the-key-to-assign, no text snippets.

### 4.3 Knob on the GMMK PRO

- The support data lists separate action groups for knob rotation and knob press (R:31646, R:28020).
- The newer key binding menu has no entry for the rotation panel (list near R:69980, panel at R:73275).
- The key table builder skips the knob and only adds rotation data for the GMMK 3 family (M:46549, M:46636, M:46811). The GMMK PRO is not in that list. So a knob assignment made in the vendor UI appears never to reach a GMMK PRO (INFERRED, static reading of the save path).
- Consequence: knob remapping is a feature where we can be better than the original, but only if the stock firmware accepts an entry in the knob slot of the key table. That is UNKNOWN and needs a hardware test under the project safety rules. Press may work where rotation does not.

### 4.4 Mouse and dock

Same panel with the mouse button list. The dock button of generation 3 mice has two separately assignable gestures, short and long press (R:80199).

## 5. Macro editor (R:71921-72700, list R:72702)

| Capability | State |
|---|---|
| Library | global, not per profile; create, edit, delete, import, export as JSON (import versions 1 and 2) |
| Name | free text |
| Repeat mode | once, while held, toggle |
| Record | keyboard keys and mouse buttons, start and stop button; always replaces existing content |
| Delay | one fixed value for all events, 10-10000 ms, default 30 ms (R:72533) |
| Recorded timing | implemented, but no control in the newer editor selects it |
| Edit | select an event, then replace its key or delete it |
| Missing | insert, move, per-event delay, undo, text entry, wheel and pointer movement, test run |
| Closing | drops unsaved changes silently; the flag for a warning is never set |
| Import | button absent while the library is empty |

Maximum number of events and macros is UNKNOWN here; take it from the protocol notes and show it as a visible counter.

## 6. Profiles and layers

- Three on-board profiles (headsets five). No renaming, duplication or export in the newer pages; import and export are disabled in code (R:63088).
- Clicking a profile activates it on the device immediately. Other tiles are locked meanwhile and a spinner is shown.
- The device reports a profile change made on the keyboard, and the app follows (M:60452 class, event 241). Which key combination does this on the GMMK PRO is not explained in the UI.
- Reset is offered for the active profile only and runs without confirmation.
- Lighting belongs to the profile, bindings to the layer. The UI shows this only through the wording on the save button.
- Profile state lives in a local database. No reading of bindings or colours back from the board was seen in the GMMK handler, so a board configured elsewhere is shown wrongly (INFERRED).

## 7. Applying changes and feedback

### 7.1 When changes take effect

| Action | Timing |
|---|---|
| Profile, layer, profile reset | immediately |
| Performance, lighting, key binding | only after the save button |
| Headset values | live, short debounce, then a save persists them |
| Colour swatches, app settings, housing colour | immediately, stored locally |
| Live preview on the device | code path exists, constant switched off for keyboards |

Writes to the GMMK PRO are paced with fixed waits of 100 to 550 ms per report (M:60452 class), so a save lasts from under a second to several seconds. The UI must stay responsive and show progress.

### 7.2 Feedback states

| State | What the user sees |
|---|---|
| Connecting | greyed rail entry, spinner on tile |
| Disconnected | page closes and the overview appears, no message |
| Unsaved | save button highlighted |
| Saving | button text changes, spinner |
| Saved | highlight goes away, no other message |
| Save failed | written to a log; no message on keyboard and mouse pages (headset pages have toasts) |
| Nothing to save | button looks inactive but is not marked disabled (R:66689) |
| Firmware | up to date, available, updating, failed; segmented progress; app must be restarted afterwards |
| Update failed | text only if the updater supplies one; no recovery advice |
| Tooltips | info icons, on hover and focus, can be switched off globally |

## 8. Application settings (R:104565-105118)

Launch at login (default on), start minimised (default off), tooltips (default on), app version, update check with progress and cancel, links to support, warranty and feature requests. Saved at once. A language selector is disabled in code although 15 translation files ship (ar, de, en, es, fr, he, it, ja, ko, pl, pt, th, tr, vi, zh).

## 9. Other device types, for later

### 9.1 Mice

| Feature | Control | Range | Step | Default | Unit | Source |
|---|---|---|---|---|---|---|
| DPI stages, earlier | track + number | 1-6 stages, 100 to sensor limit 12000, 19000 or 26000 | 10 below 10000, 100 above | 400, 800, 1600, 3200, 6400, 12800 | DPI | R:17172-17200, R:78525 |
| DPI stages, generation 3 | list + slider | 50-30000 | 50 | 1600 active | DPI | R:81055-81068 |
| Stage colour | palette | fixed set | - | per stage | - | R:25944 |
| Polling rate | dropdown, wired and wireless | 125 to model limit | - | model | Hz | R:17037 |
| Lift-off distance | choice | 1.0, 2.0; generation 3 also 0.7 | - | model | mm | R:79364 |
| Motion sync | switch | on, off | - | model | - | R:79364 |
| Debounce, earlier | slider | 0-16 | 2 | model | ms | R:79364 |
| Debounce, generation 3 | slider, two button groups | 0-16 | 1 | 2 mechanical, 0 optical | ms | R:26574, R:80970 |
| Advanced debounce | dialog, five phases | 0-16 | 2 | model | ms | R:79364-79930 |
| Standby | slider | 0 (off) to 15 or 60 by model | 1 | 5 | min | R:34797, R:40255 |

Also battery for mouse, receiver or dock, and a four-step pairing helper.

### 9.2 Hall effect keyboards

| Feature | Control | Range | Step | Default | Unit | Source |
|---|---|---|---|---|---|---|
| Actuation preset | tiles | default, FPS, MMO, MOBA, typing, custom | - | default | - | R:84967 |
| Actuation point per key | vertical slider + number | 0.1-3.7 | 0.1 | 2.0 | mm | R:84965-84966, R:84082 |
| Rapid trigger | switch per key selection | on, off | - | off (INFERRED) | - | R:85948 |
| Press and release sensitivity | two sliders | 0.1-1.0 | 0.1 | UNKNOWN | mm | R:85948-85974 |
| Deadzone | slider in dialog | 0.1-3.7 | 0.1 | 3.7 | mm | R:84720, R:75111 |
| Live key depth | gauge while pressing | - | - | - | mm | R:84847 |
| Calibration | guided steps: start, press all keys to the bottom, confirm, done | - | - | - | - | R:86277 |

Advanced keys (R:75850-78100): dynamic keystroke with four trigger points (start and end of press and release), each single or continuous; mod-tap with hold key, tap key and timeout of 10-1000 ms, step 1; toggle key with hold or retrigger. Multiple keys can be selected here, unlike in lighting.

### 9.3 Headsets and mousepad

Headset: game and chat balance (0-100, step 5), volume boost with a warning, voice prompts, microphone volume, sidetone, noise cancellation, equaliser with presets; the A5 has a parametric equaliser with undo and redo (R:90561-90807). Low priority for this project. The mousepad needs only the lighting page with zones.

## 10. Visual character

A dark, neutral surface with one large product picture as the centre of each page, controls grouped in cards beside it, and a single warm accent for active items. Density is moderate: generous spacing and large targets, at the cost of extra clicks and paging. Motion is short and decorative (about 120 transitions and 50 keyframe animations in CSS), with no reduced-motion variant and no light theme.

For our own design: keep the idea of the device as the main object, because it makes the tool easy to understand. Use our own drawing generated from key geometry, our own palette and type, light and dark following the desktop, and motion only to explain a state change.

## 11. Usability weaknesses, verified

| Claim | Result | Evidence |
|---|---|---|
| Fixed minimum window of 1440x880 | **Not true** | That value is in an unused config block (M:4193). The real window opens at 1440x800, minimum 800x600 (M:72623) |
| Poor scaling | Confirmed | Scale factor and zoom forced to 1 (M:74320, M:72637), device picture has a fixed size, few layout breakpoints (CSS) |
| Maximise does nothing | Likely (INFERRED) | Window is created as not maximisable and the handler checks that (M:72623, M:72899) |
| No keyboard operation | **Partly true** | Works: keys in the picture, sliders, picker, tooltips. Does not work: rail, tabs, profile tiles, categories, effect tiles, two-way switches are plain click areas without role or focus |
| No undo | Confirmed for keyboards and mice | Undo exists only in the headset equaliser (R:90561); no discard action on the pages read |
| Unclear save state | Confirmed | Only a highlight; no saved or failed message; the unsaved label exists only in old screens (R:103482, R:103877) |
| Edits lost silently | Confirmed | Leaving page, layer, profile or macro editor drops pending edits without a question |
| Errors hidden | Confirmed | Failed saves go to the log only |
| Destructive actions unprotected | Confirmed | Profile reset, clear all colours, delete macro |
| Current binding not shown in the panel | Confirmed | Panel state is not derived from the selected key (R:73383) |
| Disabling two keys in a row | Confirmed | Choosing the already active category returns early (R:73409); a detour is required |
| Controls without effect | Confirmed in code | OS mode on the GMMK PRO is offered, but the save path ignores it (M:46944-46980) |
| Functions built but unreachable | Confirmed | Knob rotation, website, recorded macro timing |
| Controls that contradict the data | Confirmed | Heartbeat effect offers a colour choice it does not support |
| Incomplete translation | Confirmed | Several labels hard-coded in English, placeholder tooltip texts, no language switch |
| Slow colouring | Confirmed | No drag painting or multi-select in per-key lighting |
| No motion preference | Confirmed | Zero uses of the reduced-motion query in CSS |

## 12. Windows-only functions and Linux handling

| Vendor function | How it works there | Linux handling | Decision |
|---|---|---|---|
| Media keys and volume | sent by the board as media codes | arrive as normal input events on Wayland and X11; KDE and GNOME handle them (INFERRED) | v1, no host software |
| Browser, mail, calculator, computer keys | media codes | same path; whether a desktop has a default action differs, so mention it in the UI | v1 |
| File manager | sends Meta+E | default on KDE, often unassigned on GNOME (INFERRED, test) | v1, label as Meta+E |
| Launch program | app reads the board event and starts a file (M:47318, Windows only) | optional user service reads the event and starts a `.desktop` entry chosen from the installed list. Never a shell string | later (P2) |
| Alternative without service | - | bind a rare key such as F13-F24 and let the desktop shortcut settings launch the program; needs firmware support for these codes (UNKNOWN) | document in v1 if it works |
| Open website | same event, dead in the UI | same service, default browser through the desktop | later (P2) |
| Per-app volume on the knob | native audio module is loaded, but the script layer has no caller for it (M:4874, M:72732), so apparently unfinished in 2.1.25 | WirePlumber can address streams by process id [1]; needs the user service and knob events from the board | drop for v1, idea for later |
| Switch audio device | knob entry commented out (R:28020) | default sink can be changed through WirePlumber | drop for v1 |
| Player control beyond media keys | not present | MPRIS over D-Bus [2] | drop, media keys are enough |
| Global hotkeys of the app | none found | GlobalShortcuts portal; the app can only propose a key, the user confirms [3] | drop |
| Launch at login | login item (M:73013) | Background portal with autostart option [4], or XDG autostart file outside a sandbox; default **off** | P1 |
| Tray | always present, close hides | StatusNotifierItem; GNOME needs an extension [5]. So closing must quit unless a tray is really available | P1, optional |
| App self-update | built in | distribution package, Flatpak or AppImage channel | drop |
| Device access | Windows allows it | udev rule with `uaccess`; the first-run page must detect missing rights and explain the fix | v1, essential |
| Windows/macOS mode | board setting on some models, no effect on GMMK PRO | not offered for this board; swapping Alt and Meta can be a one-click key binding template | template P1 |

Because everything in v1 is stored on the board, the app does not have to stay in the background. That is a clear advantage and should be stated in the UI.

## 13. Feature list for v1, GMMK PRO only

Compatibility here means same functions, terms users can recognise and importable data, not a copy of the look.

### P0: required for release

1. Device detection for all known GMMK PRO ids, clear page for "no device", "no permission" and "bootloader mode".
2. Three profiles: activate, local names, reset with undo.
3. Whole-board effects with brightness, speed, colour. One scrollable list, no paging. Only parameters the effect really has.
4. Per-key colours with click, drag, rectangle, shift range and groups; side lights as part of the picture.
5. Three layers of key bindings. Selecting a key shows its present function. Searchable action list, press a key to assign, modifiers, media, mouse, disable, default.
6. Polling rate and input latency with a short explanation of the trade-off.
7. One change model on all pages: a persistent bar with count of pending changes, apply, discard, undo and redo. States: unchanged, pending, writing with progress, applied, failed with reason and retry.
8. Pending edits survive changes of page, layer and profile, and an unplugged cable.
9. Full keyboard operation, visible focus, screen reader names, reduced motion, contrast to WCAG AA, text scaling, fractional scaling, usable on small laptop screens.
10. English and German from the first release.
11. Command line with the same functions through the same core.
12. Honest source of data: show that values come from local storage if the board cannot be read back, and offer to write them again.

### P1: shortly after

1. Macro editor: record with real timing or fixed delay, per-event delay, insert, move, delete, undo, visible size limit.
2. Import and export of profiles and macros in our own documented format; import of vendor macro export files if the format allows it.
3. Knob press and rotation, if hardware tests show that the firmware accepts it (section 4.3).
4. Template that swaps Alt and Meta. Windows-key lock only if the protocol supports it.
5. Live preview on the device, only if there is a non-persistent write. Otherwise preview on screen only, to avoid memory wear.
6. Tray and login start as options.
7. Colour palettes that can be renamed and removed without right click.

### P2: later

1. Optional user service for program launch and websites.
2. Firmware update with strong guard rails: exact model check, checksum, power and cable advice, no cancel during writing, recovery guide. Separate release gate.
3. Per-app volume by knob.

### Add for mice

DPI stages with direct entry, stage colours, polling per connection, lift-off, motion sync, debounce, standby, battery, firmware state of mouse and receiver, pairing, dock button. Shared parts: profile, change bar, lighting list, action list, macro editor.

### Add for Hall effect keyboards

Actuation per key with the P0 multi-select, rapid trigger, deadzone behind an advanced section, live depth gauge, calibration assistant, dynamic keystroke, mod-tap, toggle key, 8000 Hz, standby. The device drawing must support a value overlay per key from the start.

### Not planned

Cloud account, RGB sync page, warranty links, housing colour as a stored device property (at most a cosmetic choice), app self-updater.

## 14. Open points

- UNKNOWN: appearance and names suited to each effect, macro limits, wear behaviour of repeated writes, whether settings can be read back, which key combinations change profile or layer on the keyboard itself.
- UNKNOWN: whether the board accepts F13-F24 and knob entries.
- UNKNOWN: itemised GMBK effect list, default rapid trigger values, model defaults of older mice.
- INFERRED: all media and shortcut behaviour on KDE and GNOME. Test on both, on Wayland, before release.
- INFERRED: the maximise button behaviour and the scale handling were read from code and not seen running.

## 15. External sources

1. WirePlumber `wpctl` manual, volume by process id: https://pipewire.pages.freedesktop.org/wireplumber/man/wpctl.html
2. MPRIS specification: https://specifications.freedesktop.org/mpris/latest/
3. GlobalShortcuts portal: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html
4. Background portal: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Background.html
5. AppIndicator extension for GNOME Shell: https://extensions.gnome.org/extension/615/appindicator-support/
