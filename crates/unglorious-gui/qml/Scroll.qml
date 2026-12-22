import QtQuick
import QtQuick.Templates as T
import Unglorious

// Column that scrolls when there is no room, and follows the focus.
Flickable {
    id: scroll
    default property alias content: column.data
    property alias spacing: column.spacing
    readonly property Item focused: Window.activeFocusItem
    contentHeight: column.height + 8
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    pressDelay: 0
    T.ScrollBar.vertical: Bar {}
    onFocusedChanged: {
        let item = focused;
        while (item && item !== column) item = item.parent;
        if (!item) return;
        const top = focused.mapToItem(column, 0, 0).y;
        if (top < contentY) contentY = Math.max(0, top - 12);
        else if (top + focused.height > contentY + height) contentY = Math.min(contentHeight - height, top + focused.height + 12 - height);
    }
    Column {
        id: column
        x: 4
        y: 4
        width: scroll.width - 18
        spacing: 18
    }
}
