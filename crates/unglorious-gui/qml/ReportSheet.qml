import QtQuick
import Unglorious

// Shows the whole report before the user decides what to do with it.
Sheet {
    id: sheet
    title: qsTr("Report for the developers")
    wide: 680
    implicitHeight: 590
    property string report: ""
    function update() { report = Session.report(note.text); }
    onAboutToShow: update()

    Item {
        anchors.fill: parent
        Label {
            id: lead
            width: parent.width
            wrapMode: Text.Wrap
            elide: Text.ElideNone
            quiet: true
            lineHeight: 1.15
            text: qsTr("Unglorious sends nothing by itself. This is the complete content: no serial numbers, no names, no key presses, no macros. Read it, copy it and paste it into a new issue on GitHub.")
        }
        Field {
            id: note
            anchors { top: lead.bottom; topMargin: 16 }
            width: parent.width
            height: 40
            maximumLength: 500
            name: qsTr("What does not work?")
            placeholderText: qsTr("What does not work? (optional)")
            onTextChanged: if (sheet.opened) sheet.update()
        }
        Well {
            anchors { top: note.bottom; topMargin: 12; bottom: parent.bottom }
            width: parent.width
            Flickable {
                id: view
                anchors { fill: parent; margins: 14 }
                contentHeight: body.height
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                activeFocusOnTab: true
                Keys.onDownPressed: contentY = Math.min(Math.max(0, contentHeight - height), contentY + 40)
                Keys.onUpPressed: contentY = Math.max(0, contentY - 40)
                TextEdit {
                    id: body
                    width: view.width
                    wrapMode: TextEdit.Wrap
                    text: sheet.report
                    readOnly: true
                    selectByMouse: true
                    activeFocusOnTab: false
                    color: Theme.ink
                    selectionColor: Theme.ink
                    selectedTextColor: Theme.desk
                    font.family: "monospace"
                    font.pixelSize: 13
                    Accessible.name: qsTr("Report")
                }
            }
            Focus { on: view.activeFocus }
        }
    }
    buttons: [
        Push { text: qsTr("Close"); onClicked: sheet.close() },
        Push {
            text: copied.running ? qsTr("Copied") : qsTr("Copy the text")
            onClicked: { Desktop.copy(sheet.report); copied.restart(); }
            Timer { id: copied; interval: 2000 }
        },
        Push {
            text: qsTr("Open GitHub")
            Accessible.description: Store.options.reports
            onClicked: Qt.openUrlExternally(Store.options.reports + "/new")
        },
        Push {
            text: qsTr("Save the report")
            strong: true
            onClicked: { save.selectedFile = save.currentFolder + "/unglorious-report.txt"; save.open(); }
        }
    ]
    AskFile {
        id: save
        title: qsTr("Save the report")
        fileMode: AskFile.SaveFile
        defaultSuffix: "txt"
        onAccepted: {
            const result = Session.saveReport(sheet.report, selectedFile);
            Store.message = result.error ? Texts.problem(result) : qsTr("The report was saved.");
            sheet.close();
        }
    }
}
