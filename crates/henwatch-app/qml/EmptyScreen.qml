import QtQuick
import io.github.fabiogomes95.henwatch

Rectangle {
    color: Theme.bg
    PlainText {
        anchors.centerIn: parent
        width: Math.min(implicitWidth, parent.width - 40)
        horizontalAlignment: Text.AlignHCenter
        text: "Nenhum projeto acompanhado."
    }
}
