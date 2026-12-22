pragma Singleton
import QtQuick

// The surface is neutral on purpose. `light` follows the colour of the keyboard
// and is the only colour in the window.
QtObject {
    property bool dark: true
    property bool motion: true
    property color light: "#FF8000"

    readonly property color desk: dark ? "#181D1F" : "#CBD2D1"
    readonly property color panel: dark ? "#1D2325" : "#E3E8E7"
    readonly property color raised: dark ? "#2C3437" : "#F7F9F8"
    readonly property color line: dark ? "#394447" : "#B3BDBC"
    readonly property color well: dark ? "#101415" : "#C4CCCB"
    readonly property color shadow: dark ? "#050707" : "#8C9998"
    readonly property color shine: dark ? "#4A565A" : "#FFFFFF"
    readonly property color ink: dark ? "#E8EEEC" : "#161C1E"
    readonly property color muted: dark ? "#9AA8A7" : "#4E5B5D"
    readonly property color caseBody: dark ? "#23282B" : "#B4BBBD"
    readonly property color plate: dark ? "#0A0C0D" : "#3A4143"
    readonly property color cap: dark ? "#3A4145" : "#E6E5DE"
    readonly property color capAlt: dark ? "#2B3135" : "#C3C8C5"
    readonly property color capMark: dark ? "#D9DDD6" : "#3C4548"
    readonly property color onCapMark: dark ? "#1A2022" : "#F4F6F3"
    readonly property color legend: dark ? "#DCE3E1" : "#23292B"
    readonly property color onLight: luminance(light) > 0.3 ? "#101415" : "#FFFFFF"

    readonly property string text: plex.name
    readonly property string engraved: gorton.name

    readonly property FontLoader plex: FontLoader { source: "fonts/IBMPlexSans.ttf" }
    readonly property FontLoader gorton: FontLoader { source: "fonts/OpenGorton-Bold.otf" }

    function luminance(c) {
        const f = v => v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
        return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b);
    }
}
