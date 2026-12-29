import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

T.Button {
    id: button

    property bool primary: false

    implicitWidth: contentItem.implicitWidth + 2 * leftPadding
    implicitHeight: Math.max(Theme.control, contentItem.implicitHeight + 12)
    leftPadding: 14
    rightPadding: 14
    hoverEnabled: true

    contentItem: PlainText {
        text: button.text
        color: !button.enabled ? Theme.textMuted : button.primary ? Theme.accentText : Theme.text
        font.weight: button.primary ? Font.DemiBold : Font.Normal
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        wrapMode: Text.NoWrap
    }

    background: Rectangle {
        readonly property bool filled: button.primary && button.enabled
        radius: Theme.radius
        color: filled ? Theme.accent : button.down ? Theme.line : Theme.raised
        opacity: filled && button.down ? 0.8 : 1
        border.color: filled ? Theme.accent : button.enabled && button.hovered ? Theme.lineStrong : Theme.line

        Rectangle {
            anchors { fill: parent; margins: -4 }
            visible: button.visualFocus
            color: "transparent"
            radius: Theme.radius + 3
            border { width: 2; color: Theme.accent }
        }
    }
}
