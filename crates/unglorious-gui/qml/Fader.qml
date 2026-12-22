import QtQuick
import QtQuick.Templates as T
import Unglorious

Column {
    id: root
    property string label
    property real value: 0
    property bool known: true
    property alias from: slider.from
    property alias to: slider.to
    property string unit: " %"
    property bool rainbow: false
    signal moved(real value)
    spacing: 6
    opacity: enabled ? 1 : 0.4

    Item {
        width: parent.width
        height: 20
        Label { text: root.label; quiet: true; width: parent.width - (number.visible ? number.width + 4 : 0) }
        Label {
            id: number
            visible: !root.rainbow
            anchors.right: parent.right
            text: root.known ? Math.round(slider.value) + root.unit : "?"
            font.weight: Font.DemiBold
        }
    }
    T.Slider {
        id: slider
        width: parent.width
        height: 28
        from: 0
        to: 100
        stepSize: 1
        value: root.value
        Accessible.name: root.label
        // Everything between press and release is one undo step.
        onPressedChanged: pressed ? Session.beginGesture() : Session.endGesture()
        onMoved: root.moved(value)
        // The value is shown as the session has it, also after a refusal.
        Connections { target: root; function onValueChanged() { if (!slider.pressed) slider.value = root.value } }
        Keys.onPressed: event => {
            const by = { [Qt.Key_PageUp]: 10, [Qt.Key_PageDown]: -10, [Qt.Key_Home]: -1000, [Qt.Key_End]: 1000 }[event.key];
            if (!by) return;
            event.accepted = true;
            slider.value = Math.max(from, Math.min(to, slider.value + by));
            root.moved(slider.value);
        }
        background: Well {
            y: (parent.height - height) / 2
            width: parent.width
            height: root.rainbow ? 14 : 10
            radius: height / 2
            Rectangle {
                visible: root.rainbow
                anchors.fill: parent
                anchors.margins: 2
                radius: height / 2
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0; color: "#FF0000" }
                    GradientStop { position: 1 / 6; color: "#FFFF00" }
                    GradientStop { position: 2 / 6; color: "#00FF00" }
                    GradientStop { position: 3 / 6; color: "#00FFFF" }
                    GradientStop { position: 4 / 6; color: "#0000FF" }
                    GradientStop { position: 5 / 6; color: "#FF00FF" }
                    GradientStop { position: 1; color: "#FF0000" }
                }
            }
            Rectangle {
                visible: !root.rainbow && root.known
                x: 3
                y: 3
                width: slider.visualPosition * (parent.width - 6)
                height: parent.height - 6
                radius: 2
                color: Theme.light
            }
        }
        handle: Slab {
            x: slider.visualPosition * (slider.width - width)
            y: (slider.height - height) / 2
            width: 18
            height: 26
            radius: 4
            fill: Theme.dark ? "#59656A" : "#F7F9F8"
            down: slider.pressed
            Rectangle { anchors.centerIn: parent; width: 2; height: 14; color: Theme.dark ? Theme.ink : Theme.muted }
            Focus { on: slider.activeFocus }
        }
    }
}
