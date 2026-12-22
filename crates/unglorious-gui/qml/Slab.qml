import QtQuick
import Unglorious
// Raised part: lit from above, with an edge and a short shadow.
Item {
    id: slab
    property color fill: Theme.raised
    property real radius: 6
    property bool down: false
    // For coloured parts: the shading must not eat the contrast of the text.
    property bool flat: false
    readonly property bool bright: Theme.luminance(fill) > 0.18
    Rectangle {
        anchors.fill: parent
        anchors.topMargin: 2
        anchors.bottomMargin: slab.down ? 0 : -2
        radius: slab.radius + 1
        color: Theme.shadow
        opacity: Theme.dark ? 0.8 : 0.5
    }
    Rectangle {
        anchors.fill: parent
        radius: slab.radius
        gradient: Gradient {
            GradientStop { position: 0; color: Qt.lighter(slab.fill, Theme.dark ? 1.55 : 1.12) }
            GradientStop { position: 1; color: Qt.darker(slab.fill, Theme.dark ? 1.35 : 1.14) }
        }
        Rectangle {
            anchors.fill: parent
            anchors.margins: 1
            radius: slab.radius - 1
            gradient: Gradient {
                GradientStop { position: 0; color: slab.flat ? (slab.bright ? Qt.lighter(slab.fill, 1.12) : slab.fill) : slab.down ? Qt.darker(slab.fill, 1.12) : Qt.lighter(slab.fill, Theme.dark ? 1.16 : 1.03) }
                GradientStop { position: 1; color: slab.flat ? (slab.bright ? slab.fill : Qt.darker(slab.fill, 1.12)) : Qt.darker(slab.fill, slab.down ? 1.02 : 1.08) }
            }
        }
    }
}
