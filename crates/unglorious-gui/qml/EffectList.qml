import QtQuick
import QtQuick.Templates as T
import Unglorious

ListView {
    id: list
    model: Store.effects
    clip: true
    spacing: 2
    topMargin: 2
    boundsBehavior: Flickable.StopAtBounds
    activeFocusOnTab: true
    keyNavigationEnabled: true
    highlightMoveDuration: 0
    currentIndex: Store.effects.findIndex(e => e.id === Store.effect.id)
    Accessible.role: Accessible.List
    Accessible.name: qsTr("Effects")
    T.ScrollBar.vertical: Bar {}

    delegate: ListRow {
        id: item
        required property var modelData
        required property int index
        on: Store.effect.id === modelData.id
        width: ListView.view.width - 14
        text: Texts.known(modelData.name)
        onClicked: {
            Session.setEffect(modelData.id);
            // The choice of another effect must not move the list.
            ListView.view.currentIndex = Qt.binding(() => Store.effects.findIndex(e => e.id === Store.effect.id));
        }
        ShaderEffect {
            width: 79
            height: 12
            property real kind: item.modelData.number
            property real many: item.modelData.colours === "none" || item.modelData.colours === "both" && Store.slot.multicolour === true ? 1 : 0
            property size size: Qt.size(width, height)
            property color colour: Store.colour
            property color dark: "#0C0F10"
            property real rim: Theme.dark ? 0 : 0.45
            fragmentShader: "shaders/strip.frag.qsb"
        }
    }
}
