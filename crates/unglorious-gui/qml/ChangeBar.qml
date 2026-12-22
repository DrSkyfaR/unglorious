import QtQuick
import Unglorious

// Always at the same place: what is not on the keyboard yet, and how to get it there.
Rectangle {
    id: bar
    readonly property bool compact: width < 1100
    readonly property var failure: Store.status.failure ?? null
    readonly property bool dirty: Store.dirty
    readonly property bool switches: !dirty && Store.slot.wouldSwitch === true
    readonly property bool failed: failure !== null && !Store.writing && Store.message === "" && Store.state !== "reading"
    readonly property bool canRetry: !Store.blocked || Store.state === "failed"
    readonly property string say: {
        if (Store.writing && Store.leaving) return qsTr("The window closes as soon as everything is written.");
        if (Store.writing) return Store.status.phase === "verifying" ? qsTr("Checking what the keyboard has stored.")
                                                                      : qsTr("Writing to the keyboard. Please do not unplug it.");
        if (Store.message) return Store.message;
        if (Store.state === "reading") return qsTr("Reading the keyboard.");
        if (failure) return canRetry ? Texts.failure(failure) : qsTr("%1 Connect the keyboard first.").arg(Texts.failure(failure));
        if (dirty) {
            const what = Texts.changes(Store.slot.changes);
            return Store.blocked ? qsTr("Waiting for the keyboard: %1").arg(what) : qsTr("Not on the keyboard yet: %1").arg(what);
        }
        if (!Store.loaded) return "";
        if (Store.state === "no-device") return qsTr("The keyboard is not connected. You can still prepare changes.");
        if (Store.state === "unknown-model") return qsTr("Unglorious does not write to this keyboard.");
        if (Store.blocked) return qsTr("The keyboard cannot be used now. You can still prepare changes.");
        if (switches) return qsTr("The keyboard uses profile %1, layer %2.").arg(Store.slot.activeProfile).arg(Store.slot.activeLayer);
        if (!Store.knowsAll) return qsTr("Not everything stored on the keyboard is known. Your choice replaces it.");
        return qsTr("Everything is on the keyboard.");
    }
    height: 60
    gradient: Gradient {
        GradientStop { position: 0; color: Qt.lighter(Theme.panel, Theme.dark ? 1.25 : 1.04) }
        GradientStop { position: 1; color: Qt.darker(Theme.panel, 1.1) }
    }
    Rectangle { width: parent.width; height: 1; color: Theme.shine; opacity: Theme.dark ? 0.8 : 1 }
    Lamp {
        visible: bar.say !== ""
        on: bar.dirty || bar.failed
        colour: bar.failed ? Theme.warning : Theme.light
        x: 28
        width: 8
        height: 8
        anchors.verticalCenter: parent.verticalCenter
    }
    Rectangle {
        height: 3
        color: Theme.light
        visible: Store.writing
        width: parent.width * Store.status.progress
    }
    Label {
        anchors { left: parent.left; leftMargin: 50; right: actions.left; rightMargin: 20; verticalCenter: parent.verticalCenter }
        Accessible.role: Accessible.StatusBar
        Accessible.name: text
        text: bar.say
        wrapMode: Text.Wrap
        maximumLineCount: 2
        font.pixelSize: bar.compact ? 13 : 14
        quiet: !bar.dirty && !bar.failed && !Store.message
        color: bar.failed ? Theme.warning : quiet ? Theme.muted : Theme.ink
        font.weight: bar.dirty ? Font.Medium : Font.Normal
    }
    Row {
        id: actions
        anchors { right: parent.right; rightMargin: 28; verticalCenter: parent.verticalCenter }
        spacing: bar.compact ? 6 : 8
        enabled: !Store.writing
        component Act: Push { small: bar.compact; height: 36 }
        Act { visible: bar.failed; text: qsTr("Try again"); enabled: bar.canRetry; onClicked: Store.retry() }
        Act { text: qsTr("Undo"); enabled: Store.slot.canUndo === true; onClicked: Session.undo() }
        Act { text: qsTr("Redo"); enabled: Store.slot.canRedo === true; onClicked: Session.redo() }
        Act { text: qsTr("Discard"); enabled: bar.dirty; onClicked: Session.discard() }
        Act {
            text: bar.switches ? qsTr("Use this layer") : qsTr("Write to keyboard")
            strong: true
            enabled: Store.status.canWrite && (bar.dirty || bar.switches)
            onClicked: Store.write()
        }
    }
}
