import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

T.Button {
    id: button

    property bool primary: false
    // Ação destrutiva: contorno e texto na cor de perigo.
    property bool danger: false

    implicitWidth: contentItem.implicitWidth + 2 * leftPadding
    implicitHeight: Math.max(Theme.control, contentItem.implicitHeight + 12)
    leftPadding: 14
    rightPadding: 14
    hoverEnabled: true

    contentItem: PlainText {
        text: button.text
        color: !button.enabled ? Theme.textMuted : button.primary ? Theme.accentText : button.danger ? Theme.danger : Theme.text
        font.weight: button.primary ? Font.DemiBold : Font.Normal
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        wrapMode: Text.NoWrap
    }

    background: Rectangle {
        readonly property bool filled: button.primary && button.enabled
        radius: Theme.radius
        color: filled ? Theme.accent : button.danger && !button.hovered ? "transparent" : button.down ? Theme.line : Theme.raised
        opacity: filled && button.down ? 0.8 : 1
        border.color: filled ? Theme.accent : button.danger && button.enabled ? Theme.danger : button.enabled && button.hovered ? Theme.lineStrong : Theme.line

        FocusRing {
            visible: button.visualFocus
        }
    }
}
