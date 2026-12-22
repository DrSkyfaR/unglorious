import QtQuick
import QtQuick.Templates as T

// Shows the whole report before the user decides what to do with it.
T.Popup {
    id: sheet
    property bool known: true
    property string note: ""
    readonly property string content: [
        "Unglorious report 1", "",
        "Tool          0.1.0",
        "System        CachyOS, Linux 7.3.9",
        "Desktop       KDE, wayland",
        "Access rule   installed", "",
        known ? "Device 320F:5046  GMMK PRO ISO" : "Device 320F:50A1  USB DEVICE",
        known ? "  supported   yes" : "  supported   no, unknown model",
        known ? "  firmware    0007" : "  firmware    0102",
        "  interface 0  keyboard    no access (intended)",
        "  interface 1  events      no access (intended)",
        "  interface 2  settings    ready",
        "    usage 01:FF, report 7, 255 bytes",
        "    06 01 FF 09 01 A1 01 85 07 15 00 26 FF 00 ...",
        note ? "\nNote\n  " + note : ""].join("\n")
    modal: true
    focus: true
    anchors.centerIn: parent
    width: Math.min(680, parent ? parent.width - 48 : 680)
    height: Math.min(590, parent ? parent.height - 48 : 590)
    padding: 28
    T.Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, Theme.dark ? 0.62 : 0.4) }
    background: Slab { fill: Theme.panel; radius: 14 }

    contentItem: Item {
        Label { id: title; text: "Bericht für die Entwicklung"; font.pixelSize: 22; font.weight: Font.DemiBold }
        Label {
            id: lead
            anchors { top: title.bottom; topMargin: 8 }
            width: parent.width
            wrapMode: Text.Wrap
            quiet: true
            lineHeight: 1.15
            text: "Unglorious sendet nichts von selbst. Das hier ist der vollständige Inhalt: keine Seriennummern, keine Namen, keine Tastendrücke, keine Makros."
        }
        T.TextField {
            id: field
            anchors { top: lead.bottom; topMargin: 16 }
            width: parent.width
            height: 40
            leftPadding: 12
            color: Theme.ink
            font.family: Theme.text
            font.pixelSize: 14
            verticalAlignment: TextInput.AlignVCenter
            Accessible.name: "Was funktioniert nicht?"
            onTextChanged: sheet.note = text
            background: Well { focused: field.activeFocus }
            Label { visible: !field.text; x: 12; anchors.verticalCenter: parent.verticalCenter; quiet: true; text: "Was funktioniert nicht? (freiwillig)" }
        }
        Well {
            anchors { top: field.bottom; topMargin: 12; bottom: buttons.top; bottomMargin: 18 }
            width: parent.width
            Flickable {
                anchors { fill: parent; margins: 14 }
                contentHeight: body.height
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                Text { id: body; text: sheet.content; color: Theme.ink; font.family: "monospace"; font.pixelSize: 13; lineHeight: 1.2 }
            }
        }
        Row {
            id: buttons
            anchors { right: parent.right; bottom: parent.bottom }
            spacing: 8
            Push { text: "Schließen"; onClicked: sheet.close() }
            Push { text: "Text kopieren" }
            Push { text: "Bericht speichern"; strong: true; onClicked: sheet.close() }
        }
    }
}
