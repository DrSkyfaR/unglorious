import QtQuick
import Unglorious

Rectangle {
    gradient: Gradient {
        GradientStop { position: 0; color: Qt.lighter(Theme.panel, Theme.dark ? 1.18 : 1.03) }
        GradientStop { position: 0.25; color: Theme.panel }
        GradientStop { position: 1; color: Qt.darker(Theme.panel, 1.08) }
    }
    // Shadow on the desk and a lit edge.
    Rectangle {
        x: -14
        width: 14
        height: parent.height
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: "transparent" }
            GradientStop { position: 1; color: Qt.rgba(0, 0, 0, Theme.dark ? 0.35 : 0.14) }
        }
    }
    Rectangle { width: 1; height: parent.height; color: Theme.shine; opacity: Theme.dark ? 0.6 : 1 }
    Rectangle { width: parent.width; height: 1; color: Theme.shine; opacity: Theme.dark ? 0.6 : 1 }
}
