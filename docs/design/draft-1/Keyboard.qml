import QtQuick
import QtQuick.Effects
import "board.js" as Board
import "effects.js" as Effects

// Vector drawing of the board, made from key positions only.
Item {
    id: board
    required property var store
    property bool showEffect: true
    property bool showBinds: false
    property int selected: -1
    property string hint: ""
    signal pressed(int index)
    signal dragged(int index)

    readonly property real unit: Math.min((width - 2) / (Board.width + 1.1), (height - 2) / (Board.height + 0.9))
    readonly property real pad: unit * 0.4
    implicitHeight: width / (Board.width + 1.1) * (Board.height + 0.9)

    property real turns: 0
    readonly property bool still: !!store.effect.still || !Theme.motion
    FrameAnimation {
        running: board.showEffect && !board.still && board.visible
        onTriggered: board.turns += frameTime * (0.06 + 0.5 * board.store.now.speed / 100)
    }

    function lightAt(index, x, y) {
        const now = store.now;
        const painted = now.paints["k" + index];
        if (painted) return Qt.color(painted);
        if (!showEffect) return Qt.rgba(0, 0, 0, 0);
        const [hue, strength] = Effects.sample(now.effect, x, y, turns + 0.3);
        const base = store.multi ? Qt.hsva(hue, 0.9, 1, 1) : Qt.color(now.colour);
        return Qt.rgba(base.r, base.g, base.b, strength * (0.1 + 0.9 * now.brightness / 100));
    }

    // Place of the case, and the light around it for the desk shader.
    readonly property alias shell: shell
    readonly property alias spill: spillTexture
    readonly property real spillMargin: 130

    // One lamp under every key. Hidden: only the blurred copies are shown.
    Item {
        id: lights
        width: Board.width * board.unit + 6
        height: Board.height * board.unit + 6
        visible: false
        layer.enabled: true
        Repeater {
            model: Board.keys
            Rectangle {
                required property var modelData
                readonly property real inset: board.unit * 0.02
                x: modelData.x * board.unit + 3 + inset
                y: modelData.y * board.unit + 3 + inset
                width: modelData.w * board.unit - 2 * inset
                height: modelData.h * board.unit - 2 * inset
                radius: board.unit * 0.25
                color: board.lightAt(modelData.index, modelData.x + modelData.w / 2, modelData.y + modelData.h / 2)
            }
        }
    }
    // The wide empty margin lets the blur fade out instead of being cut.
    Item {
        id: framed
        width: shell.width + 2 * board.spillMargin
        height: shell.height + 2 * board.spillMargin
        visible: false
        layer.enabled: true
        ShaderEffectSource {
            sourceItem: lights
            anchors.fill: parent
            anchors.margins: board.spillMargin + board.pad - 3
        }
    }
    MultiEffect {
        id: blurred
        width: framed.width
        height: framed.height
        source: framed
        autoPaddingEnabled: false
        blurEnabled: true
        blur: 1
        blurMax: 64
        blurMultiplier: 0.8
        visible: false
    }
    ShaderEffectSource {
        id: spillTexture
        sourceItem: blurred
        visible: false
    }

    ShaderEffect {
        id: shell
        anchors.centerIn: parent
        width: Board.width * board.unit + 2 * board.pad
        height: Board.height * board.unit + 2 * board.pad
        property real unit: board.unit
        property size size: Qt.size(width, height)
        property color base: Theme.caseBody
        property color floorColour: Theme.plate
        property color leftLight: board.lightAt(Board.SIDES, 0, 3)
        property color rightLight: board.lightAt(Board.SIDES, 16.5, 3)
        property real pad: board.pad
        property real strip: board.unit * 0.17
        property real sheen: Theme.dark ? 0.55 : 0.8
        fragmentShader: "shaders/case.frag.qsb"

        Repeater {
            model: 2
            MouseArea {
                required property int index
                width: board.pad * 0.8
                height: parent.height
                x: index ? parent.width - width : 0
                onPressed: board.pressed(Board.SIDES)
            }
        }
    }
    MultiEffect {
        x: shell.x + board.pad - 3
        y: shell.y + board.pad - 3
        width: lights.width
        height: lights.height
        source: lights
        autoPaddingEnabled: false
        blurEnabled: true
        blur: 1
        blurMax: 12
        saturation: 0.1
    }

    Item {
        id: caps
        x: shell.x + board.pad
        y: shell.y + board.pad
        width: Board.width * board.unit
        height: Board.height * board.unit
        Repeater {
            model: Board.keys
            Keycap {
                required property var modelData
                spec: modelData
                unit: board.unit
                glow: board.lightAt(spec.index, spec.x + spec.w / 2, spec.y + spec.h / 2)
                bound: board.showBinds ? board.store.now.binds["k" + spec.index] || "" : ""
                selected: board.selected === spec.index
                hovered: area.over === spec.index
            }
        }
        // The knob has no light.
        ShaderEffect {
            x: 15.25 * board.unit - board.unit * 0.04
            y: -board.unit * 0.04
            width: board.unit * 1.08
            height: width
            property size size: Qt.size(width, height)
            property color base: Theme.dark ? "#4B5357" : "#AEB6B8"
            property real sheen: Theme.dark ? 0.7 : 0.9
            fragmentShader: "shaders/knob.frag.qsb"
        }

        MouseArea {
            id: area
            property int over: -1
            property int last: -1
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: over >= 0 ? Qt.PointingHandCursor : Qt.ArrowCursor
            function at(mx, my) {
                const x = mx / board.unit, y = my / board.unit;
                const hit = Board.keys.find(k => x >= k.x && x < k.x + k.w && y >= k.y && y < k.y + k.h);
                return hit ? hit.index : -1;
            }
            onPositionChanged: mouse => {
                over = at(mouse.x, mouse.y);
                if (pressed && over >= 0 && over !== last) {
                    last = over;
                    board.dragged(over);
                }
            }
            onPressed: mouse => {
                last = at(mouse.x, mouse.y);
                if (last >= 0) board.pressed(last);
            }
            onExited: over = -1
        }
    }
}
