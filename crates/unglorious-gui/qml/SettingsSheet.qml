import QtQuick
import Unglorious

// Choices about the app, not about the keyboard.
Sheet {
    id: sheet
    title: qsTr("Settings")
    wide: 600

    component Choice: Column {
        id: choice
        property string name
        property string key
        property var ids: []
        property alias options: segments.options
        width: parent?.width ?? 0
        spacing: 8
        Label { text: choice.name; quiet: true }
        Segments {
            id: segments
            name: choice.name
            padding: 20
            current: choice.ids.indexOf(Session.preferences[choice.key])
            onChosen: i => Session.setPreference(choice.key, choice.ids[i])
        }
    }

    Column {
        width: parent.width
        spacing: 18
        Choice { key: "theme"; name: qsTr("Appearance"); ids: ["desktop", "light", "dark"]; options: [qsTr("As the desktop"), qsTr("Light"), qsTr("Dark")] }
        Choice { key: "language"; name: qsTr("Language"); ids: ["desktop", "en", "de"]; options: [qsTr("As the desktop"), "English", "Deutsch"] }
        Choice { key: "legends"; name: qsTr("Printed on the keys"); ids: ["desktop", "de", "gb", "us"]; options: [qsTr("Automatic"), "ISO Deutsch", "ISO UK", "ANSI US"] }
        Choice { key: "motion"; name: qsTr("Moving preview of the effects"); ids: ["desktop", "full", "reduced"]; options: [qsTr("As the desktop"), qsTr("On"), qsTr("Off")] }
        Label {
            width: parent.width
            wrapMode: Text.Wrap
            elide: Text.ElideNone
            quiet: true
            font.pixelSize: 13
            lineHeight: 1.15
            text: qsTr("Unglorious %1. Free software under the GPL, version 3 or later. Not made or supported by Glorious.").arg(Store.options.version)
        }
    }
    buttons: [Push { text: qsTr("Close"); strong: true; onClicked: sheet.close() }]
}
