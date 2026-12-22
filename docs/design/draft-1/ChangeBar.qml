import QtQuick

// Always at the same place: what is not on the keyboard yet, and how to get it there.
Rectangle {
    id: bar
    required property var store
    readonly property bool dirty: store.changes.length > 0
    height: 60
    gradient: Gradient {
        GradientStop { position: 0; color: Qt.lighter(Theme.panel, Theme.dark ? 1.25 : 1.04) }
        GradientStop { position: 1; color: Qt.darker(Theme.panel, 1.1) }
    }
    Rectangle { width: parent.width; height: 1; color: Theme.shine; opacity: Theme.dark ? 0.8 : 1 }
    Lamp { on: bar.dirty; x: 28; width: 8; height: 8; anchors.verticalCenter: parent.verticalCenter }
    Rectangle {
        height: 3
        color: Theme.light
        visible: bar.store.phase === "writing"
        width: parent.width * bar.store.progress
    }
    Label {
        anchors { left: parent.left; leftMargin: 50; right: actions.left; rightMargin: 20; verticalCenter: parent.verticalCenter }
        Accessible.role: Accessible.StatusBar
        text: bar.store.phase === "writing" ? "Wird auf die Tastatur geschrieben. Bitte nicht abstecken."
            : bar.dirty ? "Noch nicht auf der Tastatur: " + bar.store.changes.join(", ")
            : bar.store.phase === "done" ? "Auf der Tastatur gespeichert."
            : "Alles ist auf der Tastatur."
        quiet: !bar.dirty
        font.weight: bar.dirty ? Font.Medium : Font.Normal
    }
    Row {
        id: actions
        anchors { right: parent.right; rightMargin: 28; verticalCenter: parent.verticalCenter }
        spacing: 8
        enabled: bar.store.phase !== "writing"
        Push { text: "Rückgängig"; enabled: bar.store.past.length > 0; onClicked: bar.store.undo() }
        Push { text: "Wiederholen"; enabled: bar.store.future.length > 0; onClicked: bar.store.redo() }
        Push { text: "Verwerfen"; enabled: bar.dirty; onClicked: bar.store.discard() }
        Push { text: "Auf Tastatur schreiben"; strong: true; enabled: bar.dirty; onClicked: bar.store.write() }
    }
}
