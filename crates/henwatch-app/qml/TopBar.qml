import QtQuick
import QtQuick.Layouts
import io.github.fabiogomes95.henwatch

Rectangle {
    id: bar

    required property var screen
    signal checkRequested
    signal seenRequested

    implicitHeight: Math.max(Theme.topBar, buttons.implicitHeight + 16)
    color: Theme.surface

    RowLayout {
        id: buttons
        anchors { fill: parent; leftMargin: 16; rightMargin: 12 }
        spacing: 8

        PlainText {
            text: "HENwatch"
            font.weight: Font.DemiBold
            wrapMode: Text.NoWrap
        }
        PlainText {
            Layout.fillWidth: true
            text: bar.screen.news === 0 ? "Nada novo" : bar.screen.news === 1 ? "1 novidade" : bar.screen.news + " novidades"
            color: Theme.textMuted
            elide: Text.ElideRight
            wrapMode: Text.NoWrap
        }
        ActionButton {
            text: "Verificar agora"
            enabled: !bar.screen.checking
            onClicked: bar.checkRequested()
        }
        ActionButton {
            text: "Marcar como visto"
            primary: true
            enabled: bar.screen.news > 0 && !bar.screen.checking
            onClicked: bar.seenRequested()
        }
    }

    Rectangle {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 1
        color: Theme.line
    }
}
