import QtQuick
import QtQuick.Layouts
import Unglorious

Window {
    id: window
    readonly property var pages: ["lighting", "keys", "macros", "device"]
    property string page: "lighting"
    property bool painting: false
    // Without any settings there is nothing to edit, only the state of things.
    readonly property string shown: Store.loaded ? page : "device"
    readonly property bool compact: width < 1180
    readonly property bool explains: !Store.loaded || shown === "device" && (Store.blocked || Store.state === "reading")
    property bool mayClose: false

    width: Store.options.width ?? 1280
    height: Store.options.height ?? 800
    minimumWidth: 900
    minimumHeight: 600
    visible: true
    title: Store.options.demo ? qsTr("Unglorious (simulated keyboard)") : "Unglorious"
    color: Theme.desk

    Binding { target: Theme; property: "light"; value: !Store.loaded || Store.many || Store.effect.id === "off" || Store.slot.colour === undefined ? Theme.ink : Store.colour }

    // Also for the frame of the window and the dialogs.
    Binding {
        target: Application.styleHints
        property: "colorScheme"
        value: Theme.chosen === "desktop" ? Qt.ColorScheme.Unknown : Theme.dark ? Qt.ColorScheme.Dark : Qt.ColorScheme.Light
    }

    Component.onCompleted: {
        Desktop.watch(window);
        const start = Store.options.page;
        if (start === "single-keys") painting = true;
        else if (pages.includes(start)) page = start;
        else if (start === "report") { page = "device"; report.open(); }
        else if (start === "settings") settings.open();
    }
    readonly property string language: Texts.language
    onLanguageChanged: Qt.uiLanguage = language

    onPageChanged: Store.assigning = 0
    onClosing: close => {
        if (mayClose || Store.options.screenshot) return;
        Store.settling();
        if (Store.writing) {
            close.accepted = false;
            Store.leaving = true;
        } else if (Store.dirty || Store.status.unsaved) {
            close.accepted = false;
            leaving.open();
        }
    }
    function quit() { mayClose = true; close(); }

    Connections {
        target: Session
        function onNotice(kind, details) {
            if (kind === "written") {
                // Asks if something was changed in the meantime.
                if (Store.leaving) { Store.leaving = false; window.close(); return; }
                Store.message = details.verified ? qsTr("Saved on the keyboard.")
                    : qsTr("Sent to the keyboard. It cannot be read, so please check whether everything looks right.");
            } else if (kind === "failed") {
                Store.message = "";
                // Only seen during the write. With an answer it goes on.
                if (details.needs?.length) Store.needs = details.needs;
                else Store.leaving = false;
            } else if (kind === "unfinished") {
                Store.message = qsTr("The last write was interrupted. Its changes are here again, so write once more.");
            } else if (kind === "local-not-saved") Store.message = Texts.failure(details);
        }
    }
    Connections {
        target: Store
        // The first time the page with the next step opens by itself.
        property bool settled: false
        function onStateChanged() {
            if (settled || ["searching", "reading"].includes(Store.state)) return;
            settled = true;
            if (Store.blocked && Store.options.page === "lighting") window.page = "device";
        }
        function onAssigningChanged() { if (Store.assigning) { const id = Store.assigning; window.page = "keys"; Store.assigning = id; } }
        function onMacrosChanged() {
            if (!Store.shownMacro) Store.macroId = Store.macros[0]?.id ?? 0;
        }
    }

    Shortcut { sequences: [StandardKey.Undo]; onActivated: Session.undo() }
    Shortcut { sequences: [StandardKey.Redo]; onActivated: Session.redo() }
    Shortcut { sequences: [StandardKey.Save]; onActivated: { Store.settling(); if (Store.dirty && Store.status.canWrite) Store.write(); } }
    Shortcut { sequences: [StandardKey.Quit]; onActivated: window.close() }
    Repeater {
        model: 4
        Item {
            required property int index
            Shortcut { sequence: "Alt+" + (index + 1); enabled: Store.loaded; onActivated: window.page = window.pages[index] }
        }
    }

    ShaderEffect {
        id: desk
        anchors.fill: parent
        property size size: Qt.size(width, height)
        property color base: Theme.desk
        property rect shellRect: window.place(board.shell)
        property rect keys: window.place(board.field)
        property real unit: board.unit
        property real spillGain: !board.visible || window.explains ? 0 : Theme.dark ? 1.7 : 0.6
        property real depth: !board.visible ? 0 : (Theme.dark ? 0.95 : 0.6) * board.opacity
        property real margin: board.light.border * board.unit
        property var light: board.light.spill
        fragmentShader: "shaders/desk.frag.qsb"
    }
    function place(item) {
        board.origin; item.x; item.y; item.width;
        const p = item.mapToItem(null, 0, 0);
        return Qt.rect(p.x, p.y, item.width, item.height);
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Header {
            Layout.fillWidth: true
            compact: window.compact
            page: window.pages.indexOf(window.shown)
            onPageWanted: i => window.page = window.pages[i]
            onSettingsWanted: settings.open()
        }
        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.leftMargin: 28
            spacing: window.compact ? 20 : 28

            Item {
                Layout.minimumWidth: 0
                Layout.preferredWidth: 1
                Layout.fillWidth: true
                Layout.fillHeight: true
                ColumnLayout {
                    id: stage
                    anchors.fill: parent
                    readonly property bool twoLines: width < 920
                    spacing: 0

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 44
                        opacity: Store.loaded ? 1 : 0
                        enabled: Store.loaded
                        spacing: 10
                        Label { text: qsTr("Profile"); quiet: true }
                        Segments { name: qsTr("Profile"); numerals: true; padding: window.compact ? 18 : 24; options: ["1", "2", "3"]; current: (Store.slot.profile ?? 1) - 1; onChosen: i => Session.show(i + 1, Store.slot.layer) }
                        Label { Layout.fillWidth: true; Layout.minimumWidth: 0; Layout.maximumWidth: Math.min(Math.ceil(implicitWidth), window.compact ? 90 : 180); text: Store.slot.names?.[Store.slot.profile - 1] ?? ""; font.weight: Font.Medium }
                        Item { Layout.preferredWidth: window.compact ? 0 : 14 }
                        Label { text: qsTr("Layer"); quiet: true }
                        Segments { name: qsTr("Layer"); numerals: true; padding: window.compact ? 18 : 24; options: ["1", "2", "3"]; current: (Store.slot.layer ?? 1) - 1; onChosen: i => Session.show(Store.slot.profile, i + 1) }
                        Item { Layout.fillWidth: true }
                        Segments {
                            visible: window.shown === "lighting"
                            name: qsTr("What gets a colour")
                            padding: window.compact ? 18 : 24
                            options: window.compact ? [qsTr("All"), qsTr("Single")] : [qsTr("Whole keyboard"), qsTr("Single keys")]
                            current: window.painting ? 1 : 0
                            onChosen: i => window.painting = i === 1
                        }
                        Push {
                            visible: window.shown === "keys"
                            text: window.compact ? qsTr("Reset all") : qsTr("Reset all keys")
                            enabled: (Store.slot.actions ?? []).length > 0 || Store.slot.knowsKeys === false
                            onClicked: Session.resetKeys()
                        }
                    }
                    Item {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Keyboard {
                            id: board
                            anchors.fill: parent
                            visible: window.shown !== "macros"
                            enabled: !window.explains
                            opacity: window.explains ? 0.35 : 1
                            layer.enabled: window.explains
                            lit: !window.explains
                            use: window.shown === "keys" ? "keys" : window.shown === "lighting" && window.painting ? "paint" : ""
                            running: Desktop.exposed && window.visibility !== Window.Minimized && window.visibility !== Window.Hidden && !Store.options.screenshot
                        }
                        MacroStage {
                            id: macros
                            anchors.fill: parent
                            visible: window.shown === "macros"
                        }
                    }
                    Item {
                        // Keeps its room, so the board stays in place on every page.
                        Layout.fillWidth: true
                        Layout.preferredHeight: stage.twoLines ? 150 : 90
                        LightTools { visible: window.shown === "lighting"; width: parent.width; painting: window.painting; compact: window.compact }
                        KeyTools { visible: window.shown === "keys"; width: parent.width; compact: window.compact }
                        MacroTools {
                            visible: window.shown === "macros"
                            width: parent.width
                            compact: window.compact
                            recording: macros.recording
                            full: macros.full
                            onRecordWanted: delay => macros.record(delay)
                            onPickWanted: pick.open()
                        }
                        ProfileFiles { visible: !window.explains && window.shown === "device"; width: parent.width; narrow: stage.twoLines }
                    }
                }
                StatePanel {
                    visible: window.explains
                    anchors.horizontalCenter: parent.horizontalCenter
                    // In front of the board, unless it needs more room.
                    y: Math.min(44 + (board.height - height) / 2, parent.height - height - 12) > 52 ? Math.min(44 + (board.height - height) / 2, parent.height - height - 12) : (parent.height + 40 - height) / 2
                    width: Math.min(620, parent.width)
                    height: implicitHeight
                    room: parent.height - 64
                    onReportWanted: report.open()
                }
            }
            SidePanel {
                Layout.preferredWidth: window.compact ? 270 : 296
                Layout.fillHeight: true
                EffectList { visible: window.shown === "lighting" && !window.painting; anchors { fill: parent; margins: 10; rightMargin: 4 } }
                PaintTools { visible: window.shown === "lighting" && window.painting; anchors { fill: parent; margins: 16; rightMargin: 4; bottomMargin: 0 } }
                KeyPanel { visible: window.shown === "keys"; anchors { fill: parent; margins: 20; rightMargin: 4; bottomMargin: 0 } }
                MacroPanel { visible: window.shown === "macros"; anchors { fill: parent; margins: 14; rightMargin: 4 } }
                DevicePanel { visible: window.shown === "device"; anchors { fill: parent; margins: 16; rightMargin: 4; bottomMargin: 0 } onReportWanted: report.open() }
            }
        }
        ChangeBar { Layout.fillWidth: true }
    }

    ReportSheet { id: report }
    SettingsSheet { id: settings }
    NeedsSheet {}
    PickSheet { id: pick; onPicked: action => macros.insert(action) }
    CloseSheet {
        id: leaving
        onQuitWanted: window.quit()
        onWriteWanted: Store.writeAndLeave()
    }

    // For --screenshot: waits until the keyboard was read and the picture is drawn.
    Timer {
        property int waited: 0
        property int calm: 0
        interval: 100
        repeat: true
        running: !!Store.options.screenshot
        onTriggered: {
            waited += 1;
            calm = ["searching", "reading"].includes(Store.state) ? 0 : calm + 1;
            if (calm < 8 && waited < 200) return;
            stop();
            Qt.exit(Desktop.grab(window, Store.options.screenshot) ? 0 : 1);
        }
    }
}
