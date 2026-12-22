import QtQuick
import Unglorious

// Below the events: how the macro repeats, and how it is filled.
Flow {
    id: root
    property bool compact: false
    property bool even: false
    property int pause: 50
    readonly property var modes: ["once", "while-held", "toggle"]
    signal recordWanted(int delay)
    signal pickWanted()
    property bool recording: false
    property bool full: false
    enabled: Store.shownMacro !== null && !recording
    spacing: compact ? 16 : 24

    Column {
        spacing: 8
        Label { text: qsTr("When the key is pressed, play"); quiet: true }
        Segments {
            name: qsTr("Repetition")
            padding: 20
            options: [qsTr("Once"), qsTr("While held"), qsTr("Until pressed again")]
            current: root.modes.indexOf(Store.shownMacro?.repeat ?? "")
            onChosen: i => Session.setMacroRepeat(Store.macroId, root.modes[i])
        }
    }
    Column {
        spacing: 8
        Label { text: qsTr("Pauses in a recording"); quiet: true }
        Row {
            spacing: 8
            Segments {
                name: qsTr("Pauses in a recording")
                padding: 20
                options: [qsTr("As typed"), qsTr("%1 ms").arg(root.pause)]
                current: root.even ? 1 : 0
                onChosen: i => root.even = i === 1
            }
        }
    }
    Column {
        spacing: 8
        Label { visible: !root.compact || root.full; text: root.full ? qsTr("The macro is full") : qsTr("Events"); quiet: true }
        Row {
            spacing: 8
            Push { height: 40; text: qsTr("Record"); strong: true; onClicked: root.recordWanted(root.even ? root.pause : 0) }
            Push { height: 40; text: qsTr("Add a key"); enabled: !root.full; Accessible.description: root.full ? qsTr("The macro is full") : ""; onClicked: root.pickWanted() }
        }
    }
}
