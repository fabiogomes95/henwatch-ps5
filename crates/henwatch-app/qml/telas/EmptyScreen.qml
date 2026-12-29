import QtQuick
import io.github.fabiogomes95.henwatch

Rectangle {
    id: empty

    property string message: "Nenhum projeto acompanhado."

    color: Theme.bg
    PlainText {
        anchors.centerIn: parent
        width: Math.min(implicitWidth, parent.width - 40)
        horizontalAlignment: Text.AlignHCenter
        text: empty.message
    }
}
