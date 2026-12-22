import QtQuick
import Unglorious

Scroll {
    id: root
    Column {
        width: parent.width
        spacing: 8
        Label { text: qsTr("Tool"); quiet: true }
        Segments {
            name: qsTr("Tool")
            options: [qsTr("Paint"), qsTr("Erase")]
            current: Store.erasing ? 1 : 0
            onChosen: i => Store.erasing = i === 1
        }
        Toggle {
            width: parent.width
            enabled: !Store.erasing
            text: qsTr("New colours breathe")
            checked: Store.breathing
            onClicked: Store.breathing = !Store.breathing
        }
    }
    Column {
        width: parent.width
        spacing: 8
        Label { text: Store.erasing ? qsTr("Erase a group") : qsTr("Paint a group"); quiet: true }
        Flow {
            width: parent.width
            spacing: 8
            Repeater {
                model: Store.groups
                Push {
                    required property string modelData
                    text: Texts.known(modelData)
                    implicitHeight: 34
                    onClicked: Session.paint(Session.groupLeds(modelData), Store.erasing ? "" : "" + Store.brush, Store.breathing)
                }
            }
        }
    }
    Label {
        width: parent.width
        wrapMode: Text.Wrap
        elide: Text.ElideNone
        quiet: true
        lineHeight: 1.15
        text: qsTr("Click a key or drag over several ones. With Shift you paint everything up to the last key. Own colours lie on top of the effect.")
    }
    Column {
        width: parent.width
        spacing: 8
        Toggle {
            width: parent.width
            text: qsTr("Show key colours")
            known: Store.slot.keyColoursShown !== undefined
            checked: Store.slot.keyColoursShown === true
            onClicked: Session.setSwitch("keyColoursShown", !checked)
        }
        Push {
            text: qsTr("Remove all key colours")
            enabled: (Store.slot.lights ?? []).length > 0 || !Store.slot.knowsLights
            onClicked: Session.eraseColours()
        }
    }
}
