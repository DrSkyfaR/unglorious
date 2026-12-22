import QtQuick
import Unglorious
import "board.js" as Board

// Picture of the board. One stop for Tab, then arrow keys go from key to key and
// Space does what a click does.
FocusScope {
    id: board
    property string use: "" // "", "paint" or "keys"
    property bool running: true
    property bool lit: true
    readonly property alias light: lamps
    readonly property alias shell: body
    readonly property alias field: caps
    readonly property real unit: Math.min((width - 2) / (Board.width + 1.1), (height - 2) / (Board.height + 0.9))
    readonly property real pad: unit * 0.4
    readonly property bool active: use !== ""
    // The knob has no lamp, and Fn cannot be changed.
    readonly property var usable: use === "paint" ? Store.keys.filter(k => k.led >= 0).concat(strips)
                                : use === "keys" ? Store.keys.filter(k => k.assignable) : []
    readonly property var strips: [{ id: "sides", index: Board.SIDES, x: -0.6, y: 0, w: 0.2, h: Board.height }]
    property int current: -1
    property int anchor: -1 // start of a range
    property bool stretching: false // a range grows with Shift and the arrow keys
    onActiveFocusChanged: if (!activeFocus) stretching = false

    // Whole pixels, or the textures would be blurred.
    readonly property real ratio: Screen.devicePixelRatio
    readonly property point origin: { width; height; x; y; parent.x; parent.y; parent.parent.x; parent.parent.y; return mapToItem(null, 0, 0); }
    function snap(value, offset) { return Math.round((value + offset) * ratio) / ratio - offset; }

    function act(index, range) {
        if (index < 0 || !active) return;
        if (use === "keys") {
            if (Store.assigning) assign(index);
            else Store.selected = index;
            return;
        }
        if (!range) stretching = false;
        const from = usable.some(k => k.index === anchor) ? anchor : index;
        if (range) Store.paint(Board.between(usable, from, index).map(k => k.index));
        else { anchor = index; Store.paint([index]); }
    }
    function assign(index) {
        Store.selected = index;
        Store.bind("macro:" + Store.assigning);
        if (!Store.message) Store.assigning = 0;
    }
    function go(dx, dy, range) {
        const next = Board.next(usable, current, dx, dy);
        if (next < 0) return;
        if (range && use === "paint") {
            // Such a range starts at the key that has the focus now.
            if (!stretching) anchor = current;
            stretching = true;
            act(next, true);
        } else stretching = false;
        // The focus sets `current`: the key with the focus has to stay a tab stop.
        places.itemAt(usable.findIndex(k => k.index === next))?.forceActiveFocus(Qt.TabFocusReason);
    }

    BoardLight { id: lamps; on: Store.loaded && board.lit }
    Timer {
        // 25 pictures a second are smooth enough for a preview.
        interval: 40
        repeat: true
        running: board.running && board.visible && Theme.motion && moving
        readonly property bool moving: Store.loaded && (!["static", "off", ""].includes(Store.effect.id)
            || (Store.slot.lights ?? []).some(l => l.breathing))
        onTriggered: lamps.turns += interval / 1000 * (0.06 + 0.5 * (Store.slot.speed ?? 50) / 100)
    }

    ShaderEffect {
        id: body
        x: caps.x - board.pad
        y: caps.y - board.pad
        width: Board.width * board.unit + 2 * board.pad
        height: Board.height * board.unit + 2 * board.pad
        property real unit: board.unit
        property size size: Qt.size(width, height)
        property color base: Theme.caseBody
        property color floorColour: Theme.plate
        property var lamps: board.light.lamps
        property real pad: board.pad
        property real strip: board.unit * 0.17
        property real sheen: Theme.dark ? 0.55 : 0.8
        fragmentShader: "shaders/case.frag.qsb"
    }
    Caps {
        id: caps
        x: board.snap((board.width - width) / 2, board.origin.x)
        y: board.snap((board.height - height) / 2, board.origin.y)
        width: Math.ceil(Board.width * board.unit * board.ratio) / board.ratio
        height: Math.ceil(Board.height * board.unit * board.ratio) / board.ratio
        unit: board.unit
        light: lamps
        showBinds: board.use === "keys"
        over: area.over

        ShaderEffect {
            id: knob
            readonly property bool changed: caps.showBinds && Store.keys.some(k => k.id === Board.KNOB && Store.binds[k.index])
            x: 15.25 * board.unit - board.unit * 0.04
            y: -board.unit * 0.04
            width: board.unit * 1.08
            height: width
            property size size: Qt.size(width, height)
            property color base: changed ? Theme.capMark : Theme.dark ? "#4B5357" : "#AEB6B8"
            property real sheen: Theme.dark ? 0.7 : 0.9
            fragmentShader: "shaders/knob.frag.qsb"
        }
        Repeater {
            id: places
            model: board.usable
            KeyPlace { picture: board }
        }
    }
    MouseArea {
        id: area
        property int over: -1
        property int last: -1
        anchors.fill: body
        enabled: board.active
        hoverEnabled: true
        cursorShape: over >= 0 ? Qt.PointingHandCursor : Qt.ArrowCursor
        function at(mouse) {
            const x = (mouse.x - board.pad) / board.unit, y = (mouse.y - board.pad) / board.unit;
            if (board.use === "paint" && (x < -0.05 || x > Board.width + 0.05)) return Board.SIDES;
            return Board.at(board.usable, x, y);
        }
        onPositionChanged: mouse => {
            over = at(mouse);
            if (!pressed || over < 0 || over === last || board.use !== "paint") return;
            last = over;
            board.act(over, false);
        }
        onPressed: mouse => {
            last = at(mouse);
            if (last < 0) return;
            Session.beginGesture(); // press and drag are one undo step
            board.act(last, mouse.modifiers & Qt.ShiftModifier);
            places.itemAt(board.usable.findIndex(k => k.index === last))?.forceActiveFocus(Qt.MouseFocusReason);
        }
        onReleased: Session.endGesture()
        onCanceled: Session.endGesture()
        onExited: over = -1
        onEnabledChanged: over = -1
    }
}
