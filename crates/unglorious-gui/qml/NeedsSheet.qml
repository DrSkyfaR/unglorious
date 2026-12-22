import QtQuick
import Unglorious

// Opens when a write would replace something that nobody knows.
Sheet {
    id: sheet
    readonly property var list: Store.needs
    readonly property bool canConfirm: list.length > 0 && list.every(n => n.canConfirm)
    title: canConfirm ? qsTr("Replace unknown settings?") : qsTr("Something is missing")
    onListChanged: if (list.length) open()
    property bool agreed: false
    onOpened: agreed = false
    // Whoever does not go on with the write wants to see the window.
    onClosed: { if (!agreed) Store.leaving = false; Store.needs = []; }
    function say(need) {
        const place = qsTr("Profile %1, layer %2").arg(need.profile).arg(need.layer);
        if (need.saved) return qsTr("%1: everything else becomes as it is saved on this computer.").arg(place);
        switch (need.kind) {
        case "replace-keys": return qsTr("%1: all other keys get their normal function.").arg(place);
        case "replace-key-colours": return qsTr("%1: all other key colours are removed.").arg(place);
        case "choose-effect": return qsTr("%1: choose an effect first.").arg(place);
        default: return qsTr("%1: choose a colour first.").arg(place);
        }
    }
    Column {
        width: parent.width
        spacing: 12
        Label {
            width: parent.width
            wrapMode: Text.Wrap
            elide: Text.ElideNone
            quiet: true
            lineHeight: 1.15
            text: sheet.canConfirm ? qsTr("The keyboard stores these settings only as a whole, and its present ones could not be read:")
                                   : qsTr("The keyboard cannot be read, so a few choices are needed:")
        }
        Repeater {
            model: sheet.list
            Label { required property var modelData; width: parent.width; wrapMode: Text.Wrap; elide: Text.ElideNone; text: sheet.say(modelData) }
        }
    }
    buttons: [
        Push { text: qsTr("Cancel"); onClicked: sheet.close() },
        Push {
            strong: true
            text: sheet.canConfirm ? qsTr("Replace and write") : qsTr("Show")
            onClicked: {
                const first = sheet.list.find(n => !n.canConfirm);
                sheet.agreed = sheet.canConfirm;
                sheet.close();
                if (sheet.agreed) Store.agree();
                else Session.show(first.profile, first.layer);
            }
        }
    ]
}
