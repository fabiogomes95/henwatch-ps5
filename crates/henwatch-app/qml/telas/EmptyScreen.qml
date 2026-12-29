import QtQuick
import QtQuick.Layouts
import io.github.fabiogomes95.henwatch

Rectangle {
    id: empty

    property string message: "Nenhum projeto acompanhado."
    property bool canAdd: false

    signal addRequested

    color: Theme.bg
    ColumnLayout {
        anchors.centerIn: parent
        width: parent.width - 40
        spacing: 12
        PlainText {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            text: empty.message
        }
        ActionButton {
            Layout.alignment: Qt.AlignHCenter
            visible: empty.canAdd
            text: "Adicionar projeto"
            onClicked: empty.addRequested()
        }
    }
}
