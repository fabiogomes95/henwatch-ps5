import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

Rectangle {
    id: panel

    required property var screen
    readonly property var projects: screen.projects
    // Com as configurações abertas, nenhuma linha se abre para o painel.
    property bool detached: false
    property alias current: list.currentIndex

    signal picked
    signal addRequested(string address)

    function startAdding() {
        footer.start();
    }
    function show(index) {
        list.currentIndex = index;
        list.positionViewAtIndex(index, ListView.Contain);
    }

    color: Theme.surface

    // Fica por baixo das linhas: a selecionada passa por cima e se abre para o painel.
    Rectangle {
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
        width: 1
        color: Theme.line
    }

    ListView {
        id: list
        anchors { top: parent.top; left: parent.left; right: parent.right; bottom: footer.top }
        clip: true
        activeFocusOnTab: true
        boundsBehavior: Flickable.StopAtBounds
        // Só a quantidade: assim uma atualização não perde a seleção nem a rolagem.
        model: panel.projects.length
        highlightMoveDuration: 0
        T.ScrollBar.vertical: ThinScrollBar {}

        delegate: Rectangle {
            id: row

            required property int index
            readonly property var project: panel.projects[index]
            readonly property bool selected: ListView.isCurrentItem

            width: ListView.view.width
            height: Math.max(Theme.row, words.implicitHeight + 16)
            color: selected && !panel.detached ? Theme.bg : hover.hovered ? Theme.raised : "transparent"

            Accessible.role: Accessible.ListItem
            Accessible.name: project.name + ", " + project.stateText
            Accessible.selected: selected

            // O acento diz qual projeto está aberto ao lado.
            Rectangle {
                anchors { left: parent.left; top: parent.top; bottom: parent.bottom; bottomMargin: 1 }
                visible: row.selected && !panel.detached
                width: 3
                color: Theme.accent
            }

            Column {
                id: words
                anchors { left: parent.left; right: icon.left; leftMargin: 16; rightMargin: 10; verticalCenter: parent.verticalCenter }
                spacing: 2

                PlainText {
                    width: parent.width
                    text: row.project.name
                    font.weight: row.selected ? Font.DemiBold : Font.Normal
                    elide: Text.ElideRight
                    wrapMode: Text.NoWrap
                }
                PlainText {
                    width: parent.width
                    text: row.project.stateText
                    color: row.project.state === "worth" ? Theme.warning : row.project.state === "failed" ? Theme.danger : row.project.state === "news" ? Theme.text : Theme.textMuted
                    font.pointSize: Theme.sizeSmall
                    elide: Text.ElideRight
                    wrapMode: Text.NoWrap
                }
            }
            StateIcon {
                id: icon
                anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                kind: row.project.state
            }
            Rectangle {
                anchors { left: parent.left; right: parent.right; rightMargin: 1; bottom: parent.bottom }
                height: 1
                color: Theme.line
            }
            Rectangle {
                anchors { fill: parent; margins: 2 }
                visible: row.selected && list.activeFocus && panel.keyboard
                color: "transparent"
                radius: Theme.radius
                border { width: 2; color: Theme.strong }
            }
            HoverHandler {
                id: hover
            }
            TapHandler {
                onTapped: {
                    panel.keyboard = false;
                    list.currentIndex = row.index;
                    list.forceActiveFocus(Qt.MouseFocusReason);
                    panel.picked();
                }
            }
        }

        Keys.onPressed: panel.keyboard = true
        Keys.onReturnPressed: panel.picked()
        Keys.onEnterPressed: panel.picked()
        onActiveFocusChanged: if (!activeFocus) panel.keyboard = true
    }

    AddProject {
        id: footer
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; rightMargin: 1 }
        screen: panel.screen
        onAddRequested: (address) => panel.addRequested(address)
        onAdded: {
            panel.picked();
            // A lista só cresce depois deste sinal.
            Qt.callLater(() => panel.show(panel.projects.length - 1));
        }
    }

    // O contorno de foco some depois de um clique e volta com o teclado.
    property bool keyboard: true
}
