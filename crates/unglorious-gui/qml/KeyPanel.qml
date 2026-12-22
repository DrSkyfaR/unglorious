import QtQuick
import Unglorious

// Right side of the keys page: what the chosen key does, and what it could do.
Item {
    id: root
    readonly property var bound: Store.binds[Store.selected] ?? null
    readonly property var factory: Store.keyOf[Store.selected]?.factory ?? null

    Column {
        id: headline
        width: parent.width - 14
        spacing: 2
        Label {
            width: parent.width
            Accessible.ignored: false
            text: Store.selected < 0 ? qsTr("Choose a key") : Texts.key(Store.selected)
            font.pixelSize: 22
            font.weight: Font.DemiBold
        }
        Label {
            width: parent.width
            Accessible.ignored: false
            quiet: !root.bound
            text: Store.selected < 0 ? qsTr("Then choose what it does.")
                : root.bound ? qsTr("Now: %1").arg(Texts.action(root.bound))
                : Store.slot.knowsKeys ? qsTr("Normal function") : qsTr("The present function is unknown.")
        }
    }
    FunctionList {
        anchors { top: headline.bottom; topMargin: 14; bottom: parent.bottom }
        width: parent.width
        enabled: Store.selected >= 0
        opacity: enabled ? 1 : 0.45
        entries: Store.functions
        current: {
            const action = root.bound ?? root.factory;
            if (!action) return "";
            // A shortcut is in the list itself, another combination only as its key.
            return !action.held || Store.functions.some(f => f.id === action.id) ? action.id : Session.actionWith(action.id, 0);
        }
        onPicked: action => {
            // Media keys, shortcuts and the like cannot be combined with more keys.
            const own = Store.functions.find(f => f.id === action);
            Store.bind(own.held ? action : Session.actionWith(action, Store.held) || action);
        }
    }
}
