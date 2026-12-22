import QtQuick
import QtQuick.Templates as T
import Unglorious

// One line of a list with a lamp for the chosen one.
T.AbstractButton {
    id: row
    property bool on: false
    default property alias extra: extras.data
    implicitHeight: 40
    activeFocusOnTab: false
    Accessible.role: Accessible.ListItem
    Accessible.name: text
    Accessible.selectable: true
    Accessible.selected: on
    Keys.onReturnPressed: click()
    Keys.onEnterPressed: click()
    background: Item {
        Slab { visible: row.on; anchors.fill: parent; anchors.bottomMargin: 2 }
        Rectangle { visible: row.hovered && !row.on; anchors.fill: parent; radius: 6; color: Theme.raised; opacity: 0.45 }
        Lamp { visible: row.on; on: true; width: 4; height: 18; x: 8; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: -1 }
        Focus { on: row.activeFocus; gap: -1 }
    }
    contentItem: Item {
        Label {
            anchors { left: parent.left; leftMargin: row.on ? 24 : 12; right: extras.left; rightMargin: 8; verticalCenter: parent.verticalCenter; verticalCenterOffset: -1 }
            text: row.text
            font.weight: row.on ? Font.DemiBold : Font.Normal
        }
        Item {
            id: extras
            anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
            width: childrenRect.width
            height: childrenRect.height
        }
    }
}
