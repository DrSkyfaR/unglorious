.pragma library
// Approximate previews. The real animation runs in the keyboard.
// colour: "both" single or multicolour, "single", "none"
const list = [
    { id: "static", name: "Einfarbig", colour: "both", still: true },
    { id: "breathing", name: "Atmen", colour: "single" },
    { id: "glorious", name: "Glorious", colour: "none" },
    { id: "rainbow", name: "Regenbogen", colour: "none" },
    { id: "wave-1", name: "Welle 1", colour: "both" },
    { id: "wave-2", name: "Welle 2", colour: "both" },
    { id: "spiral", name: "Spirale", colour: "both" },
    { id: "ripple", name: "Wellenring", colour: "both" },
    { id: "trace", name: "Spur", colour: "both" },
    { id: "fast-trace", name: "Schnelle Spur", colour: "both" },
    { id: "matrix-2", name: "Matrix 2", colour: "both" },
    { id: "matrix-3", name: "Matrix 3", colour: "both" },
    { id: "acid", name: "Acid", colour: "none" },
    { id: "heartbeat", name: "Herzschlag", colour: "none" },
    { id: "digital", name: "Digital", colour: "both" },
    { id: "kamehameha", name: "Kamehameha", colour: "both" },
    { id: "pingpong", name: "Pingpong", colour: "both" },
    { id: "surmount", name: "Surmount", colour: "both" },
    { id: "off", name: "Aus", colour: "none", still: true },
];
const byId = list.reduce((all, e) => { all[e.id] = e; return all; }, {});
const wrap = v => v - Math.floor(v);
const wave = v => 0.5 + 0.5 * Math.cos(2 * Math.PI * v);
const noise = v => wrap(Math.sin(v * 127.1) * 43758.5453);

// Position in key units, time in turns. Returns [hue 0-1, strength 0-1].
function sample(id, x, y, t) {
    const dx = x - 8.1, dy = (y - 3.1) * 1.3, r = Math.hypot(dx, dy);
    switch (id) {
    case "off": return [0, 0];
    case "static": return [x / 17, 1];
    case "breathing": return [0, 0.08 + 0.92 * wave(t)];
    case "rainbow": return [wrap(t * 0.5), 1];
    case "glorious": return [wrap(x / 17 + y / 30 - t * 0.6), 1];
    case "wave-1": return [wrap(x / 17 - t), 0.15 + 0.85 * wave(x / 11 - t)];
    case "wave-2": return [wrap(y / 9 + x / 40 - t), 0.15 + 0.85 * wave(y / 6 + x / 30 - t)];
    case "spiral": return [wrap(Math.atan2(dy, dx) / 6.2832 + r / 14 - t), 0.15 + 0.85 * wave(Math.atan2(dy, dx) / 6.2832 + r / 14 - t)];
    case "ripple": return [wrap(r / 10 - t), Math.pow(wave(r / 6 - t), 2)];
    case "acid": return [0.2 + 0.18 * Math.sin(x * 0.7 + t * 6) * Math.cos(y + t * 4), 1];
    case "heartbeat": return [0.97, Math.max(0.08, Math.pow(wave(t * 1.4), 6), 0.7 * Math.pow(wave(t * 1.4 - 0.22), 8)) * Math.max(0.2, 1 - r / 11)];
    case "matrix-2": case "matrix-3": { const c = Math.floor(x * (id === "matrix-2" ? 1 : 0.6)); return [0.36, Math.pow(1 - wrap(t * 1.3 + noise(c + 3) - y / 8), 2)]; }
    case "digital": return [noise(Math.floor(x) + Math.floor(t * 3)), noise(Math.floor(x) * 7 + Math.floor(y) * 13 + Math.floor(t * 4)) > 0.5 ? 1 : 0.06];
    case "pingpong": return [wrap(t * 0.3), Math.exp(-Math.pow((x - 16 * Math.abs(2 * wrap(t * 0.7) - 1)) / 2.2, 2))];
    default: { const p = wrap(t * (id === "trace" ? 0.6 : 1.1)) * 20 - 2; const d = p - x - (id === "surmount" ? y : 0); return [wrap(x / 17), d > 0 ? Math.exp(-d / 4) : 0]; }
    }
}
