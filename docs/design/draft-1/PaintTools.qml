import QtQuick
import "board.js" as Board

Column {
    id: root
    required property var store
    property color brush: "#1E90FF"
    property bool erasing: false
    spacing: 18

    Column {
        width: parent.width
        spacing: 8
        Label { text: "Werkzeug"; quiet: true }
        Segments {
            name: "Werkzeug"
            options: ["Malen", "Radieren"]
            current: root.erasing ? 1 : 0
            onChosen: i => root.erasing = i === 1
        }
    }
    Column {
        width: parent.width
        spacing: 8
        Label { text: root.erasing ? "Gruppe leeren" : "Gruppe färben"; quiet: true }
        Flow {
            width: parent.width
            spacing: 8
            Repeater {
                model: Board.groups
                Push {
                    required property var modelData
                    text: modelData.name
                    implicitHeight: 34
                    onClicked: root.store.paint(modelData.keys, root.erasing ? null : "" + root.brush)
                }
            }
        }
    }
    Label {
        width: parent.width
        wrapMode: Text.Wrap
        quiet: true
        lineHeight: 1.2
        text: "Klicke auf eine Taste oder ziehe mit gedrückter Maustaste über mehrere. Gemalte Farben liegen über dem Effekt."
    }
}
