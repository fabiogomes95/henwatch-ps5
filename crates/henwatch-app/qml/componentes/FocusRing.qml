// O contorno de foco do teclado, por fora do controle.
import QtQuick
import io.github.fabiogomes95.henwatch

Rectangle {
    anchors { fill: parent; margins: -4 }
    color: "transparent"
    radius: Theme.radius + 3
    border { width: 2; color: Theme.strong }
}
