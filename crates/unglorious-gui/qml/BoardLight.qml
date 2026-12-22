import QtQuick
import Unglorious
import "board.js" as Board

// Light of all lamps, computed by the graphics card. While an effect runs only
// `turns` changes, so the processor has next to nothing to do.
Item {
    id: light
    property real turns: 0.3
    property bool on: true
    // Lamps, 128 x 1.
    readonly property alias lamps: lampsItem
    // The same light spread over the desk, 8 pixels for a key unit, with a border.
    readonly property alias lit: litItem
    readonly property alias spill: second
    readonly property real border: 2.5
    readonly property int texels: 8
    readonly property size area: Qt.size((Board.width + 2 * border) * texels, (Board.height + 2 * border) * texels)
    visible: false

    // Shown as one, although each of the strips has several lamps.
    readonly property var sides: {
        const known = Store.sides.map(led => Store.lights[led]);
        return known.length && known.every(l => l) ? known[0] : null;
    }
    readonly property var places: {
        const list = Store.keys.filter(k => k.led >= 0).map(k => ({ lamp: k.led, x: k.x + k.w / 2, y: k.y + k.h / 2 }));
        return list.concat([{ lamp: Board.LEFT_LAMP, x: 0, y: 3 }, { lamp: Board.RIGHT_LAMP, x: 16.5, y: 3 }]);
    }

    Item {
        id: factsItem
        width: 128
        height: 3
        layer { enabled: true; textureSize: Qt.size(128, 3); smooth: false }
        Repeater {
            model: light.places
            Item {
                id: fact
                required property var modelData
                readonly property var own: (modelData.lamp >= Board.LEFT_LAMP ? light.sides : Store.lights[modelData.lamp]) ?? null
                x: modelData.lamp
                Rectangle { width: 1; height: 1; antialiasing: false; color: Qt.rgba(fact.modelData.x / 17, fact.modelData.y / 7, 0, 1) }
                Rectangle { y: 1; width: 1; height: 1; antialiasing: false; color: fact.own?.colour ?? "transparent" }
                Rectangle { y: 2; width: 1; height: 1; antialiasing: false; color: fact.own?.breathing ? "white" : "black" }
            }
        }
    }
    ShaderEffect {
        id: lampsItem
        width: 128
        height: 1
        layer { enabled: true; textureSize: Qt.size(128, 1); smooth: false }
        property real kind: light.on ? Store.effect.number : 0
        property real turns: light.turns
        property real many: Store.many ? 1 : 0
        property real brightness: 0.1 + 0.9 * (Store.slot.brightness ?? 100) / 100
        property real painted: light.on && Store.slot.keyColoursShown !== false ? 1 : 0
        property real paintLevel: 0.1 + 0.9 * (Store.slot.keyBrightness ?? 100) / 100
        property color colour: Store.colour
        property var facts: factsItem
        blending: false
        fragmentShader: "shaders/lamps.frag.qsb"
    }
    Item {
        id: cellsItem
        width: light.area.width
        height: light.area.height
        layer { enabled: true; textureSize: light.area; smooth: false }
        Repeater {
            model: Store.keys.filter(k => k.led >= 0)
            Item {
                id: cell
                required property var modelData
                readonly property color number: Qt.rgba(0, modelData.led / 255, 0, 1)
                x: (light.border + modelData.x) * light.texels
                y: (light.border + modelData.y) * light.texels
                Rectangle { antialiasing: false; color: cell.number; width: cell.modelData.w * light.texels; height: light.texels }
                Rectangle {
                    visible: cell.modelData.h > 1
                    antialiasing: false
                    color: cell.number
                    x: cell.modelData.notch * light.texels
                    width: cell.modelData.w * light.texels - x
                    height: cell.modelData.h * light.texels
                }
            }
        }
    }
    ShaderEffect {
        id: litItem
        width: light.area.width
        height: light.area.height
        layer { enabled: true; textureSize: light.area; smooth: true }
        property var cells: cellsItem
        property var lamps: lampsItem
        blending: false
        fragmentShader: "shaders/lit.frag.qsb"
    }
    component Blur: ShaderEffect {
        width: light.area.width
        height: light.area.height
        layer { enabled: true; textureSize: light.area; smooth: true }
        property point along
        property var source
        blending: false
        fragmentShader: "shaders/blur.frag.qsb"
    }
    Blur { id: first; source: litItem; along: Qt.point(1 / light.area.width, 0) }
    Blur { id: second; source: first; along: Qt.point(0, 1 / light.area.height) }
}
