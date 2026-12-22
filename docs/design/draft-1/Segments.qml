import QtQuick
import QtQuick.Templates as T

// Small switch between a few choices, with arrow keys.
Well {
    id: root
    property var options: []
    property int current: 0
    property string name: ""
    property bool numerals: false
    signal chosen(int index)
    implicitWidth: row.implicitWidth + 6
    implicitHeight: 40
    Accessible.role: Accessible.Grouping
    Accessible.name: name

    Row {
        id: row
        x: 3
        y: 3
        spacing: 2
        Repeater {
            model: root.options
            T.AbstractButton {
                id: option
                required property int index
                required property string modelData
                readonly property bool on: root.current === index
                implicitHeight: 34
                implicitWidth: Math.max(34, label.implicitWidth + 24)
                Accessible.role: Accessible.RadioButton
                Accessible.name: modelData
                Accessible.checked: on
                onClicked: root.chosen(index)
                Keys.onRightPressed: root.chosen(Math.min(index + 1, root.options.length - 1))
                Keys.onLeftPressed: root.chosen(Math.max(index - 1, 0))
                background: Item {
                    Slab { visible: option.on; anchors.fill: parent; anchors.bottomMargin: 2 }
                    Rectangle { visible: option.hovered && !option.on; anchors.fill: parent; radius: 6; color: Theme.raised; opacity: 0.45 }
                    Lamp { on: true; visible: option.on; anchors { bottom: parent.bottom; bottomMargin: 6; horizontalCenter: parent.horizontalCenter } height: 3 }
                    Focus { on: option.visualFocus; gap: 0 }
                }
                contentItem: Text {
                    id: label
                    text: option.modelData
                    color: option.on ? Theme.ink : Theme.muted
                    bottomPadding: 4
                    font.family: root.numerals ? Theme.engraved : Theme.text
                    font.pixelSize: root.numerals ? 15 : 14
                    font.weight: root.numerals ? Font.Bold : Font.Medium
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }
            }
        }
    }
}
