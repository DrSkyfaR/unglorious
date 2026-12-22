import QtQuick
import Unglorious

// Engraved legend. The engraving font has no umlauts, so the dots are drawn.
Item {
    id: legend
    property string text
    property real size: 15
    property color color: Theme.legend
    readonly property bool umlaut: "ÄÖÜ".includes(text) && text.length === 1
    readonly property bool engraved: /^[\x21-\x7E ]*$/.test(shown.text)
    property real room: 1000
    implicitWidth: shown.implicitWidth
    transformOrigin: Item.TopLeft
    scale: Math.min(1, room / Math.max(1, shown.implicitWidth))
    implicitHeight: shown.implicitHeight

    Text {
        id: shown
        textFormat: Text.PlainText
        text: legend.umlaut ? { "Ä": "A", "Ö": "O", "Ü": "U" }[legend.text] : legend.text
        color: legend.color
        font.family: legend.engraved ? Theme.engraved : Theme.text
        font.pixelSize: legend.size
        font.weight: legend.engraved ? Font.Bold : Font.DemiBold
        renderType: Text.CurveRendering
    }
    Repeater {
        model: legend.umlaut ? 2 : 0
        Rectangle {
            required property int index
            width: Math.max(2, legend.size * 0.16)
            height: width
            radius: width / 2
            color: legend.color
            x: shown.width / 2 + (index ? 0.1 : -0.1) * legend.size - (index ? 0 : width)
            y: shown.y + shown.baselineOffset - legend.size * 0.98
        }
    }
}
