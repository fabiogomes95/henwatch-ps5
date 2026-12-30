// O menu de um projeto, atrás dos três pontos.
import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

T.AbstractButton {
    id: button

    required property string name

    signal removeRequested

    implicitWidth: Theme.control
    implicitHeight: Theme.control
    hoverEnabled: true
    Accessible.name: "Opções de " + name
    onClicked: menu.opened ? menu.close() : menu.open()

    contentItem: Item {
        LineIcon {
            anchors.centerIn: parent
            kind: "more"
            ink: button.hovered || menu.opened ? Theme.text : Theme.textMuted
        }
    }
    background: Rectangle {
        radius: Theme.radius
        color: button.hovered || menu.opened ? Theme.raised : "transparent"
        FocusRing {
            visible: button.visualFocus
        }
    }

    T.Menu {
        id: menu
        y: button.height + 4
        width: remove.implicitWidth + 8
        height: remove.implicitHeight + 8
        padding: 4
        margins: 8
        // Só depois de fechar: ao sair, o menu devolve o foco ao botão.
        property bool chosen: false
        onOpened: remove.forceActiveFocus(Qt.PopupFocusReason)
        onClosed: {
            if (chosen)
                button.removeRequested();
            chosen = false;
        }
        contentItem: Item {
            T.MenuItem {
                id: remove
                width: parent.width
                implicitWidth: words.implicitWidth + 24
                implicitHeight: Theme.control
                hoverEnabled: true
                text: "Remover projeto"
                onTriggered: {
                    menu.chosen = true;
                    menu.close();
                }
                Keys.onReturnPressed: click()
                contentItem: PlainText {
                    id: words
                    leftPadding: 12
                    text: remove.text
                    color: remove.hovered || remove.activeFocus ? Theme.danger : Theme.text
                    verticalAlignment: Text.AlignVCenter
                    wrapMode: Text.NoWrap
                }
                background: Rectangle {
                    radius: Theme.radius
                    color: remove.hovered || remove.activeFocus ? Theme.line : "transparent"
                }
            }
        }
        background: Rectangle {
            radius: Theme.radius
            color: Theme.raised
            border.color: Theme.lineStrong
        }
    }
}
