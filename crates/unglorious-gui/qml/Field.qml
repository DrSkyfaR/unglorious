import QtQuick
import QtQuick.Templates as T
import Unglorious

// Text field. `value` is what counts, `done` tells what the user made of it: with
// Return, and whenever the field is left in any way.
T.TextField {
    id: field
    property string value: ""
    property string name: ""
    property bool keeps: false // its text is no value, as in a search
    signal done(string text)
    implicitHeight: 32
    implicitWidth: 120
    leftPadding: 10
    rightPadding: 8
    text: value
    onValueChanged: text = value
    color: Theme.ink
    placeholderTextColor: Theme.muted
    selectionColor: Theme.ink
    selectedTextColor: Theme.desk
    font.family: Theme.text
    font.pixelSize: 14
    verticalAlignment: TextInput.AlignVCenter
    selectByMouse: true
    opacity: enabled ? 1 : 0.5
    Accessible.name: name
    Accessible.description: placeholderText
    function settle() {
        if (keeps || text === value) return;
        if (acceptableInput) done(text);
        else text = value;
    }
    onEditingFinished: settle()
    onActiveFocusChanged: if (!activeFocus) settle()
    onVisibleChanged: if (!visible) settle()
    Connections { target: Store; function onSettling() { if (field.activeFocus) field.settle(); } }
    Keys.onEscapePressed: event => { event.accepted = text !== value; text = value; }
    background: Well { focused: field.activeFocus }
    Label {
        visible: field.text === "" && field.preeditText === ""
        anchors { left: parent.left; leftMargin: field.leftPadding; right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
        text: field.placeholderText
        quiet: true
    }
}
