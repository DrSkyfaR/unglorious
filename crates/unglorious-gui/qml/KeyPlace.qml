import QtQuick
import Unglorious
import "board.js" as Board

// Focus, selection and description of one key. The key itself is drawn by Caps.
Item {
    id: place
    required property var modelData
    required property int index
    // Not `Keyboard`: Qt before 6.11 cannot load two types that need each other.
    required property var picture
    readonly property bool strip: modelData.index === Board.SIDES
    readonly property bool selected: picture.use === "keys" && Store.selected === modelData.index
    readonly property bool isTabStop: picture.usable.some(k => k.index === picture.current) ? picture.current === modelData.index : index === 0
    x: modelData.x * picture.unit
    y: modelData.y * picture.unit
    width: modelData.w * picture.unit
    height: modelData.h * picture.unit
    z: selected || activeFocus ? 1 : 0
    activeFocusOnTab: isTabStop
    onActiveFocusChanged: if (activeFocus) picture.current = modelData.index

    Keys.onPressed: event => {
        const by = { [Qt.Key_Left]: [-1, 0], [Qt.Key_Right]: [1, 0], [Qt.Key_Up]: [0, -1], [Qt.Key_Down]: [0, 1] }[event.key];
        const range = event.modifiers & Qt.ShiftModifier;
        if (by) picture.go(by[0], by[1], range);
        else if ([Qt.Key_Space, Qt.Key_Return, Qt.Key_Enter].includes(event.key)) picture.act(modelData.index, range);
        else return;
        event.accepted = true;
    }

    Accessible.role: picture.use === "keys" ? Accessible.RadioButton : Accessible.Button
    Accessible.focusable: true
    Accessible.focused: activeFocus
    Accessible.checkable: picture.use === "keys"
    Accessible.checked: selected
    Accessible.name: Texts.key(modelData.index)
    Accessible.description: {
        if (picture.use === "keys") {
            const bound = Store.binds[modelData.index];
            return bound ? Texts.action(bound) : Store.slot.knowsKeys ? qsTr("Normal function") : qsTr("The present function is unknown.");
        }
        const own = strip ? picture.light.sides : Store.lights[modelData.led];
        return own ? qsTr("Own colour %1").arg(own.colour) : Store.slot.knowsLights ? qsTr("No own colour") : qsTr("The present colour is unknown.");
    }
    Accessible.onPressAction: picture.act(modelData.index, false)

    component Ring: Rectangle {
        radius: place.strip ? 6 : place.picture.unit * 0.14
        color: "transparent"
        border.color: Theme.dark ? "#FFFFFF" : Theme.ink
    }
    Ring { visible: place.selected; anchors { fill: parent; margins: -2 } border.width: 3 }
    // Dark and light, so that it is seen on every colour.
    Ring { visible: focusRing.visible; anchors { fill: parent; margins: -3 } border { width: 5; color: Theme.dark ? "#000000" : "#FFFFFF" } }
    Ring { id: focusRing; visible: place.activeFocus && Desktop.keyboardUsed; anchors { fill: parent; margins: -2 } border.width: 2 }
    Ring { visible: place.strip && focusRing.visible; x: (Board.width + 0.4 - place.modelData.x) * place.picture.unit - 2; y: -2
        width: parent.width + 4; height: parent.height + 4; border.width: 2 }
}
