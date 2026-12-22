pragma Singleton
import QtQuick
import Unglorious
import "board.js" as Board

// What the window shows. Reading a list of the session copies it, so the copies
// are kept here.
QtObject {
    id: store

    readonly property var status: Session.status
    readonly property var slot: Session.slot
    readonly property var macros: Session.macros
    readonly property var options: Session.options

    readonly property string state: status.state
    readonly property bool writing: status.writing
    readonly property bool loaded: slot.profile !== undefined
    readonly property bool dirty: loaded && slot.dirty
    // States in which the keyboard cannot be used until something is done.
    readonly property bool blocked: !["ready", "reading", "writing", "searching"].includes(state)

    // Without a keyboard the legends decide.
    readonly property string layout: Session.board.layout || (Texts.legends === "us" ? "ansi" : "iso")
    readonly property var keys: Board.place(layout, layout === "ansi" ? Session.board.ansi : Session.board.iso)
    readonly property var keyOf: { const all = {}; for (const key of keys) all[key.index] = key; return all; }
    readonly property var sides: Session.board.sides
    readonly property var groups: Session.board.groups

    readonly property var effects: { Session.board; return Session.effects(); }
    readonly property var effect: effects.find(e => e.id === slot.effect) ?? { id: "", number: 0, colours: "none", hasSpeed: false }
    readonly property bool many: effect.colours === "none" || effect.colours === "both" && slot.multicolour === true
    readonly property bool knowsAll: slot.effectSource !== "unknown" && slot.knowsKeys === true && slot.knowsLights === true
        && (slot.colour !== undefined || effect.colours === "none")
    readonly property color colour: slot.colour ?? "#FFFFFF"
    // Colours of single keys by the number of the lamp.
    readonly property var lights: { const all = {}; for (const l of slot.lights ?? []) all[l.led] = l; return all; }
    readonly property var binds: { const all = {}; for (const a of slot.actions ?? []) all[a.index] = a; return all; }

    readonly property var functions: {
        const list = Session.actions(Texts.letters);
        const own = macros.filter(m => m.events.length).map(m => ({ id: "macro:" + m.id, held: 0, macro: m.id, key: "", name: "", group: "Macros" }));
        return own.concat(list);
    }

    // ----- state of the window
    property int selected: -1
    readonly property int held: binds[selected]?.held ?? 0 // modifiers of its function
    property int assigning: 0     // macro that waits for a key
    property int macroId: 0
    readonly property var shownMacro: macros.find(m => m.id === macroId) ?? null
    property color brush: "#1E90FF"
    property bool erasing: false
    property bool breathing: false
    // One line for the bar at the bottom, until something changes.
    property string message: ""
    readonly property string place: slot.profile + "/" + slot.layer
    property var needs: []
    // The window closes after the write that is running or being agreed on.
    property bool leaving: false
    // Fields hand over what was typed.
    signal settling()

    onSelectedChanged: message = ""
    onSlotChanged: if (dirty) message = ""
    onMacrosChanged: message = ""
    onPlaceChanged: message = ""
    onBlockedChanged: message = ""

    function write() { settling(); start(Session.write()); }
    function writeAndLeave() { leaving = true; write(); }
    function agree() { start(Session.confirmAndWrite()); }
    function retry() { settling(); start(Session.retry()); }
    function start(open) {
        if (!open.length && !writing) leaving = false;
        needs = open;
    }

    function paint(indices, gesture) {
        const leds = [];
        for (const index of indices) {
            if (index === Board.SIDES) leds.push(...sides);
            else if (keyOf[index]?.led >= 0) leds.push(keyOf[index].led);
        }
        if (leds.length) Session.paint(leds, erasing ? "" : "" + brush, breathing);
    }
    function bind(action) {
        if (selected < 0) return;
        if (!Session.bind(selected, action)) message = qsTr("This keyboard cannot do that with this key.");
    }
}
