import QtQuick
import Unglorious

// Field for a whole number. Up and Down change it by one step.
Field {
    id: field
    property int number: 0
    property int from: 0
    property int to: 100
    property int step: 10
    signal chosen(int number)
    function choose(wanted) { chosen(Math.max(from, Math.min(to, Math.round(wanted)))); }
    value: "" + number
    horizontalAlignment: TextInput.AlignRight
    inputMethodHints: Qt.ImhDigitsOnly
    validator: RegularExpressionValidator { regularExpression: /[0-9]{1,5}/ }
    Accessible.role: Accessible.SpinBox
    onDone: text => { const wanted = Number(text); choose(wanted); field.text = "" + number; }
    Keys.onUpPressed: choose(number + step)
    Keys.onDownPressed: choose(number - step)
}
