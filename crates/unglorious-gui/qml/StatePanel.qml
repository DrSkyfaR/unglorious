import QtQuick
import QtQuick.Templates as T
import Unglorious

// Explains why the keyboard cannot be used and what to do now.
Slab {
    id: root
    signal reportWanted()
    readonly property string state_: Store.state
    readonly property var help: state_ === "no-permission" ? Session.accessHelp() : ({})
    readonly property var words: {
        switch (state_) {
        case "searching": return [qsTr("Looking for your keyboard"), ""];
        case "reading": return [qsTr("Reading the keyboard"), qsTr("This takes a few seconds.")];
        case "no-device": return [qsTr("No keyboard found"), qsTr("Connect your GMMK PRO with its USB cable. It appears here by itself.")];
        case "unknown-model": return [qsTr("This keyboard is not supported yet"),
            qsTr("Unglorious recognises it, but never writes to a keyboard it does not know. So nothing can break. With a report you help to add it.")];
        case "other-firmware": return [qsTr("This firmware is not known yet"),
            qsTr("The keyboard answers differently than expected, so Unglorious does not write to it. With a report you help to add it.")];
        case "no-permission": return [qsTr("Access is missing"), help.installed
            ? qsTr("The access rule is installed, but not active yet. Connect the keyboard again, or paste this into a terminal:")
            : qsTr("Linux does not let programs talk to the keyboard yet. Paste this into a terminal. It asks for your password and installs one rule, for this keyboard only:")];
        case "bootloader": return [qsTr("The keyboard waits for an update"),
            qsTr("It is in the mode for firmware updates and does not work as a keyboard now. Unplug it, wait a few seconds and connect it again without holding a key.")];
        case "twins": return [qsTr("Two keyboards of the same model"),
            qsTr("They cannot be told apart, and their settings would get mixed up. Unplug one of them.")];
        default: return [qsTr("The keyboard does not answer"), Store.status.failure ? Texts.failure(Store.status.failure) : ""];
        }
    }
    fill: Theme.panel
    radius: 14
    // Only the command may be too long for the window. It scrolls then.
    property real room: 1000
    readonly property real rest: heading.height + lead.height + after.height + actions.height + 4 * column.spacing + 56
    implicitHeight: column.height + 56
    Accessible.role: Accessible.Pane
    Accessible.name: words[0]

    Column {
        id: column
        x: 28
        y: 28
        width: parent.width - 56
        spacing: 14
        Label { id: heading; width: parent.width; wrapMode: Text.Wrap; text: root.words[0]; font.pixelSize: 22; font.weight: Font.DemiBold; Accessible.role: Accessible.Heading }
        Label { id: lead; visible: text !== ""; width: parent.width; wrapMode: Text.Wrap; elide: Text.ElideNone; quiet: true; lineHeight: 1.2; text: root.words[1] }
        Well {
            visible: root.state_ === "reading"
            width: parent.width
            height: 10
            radius: 5
            Rectangle { x: 3; y: 3; height: 4; radius: 2; color: Theme.light; width: Math.max(4, (parent.width - 6) * Store.status.progress) }
        }
        Well {
            id: block
            visible: root.state_ === "no-permission"
            width: parent.width
            height: visible ? Math.max(60, Math.min(command.height + 24, root.room - root.rest)) : 0
            Flickable {
                id: view
                anchors { fill: parent; margins: 12; rightMargin: 6 }
                contentHeight: command.height
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                activeFocusOnTab: contentHeight > height
                Keys.onDownPressed: contentY = Math.min(Math.max(0, contentHeight - height), contentY + 40)
                Keys.onUpPressed: contentY = Math.max(0, contentY - 40)
                T.ScrollBar.vertical: Bar {}
                TextEdit {
                    id: command
                    width: view.width - 14
                    readOnly: true
                    selectByMouse: true
                    wrapMode: TextEdit.WrapAnywhere
                    text: root.help.command ?? ""
                    color: Theme.ink
                    selectionColor: Theme.ink
                    selectedTextColor: Theme.desk
                    font.family: "monospace"
                    font.pixelSize: 12
                    Accessible.name: qsTr("Command")
                }
            }
            Focus { on: view.activeFocus }
        }
        Label {
            id: after
            visible: root.state_ === "no-permission"
            width: parent.width
            wrapMode: Text.Wrap
            elide: Text.ElideNone
            quiet: true
            text: qsTr("After that it goes on here by itself.")
        }
        Row {
            id: actions
            spacing: 8
            Push {
                visible: root.state_ === "no-permission"
                strong: true
                text: copied.running ? qsTr("Copied") : qsTr("Copy the command")
                onClicked: { Desktop.copy(root.help.command); copied.restart(); }
                Timer { id: copied; interval: 2000 }
            }
            Push { visible: root.state_ === "failed"; strong: true; text: qsTr("Try again"); onClicked: Store.retry() }
            Push {
                visible: ["unknown-model", "other-firmware", "no-device", "failed"].includes(root.state_)
                strong: ["unknown-model", "other-firmware"].includes(root.state_)
                text: qsTr("Create a report")
                onClicked: root.reportWanted()
            }
        }
    }
}
