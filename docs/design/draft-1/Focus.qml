import QtQuick
// Keyboard focus ring, the same everywhere.
Rectangle {
    property bool on: false
    property real gap: 3
    anchors.fill: parent
    anchors.margins: -gap
    radius: 8
    color: "transparent"
    border.width: 2
    border.color: Theme.ink
    visible: on
}
