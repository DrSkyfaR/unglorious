import QtQuick
import Unglorious

Scroll {
    id: root
    signal reportWanted()
    readonly property var keyboard: Store.status.keyboard ?? null
    readonly property bool ready: Store.state === "ready"

    component Fact: Item {
        id: fact
        property string name
        property string value
        property bool good: false
        width: parent.width
        height: 26
        Accessible.role: Accessible.StaticText
        Accessible.name: name + ": " + value
        Label { text: fact.name; quiet: true }
        Lamp { visible: fact.good; on: true; colour: "#3DDC4A"; width: 7; height: 7; anchors { right: answer.left; rightMargin: 9; verticalCenter: answer.verticalCenter } }
        Label { id: answer; anchors.right: parent.right; text: fact.value; font.weight: Font.Medium }
    }
    component Hint: Label { width: parent.width; wrapMode: Text.Wrap; elide: Text.ElideNone; quiet: true; font.pixelSize: 13; lineHeight: 1.1 }

    Label {
        width: parent.width
        wrapMode: Text.Wrap
        text: root.keyboard?.name ?? qsTr("No keyboard")
        font.pixelSize: 22
        font.weight: Font.DemiBold
    }
    Column {
        visible: root.keyboard !== null
        width: parent.width
        Fact { name: qsTr("USB ID"); value: root.keyboard?.id ?? "" }
        Fact { name: qsTr("Firmware"); value: root.keyboard?.firmware ?? qsTr("unknown") }
        Fact { visible: value !== ""; name: qsTr("Port"); value: root.keyboard?.port ?? "" }
        Fact { name: qsTr("Access"); good: root.ready; value: root.ready ? qsTr("Ready") : Store.blocked ? qsTr("Not possible") : qsTr("Busy") }
        Fact { visible: root.ready; name: qsTr("Reading back"); value: Store.status.readBack === "works" ? qsTr("Works") : qsTr("Not possible") }
    }
    Column {
        visible: Store.status.choices.length > 1
        width: parent.width
        spacing: 2
        Label { text: qsTr("Connected keyboards"); quiet: true; bottomPadding: 6 }
        // Twins cannot be told apart, so there is nothing to choose.
        Repeater {
            model: Store.state === "twins" ? Store.status.choices : []
            Fact { required property var modelData; name: modelData.name; value: modelData.port }
        }
        Repeater {
            model: Store.state === "twins" ? [] : Store.status.choices
            ListRow {
                required property var modelData
                activeFocusOnTab: true
                width: parent.width
                text: modelData.name
                on: modelData.port === root.keyboard?.port
                onClicked: Session.selectKeyboard(modelData.port)
                Label { quiet: true; text: modelData.port }
            }
        }
    }
    Column {
        visible: Store.loaded
        width: parent.width
        spacing: 6
        Toggle {
            width: parent.width
            text: qsTr("Super key locked")
            known: Store.slot.winLock !== undefined
            checked: Store.slot.winLock === true
            onClicked: Session.setSwitch("winLock", !checked)
        }
        Toggle {
            width: parent.width
            text: qsTr("Show Caps Lock with the lights")
            known: Store.slot.capsIndicator !== undefined
            checked: Store.slot.capsIndicator === true
            onClicked: Session.setSwitch("capsIndicator", !checked)
        }
    }
    Column {
        visible: Store.slot.takesZones === true
        width: parent.width
        spacing: 8
        Label { text: qsTr("Lights that are on"); quiet: true }
        Segments {
            readonly property var ids: ["all", "keys-only", "sides-only"]
            padding: 18
            name: qsTr("Lights that are on")
            options: [qsTr("All"), qsTr("Keys"), qsTr("Sides")]
            current: ids.indexOf(Store.slot.zones ?? "")
            onChosen: i => Session.setZones(ids[i])
        }
    }
    Column {
        visible: Store.loaded
        width: parent.width
        spacing: 8
        Label { text: qsTr("Input latency in milliseconds"); quiet: true }
        Segments {
            readonly property var numbers: [2, 8, 16]
            visible: Store.slot.takesLatency === true
            name: qsTr("Input latency in milliseconds")
            numerals: true
            options: ["2", "8", "16"]
            current: numbers.indexOf(Store.slot.latency ?? 0)
            onChosen: i => Session.setNumber("latency", numbers[i])
        }
        Hint {
            text: Store.slot.takesLatency === true
                ? qsTr("Smaller reacts faster. If keys trigger twice, choose a larger value.")
                : qsTr("This firmware changes it only on the keyboard itself, with Fn and D.")
        }
    }
    Push {
        visible: root.ready && root.keyboard !== null
        text: qsTr("Read the keyboard again")
        onClicked: Session.readAgain()
    }
    Column {
        width: parent.width
        spacing: 10
        Label { text: Store.state === "unknown-model" ? qsTr("Help us to support it") : qsTr("Something does not work?"); font.weight: Font.DemiBold }
        Hint { font.pixelSize: 14; lineHeight: 1.15; text: qsTr("A report describes your keyboard technically. You see all of it before you pass it on.") }
        Push { text: qsTr("Create a report"); onClicked: root.reportWanted() }
    }
}
