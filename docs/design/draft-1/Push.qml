import QtQuick
import QtQuick.Templates as T

T.Button {
    id: button
    property bool strong: false
    property color fill: strong ? Theme.light : Theme.raised
    implicitHeight: 36
    implicitWidth: label.implicitWidth + 28
    font.family: Theme.text
    font.pixelSize: 14
    font.weight: strong ? Font.DemiBold : Font.Medium
    opacity: enabled ? 1 : 0.4
    background: Slab {
        fill: button.hovered && !button.down ? Qt.lighter(button.fill, Theme.dark ? 1.15 : 1.03) : button.fill
        down: button.down
        // The main button is lit from behind.
        Rectangle {
            visible: button.strong && button.enabled
            z: -1
            anchors.fill: parent
            anchors.margins: -5
            radius: 11
            color: button.fill
            opacity: 0.16
        }
        Focus { on: button.visualFocus }
    }
    contentItem: Text {
        id: label
        text: button.text
        font: button.font
        color: button.strong ? Theme.onLight : Theme.ink
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
}
