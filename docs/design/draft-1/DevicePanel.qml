import QtQuick

Column {
    id: root
    required property bool known
    signal reportWanted()
    spacing: 18

    component Fact: Item {
        id: fact
        property string name
        property string value
        property bool good: false
        width: parent.width
        height: 26
        Label { text: fact.name; quiet: true }
        Lamp { visible: fact.good; on: true; colour: "#3DDC4A"; width: 7; height: 7; anchors { right: value.left; rightMargin: 9; verticalCenter: value.verticalCenter } }
        Label { id: value; anchors.right: parent.right; text: fact.value; font.weight: Font.Medium }
    }

    Label {
        width: parent.width
        wrapMode: Text.Wrap
        text: root.known ? "GMMK Pro ISO" : "Unbekannte Tastatur"
        font.pixelSize: 22
        font.weight: Font.DemiBold
    }
    Column {
        width: parent.width
        Fact { name: "USB-Kennung"; value: root.known ? "320F:5046" : "320F:50A1" }
        Fact { name: "Firmware"; value: root.known ? "0007" : "0102" }
        Fact { name: "Anschluss"; value: "3-1.2" }
        Fact { name: "Zugriff"; value: root.known ? "Bereit" : "Nur Erkennung"; good: root.known }
    }
    Column {
        visible: root.known
        width: parent.width
        spacing: 8
        Label { text: "Eingabelatenz in Millisekunden"; quiet: true }
        Segments { name: "Eingabelatenz"; numerals: true; options: ["2", "8", "16"]; current: 2 }
        Label {
            width: parent.width
            wrapMode: Text.Wrap
            quiet: true
            font.pixelSize: 13
            text: "Kleiner reagiert schneller. Falls Tasten doppelt auslösen, wähle einen größeren Wert."
        }
    }
    Column {
        width: parent.width
        spacing: 10
        Label { text: root.known ? "Etwas funktioniert nicht?" : "Hilf uns, sie zu unterstützen"; font.weight: Font.DemiBold }
        Label {
            width: parent.width
            wrapMode: Text.Wrap
            quiet: true
            lineHeight: 1.15
            text: "Ein Bericht beschreibt deine Tastatur technisch. Du siehst alles, bevor du ihn weitergibst."
        }
        Push { text: "Bericht erstellen"; strong: !root.known; onClicked: root.reportWanted() }
    }
}
