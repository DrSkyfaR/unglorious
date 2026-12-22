import QtQuick
import QtQuick.Templates as T
import Unglorious

// A switch with its text at the left.
T.AbstractButton {
    id: toggle
    property bool known: true
    implicitHeight: Math.max(32, words.implicitHeight + 8)
    Accessible.name: text
    Accessible.description: known ? "" : qsTr("Unknown")
    Keys.onReturnPressed: click()
    opacity: enabled ? 1 : 0.5
    // Not checkable: the state belongs to the session, clicks only ask for a change.
    Accessible.role: Accessible.CheckBox
    Accessible.checkable: true
    Accessible.checked: checked
    contentItem: Label {
        id: words
        text: toggle.text
        Accessible.ignored: true
        rightPadding: 56
        wrapMode: Text.Wrap
        elide: Text.ElideNone
        verticalAlignment: Text.AlignVCenter
    }
    background: Rectangle { visible: toggle.hovered; color: Theme.raised; opacity: 0.3; radius: 6; anchors { fill: parent; margins: -4 } }
    indicator: Well {
        x: toggle.width - width
        y: (toggle.height - height) / 2
        width: 44
        height: 24
        radius: 7
        Slab {
            x: toggle.known ? (toggle.checked ? parent.width - width - 3 : 3) : (parent.width - width) / 2
            y: 3
            width: 20
            height: 17
            radius: 4
            fill: Theme.dark ? "#59656A" : "#F7F9F8"
            Behavior on x { enabled: Theme.motion; NumberAnimation { duration: 90 } }
            Lamp { anchors.centerIn: parent; width: 8; height: 4; on: toggle.checked && toggle.known }
        }
        Focus { on: toggle.activeFocus }
    }
}
