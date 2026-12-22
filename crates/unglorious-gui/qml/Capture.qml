import QtQuick
import Unglorious

// Takes the next key press, or all of them, while it has the focus.
Item {
    id: capture
    property bool all: false // also releases, for recordings
    property int also: 0     // modifiers that the key gets in any case
    property int lone: 0     // a modifier that was pressed without another key
    signal got(string action)
    signal key(int code, bool pressed)
    signal lost()
    function start() { lone = 0; forceActiveFocus(Qt.OtherFocusReason); }
    onActiveFocusChanged: if (!activeFocus) lost()

    function held(modifiers) {
        return (modifiers & Qt.ControlModifier ? 1 : 0) | (modifiers & Qt.ShiftModifier ? 2 : 0)
             | (modifiers & Qt.AltModifier ? 4 : 0) | (modifiers & Qt.MetaModifier ? 8 : 0);
    }
    readonly property var modifierKeys: [Qt.Key_Control, Qt.Key_Shift, Qt.Key_Alt, Qt.Key_Meta, Qt.Key_AltGr, Qt.Key_Super_L, Qt.Key_Super_R]

    // Shortcuts of the window must not work now.
    Keys.onShortcutOverride: event => event.accepted = true
    Keys.onPressed: event => {
        event.accepted = true;
        if (event.isAutoRepeat) return;
        if (all) key(event.nativeScanCode, true);
        else if (modifierKeys.includes(event.key)) lone = event.nativeScanCode;
        else { lone = 0; got(Session.actionOf(event.nativeScanCode, held(event.modifiers) | also)); }
    }
    Keys.onReleased: event => {
        event.accepted = true;
        if (event.isAutoRepeat) return;
        if (all) key(event.nativeScanCode, false);
        else if (lone && lone === event.nativeScanCode) got(Session.actionOf(lone, 0));
    }
}
