import QtQuick
import QtQuick.Templates as T
import Unglorious

// Middle of the macros page: the events in their order.
Item {
    id: root
    property bool compact: false
    readonly property var chosen: Store.shownMacro
    readonly property var events: chosen?.events ?? []
    readonly property int limit: chosen?.limit ?? 81
    readonly property bool full: events.length + 2 > limit
    property alias recording: recorder.on
    property int row: -1 // chosen event; new keys go behind it

    // Another number of rows makes the list start again at the top.
    onEventsChanged: {
        const y = list.contentY;
        if (list.count === events.length) return;
        list.model = events.length;
        list.forceLayout();
        list.contentY = Math.max(0, Math.min(y, list.contentHeight - list.height));
    }
    readonly property int macroId: Store.macroId
    onMacroIdChanged: { row = -1; list.contentY = 0; }

    // Called with the choice of a key.
    function insert(action) {
        const at = row < 0 ? events.length : row + 1;
        if (!Session.insertMacroKey(Store.macroId, at, action)) {
            Store.message = full ? tooLong() : qsTr("This key cannot be added here.");
            return;
        }
        choose(at);
    }
    function choose(at) {
        row = at;
        list.currentIndex = at;
        list.positionViewAtIndex(at, ListView.Contain);
    }
    function tooLong() { return qsTr("The macro is full (%1 events).").arg(limit); }
    // The focus goes to the row that takes the place, so that Delete works again.
    function remove(at) {
        const done = Session.removeMacroEvent(Store.macroId, at);
        refuse(done);
        if (!done) return;
        const left = events.length;
        row = -1;
        if (!left) return;
        choose(Math.min(at, left - 1));
        list.forceActiveFocus(Qt.OtherFocusReason);
    }
    function refuse(done) { if (!done) Store.message = qsTr("The order of these events cannot be changed that way."); }

    Well {
        anchors { fill: parent; topMargin: 14; bottomMargin: 18 }
        radius: 12

        Item {
            id: head
            visible: root.events.length > 0
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 12 }
            height: 32
            Label { x: 8; anchors.verticalCenter: parent.verticalCenter; font.weight: Font.DemiBold
                text: qsTr("%1 of %2 events").arg(root.events.length).arg(root.limit) }
            Row {
                anchors { right: parent.right; rightMargin: 8 }
                spacing: 8
                Label { height: 32; verticalAlignment: Text.AlignVCenter; quiet: true; text: qsTr("All pauses") }
                Number { id: all; width: 70; name: qsTr("All pauses in milliseconds"); from: 1; to: 32767; number: 50; onChosen: n => number = n }
                Push { small: true; height: 32; text: qsTr("Apply"); onClicked: Session.setAllMacroDelays(Store.macroId, all.number) }
            }
        }
        ListView {
            id: list
            visible: root.events.length > 0
            anchors { left: parent.left; right: parent.right; top: head.bottom; bottom: parent.bottom; margins: 12; topMargin: 10 }
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            activeFocusOnTab: true
            highlightMoveDuration: 0
            onCurrentIndexChanged: if (activeFocus && Desktop.keyboardUsed) root.row = currentIndex
            onActiveFocusChanged: if (activeFocus && Desktop.keyboardUsed) root.row = currentIndex
            Accessible.role: Accessible.List
            Accessible.name: qsTr("Events of the macro")
            T.ScrollBar.vertical: Bar {}
            delegate: EventRow {
                width: ListView.view.width - 16
                event: root.events[index] ?? {}
                on: root.row === index
                onClicked: { root.choose(index); forceActiveFocus(); }
                onDelayed: ms => Session.setMacroDelay(Store.macroId, index, ms)
                onRemoved: root.remove(index)
                onSwapped: down => {
                    const at = down ? index : index - 1;
                    const done = Session.swapMacroEvents(Store.macroId, at);
                    root.refuse(done);
                    if (done) root.choose(down ? index + 1 : index - 1);
                }
                canRise: index > 0 && root.events[index - 1]?.canSwap === true
                canFall: event.canSwap === true
            }
        }
        Column {
            visible: root.events.length === 0 && !recorder.on
            anchors.centerIn: parent
            width: Math.min(420, parent.width - 48)
            spacing: 8
            Label { width: parent.width; horizontalAlignment: Text.AlignHCenter; font.pixelSize: 20; font.weight: Font.DemiBold
                text: root.chosen ? qsTr("This macro is empty") : qsTr("No macro chosen") }
            Label { width: parent.width; horizontalAlignment: Text.AlignHCenter; quiet: true; wrapMode: Text.Wrap; elide: Text.ElideNone; lineHeight: 1.15
                text: root.chosen ? qsTr("Record what you type, or add keys one by one.") : qsTr("Create one at the right, then record what you type.") }
        }
        Recorder {
            id: recorder
            anchors.fill: parent
            onFilled: Store.message = root.tooLong()
        }
    }
    function record(delay) { row = -1; recorder.start(delay); }
}
