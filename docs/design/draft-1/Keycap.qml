import QtQuick
import "board.js" as Board

Item {
    id: cap
    required property var spec
    required property real unit
    property color glow: "transparent"
    property string bound: ""
    property bool selected: false
    property bool hovered: false

    readonly property real notch: (spec.notch || 0) * unit
    readonly property color base: bound ? Theme.capMark : spec.alt ? Theme.capAlt : Theme.cap
    readonly property color marking: bound ? Theme.onCapMark : Theme.dark
        ? Qt.tint(Theme.legend, Qt.rgba(glow.r, glow.g, glow.b, glow.a * 0.5)) : Theme.legend

    x: spec.x * unit
    y: spec.y * unit
    z: selected ? 1 : 0
    width: spec.w * unit
    height: spec.h * unit

    Accessible.role: Accessible.Button
    Accessible.name: Board.title(spec.index) + (bound ? ", belegt mit " + bound : "")

    ShaderEffect {
        anchors.fill: parent
        property real unit: cap.unit
        property real notch: cap.notch
        property real press: 0
        property size size: Qt.size(width, height)
        property color base: cap.hovered ? Qt.lighter(cap.base, Theme.dark ? 1.3 : 1.04) : cap.base
        property color glow: cap.glow
        property real gloss: Theme.dark ? 0.10 : 0.12
        property real sheen: Theme.dark ? 0.75 : 1.1
        fragmentShader: "shaders/cap.frag.qsb"
    }
    Rectangle {
        visible: cap.selected
        anchors.fill: parent
        anchors.margins: -2
        radius: cap.unit * 0.14
        color: "transparent"
        border.width: 3
        border.color: Theme.dark ? "#FFFFFF" : Theme.ink
    }

    Legend {
        visible: !cap.bound
        x: cap.unit * 0.23 + cap.notch
        y: cap.unit * (cap.spec.shift ? 0.42 : 0.17)
        text: cap.spec.legend
        room: cap.width - cap.notch - cap.unit * 0.42
        size: cap.unit * (cap.spec.legend.length > 1 ? 0.18 : 0.27)
        color: cap.marking
    }
    Legend {
        visible: !cap.bound && cap.spec.shift !== ""
        x: cap.unit * 0.23
        y: cap.unit * 0.15
        text: cap.spec.shift
        size: cap.unit * 0.21
        color: cap.marking
    }
    // A changed key wears a cap of another colour.
    Text {
        visible: cap.bound !== ""
        x: cap.unit * 0.15
        y: cap.unit * 0.1
        width: cap.width - 2 * x
        height: cap.height - cap.unit * 0.32
        text: cap.bound
        color: cap.marking
        font.family: Theme.text
        font.pixelSize: cap.unit * 0.23
        fontSizeMode: Text.Fit
        minimumPixelSize: 7
        font.weight: Font.DemiBold
        wrapMode: Text.WordWrap
        maximumLineCount: 2
        elide: Text.ElideRight
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        lineHeight: 0.9
    }
}
