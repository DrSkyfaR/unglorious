import QtQuick
import Unglorious

// What is printed on a cap, or its new function.
Item {
    id: cap
    required property var spec
    required property real unit
    property string bound: ""
    readonly property var words: Texts.legend(spec.id)
    readonly property string main: words[0]
    readonly property string shift: words[1] ?? ""
    // Not `visible`: a change of it is not noticed inside of a hidden layer.
    x: spec.x * unit
    y: spec.y * unit
    width: spec.w * unit
    height: spec.h * unit

    Legend {
        opacity: cap.bound ? 0 : 1
        x: cap.unit * (0.23 + cap.spec.notch)
        y: cap.unit * (cap.shift ? 0.42 : 0.17)
        text: cap.main
        room: cap.width - cap.unit * (cap.spec.notch + 0.42)
        size: cap.unit * (cap.main.length > 1 ? 0.18 : 0.27)
    }
    Legend {
        opacity: cap.bound || !cap.shift ? 0 : 1
        x: cap.unit * 0.23
        y: cap.unit * 0.15
        text: cap.shift
        size: cap.unit * 0.21
    }
    // A changed key wears a cap of another colour.
    Text {
        textFormat: Text.PlainText
        opacity: cap.bound ? 1 : 0
        x: cap.unit * (0.15 + cap.spec.notch)
        y: cap.unit * 0.1
        width: cap.width - cap.unit * (0.3 + cap.spec.notch)
        height: cap.height - cap.unit * 0.32
        text: cap.bound.replace(/\+(?=.)/g, "+\u200B") // may break after a plus sign
        color: Theme.textOnCapMark
        renderType: Text.CurveRendering
        font.family: Theme.text
        font.pixelSize: cap.unit * 0.23
        fontSizeMode: Text.Fit
        minimumPixelSize: 7
        font.weight: Font.DemiBold
        wrapMode: Text.WordWrap
        maximumLineCount: 3
        elide: Text.ElideRight
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        lineHeight: 0.9
    }
}
