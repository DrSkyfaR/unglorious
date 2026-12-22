import QtQuick
import Unglorious
// Small status light in the colour of the keyboard.
Item {
    id: lamp
    property bool on: false
    property color colour: Theme.light
    implicitWidth: 14
    implicitHeight: 4
    Repeater {
        model: lamp.on ? 3 : 0
        Rectangle {
            required property int index
            anchors.centerIn: parent
            width: lamp.width + 4 * (index + 1)
            height: lamp.height + 4 * (index + 1)
            radius: height / 2
            color: lamp.colour
            opacity: 0.13
        }
    }
    Rectangle {
        anchors.fill: parent
        radius: height / 2
        color: lamp.on ? Qt.tint(lamp.colour, "#40FFFFFF") : Theme.shadow
    }
}
