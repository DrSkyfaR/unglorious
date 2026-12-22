import QtQuick
import Unglorious

// Chooses a key for a macro from a list.
Sheet {
    id: sheet
    title: qsTr("Add a key")
    wide: 420
    implicitHeight: 540
    signal picked(string action)
    FunctionList {
        anchors.fill: parent
        focus: true
        // The keyboard can play only these in a macro.
        entries: Store.functions.filter(f => f.group === "Keys" && !/^f(1[3-9]|2\d)$/.test(f.key) && !/^F(1[3-9]|2\d)$/.test(f.name)
            || f.group === "Modifiers" || ["mouse:left", "mouse:right", "mouse:middle"].includes(f.id))
        onPicked: action => { sheet.close(); sheet.picked(action); }
    }
    buttons: [Push { text: qsTr("Cancel"); onClicked: sheet.close() }]
}
