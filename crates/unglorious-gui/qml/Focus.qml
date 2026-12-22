import QtQuick
import Unglorious

// Focus ring, the same everywhere. Shown only while the keyboard is used.
Rectangle {
    property bool on: false
    property real gap: 3
    anchors.fill: parent
    anchors.margins: -gap
    radius: 8
    color: "transparent"
    border.width: 2
    border.color: Theme.ink
    visible: on && Desktop.keyboardUsed
}
