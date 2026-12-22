import QtQuick
import QtQuick.Templates as T
import QtQuick.Layouts
import "."

Window {
    id: window
    property alias store: store
    property int page: 0
    property int mode: 0
    property int selected: -1
    property bool known: true // false shows the page for an unsupported keyboard
    property alias report: report
    onKnownChanged: if (!known) page = 3
    readonly property bool compact: width < 1180
    readonly property bool painting: page === 0 && mode === 1

    width: 1280
    height: 800
    minimumWidth: 960
    minimumHeight: 640
    visible: true
    title: "Unglorious"
    color: Theme.desk

    Store { id: store }
    Binding { target: Theme; property: "light"; value: store.multi || store.now.effect === "off" ? Theme.ink : store.now.colour }

    Shortcut { sequences: [StandardKey.Undo]; onActivated: store.undo() }
    Shortcut { sequences: [StandardKey.Redo]; onActivated: store.redo() }
    Shortcut { sequences: [StandardKey.Save]; onActivated: if (store.changes.length) store.write() }

    ShaderEffect {
        id: desk
        anchors.fill: parent
        property size size: Qt.size(width, height)
        property color base: Theme.desk
        property rect shellRect: {
            board.x; board.y; board.width; board.height; stage.x; stage.y; row.y; width; height;
            const p = board.mapToItem(desk, board.shell.x, board.shell.y);
            return Qt.rect(p.x, p.y, board.shell.width, board.shell.height);
        }
        property real unit: board.unit
        property real spillGain: Theme.dark ? 1.7 : 0.6
        property real depth: Theme.dark ? 0.95 : 0.6
        property real margin: board.spillMargin
        property var light: board.spill
        fragmentShader: "shaders/desk.frag.qsb"
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: 64
            Image {
                id: mark
                x: 26
                anchors.verticalCenter: parent.verticalCenter
                source: "images/icon.svg"
                sourceSize: Qt.size(38, 38)
            }
            Text {
                id: word
                x: 76
                anchors.verticalCenter: parent.verticalCenter
                text: "Unglorious"
                color: Theme.ink
                font.family: Theme.engraved
                font.pixelSize: 21
                font.weight: Font.Bold
            }
            Segments {
                anchors { left: word.right; leftMargin: window.compact ? 18 : 32; verticalCenter: parent.verticalCenter }
                name: "Bereich"
                options: ["Licht", "Tasten", "Makros", "Gerät"]
                current: window.page
                onChosen: i => { if (i !== 2) window.page = i }
            }
            Row {
                anchors { right: parent.right; rightMargin: 28; verticalCenter: parent.verticalCenter }
                spacing: 16
                Column {
                    Label { anchors.right: parent.right; text: window.known ? "GMMK Pro ISO" : "Unbekannte Tastatur"; font.weight: Font.DemiBold }
                    Label { anchors.right: parent.right; text: window.known ? "Verbunden, Firmware 0007" : "Noch nicht unterstützt"; quiet: true; font.pixelSize: 12 }
                }
                Push { text: Theme.dark ? "Hell" : "Dunkel"; onClicked: Theme.dark = !Theme.dark }
            }
        }

        RowLayout {
            id: row
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.leftMargin: 28
            spacing: compact ? 20 : 28

            ColumnLayout {
                id: stage
                Layout.minimumWidth: 0
                Layout.preferredWidth: 1
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                RowLayout {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 44
                    opacity: window.known ? 1 : 0
                    enabled: window.known
                    spacing: 10
                    z: 1
                    Label { text: "Profil"; quiet: true }
                    Segments { name: "Profil"; numerals: true; options: ["1", "2", "3"]; current: store.profile - 1; onChosen: i => store.profile = i + 1 }
                    Label { text: store.profileNames[store.profile - 1]; font.weight: Font.Medium }
                    Item { Layout.preferredWidth: 14 }
                    Label { text: "Ebene"; quiet: true }
                    Segments { name: "Ebene"; numerals: true; options: ["1", "2", "3"]; current: store.layer - 1; onChosen: i => store.layer = i + 1 }
                    Item { Layout.fillWidth: true }
                    Segments {
                        visible: window.page === 0
                        name: "Was gefärbt wird"
                        options: window.compact ? ["Alles", "Einzeln"] : ["Ganze Tastatur", "Einzelne Tasten"]
                        current: window.mode
                        onChosen: i => window.mode = i
                    }
                }

                Keyboard {
                    id: board
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    store: store
                    showBinds: window.page === 1
                    showEffect: window.known
                    opacity: window.known ? 1 : 0.35
                    selected: window.page === 1 ? window.selected : -1
                    onPressed: index => {
                        if (window.painting) {
                            store.lastMerge = ""; // press and drag are one undo step
                            store.paint([index], tools.erasing ? null : "" + tools.brush, "drag");
                        }
                        else if (window.page === 1 && index < 200) window.selected = index;
                    }
                    onDragged: index => { if (window.painting) store.paint([index], tools.erasing ? null : "" + tools.brush, "drag") }
                }

                Flow {
                    // Keeps its room, so the board stays in place on every page.
                    opacity: window.page === 0 ? 1 : 0
                    enabled: window.page === 0
                    Layout.fillWidth: true
                    Layout.bottomMargin: 24
                    spacing: 24
                    ColourRow {
                        compact: window.compact
                        colour: window.painting ? tools.brush : store.now.colour
                        multi: !window.painting && store.multi
                        allowMulti: !window.painting && store.effect.colour === "both"
                        allowSingle: window.painting || store.effect.colour !== "none"
                        onPicked: (c, merge) => {
                            if (window.painting) { tools.brush = c; tools.erasing = false; }
                            else store.change({ colour: c, multi: false }, merge);
                        }
                        onMultiPicked: store.change({ multi: true })
                    }
                    Fader {
                        visible: !window.painting
                        width: 110
                        label: "Helligkeit"
                        value: store.now.brightness
                        onMoved: v => store.change({ brightness: v }, "brightness")
                        onReleased: store.lastMerge = ""
                    }
                    Fader {
                        visible: !window.painting && !store.effect.still
                        width: 110
                        label: "Tempo"
                        value: store.now.speed
                        onMoved: v => store.change({ speed: v }, "speed")
                        onReleased: store.lastMerge = ""
                    }
                }
            }

            Rectangle {
                Layout.preferredWidth: window.compact ? 270 : 296
                Layout.fillHeight: true
                gradient: Gradient {
                    GradientStop { position: 0; color: Qt.lighter(Theme.panel, Theme.dark ? 1.18 : 1.03) }
                    GradientStop { position: 0.25; color: Theme.panel }
                    GradientStop { position: 1; color: Qt.darker(Theme.panel, 1.08) }
                }
                // Shadow on the desk and a lit edge.
                Rectangle {
                    x: -14; width: 14; height: parent.height
                    gradient: Gradient {
                        orientation: Gradient.Horizontal
                        GradientStop { position: 0; color: "transparent" }
                        GradientStop { position: 1; color: Qt.rgba(0, 0, 0, Theme.dark ? 0.35 : 0.14) }
                    }
                }
                Rectangle { width: 1; height: parent.height; color: Theme.shine; opacity: Theme.dark ? 0.6 : 1 }
                Rectangle { width: parent.width; height: 1; color: Theme.shine; opacity: Theme.dark ? 0.6 : 1 }
                EffectList {
                    visible: window.page === 0 && !window.painting
                    anchors { fill: parent; margins: 12; rightMargin: 4 }
                    store: store
                }
                PaintTools {
                    id: tools
                    visible: window.painting
                    anchors { fill: parent; margins: 20 }
                    store: store
                }
                DevicePanel {
                    visible: window.page === 3
                    anchors { fill: parent; margins: 20 }
                    known: window.known
                    onReportWanted: report.open()
                }
                ActionList {
                    visible: window.page === 1
                    anchors { fill: parent; margins: 20; rightMargin: 6 }
                    store: store
                    selected: window.selected
                }
            }
        }

        ChangeBar { Layout.fillWidth: true; store: store; visible: window.known }
    }
    ReportSheet { id: report; known: window.known }
}
