import QtQuick
import Unglorious
import "board.js" as Board

// All caps with their legends. The parts that stand still are kept as textures;
// one shader adds the light.
Item {
    id: caps
    required property real unit
    required property BoardLight light
    property bool showBinds: false
    property int over: -1

    component Hidden: Item { anchors.fill: parent; visible: false; layer.enabled: true }
    function bound(index) { return showBinds && Store.binds[index] ? Texts.onCap(Store.binds[index]) : ""; }

    Hidden {
        id: surfaceItem
        Repeater {
            model: Store.keys.filter(k => k.id !== Board.KNOB)
            ShaderEffect {
                required property var modelData
                readonly property color plain: caps.showBinds && Store.binds[modelData.index] ? Theme.capMark : modelData.alt ? Theme.capAlt : Theme.cap
                x: modelData.x * caps.unit
                y: modelData.y * caps.unit
                width: modelData.w * caps.unit
                height: modelData.h * caps.unit
                property real unit: caps.unit
                property real notch: modelData.notch * caps.unit
                property size size: Qt.size(width, height)
                property color base: caps.over === modelData.index ? Qt.lighter(plain, Theme.dark ? 1.3 : 1.04) : plain
                property real gloss: Theme.dark ? 0.10 : 0.12
                property real sheen: Theme.dark ? 0.75 : 1.1
                fragmentShader: "shaders/cap.frag.qsb"
            }
        }
    }
    Hidden {
        id: maskItem
        layer.smooth: false
        Repeater {
            model: Store.keys.filter(k => k.led >= 0)
            ShaderEffect {
                required property var modelData
                x: modelData.x * caps.unit
                y: modelData.y * caps.unit
                width: modelData.w * caps.unit
                height: modelData.h * caps.unit
                property real unit: caps.unit
                property real notch: modelData.notch * caps.unit
                property size size: Qt.size(width, height)
                property real lamp: modelData.led
                property real tinted: caps.showBinds && Store.binds[modelData.index] ? 0 : 1
                fragmentShader: "shaders/mask.frag.qsb"
            }
        }
    }
    Hidden {
        id: nearItem
        Repeater {
            model: Store.keys.filter(k => k.led >= 0)
            ShaderEffect {
                required property var modelData
                x: modelData.x * caps.unit - margin
                y: modelData.y * caps.unit - margin
                width: size.width + 2 * margin
                height: size.height + 2 * margin
                property real margin: caps.unit * 0.3
                property real unit: caps.unit
                property real notch: modelData.notch * caps.unit
                property size size: Qt.size(modelData.w * caps.unit, modelData.h * caps.unit)
                fragmentShader: "shaders/near.frag.qsb"
            }
        }
    }
    Hidden {
        id: legendsItem
        Repeater {
            model: Store.keys.filter(k => k.id !== Board.KNOB)
            CapText {
                required property var modelData
                spec: modelData
                unit: caps.unit
                bound: caps.bound(modelData.index)
            }
        }
    }
    ShaderEffect {
        anchors.fill: parent
        readonly property size area: caps.light.area
        readonly property real texels: caps.light.texels
        property real tint: Theme.dark ? 0.5 : 0
        property point glowStep: Qt.point(1 / area.width, 1 / area.height)
        property rect field: Qt.rect(caps.light.border * texels / area.width, caps.light.border * texels / area.height,
                                     Board.width * texels / area.width, Board.height * texels / area.height)
        property var surface: surfaceItem
        property var mask: maskItem
        property var legends: legendsItem
        property var lamps: caps.light.lamps
        property var lit: caps.light.lit
        property var near: nearItem
        fragmentShader: "shaders/board.frag.qsb"
    }
}
