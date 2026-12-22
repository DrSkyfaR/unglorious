import QtQuick
import QtQuick.Templates as T
import Unglorious

// Right side of the macros page: all macros, and the chosen one.
Item {
    id: root
    readonly property var chosen: Store.shownMacro
    function add() {
        const id = Session.addMacro(Texts.newMacroName());
        if (id) Store.macroId = id;
        else Store.message = qsTr("There is no room for another macro.");
    }
    function keysOf(item) {
        return item.keys.map(k => qsTr("%1 (profile %2, layer %3)").arg(Texts.key(k.index)).arg(k.profile).arg(k.layer)).join(", ");
    }

    ListView {
        id: list
        anchors { top: parent.top; left: parent.left; right: parent.right; bottom: addButton.top; bottomMargin: 10 }
        clip: true
        spacing: 2
        topMargin: 2
        boundsBehavior: Flickable.StopAtBounds
        activeFocusOnTab: count > 0
        highlightMoveDuration: 0
        model: Store.macros
        currentIndex: Store.macros.findIndex(m => m.id === Store.macroId)
        Accessible.role: Accessible.List
        Accessible.name: qsTr("Macros")
        T.ScrollBar.vertical: Bar {}
        delegate: ListRow {
            id: row
            required property var modelData
            width: ListView.view.width - 14
            text: Texts.macroName(modelData)
            on: Store.macroId === modelData.id
            onClicked: Store.macroId = modelData.id
            Label { quiet: true; font.pixelSize: 13; text: row.modelData.keys.length ? row.modelData.keys.map(k => Texts.key(k.index)).slice(0, 2).join(", ") : qsTr("no key") }
        }
        Label {
            visible: list.count === 0
            width: parent.width - 14
            x: 4
            topPadding: 6
            wrapMode: Text.Wrap
            elide: Text.ElideNone
            lineHeight: 1.15
            quiet: true
            text: qsTr("A macro plays several key presses with one key. You have none yet.")
        }
    }
    Push {
        id: addButton
        anchors { left: parent.left; bottom: details.visible ? details.top : parent.bottom; bottomMargin: details.visible ? 18 : 0 }
        text: qsTr("New macro")
        strong: Store.macros.length === 0
        onClicked: root.add()
    }
    Column {
        id: details
        visible: root.chosen !== null
        anchors { left: parent.left; right: parent.right; rightMargin: 14; bottom: parent.bottom }
        spacing: 10
        Rectangle { width: parent.width; height: 1; color: Theme.line }
        Column {
            width: parent.width
            spacing: 6
            Label { text: qsTr("Name"); quiet: true }
            Field {
                width: parent.width
                name: qsTr("Name of the macro")
                value: root.chosen?.name ?? ""
                placeholderText: root.chosen ? Texts.macroName(root.chosen) : ""
                maximumLength: Store.slot.nameLength ?? 32
                onDone: text => Session.renameMacro(Store.macroId, text)
            }
        }
        Label {
            width: parent.width
            wrapMode: Text.Wrap
            elide: Text.ElideRight
            maximumLineCount: 3
            quiet: true
            font.pixelSize: 13
            text: root.chosen?.keys.length ? qsTr("Played by %1").arg(root.keysOf(root.chosen))
                : qsTr("No key plays it yet, so it stays on this computer.")
        }
        Row {
            spacing: 8
            Push {
                text: qsTr("Assign to a key")
                enabled: (root.chosen?.events.length ?? 0) > 0
                onClicked: Store.assigning = Store.macroId
            }
            Push { text: qsTr("Delete"); onClicked: Session.deleteMacro(Store.macroId) }
        }
    }
}
