import QtQuick
import QtQuick.Templates as T
import Unglorious

T.Button {
    id: button
    property bool strong: false
    property bool small: false
    property color fill: strong ? Theme.light : Theme.raised
    implicitHeight: small ? 28 : 36
    implicitWidth: label.implicitWidth + (small ? 20 : 28)
    font.family: Theme.text
    font.pixelSize: small ? 13 : 14
    font.weight: strong ? Font.DemiBold : Font.Medium
    opacity: enabled ? 1 : 0.4
    Accessible.name: text
    Keys.onReturnPressed: click()
    Keys.onEnterPressed: click()
    background: Slab {
        fill: button.hovered && !button.down && !button.strong ? Qt.lighter(button.fill, Theme.dark ? 1.15 : 1.03) : button.fill
        flat: button.strong
        down: button.down
        // The main button is lit from behind.
        Rectangle {
            visible: button.strong && button.enabled
            z: -1
            anchors.fill: parent
            anchors.margins: button.hovered ? -7 : -5
            radius: 11
            color: button.fill
            opacity: 0.16
        }
        Focus { on: button.activeFocus }
    }
    contentItem: Text {
        id: label
        textFormat: Text.PlainText
        text: button.text
        font: button.font
        color: button.strong ? Theme.textOnLight : Theme.ink
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
    }
}
