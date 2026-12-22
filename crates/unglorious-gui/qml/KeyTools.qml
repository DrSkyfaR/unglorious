import QtQuick
import QtQuick.Templates as T
import Unglorious

// Below the board on the keys page.
Flow {
    id: root
    property bool compact: false
    readonly property bool chosen: Store.selected >= 0
    readonly property bool listening: capture.activeFocus
    readonly property var factory: Store.keyOf[Store.selected]?.factory ?? null
    readonly property var present: Store.binds[Store.selected] ?? factory
    // Media keys, macros and the like cannot be combined with more keys.
    readonly property bool combines: chosen && present !== null && Session.actionWith(present.id, 1) !== ""
    function hold(held) {
        const action = Session.actionWith(present.id, held);
        Store.bind(action === factory?.id ? "" : action);
    }
    spacing: compact ? 10 : 24

    Column {
        visible: Store.assigning !== 0
        spacing: 8
        Label { text: qsTr("Macro"); quiet: true }
        Row {
            spacing: 12
            Label {
                height: 36
                verticalAlignment: Text.AlignVCenter
                text: qsTr("Choose the key that plays “%1”.").arg(Texts.base({ macro: Store.assigning }))
                font.weight: Font.DemiBold
            }
            Push { text: qsTr("Cancel"); onClicked: Store.assigning = 0 }
        }
    }
    Column {
        visible: !Store.assigning
        spacing: 8
        Label { text: qsTr("Hold as well"); quiet: true }
        Well {
            implicitWidth: buttons.implicitWidth + 6
            implicitHeight: 36
            enabled: root.combines
            opacity: enabled ? 1 : 0.5
            Row {
                id: buttons
                x: 3
                y: 3
                spacing: 2
                Repeater {
                    model: [[1, qsTr("Ctrl")], [2, qsTr("Shift")], [4, qsTr("Alt")], [8, qsTr("Super")]]
                    T.AbstractButton {
                        id: option
                        required property var modelData
                        readonly property bool on: Store.held & modelData[0]
                        implicitHeight: 30
                        implicitWidth: label.implicitWidth + 24
                        text: modelData[1]
                        Accessible.role: Accessible.CheckBox
                        Accessible.name: text
                        checkable: true
                        checked: on
                        Keys.onReturnPressed: click()
                        Accessible.description: root.chosen && !root.combines ? qsTr("Not possible with this function") : ""
                        onClicked: root.hold(Store.held ^ modelData[0])
                        background: Item {
                            Slab { visible: option.on; anchors.fill: parent; anchors.bottomMargin: 2 }
                            Rectangle { visible: option.hovered && !option.on; anchors.fill: parent; radius: 6; color: Theme.raised; opacity: 0.45 }
                            Lamp { on: true; visible: option.on; anchors { bottom: parent.bottom; bottomMargin: 5; horizontalCenter: parent.horizontalCenter } height: 3 }
                            Focus { on: option.activeFocus; gap: 0 }
                        }
                        contentItem: Label { id: label; text: option.text; quiet: !option.on; bottomPadding: 4; font.weight: Font.Medium
                            horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                    }
                }
            }
        }
    }
    Column {
        visible: !Store.assigning
        spacing: 8
        Label { text: root.listening ? qsTr("Press the key or shortcut now") : qsTr("Function"); quiet: !root.listening }
        Row {
            spacing: 8
            enabled: root.chosen
            Push {
                text: root.listening ? qsTr("Cancel") : qsTr("Press a key")
                strong: root.listening
                // Taking the focus away from the capture ends it.
                onClicked: if (!root.wasListening) capture.start()
                onPressed: root.wasListening = root.listening
            }
            Push { text: qsTr("Disable"); onClicked: Store.bind("disabled") }
            Push {
                text: qsTr("Normal")
                enabled: Store.binds[Store.selected] !== undefined || Store.slot.knowsKeys === false
                Accessible.description: qsTr("Restores the normal function")
                onClicked: Store.bind("")
            }
        }
    }
    property bool wasListening: false
    Capture {
        id: capture
        also: Store.held
        onGot: action => {
            if (action) Store.bind(action);
            else Store.message = qsTr("The keyboard cannot send this key.");
            root.forceActiveFocus();
            parent.nextItemInFocusChain()?.forceActiveFocus(Qt.TabFocusReason);
        }
    }
}
