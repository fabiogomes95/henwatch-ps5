// Liga e desliga, com o texto ao lado.
import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

T.Switch {
    id: toggle

    implicitWidth: contentItem.implicitWidth + leftPadding
    implicitHeight: Math.max(indicator.implicitHeight, contentItem.implicitHeight)
    leftPadding: indicator.width + 12

    indicator: Rectangle {
        implicitWidth: 38
        implicitHeight: 22
        y: (toggle.height - height) / 2
        radius: height / 2
        color: toggle.checked ? Theme.accent : "transparent"
        border.color: toggle.checked ? Theme.accent : toggle.enabled ? Theme.lineStrong : Theme.line

        Rectangle {
            x: toggle.checked ? parent.width - width - 3 : 3
            y: 3
            width: 16
            height: 16
            radius: 8
            color: toggle.checked ? Theme.accentText : toggle.enabled ? Theme.lineStrong : Theme.line
        }
        FocusRing {
            visible: toggle.visualFocus
            radius: height / 2
        }
    }

    contentItem: PlainText {
        text: toggle.text
        color: toggle.enabled ? Theme.text : Theme.textMuted
        verticalAlignment: Text.AlignVCenter
    }
}
