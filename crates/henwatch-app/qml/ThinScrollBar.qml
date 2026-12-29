import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

T.ScrollBar {
    id: bar

    implicitWidth: 10
    padding: 2
    minimumSize: 0.08
    visible: size < 1

    contentItem: Rectangle {
        implicitWidth: 6
        radius: 3
        color: Theme.lineStrong
        opacity: bar.pressed || bar.hovered ? 1 : 0.6
    }
}
