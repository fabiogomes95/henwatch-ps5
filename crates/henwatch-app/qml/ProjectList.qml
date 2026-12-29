import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

Rectangle {
    id: panel

    required property var projects
    property alias current: list.currentIndex

    color: Theme.surface

    // Fica por baixo das linhas: a selecionada passa por cima e se abre para o painel.
    Rectangle {
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
        width: 1
        color: Theme.line
    }

    ListView {
        id: list
        anchors.fill: parent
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
            color: selected ? Theme.bg : hover.hovered ? Theme.raised : "transparent"

            Accessible.role: Accessible.ListItem
            Accessible.name: project.name + ", " + project.stateText
            Accessible.selected: selected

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
                border { width: 2; color: Theme.accent }
            }
            HoverHandler {
                id: hover
            }
            TapHandler {
                onTapped: {
                    panel.keyboard = false;
                    list.currentIndex = row.index;
                    list.forceActiveFocus(Qt.MouseFocusReason);
                }
            }
        }

        Keys.onPressed: panel.keyboard = true
        onActiveFocusChanged: if (!activeFocus) panel.keyboard = true
    }

    // O contorno de foco some depois de um clique e volta com o teclado.
    property bool keyboard: true
}
