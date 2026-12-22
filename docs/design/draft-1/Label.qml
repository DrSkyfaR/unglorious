import QtQuick
Text {
    property bool quiet: false
    color: quiet ? Theme.muted : Theme.ink
    font.family: Theme.text
    font.pixelSize: 14
    elide: Text.ElideRight
}
