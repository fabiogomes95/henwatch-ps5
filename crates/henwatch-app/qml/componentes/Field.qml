// Campo de uma linha, para dado técnico: em largura fixa.
import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

T.TextField {
    id: field

    property string placeholder: ""

    implicitWidth: 180
    implicitHeight: Math.max(Theme.control, contentHeight + 12)
    leftPadding: 10
    rightPadding: 10
    verticalAlignment: TextInput.AlignVCenter
    color: Theme.text
    selectionColor: Theme.accent
    selectedTextColor: Theme.accentText
    selectByMouse: true
    maximumLength: 300
    font { family: Theme.mono; pointSize: Theme.sizeSmall }

    background: Rectangle {
        radius: Theme.radius
        color: Theme.bg
        border { width: field.activeFocus ? 2 : 1; color: field.activeFocus ? Theme.accent : Theme.lineStrong }
        PlainText {
            anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
            visible: field.text === ""
            text: field.placeholder
            color: Theme.textMuted
            font.pointSize: Theme.sizeSmall
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
            wrapMode: Text.NoWrap
        }
    }
}
