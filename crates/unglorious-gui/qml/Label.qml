import QtQuick
import Unglorious
// Names come from files of other people, so none of them is read as HTML.
Text {
    textFormat: Text.PlainText
    property bool quiet: false
    color: quiet ? Theme.muted : Theme.ink
    font.family: Theme.text
    font.pixelSize: 14
    elide: Text.ElideRight
    // Text of several lines explains something; short words are the names of controls.
    Accessible.role: Accessible.StaticText
    Accessible.name: text
    Accessible.ignored: wrapMode === Text.NoWrap
}
