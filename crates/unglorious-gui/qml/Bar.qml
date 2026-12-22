import QtQuick
import QtQuick.Templates as T
import Unglorious

T.ScrollBar {
    id: bar
    implicitWidth: 8
    implicitHeight: 8
    visible: size < 1
    Accessible.ignored: true
    contentItem: Rectangle { radius: 4; color: bar.pressed || bar.hovered ? Theme.muted : Theme.line }
}
