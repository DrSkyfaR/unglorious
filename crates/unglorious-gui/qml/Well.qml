import QtQuick
import Unglorious
// Milled recess that holds switches, sliders and fields.
Item {
    id: well
    property real radius: 8
    property bool focused: false
    Rectangle {
        anchors.fill: parent
        anchors.bottomMargin: -1
        radius: well.radius
        color: Theme.shine
        opacity: Theme.dark ? 0.35 : 0.9
    }
    Rectangle {
        anchors.fill: parent
        radius: well.radius
        color: well.focused ? Theme.ink : Theme.shadow
        Rectangle {
            anchors.fill: parent
            anchors.margins: well.focused ? 2 : 1
            anchors.bottomMargin: well.focused ? 2 : 0
            radius: well.radius - 1
            gradient: Gradient {
                GradientStop { position: 0; color: Qt.darker(Theme.well, Theme.dark ? 1.35 : 1.12) }
                GradientStop { position: Math.min(0.5, 6 / Math.max(12, well.height)); color: Theme.well }
                GradientStop { position: 1; color: Theme.well }
            }
        }
    }
}
