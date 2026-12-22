.pragma library
// Places of the keys in key units. The names are those of gmmk-proto, which also
// tells the numbers of keys and lamps.

const width = 16.25, height = 6.25;
const SIDES = 200; // stands for all side lights
const LEFT_LAMP = 126, RIGHT_LAMP = 127; // free places in the texture of the lamps
const KNOB = "encoder";

const letters = text => [...text].map(c => [c]);
const last = 15.25;
const functions = [[0, 0, [["escape"]]], [0, 1.25, [["f1"], ["f2"], ["f3"], ["f4"]]], [0, 5.5, [["f5"], ["f6"], ["f7"], ["f8"]]],
    [0, 9.75, [["f9"], ["f10"], ["f11"], ["f12"]]], [0, 14, [["printscreen"]]], [0, last, [[KNOB]]]];
const digits = [1.25, 0, [["backquote"], ...letters("1234567890"), ["minus"], ["equal"], ["backspace", 2]]];
const column = [[1.25, last, [["delete"]]], [2.25, last, [["pageup"]]], [3.25, last, [["pagedown"]]], [4.25, last, [["end"]]]];
const bottom = [[4.25, 14.25, [["arrowup"]]],
    [5.25, 0, [["controlleft", 1.25], ["metaleft", 1.25], ["altleft", 1.25], ["space", 6.25], ["altright"], ["fn"], ["controlright"]]],
    [5.25, 13.25, [["arrowleft"], ["arrowdown"], ["arrowright"]]]];
const upper = [["tab", 1.5], ...letters("qwertyuiop"), ["bracketleft"], ["bracketright"]];
const middle = [["capslock", 1.75], ...letters("asdfghjkl"), ["semicolon"], ["quote"]];
const lower = [...letters("zxcvbnm"), ["comma"], ["period"], ["slash"], ["shiftright", 1.75]];

const rows = {
    iso: [...functions, digits, [2.25, 0, upper], [3.25, 0, [...middle, ["isohash"]]], [2.25, 13.5, [["enter", 1.5, 2, 0.25]]],
        [4.25, 0, [["shiftleft", 1.25], ["isobackslash"], ...lower]], ...column, ...bottom],
    ansi: [...functions, digits, [2.25, 0, [...upper, ["backslash", 1.5]]], [3.25, 0, [...middle, ["enter", 2.25]]],
        [4.25, 0, [["shiftleft", 2.25], ...lower]], ...column, ...bottom],
};

// `facts` are the keys as gmmk-proto knows them.
function place(layout, facts) {
    const byId = {};
    for (const fact of facts) byId[fact.id] = fact;
    const out = [];
    for (const row of rows[layout]) {
        let x = row[1];
        for (const item of row[2]) {
            const id = item[0], w = item[1] || 1, h = item[2] || 1;
            const fact = byId[id];
            if (fact) out.push({ id, index: fact.index, led: fact.led === undefined ? -1 : fact.led, assignable: fact.assignable,
                factory: fact.factory, x, y: row[0], w, h, notch: item[3] || 0, alt: id.length > 1 && !/^(minus|equal|bracket|semicolon|quote|backquote|comma|period|slash|iso|arrow)/.test(id) });
            x += w;
        }
    }
    return out;
}

const middleOf = key => ({ x: key.x + key.w / 2, y: key.y + key.h / 2 });

function at(keys, x, y) {
    // The ISO Enter key lies on the corner of its neighbour.
    const hit = keys.find(k => x >= k.x + (y >= k.y + 1 ? k.notch : 0) && x < k.x + k.w && y >= k.y && y < k.y + k.h);
    return hit ? hit.index : -1;
}

// All keys in the rectangle between two keys.
function between(keys, from, to) {
    const a = keys.find(k => k.index === from), b = keys.find(k => k.index === to);
    if (!a || !b) return b ? [b] : [];
    const p = middleOf(a), q = middleOf(b);
    const inside = (v, one, two) => v >= Math.min(one, two) - 0.3 && v <= Math.max(one, two) + 0.3;
    return keys.filter(k => { const m = middleOf(k); return inside(m.x, p.x, q.x) && inside(m.y, p.y, q.y); });
}

// Next key in a direction. Stays at the edge.
function next(keys, from, dx, dy) {
    const here = keys.find(k => k.index === from);
    if (!here) return keys.length ? keys[0].index : -1;
    const m = middleOf(here);
    let best = from, least = Infinity;
    for (const key of keys) {
        if (key === here) continue;
        const c = middleOf(key);
        const along = dx ? (c.x - m.x) * dx : (c.y - m.y) * dy;
        if (along < 0.45) continue;
        const across = dx ? Math.max(0, Math.abs(c.y - m.y) - (key.h + here.h) / 2 + 1)
                          : Math.max(0, Math.abs(c.x - m.x) - (key.w + here.w) / 2 + 1) + Math.abs(c.x - m.x) * 0.05;
        if (dx && across > 0.75) continue;
        const cost = along + across * (dx ? 4 : 2);
        if (cost < least) { least = cost; best = key.index; }
    }
    return best;
}
