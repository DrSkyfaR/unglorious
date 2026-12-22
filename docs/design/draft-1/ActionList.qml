import QtQuick
import QtQuick.Templates as T
import "board.js" as Board

Column {
    id: root
    required property var store
    required property int selected
    spacing: 14

    readonly property var actions: [
        ["Tasten", "Esc"], ["Tasten", "Strg"], ["Tasten", "Entf"], ["Tasten", "Pos1"], ["Tasten", "Einfg"], ["Tasten", "Super"],
        ["Kurzbefehle", "Kopieren"], ["Kurzbefehle", "Einfügen"], ["Kurzbefehle", "Rückgängig"], ["Kurzbefehle", "Bildschirm sperren"],
        ["Medien", "Stumm"], ["Medien", "Lauter"], ["Medien", "Leiser"], ["Medien", "Wiedergabe"], ["Medien", "Nächster Titel"],
        ["Maus", "Linksklick"], ["Maus", "Rechtsklick"], ["Maus", "Zurück"],
        ["Tastatur", "Nächstes Profil"], ["Tastatur", "Nächste Ebene"], ["Tastatur", "Deaktiviert"],
    ].map(a => ({ group: a[0], name: a[1] }))
    readonly property string bound: store.now.binds["k" + selected] || ""

    Column {
        width: parent.width
        spacing: 2
        Label {
            text: root.selected < 0 ? "Wähle eine Taste" : Board.title(root.selected)
            font.pixelSize: 22
            font.weight: Font.DemiBold
        }
        Label {
            visible: root.selected >= 0
            quiet: true
            text: root.bound ? "Belegt mit " + root.bound : "Normale Funktion"
        }
    }
    Push {
        visible: root.bound !== ""
        text: "Normale Funktion wiederherstellen"
        onClicked: root.store.bind(root.selected, null)
    }
    T.TextField {
        id: search
        width: parent.width - 14
        height: 36
        leftPadding: 12
        color: Theme.ink
        font.family: Theme.text
        font.pixelSize: 14
        verticalAlignment: TextInput.AlignVCenter
        Accessible.name: "Funktion suchen"
        background: Well { focused: search.activeFocus }
        Label { visible: !search.text; x: 12; anchors.verticalCenter: parent.verticalCenter; text: "Funktion suchen"; quiet: true }
    }
    ListView {
        id: list
        width: parent.width
        height: root.height - y
        clip: true
        enabled: root.selected >= 0
        opacity: enabled ? 1 : 0.45
        boundsBehavior: Flickable.StopAtBounds
        model: root.actions.filter(a => (a.name + a.group).toLowerCase().includes(search.text.toLowerCase()))
        T.ScrollBar.vertical: T.ScrollBar { width: 8; contentItem: Rectangle { radius: 4; color: Theme.line } }
        delegate: Column {
            id: entry
            required property var modelData
            required property int index
            width: ListView.view.width - 14
            Label {
                visible: entry.index === 0 || list.model[entry.index - 1].group !== entry.modelData.group
                text: entry.modelData.group
                quiet: true
                topPadding: entry.index ? 14 : 0
                bottomPadding: 4
                leftPadding: 12
            }
            T.AbstractButton {
                id: action
                readonly property bool on: root.bound === entry.modelData.name
                width: parent.width
                height: 34
                Accessible.name: entry.modelData.name
                onClicked: root.store.bind(root.selected, entry.modelData.name)
                background: Item {
                    Slab { visible: action.on; anchors.fill: parent; anchors.bottomMargin: 2 }
                    Rectangle { visible: action.hovered && !action.on; anchors.fill: parent; radius: 6; color: Theme.raised; opacity: 0.45 }
                    Lamp { visible: action.on; on: true; width: 4; height: 16; x: 8; y: 8 }
                    Focus { on: action.visualFocus; gap: -2 }
                }
                contentItem: Label { leftPadding: action.on ? 24 : 12; verticalAlignment: Text.AlignVCenter; text: entry.modelData.name }
            }
        }
    }
}
