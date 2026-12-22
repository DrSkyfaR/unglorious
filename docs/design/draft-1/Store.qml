import QtQuick
import "effects.js" as Effects

// Sample state for the draft. The real one comes from unglorious-core.
QtObject {
    id: store

    property int profile: 1
    property int layer: 1
    readonly property string slot: profile + "-" + layer
    readonly property var profileNames: ["Alltag", "Spielen", "Schnitt"]

    property var all: ({})
    property var saved: ({})
    property var past: []
    property var future: []
    readonly property var now: all[slot] || blank
    readonly property var kept: saved[slot] || blank
    readonly property var effect: Effects.byId[now.effect]
    readonly property bool multi: effect.colour === "none" || effect.colour === "both" && now.multi

    property string phase: "idle" // idle, writing, done
    property real progress: 0

    readonly property var blank: ({ effect: "static", colour: "#FF8000", multi: false, brightness: 100, speed: 50, paints: {}, binds: {} })

    readonly property var changes: {
        const out = [], a = now, b = kept;
        if (a.effect !== b.effect) out.push("Effekt");
        if (a.colour !== b.colour || a.multi !== b.multi) out.push("Farbe");
        if (a.brightness !== b.brightness) out.push("Helligkeit");
        if (a.speed !== b.speed) out.push("Tempo");
        const count = (x, y) => new Set(Object.keys(x).concat(Object.keys(y))).size
            - Object.keys(x).filter(k => x[k] === y[k]).length;
        const paints = count(a.paints, b.paints), binds = count(a.binds, b.binds);
        if (paints) out.push(paints === 1 ? "1 Tastenfarbe" : paints + " Tastenfarben");
        if (binds) out.push(binds === 1 ? "1 Taste" : binds + " Tasten");
        return out;
    }

    // `merge` folds a drag into one undo step.
    property string lastMerge: ""
    function change(patch, merge) {
        const next = Object.assign({}, all);
        next[slot] = Object.assign({}, now, patch);
        if (!merge || merge !== lastMerge) past = past.concat([all]);
        lastMerge = merge || "";
        future = [];
        all = next;
        phase = "idle";
    }
    function paint(keys, colour, merge) {
        const paints = Object.assign({}, now.paints);
        for (const key of keys) {
            if (colour) paints["k" + key] = colour;
            else delete paints["k" + key];
        }
        change({ paints }, merge);
    }
    function bind(key, action) {
        const binds = Object.assign({}, now.binds);
        if (action) binds["k" + key] = action;
        else delete binds["k" + key];
        change({ binds });
    }
    function undo() {
        if (!past.length) return;
        future = [all].concat(future);
        all = past[past.length - 1];
        past = past.slice(0, -1);
        lastMerge = "";
    }
    function redo() {
        if (!future.length) return;
        past = past.concat([all]);
        all = future[0];
        future = future.slice(1);
        lastMerge = "";
    }
    function discard() {
        change(kept);
    }
    function write() {
        phase = "writing";
        writing.restart();
    }

    property var writing: SequentialAnimation {
        NumberAnimation { target: store; property: "progress"; from: 0; to: 1; duration: 1300 }
        ScriptAction { script: { store.saved = store.all; store.phase = "done" } }
    }
}
