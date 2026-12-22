import QtQuick
import QtQuick.Templates as T
import Unglorious

// Palette, hue and hex value in one line. The palette is one stop for Tab, then
// arrow keys go from colour to colour and Space chooses.
Row {
    id: root
    property color colour: "#FF8000"
    property bool known: true
    property bool multi: false
    property bool allowMulti: false
    property bool allowSingle: true
    property bool compact: false
    signal picked(string colour)
    signal multiPicked()
    spacing: compact ? 14 : 20

    readonly property var swatches: [
        ["#FFFFFF", qsTr("White")], ["#FF2D2D", qsTr("Red")], ["#FF8000", qsTr("Orange")], ["#FFD000", qsTr("Yellow")],
        ["#3DDC4A", qsTr("Green")], ["#00D5C8", qsTr("Turquoise")], ["#1E90FF", qsTr("Light blue")], ["#0000FF", qsTr("Blue")],
        ["#8A3FFC", qsTr("Violet")], ["#FF3EA5", qsTr("Pink")]]
    function hex(c): string { return ("" + c).toUpperCase(); }
    // Place in the palette. -1 stands for many colours.
    readonly property int first: allowMulti ? -1 : 0
    readonly property int last: allowSingle ? swatches.length - 1 : -1
    readonly property int stop: multi || !known || !allowSingle ? first : Math.max(0, swatches.findIndex(s => s[0] === hex(colour)))
    function go(place: int) {
        const next = Math.max(first, Math.min(place, last));
        (next < 0 ? many : single.itemAt(next))?.forceActiveFocus(Qt.TabFocusReason);
    }

    component Swatch: T.RadioButton {
        id: swatch
        property color fill
        property bool on: false
        property int place: -1
        property color mark: Theme.luminance(fill) > 0.18 ? "#000000" : "#FFFFFF"
        implicitWidth: 30
        implicitHeight: 30
        opacity: enabled ? 1 : 0.4
        checked: on
        activeFocusOnTab: activeFocus || place === root.stop
        Keys.onLeftPressed: root.go(place - 1)
        Keys.onRightPressed: root.go(place + 1)
        Accessible.name: text
        Keys.onReturnPressed: click()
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
            Focus { on: swatch.activeFocus; gap: 4 }
            // Not a ring, or it would look like the focus.
            Label {
                visible: swatch.on
                z: 1
                anchors.centerIn: parent
                text: "✓"
                color: swatch.mark
                font.pixelSize: 19
                font.weight: Font.Bold
            }
        }
    }

    Column {
        spacing: 8
        Label { text: qsTr("Colour"); quiet: true }
        Row {
            spacing: root.compact ? 6 : 8
            Swatch {
                id: many
                visible: root.allowMulti
                on: root.multi
                mark: "#000000"
                text: qsTr("Many colours")
                onClicked: root.multiPicked()
                contentItem: Item {
                    Row {
                        x: 1
                        y: 1
                        Repeater {
                            model: ["#FF2D2D", "#FFD000", "#3DDC4A", "#1E90FF"]
                            Rectangle { required property string modelData; width: 7; height: 28; color: modelData }
                        }
                    }
                }
            }
            Repeater {
                id: single
                model: root.swatches
                Swatch {
                    required property var modelData
                    required property int index
                    place: index
                    enabled: root.allowSingle
                    fill: modelData[0]
                    text: modelData[1]
                    on: root.known && !root.multi && root.allowSingle && root.hex(root.colour) === modelData[0]
                    onClicked: root.picked(modelData[0])
                }
            }
        }
    }
    Fader {
        width: root.compact ? 84 : 110
        label: qsTr("Hue")
        rainbow: true
        to: 359
        enabled: root.allowSingle
        value: Math.max(0, root.colour.hsvHue * 360)
        onMoved: v => root.picked(root.hex(Qt.hsva(v / 360, 1, 1, 1)))
    }
    Column {
        spacing: 6
        Label { text: qsTr("Hex"); quiet: true }
        Field {
            width: 84
            name: qsTr("Colour as hex value")
            enabled: root.allowSingle
            value: root.multi || !root.known ? "" : root.hex(root.colour)
            maximumLength: 7
            validator: RegularExpressionValidator { regularExpression: /#?[0-9A-Fa-f]{6}/ }
            onDone: text => root.picked("#" + text.replace("#", "").toUpperCase())
        }
    }
}
