import QtQuick
import QtQuick.Templates as T
import "effects.js" as Effects

ListView {
    id: list
    required property var store
    model: Effects.list
    clip: true
    spacing: 2
    boundsBehavior: Flickable.StopAtBounds
    keyNavigationEnabled: true
    Accessible.role: Accessible.List
    Accessible.name: "Effekte"
    T.ScrollBar.vertical: T.ScrollBar {
        width: 8
        contentItem: Rectangle { radius: 4; color: Theme.line }
    }

    delegate: T.AbstractButton {
        id: item
        required property var modelData
        readonly property bool on: list.store.now.effect === modelData.id
        width: ListView.view.width - 14
        height: 40
        Accessible.name: modelData.name
        Accessible.checked: on
        onClicked: list.store.change({ effect: modelData.id })
        background: Item {
            Slab { visible: item.on; anchors.fill: parent; anchors.bottomMargin: 2 }
            Rectangle { visible: item.hovered && !item.on; anchors.fill: parent; radius: 6; color: Theme.raised; opacity: 0.45 }
            Lamp { visible: item.on; on: true; width: 4; height: 18; x: 8; y: 11 }
            Focus { on: item.visualFocus; gap: -2 }
        }
        contentItem: Item {
            Label {
                x: item.on ? 24 : 12
                anchors.verticalCenter: parent.verticalCenter
                text: item.modelData.name
                color: Theme.ink
                font.weight: item.on ? Font.DemiBold : Font.Normal
            }
            // A slice of the board in this effect.
            Row {
                anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                spacing: 2
                Repeater {
                    model: 9
                    Rectangle {
                        required property int index
                        readonly property var s: Effects.sample(item.modelData.id, index * 1.9, 2.6, 0.62)
                        readonly property bool hued: item.modelData.colour === "none"
                            || item.modelData.colour === "both" && list.store.now.multi
                        readonly property color c: hued ? Qt.hsva(s[0], 0.9, 1, 1) : list.store.now.colour
                        width: 7
                        height: 12
                        radius: 2
                        color: "#0C0F10"
                        Rectangle { anchors.fill: parent; radius: 2; color: parent.c; opacity: parent.s[1] }
                    }
                }
            }
        }
    }
}
