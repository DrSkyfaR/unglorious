.pragma library
// ISO layout in key units. Position names and indices as in
// docs/protocol/data/gmmk-pro-keymap.json; legends for the German layout.
function row(y, base, x, list) {
    const out = [];
    let col = 0;
    // No destructuring defaults: QML's engine keeps values of the last round.
    for (const item of list) {
        const w = item[2] || 1, index = item[4] === undefined ? base + col : item[4];
        out.push({ index: index, name: item[0], legend: item[1], shift: item[3] || "", x: x, y: y, w: w, h: 1,
                   alt: item[1].length > 1 || w > 1 });
        x += w;
        col = index - base + 1;
    }
    return out;
}
const letters = (s) => [...s].map(c => ["Key" + c, c]);
const side = [15.25];

const keys = [].concat(
    row(0, 0, 0, [["Escape", "Esc"]]),
    row(0, 1, 1.25, ["F1", "F2", "F3", "F4"].map(n => [n, n])),
    row(0, 5, 5.5, ["F5", "F6", "F7", "F8"].map(n => [n, n])),
    row(0, 9, 9.75, ["F9", "F10", "F11", "F12"].map(n => [n, n])),
    row(0, 13, 14, [["PrintScreen", "Druck"]]),
    row(1.25, 20, 0, [["Backquote", "^", 1, "°"], ["Digit1", "1", 1, "!"], ["Digit2", "2", 1, "\""], ["Digit3", "3", 1, "§"],
        ["Digit4", "4", 1, "$"], ["Digit5", "5", 1, "%"], ["Digit6", "6", 1, "&"], ["Digit7", "7", 1, "/"], ["Digit8", "8", 1, "("],
        ["Digit9", "9", 1, ")"], ["Digit0", "0", 1, "="], ["Minus", "ß", 1, "?"], ["Equal", "´", 1, "`"], ["Backspace", "←", 2]]),
    row(1.25, 34, side[0], [["Delete", "Entf"]]),
    row(2.25, 40, 0, [["Tab", "Tab", 1.5], ...letters("QWERT"), ["KeyY", "Z"], ...letters("UIOP"), ["BracketLeft", "Ü"], ["BracketRight", "+", 1, "*"]]),
    row(2.25, 54, side[0], [["PageUp", "Bild", 1, "↑"]]),
    row(3.25, 60, 0, [["CapsLock", "Caps", 1.75], ...letters("ASDFGHJKL"), ["Semicolon", "Ö"], ["Quote", "Ä"], ["IsoHash", "#", 1, "'"]]),
    [{ index: 73, name: "Enter", legend: "Enter", shift: "", x: 13.5, y: 2.25, w: 1.5, h: 2, notch: 0.25, alt: true }],
    row(3.25, 74, side[0], [["PageDown", "Bild", 1, "↓"]]),
    row(4.25, 80, 0, [["ShiftLeft", "Shift", 1.25], ["IsoBackslash", "<", 1, ">"], ["KeyZ", "Y"], ...letters("XCVBNM"),
        ["Comma", ",", 1, ";"], ["Period", ".", 1, ":"], ["Slash", "-", 1, "_"], ["ShiftRight", "Shift", 1.75]]),
    row(4.25, 93, 14.25, [["ArrowUp", "↑"]]),
    row(4.25, 94, side[0], [["End", "Ende"]]),
    row(5.25, 100, 0, [["ControlLeft", "Strg", 1.25], ["MetaLeft", "Super", 1.25], ["AltLeft", "Alt", 1.25], ["Space", "", 6.25, "", 105],
        ["AltRight", "AltGr", 1, "", 108], ["Fn", "Fn", 1, "", 109], ["ControlRight", "Strg", 1, "", 110]]),
    row(5.25, 112, 13.25, [["ArrowLeft", "←"], ["ArrowDown", "↓"], ["ArrowRight", "→"]]));

const width = 16.25, height = 6.25;
const SIDES = 200; // stands for all side lights
const byIndex = keys.reduce((all, k) => { all[k.index] = k; return all; }, {});
const pick = (test) => keys.filter(k => test(k.name)).map(k => k.index);
const groups = [
    { name: "WASD", keys: pick(n => /^Key[WASD]$/.test(n)) },
    { name: "Pfeile", keys: pick(n => n.startsWith("Arrow")) },
    { name: "Buchstaben", keys: pick(n => /^Key/.test(n)) },
    { name: "Ziffern", keys: pick(n => /^Digit/.test(n)) },
    { name: "F-Tasten", keys: pick(n => /^F\d/.test(n)) },
    { name: "Umschalter", keys: pick(n => /^(Shift|Control|Alt|Meta|Caps)/.test(n)) },
    { name: "Seitenleisten", keys: [SIDES] },
    { name: "Alles", keys: keys.map(k => k.index).concat(SIDES) },
];
const longNames = { CapsLock: "Feststelltaste", Space: "Leertaste", Enter: "Eingabe", Escape: "Esc", Backspace: "Rücktaste",
    ArrowUp: "Pfeil hoch", ArrowDown: "Pfeil runter", ArrowLeft: "Pfeil links", ArrowRight: "Pfeil rechts",
    PageUp: "Bild auf", PageDown: "Bild ab", PrintScreen: "Druck", MetaLeft: "Super", ShiftLeft: "Umschalt links", ShiftRight: "Umschalt rechts",
    ControlLeft: "Strg links", ControlRight: "Strg rechts", AltLeft: "Alt links", AltRight: "Alt Gr" };
function title(index) {
    if (index === SIDES) return "Seitenleisten";
    const key = byIndex[index];
    return key ? longNames[key.name] || key.legend : "";
}
