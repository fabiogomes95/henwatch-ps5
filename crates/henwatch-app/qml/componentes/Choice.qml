// Escolha de um item numa lista. Os itens são dado técnico, em largura fixa; o primeiro é o "nenhum".
import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

T.ComboBox {
    id: choice

    implicitWidth: 180
    implicitHeight: Math.max(Theme.control, contentItem.implicitHeight + 12)
    leftPadding: 12
    rightPadding: 34
    hoverEnabled: true

    contentItem: PlainText {
        text: choice.displayText
        color: choice.enabled ? Theme.text : Theme.textMuted
        font.family: choice.currentIndex > 0 ? Theme.mono : Qt.application.font.family
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        wrapMode: Text.NoWrap
    }

    indicator: LineIcon {
        visible: choice.enabled
        x: choice.width - width - 12
        y: (choice.height - height) / 2
        kind: "down"
        ink: Theme.textMuted
    }

    background: Rectangle {
        radius: Theme.radius
        color: choice.hovered || choice.down ? Theme.raised : "transparent"
        border.color: choice.enabled ? Theme.lineStrong : Theme.line
        FocusRing {
            visible: choice.visualFocus
        }
    }

    delegate: T.ItemDelegate {
        id: option

        required property int index
        required property string modelData

        width: ListView.view.width
        implicitHeight: label.implicitHeight + 10
        highlighted: choice.highlightedIndex === index
        hoverEnabled: true
        contentItem: Item {
            PlainText {
                id: label
                anchors { left: parent.left; right: parent.right; leftMargin: 12; rightMargin: 12; verticalCenter: parent.verticalCenter }
                text: option.modelData
                font.family: option.index > 0 ? Theme.mono : Qt.application.font.family
                font.weight: choice.currentIndex === option.index ? Font.DemiBold : Font.Normal
                elide: Text.ElideRight
                wrapMode: Text.NoWrap
            }
        }
        background: Rectangle {
            color: option.highlighted ? Theme.line : "transparent"
        }
    }

    popup: T.Popup {
        y: choice.height + 4
        width: choice.width
        height: Math.min(contentItem.implicitHeight + 2, 280)
        padding: 1
        contentItem: ListView {
            clip: true
            implicitHeight: contentHeight
            model: choice.popup.visible ? choice.delegateModel : null
            currentIndex: choice.highlightedIndex
            boundsBehavior: Flickable.StopAtBounds
            highlightMoveDuration: 0
            T.ScrollBar.vertical: ThinScrollBar {}
        }
        background: Rectangle {
            radius: Theme.radius
            color: Theme.raised
            border.color: Theme.lineStrong
        }
    }
}
