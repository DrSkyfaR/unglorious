.pragma library
// What is printed on the keys, by the names of gmmk-proto: [main, with Shift].

const common = {
    escape: ["Esc"], tab: ["Tab"], capslock: ["Caps"], backspace: ["←"], enter: ["Enter"], space: [""], fn: ["Fn"],
    arrowup: ["↑"], arrowdown: ["↓"], arrowleft: ["←"], arrowright: ["→"], shiftleft: ["Shift"], shiftright: ["Shift"],
    altleft: ["Alt"], altright: ["AltGr"], metaleft: ["Super"], metaright: ["Super"], encoder: [""],
};
const english = Object.assign({}, common, {
    controlleft: ["Ctrl"], controlright: ["Ctrl"], delete: ["Del"], end: ["End"], pageup: ["PgUp"], pagedown: ["PgDn"],
    printscreen: ["PrtSc"],
    1: ["1", "!"], 4: ["4", "$"], 5: ["5", "%"], 6: ["6", "^"], 7: ["7", "&"], 8: ["8", "*"], 9: ["9", "("], 0: ["0", ")"],
    minus: ["-", "_"], equal: ["=", "+"], bracketleft: ["[", "{"], bracketright: ["]", "}"], semicolon: [";", ":"],
    comma: [",", "<"], period: [".", ">"], slash: ["/", "?"], isobackslash: ["\\", "|"],
});
const sets = {
    us: Object.assign({}, english, {
        backquote: ["`", "~"], 2: ["2", "@"], 3: ["3", "#"], quote: ["'", "\""], backslash: ["\\", "|"], isohash: ["\\", "|"],
        altright: ["Alt"],
    }),
    gb: Object.assign({}, english, {
        backquote: ["`", "¬"], 2: ["2", "\""], 3: ["3", "£"], quote: ["'", "@"], backslash: ["#", "~"], isohash: ["#", "~"],
    }),
    de: Object.assign({}, common, {
        controlleft: ["Strg"], controlright: ["Strg"], delete: ["Entf"], end: ["Ende"], pageup: ["Bild", "↑"],
        pagedown: ["Bild", "↓"], printscreen: ["Druck"], y: ["Z"], z: ["Y"],
        backquote: ["^", "°"], 1: ["1", "!"], 2: ["2", "\""], 3: ["3", "§"], 4: ["4", "$"], 5: ["5", "%"], 6: ["6", "&"],
        7: ["7", "/"], 8: ["8", "("], 9: ["9", ")"], 0: ["0", "="], minus: ["ß", "?"], equal: ["´", "`"], bracketleft: ["Ü"],
        bracketright: ["+", "*"], semicolon: ["Ö"], quote: ["Ä"], isohash: ["#", "'"], backslash: ["#", "'"],
        isobackslash: ["<", ">"], comma: [",", ";"], period: [".", ":"], slash: ["-", "_"],
    }),
};

function legend(set, id) {
    const found = sets[set][id];
    // Letters and F keys are named like their legend.
    return found ? found : [id.toUpperCase()];
}

// Whether the legend alone says which key it is, as for letters and signs.
function isSign(id) {
    return id.length === 1 || /^f\d+$/.test(id) || /^(minus|equal|bracket|semicolon|quote|backquote|comma|period|slash|backslash|iso)/.test(id);
}
