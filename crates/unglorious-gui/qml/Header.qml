import QtQuick
import Unglorious

Item {
    id: root
    property int page: 0
    property bool compact: false
    signal pageWanted(int page)
    signal settingsWanted()
    readonly property var keyboard: Store.status.keyboard ?? null
    readonly property string about: {
        switch (Store.state) {
        case "searching": return qsTr("Searching");
        case "no-device": return qsTr("Not connected");
        case "unknown-model": case "other-firmware": return qsTr("Not supported yet");
        case "no-permission": return qsTr("No access");
        case "bootloader": return qsTr("Waits for an update");
        case "twins": return qsTr("Two of the same model");
        case "failed": return qsTr("Does not answer");
        case "reading": return qsTr("Is being read");
        case "writing": return qsTr("Is being written");
        default: return keyboard?.firmware ? qsTr("Connected, firmware %1").arg(keyboard.firmware) : qsTr("Connected");
        }
    }
    height: 64
    Image { x: 26; anchors.verticalCenter: parent.verticalCenter; source: "images/icon.svg"; sourceSize: Qt.size(38, 38) }
    Text {
        id: word
        textFormat: Text.PlainText
        x: 76
        anchors.verticalCenter: parent.verticalCenter
        text: "Unglorious"
        color: Theme.ink
        font.family: Theme.engraved
        font.pixelSize: 21
        font.weight: Font.Bold
    }
    Segments {
        id: tabs
        anchors { left: word.right; leftMargin: root.compact ? 18 : 32; verticalCenter: parent.verticalCenter }
        name: qsTr("Page")
        enabled: Store.loaded
        padding: root.compact ? 20 : 24
        options: [qsTr("Lighting"), qsTr("Keys"), qsTr("Macros"), qsTr("Device")]
        current: root.page
        onChosen: i => root.pageWanted(i)
    }
    Column {
        anchors { left: tabs.right; leftMargin: 12; right: settings.left; rightMargin: 16; verticalCenter: parent.verticalCenter }
        Label { width: parent.width; horizontalAlignment: Text.AlignRight; text: root.keyboard?.name ?? qsTr("No keyboard"); font.weight: Font.DemiBold }
        Row {
            anchors.right: parent.right
            spacing: 7
            Rectangle {
                id: demo
                visible: Store.options.demo
                width: demoText.implicitWidth + 10
                height: 16
                radius: 4
                color: Theme.ink
                Accessible.role: Accessible.StaticText
                Accessible.name: qsTr("This keyboard is only simulated.")
                Label { id: demoText; anchors.centerIn: parent; text: qsTr("Simulated"); color: Theme.desk; font.pixelSize: 11; font.weight: Font.DemiBold }
            }
            Label { width: Math.min(implicitWidth, tabs.parent.width - tabs.x - tabs.width - settings.width - 60 - (demo.visible ? demo.width + 7 : 0)); text: root.about; quiet: true; font.pixelSize: 12; Accessible.ignored: false }
        }
    }
    Push { id: settings; anchors { right: parent.right; rightMargin: 28; verticalCenter: parent.verticalCenter } text: qsTr("Settings"); onClicked: root.settingsWanted() }
}
