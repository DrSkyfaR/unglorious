import QtQuick
import QtQuick.Templates as T
import Unglorious

// One press or release, and the pause after it.
T.AbstractButton {
    id: row
    required property int index
    property var event: ({})
    property bool on: false
    property bool canRise: false
    property bool canFall: false
    readonly property string keyName: event.id ? Texts.action(event) : ""
    signal delayed(int ms)
    signal removed()
    signal swapped(bool down)
    implicitHeight: 40
    activeFocusOnTab: false
    Accessible.role: Accessible.ListItem
    Accessible.name: event.pressed ? qsTr("Press %1").arg(keyName) : qsTr("Release %1").arg(keyName)
    Accessible.description: qsTr("then wait %1 ms").arg(event.delay ?? 0)
    Keys.onPressed: event => {
        if (event.key === Qt.Key_Delete) removed();
        else if (event.modifiers & Qt.ControlModifier && event.key === Qt.Key_Up) { if (canRise) swapped(false); }
        else if (event.modifiers & Qt.ControlModifier && event.key === Qt.Key_Down) { if (canFall) swapped(true); }
        else return;
        event.accepted = true;
    }
    background: Item {
        Rectangle { anchors.fill: parent; radius: 6; color: Theme.raised; opacity: row.on ? 0.8 : row.hovered ? 0.35 : row.index % 2 ? 0 : 0.14 }
        Focus { on: row.activeFocus; gap: -1 }
    }
    component Small: T.AbstractButton {
        id: small
        implicitWidth: 28
        implicitHeight: 28
        opacity: enabled ? 1 : 0.25
        activeFocusOnTab: row.on
        Accessible.name: text
        Keys.onReturnPressed: click()
        property string sign
        background: Item {
            Slab { visible: small.hovered && small.enabled; anchors.fill: parent; radius: 5 }
            Focus { on: small.activeFocus; gap: 0 }
        }
        contentItem: Label { text: small.sign; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; font.pixelSize: 16 }
    }
    contentItem: Item {
        Label { id: position; x: 8; width: 26; anchors.verticalCenter: parent.verticalCenter; text: row.index + 1; quiet: true; font.pixelSize: 12; horizontalAlignment: Text.AlignRight }
        // A small cap: up when released, pushed down when pressed.
        Slab {
            id: cap
            anchors { left: position.right; leftMargin: 14; verticalCenter: parent.verticalCenter; verticalCenterOffset: row.event.pressed ? 1 : -1 }
            width: Math.max(32, name.implicitWidth + 18)
            height: 28
            radius: 5
            fill: Theme.cap
            down: row.event.pressed === true
            Label { id: name; anchors.centerIn: parent; text: row.keyName; color: Theme.legend; font.weight: Font.DemiBold; font.pixelSize: 13 }
        }
        Label {
            anchors { left: cap.right; leftMargin: 12; right: pause.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
            text: row.event.pressed ? qsTr("↓ press") : qsTr("↑ release")
            quiet: !row.event.pressed
        }
        Row {
            id: pause
            anchors { right: tools.left; rightMargin: 14; verticalCenter: parent.verticalCenter }
            spacing: 6
            Label { height: 28; verticalAlignment: Text.AlignVCenter; quiet: true; text: qsTr("then wait"); visible: row.width > 480 }
            Number { width: 64; height: 28; from: 1; to: 32767; number: row.event.delay ?? 1; name: qsTr("Pause in milliseconds"); activeFocusOnTab: row.on
                onChosen: n => { if (n !== number) row.delayed(n) } }
            Label { height: 28; verticalAlignment: Text.AlignVCenter; quiet: true; text: "ms" }
        }
        Row {
            id: tools
            anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
            Small { sign: "↑"; text: qsTr("Earlier"); enabled: row.canRise; onClicked: row.swapped(false) }
            Small { sign: "↓"; text: qsTr("Later"); enabled: row.canFall; onClicked: row.swapped(true) }
            Small { sign: "×"; text: qsTr("Remove press and release"); onClicked: row.removed() }
        }
    }
}
