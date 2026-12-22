import QtQuick
import Unglorious

// Below the board on the device page: names and files of the three profiles.
Row {
    id: root
    spacing: 20
    property int profile: 1
    property bool narrow: false // the buttons get a line of their own

    function tell(result, done) {
        if (result.error) { Store.message = Texts.problem(result); return; }
        const left = [];
        if (result.missingKeys?.length) left.push(qsTr("%n key(s) that this keyboard does not have", "", result.missingKeys.length));
        if (result.latency) left.push(qsTr("input latency"));
        if (result.zones) left.push(qsTr("light zones"));
        Store.message = left.length ? qsTr("%1 Left out: %2.").arg(done).arg(left.join(", ")) : done;
    }

    component Buttons: Row {
        id: buttons
        property int number
        spacing: 6
        Push {
            small: true
            text: qsTr("Load")
            Accessible.name: qsTr("Load profile %1 from a file").arg(buttons.number)
            onClicked: { root.profile = buttons.number; open.open(); }
        }
        Push {
            small: true
            text: qsTr("Save")
            Accessible.name: qsTr("Save profile %1 to a file").arg(buttons.number)
            onClicked: {
                root.profile = buttons.number;
                const name = Texts.profile(buttons.number).replace(/[^\p{L}\p{N} _-]/gu, "").trim();
                save.selectedFile = save.currentFolder + "/" + encodeURIComponent((name || "profile") + ".json");
                save.open();
            }
        }
    }

    Repeater {
        model: 3
        Column {
            id: entry
            required property int index
            readonly property int number: index + 1
            width: (root.width - 2 * root.spacing) / 3
            spacing: 6
            Item {
                width: parent.width
                height: root.narrow ? 20 : 28
                Label { anchors.verticalCenter: parent.verticalCenter; quiet: true; text: qsTr("Profile %1").arg(entry.number) }
                Buttons { visible: !root.narrow; number: entry.number; anchors.right: parent.right }
            }
            Field {
                width: parent.width
                name: qsTr("Name of profile %1").arg(entry.number)
                placeholderText: qsTr("No name")
                maximumLength: Store.slot.nameLength ?? 32
                value: Store.slot.names?.[entry.index] ?? ""
                onDone: text => Session.renameProfile(entry.number, text)
            }
            Item { width: 1; height: 1; visible: root.narrow }
            Buttons { visible: root.narrow; number: entry.number }
        }
    }
    AskFile {
        id: open
        title: qsTr("Load a profile")
        nameFilters: [qsTr("Profiles (*.json)")]
        onAccepted: {
            const result = Session.openProfile(root.profile, selectedFile);
            // First, because it takes the message away.
            if (!result.error) Session.show(root.profile, Store.slot.layer);
            root.tell(result, qsTr("The profile was loaded and can be undone."));
        }
    }
    AskFile {
        id: save
        title: qsTr("Save the profile")
        nameFilters: [qsTr("Profiles (*.json)")]
        fileMode: AskFile.SaveFile
        defaultSuffix: "json"
        onAccepted: root.tell(Session.saveProfile(root.profile, selectedFile), qsTr("The profile was saved."))
    }
}
