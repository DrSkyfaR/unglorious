import QtQuick
import Unglorious

Sheet {
    id: sheet
    readonly property bool dirty: Store.dirty
    title: dirty ? qsTr("Quit without writing?") : qsTr("Quit without saving?")
    signal quitWanted()
    signal writeWanted()
    Label {
        width: parent.width
        wrapMode: Text.Wrap
        elide: Text.ElideNone
        quiet: true
        lineHeight: 1.15
        text: sheet.dirty ? qsTr("Not on the keyboard yet: %1").arg(Texts.changes(Store.slot.changes ?? []))
            : qsTr("Names or macros could not be saved on this computer. Unglorious tries it once more when it quits, but that can fail again.")
    }
    buttons: [
        Push { text: qsTr("Cancel"); onClicked: sheet.close() },
        Push { text: qsTr("Quit"); strong: !sheet.dirty; onClicked: sheet.quitWanted() },
        Push { text: qsTr("Write and quit"); visible: sheet.dirty; strong: true; enabled: Store.status.canWrite; onClicked: { sheet.close(); sheet.writeWanted(); } }
    ]
}
