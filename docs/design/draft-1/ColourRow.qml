import QtQuick
import QtQuick.Templates as T

// Palette, hue and hex value in one line.
Row {
    id: root
    property color colour: "#FF8000"
    property bool multi: false
    property bool allowMulti: false
    property bool allowSingle: true
    signal picked(string colour, string merge)
    signal multiPicked()
    spacing: compact ? 14 : 20
    property bool compact: false

    readonly property var swatches: ["#FFFFFF", "#FF2D2D", "#FF8000", "#FFD000", "#3DDC4A", "#00D5C8", "#1E90FF", "#0000FF", "#8A3FFC", "#FF3EA5"]
    function hex(c) { return ("" + c).toUpperCase(); }

    component Swatch: T.AbstractButton {
        id: swatch
        property color fill
        property bool on: false
        implicitWidth: 30
        implicitHeight: 30
        background: Rectangle {
            radius: 6
            color: Theme.shadow
            // A translucent cap lit from below.
            Rectangle {
                anchors.fill: parent
                anchors.margins: 1
                radius: 5
                gradient: Gradient {
                    GradientStop { position: 0; color: Qt.lighter(swatch.fill, 1.12) }
                    GradientStop { position: 0.75; color: swatch.fill }
                    GradientStop { position: 1; color: Qt.darker(swatch.fill, 1.35) }
                }
            }
            Rectangle { x: 5; y: 3; width: parent.width - 10; height: 8; radius: 4; color: "white"; opacity: 0.22 }
            Rectangle {
                visible: swatch.on
                anchors.fill: parent
                anchors.margins: -4
                radius: 9
                color: "transparent"
                border.width: 2
                border.color: Theme.ink
            }
            Focus { on: swatch.visualFocus && !swatch.on; gap: 4 }
        }
    }

    Column {
        spacing: 8
        Label { text: "Farbe"; quiet: true }
        Row {
            spacing: root.compact ? 6 : 8
            Swatch {
                id: many
                visible: root.allowMulti
                on: root.multi
                Accessible.name: "Mehrfarbig"
                onClicked: root.multiPicked()
                Row {
                    anchors.fill: parent
                    anchors.margins: 1
                    Repeater {
                        model: ["#FF2D2D", "#FFD000", "#3DDC4A", "#1E90FF"]
                        Rectangle { required property string modelData; width: 7; height: 28; color: modelData }
                    }
                }
            }
            Repeater {
                model: root.swatches
                Swatch {
                    required property string modelData
                    enabled: root.allowSingle
                    fill: modelData
                    on: !root.multi && root.hex(root.colour) === modelData
                    Accessible.name: "Farbe " + modelData
                    onClicked: root.picked(modelData, "")
                }
            }
        }
    }
    Fader {
        width: root.compact ? 84 : 110
        label: "Farbton"
        rainbow: true
        to: 359
        enabled: root.allowSingle
        value: Math.max(0, root.colour.hsvHue * 360)
        onMoved: v => root.picked(root.hex(Qt.hsva(v / 360, 1, 1, 1)), "hue")
    }
    Column {
        spacing: 6
        Label { text: "Hex"; quiet: true }
        T.TextField {
            id: field
            width: 84
            height: 32
            leftPadding: 10
            text: root.multi ? "" : root.hex(root.colour)
            color: Theme.ink
            selectionColor: Theme.ink
            selectedTextColor: Theme.desk
            font.family: Theme.text
            font.pixelSize: 14
            verticalAlignment: TextInput.AlignVCenter
            maximumLength: 7
            validator: RegularExpressionValidator { regularExpression: /#?[0-9A-Fa-f]{6}/ }
            Accessible.name: "Hex-Wert der Farbe"
            onEditingFinished: root.picked("#" + text.replace("#", "").toUpperCase(), "")
            background: Well { focused: field.activeFocus }
        }
    }
}
