import QtQuick
import QtQuick.Templates as T
import Unglorious

// Window inside the window: title, content, buttons at the lower right.
T.Popup {
    id: sheet
    property string title
    property real wide: 560
    default property alias content: body.data
    property alias buttons: actions.data
    modal: true
    focus: true
    parent: T.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(wide, parent ? parent.width - 48 : wide)
    height: Math.min(implicitHeight, parent ? parent.height - 48 : implicitHeight)
    implicitHeight: 28 * 2 + heading.height + 16 + body.implicitHeight + 24 + 36
    padding: 28
    T.Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, Theme.dark ? 0.62 : 0.4) }
    background: Slab { fill: Theme.panel; radius: 14 }

    contentItem: FocusScope {
        Accessible.role: Accessible.Dialog
        Accessible.name: sheet.title
        focus: true
        Label { id: heading; width: parent.width; text: sheet.title; font.pixelSize: 22; font.weight: Font.DemiBold; Accessible.role: Accessible.Heading }
        Item {
            id: body
            anchors { left: parent.left; right: parent.right; top: heading.bottom; topMargin: 16; bottom: actions.top; bottomMargin: 24 }
            implicitHeight: children.length ? children[0].implicitHeight : 0
        }
        Row {
            id: actions
            anchors { right: parent.right; bottom: parent.bottom }
            spacing: 8
        }
    }
}
