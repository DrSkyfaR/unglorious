import QtQuick
import Unglorious

// Below the board on the lighting page: colour and strength.
Flow {
    id: root
    property bool painting: false
    property bool compact: false
    spacing: 20

    ColourRow {
        compact: root.compact
        colour: root.painting ? Store.brush : Store.colour
        known: root.painting || Store.slot.colour !== undefined
        multi: !root.painting && Store.many
        allowMulti: !root.painting && Store.effect.colours === "both"
        allowSingle: root.painting || Store.effect.colours !== "none"
        onPicked: c => {
            if (!root.painting) { Session.setColour(c); return; }
            Store.brush = c;
            Store.erasing = false;
        }
        onMultiPicked: Session.setColour("")
    }
    Fader {
        visible: !root.painting
        width: 118
        label: qsTr("Brightness")
        known: Store.slot.brightness !== undefined
        value: Store.slot.brightness ?? 100
        onMoved: v => Session.setNumber("brightness", v)
    }
    Fader {
        visible: !root.painting && Store.effect.hasSpeed
        width: 118
        label: qsTr("Speed")
        known: Store.slot.speed !== undefined
        value: Store.slot.speed ?? 50
        onMoved: v => Session.setNumber("speed", v)
    }
    Fader {
        visible: root.painting
        width: root.compact ? 200 : 234
        label: qsTr("Key colour brightness")
        known: Store.slot.keyBrightness !== undefined
        value: Store.slot.keyBrightness ?? 100
        onMoved: v => Session.setNumber("keyBrightness", v)
    }
}
