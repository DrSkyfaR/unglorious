import QtQuick
import QtQuick.Templates as T
import Unglorious

// Small switch between a few choices. One stop for Tab, then arrow keys.
Well {
    id: root
    property var options: []
    property int current: 0 // -1: unknown
    property string name: ""
    property bool numerals: false
    property int padding: 24
    signal chosen(int index)
    implicitWidth: row.implicitWidth + 6
    implicitHeight: 40
    opacity: enabled ? 1 : 0.5
    Accessible.role: Accessible.Grouping
    Accessible.name: name

    function step(from: int, by: int) {
        const next = Math.max(0, Math.min(from + by, options.length - 1));
        chosen(next);
        // The switch may be gone by now, if it led to another page.
        choices.itemAt(next)?.forceActiveFocus(Qt.TabFocusReason);
    }

    Row {
        id: row
        x: 3
        y: 3
        spacing: 2
        Repeater {
            id: choices
            model: root.options
            T.RadioButton {
                id: option
                required property int index
                required property string modelData
                readonly property bool on: root.current === index
                activeFocusOnTab: activeFocus || index === Math.max(0, root.current) // Qt refuses to change it on the focused item
                implicitHeight: 34
                implicitWidth: Math.max(34, label.implicitWidth + root.padding)
                checked: on
                Accessible.name: modelData
                onClicked: root.chosen(index)
                Keys.onRightPressed: root.step(index, 1)
                Keys.onLeftPressed: root.step(index, -1)
                Keys.onReturnPressed: click()
                background: Item {
                    Slab { visible: option.on; anchors.fill: parent; anchors.bottomMargin: 2 }
                    Rectangle { visible: option.hovered && !option.on; anchors.fill: parent; radius: 6; color: Theme.raised; opacity: 0.45 }
                    Lamp { on: true; visible: option.on; anchors { bottom: parent.bottom; bottomMargin: 6; horizontalCenter: parent.horizontalCenter } height: 3 }
                    Focus { on: option.activeFocus; gap: 0 }
                }
                contentItem: Text {
                    id: label
                    textFormat: Text.PlainText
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
