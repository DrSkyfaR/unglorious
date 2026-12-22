import QtQuick
import QtQuick.Templates as T
import Unglorious

// Everything a key can do, with a search field.
FocusScope {
    id: root
    property var entries: []
    property string current: "" // id of the present function
    signal picked(string action)
    // What is searched and shown; made once, because there are nearly 200.
    readonly property var named: entries.map(e => ({ id: e.id, group: Texts.known(e.group), name: Texts.action(e) }))
    readonly property var found: {
        const words = search.text.toLowerCase().split(" ").filter(w => w);
        return named.filter(e => words.every(w => (e.name + " " + e.group + " " + e.id).toLowerCase().includes(w)));
    }

    Field {
        id: search
        width: parent.width - 14
        height: 36
        focus: true
        keeps: true
        name: qsTr("Search for a function")
        placeholderText: name
        onTextChanged: list.currentIndex = 0
        Keys.onDownPressed: list.forceActiveFocus(Qt.TabFocusReason)
        Keys.onReturnPressed: if (text && root.found.length) root.picked(root.found[0].id)
        Keys.onEscapePressed: event => { event.accepted = text !== ""; text = ""; }
    }
    Label {
        visible: root.found.length === 0
        anchors { top: search.bottom; topMargin: 18 }
        x: 12
        text: qsTr("Nothing found")
        quiet: true
    }
    ListView {
        id: list
        anchors { top: search.bottom; topMargin: 12; bottom: parent.bottom }
        width: parent.width
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        activeFocusOnTab: true
        highlightMoveDuration: 0
        model: root.found
        Accessible.role: Accessible.List
        Accessible.name: qsTr("Functions")
        T.ScrollBar.vertical: Bar {}
        delegate: FocusScope {
            id: entry
            required property var modelData
            required property int index
            readonly property bool first: index === 0 || root.found[index - 1]?.group !== modelData.group
            width: ListView.view.width - 14
            height: action.y + action.height
            Label {
                visible: entry.first
                text: entry.modelData.group
                quiet: true
                topPadding: entry.index ? 14 : 0
                x: 12
            }
            ListRow {
                id: action
                focus: true
                y: entry.first ? (entry.index ? 38 : 24) : 0
                width: parent.width
                height: 34
                text: entry.modelData.name
                on: root.current === entry.modelData.id
                onClicked: { list.currentIndex = entry.index; root.picked(entry.modelData.id); }
            }
        }
    }
}
