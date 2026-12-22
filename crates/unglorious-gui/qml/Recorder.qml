import QtQuick
import Unglorious

// Records key presses while it has the focus.
Rectangle {
    id: root
    property bool on: false
    property int delay: 0 // 0: as typed
    property int count: 0
    readonly property int limit: Store.shownMacro?.limit ?? 81
    readonly property int patience: 5 // seconds without a key
    signal filled()
    visible: on
    radius: 12
    color: Theme.well

    function start(wanted) {
        delay = wanted;
        count = 0;
        Session.startRecording();
        on = true;
        capture.start();
        idle.restart();
    }
    function stop() {
        if (!on) return;
        on = false;
        idle.stop();
        if (count) Session.finishRecording(Store.macroId, delay);
        root.nextItemInFocusChain()?.forceActiveFocus(Qt.OtherFocusReason);
    }

    Capture {
        id: capture
        all: true
        onLost: root.stop()
        onKey: (code, pressed) => {
            root.count = Session.record(code, pressed, Date.now());
            idle.restart();
            if (root.count + 1 < root.limit) return;
            root.stop();
            root.filled();
        }
    }
    // Nobody has to use the mouse to stop.
    Timer { id: idle; interval: root.patience * 1000; onTriggered: root.stop() }
    Column {
        anchors.centerIn: parent
        width: Math.min(420, parent.width - 48)
        spacing: 10
        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 14
            Lamp { on: true; colour: "#FF2D2D"; width: 10; height: 10; anchors.verticalCenter: parent.verticalCenter }
            Label { text: qsTr("Recording: type now"); font.pixelSize: 20; font.weight: Font.DemiBold; Accessible.role: Accessible.AlertMessage; Accessible.name: text }
        }
        Label { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: qsTr("%1 of %2 events").arg(root.count).arg(root.limit); font.weight: Font.Medium }
        Label { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; elide: Text.ElideNone; quiet: true; lineHeight: 1.15
            text: qsTr("It stops by itself after %n second(s) without a key, or when you click Stop. The old events are replaced.", "", root.patience) }
        Push { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("Stop"); strong: true; activeFocusOnTab: false; onClicked: root.stop() }
    }
}
