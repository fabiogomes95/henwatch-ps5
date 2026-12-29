// O rodapé da lista: o botão de adicionar, que vira o campo do endereço.
import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

Rectangle {
    id: footer

    required property var screen
    property bool open: false
    // O erro vale só para o que foi enviado: some quando a pessoa corrige.
    property string sent: ""
    readonly property bool adding: screen.adding

    signal addRequested(string address)
    signal added

    function start() {
        open = true;
        field.forceActiveFocus(Qt.TabFocusReason);
    }
    function close() {
        open = false;
        sent = "";
        field.clear();
        opener.forceActiveFocus(Qt.OtherFocusReason);
    }
    function send() {
        if (!submit.enabled)
            return;
        sent = field.text;
        footer.addRequested(sent);
    }

    onAddingChanged: {
        if (!adding && screen.addError === null && open) {
            close();
            added();
        }
    }

    implicitHeight: open ? form.implicitHeight + 20 : Math.max(44, opener.implicitHeight)
    color: Theme.surface

    T.Button {
        id: opener
        anchors.fill: parent
        implicitHeight: words.implicitHeight + 20
        visible: !footer.open
        hoverEnabled: true
        text: "Adicionar projeto"
        onClicked: footer.start()

        contentItem: Item {
            LineIcon {
                id: plus
                anchors { left: parent.left; leftMargin: 16; verticalCenter: parent.verticalCenter }
                ink: words.color
            }
            PlainText {
                id: words
                anchors { left: plus.right; right: parent.right; leftMargin: 8; rightMargin: 12; verticalCenter: parent.verticalCenter }
                text: opener.text
                color: opener.hovered ? Theme.text : Theme.textMuted
                elide: Text.ElideRight
                wrapMode: Text.NoWrap
            }
        }
        background: Rectangle {
            color: opener.hovered ? Theme.raised : "transparent"
            FocusRing {
                anchors.margins: 3
                radius: Theme.radius
                visible: opener.visualFocus
            }
        }
    }

    ColumnLayout {
        id: form
        anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: 12; rightMargin: 12; topMargin: 10 }
        visible: footer.open
        spacing: 8

        Keys.onEscapePressed: footer.close()

        T.TextField {
            id: field
            Layout.fillWidth: true
            implicitHeight: Math.max(Theme.control, contentHeight + 12)
            leftPadding: 10
            rightPadding: 10
            verticalAlignment: TextInput.AlignVCenter
            color: Theme.text
            selectionColor: Theme.accent
            selectedTextColor: Theme.accentText
            selectByMouse: true
            readOnly: footer.adding
            maximumLength: 300
            font { family: Theme.mono; pointSize: Theme.sizeSmall }
            Accessible.name: "Projeto no GitHub: dono/projeto ou link"
            onAccepted: footer.send()

            background: Rectangle {
                radius: Theme.radius
                color: Theme.bg
                border { width: field.activeFocus ? 2 : 1; color: field.activeFocus ? Theme.accent : Theme.lineStrong }
                PlainText {
                    anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
                    visible: field.text === ""
                    text: "dono/projeto ou link"
                    color: Theme.textMuted
                    font.pointSize: Theme.sizeSmall
                    verticalAlignment: Text.AlignVCenter
                    elide: Text.ElideRight
                    wrapMode: Text.NoWrap
                }
            }
        }
        PlainText {
            Layout.fillWidth: true
            visible: footer.screen.addError !== null && field.text === footer.sent
            text: footer.screen.addError ?? ""
            color: Theme.danger
            font.pointSize: Theme.sizeSmall
        }
        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            ActionButton {
                id: submit
                Layout.fillWidth: true
                primary: true
                text: footer.adding ? "Procurando" : "Adicionar"
                enabled: field.text.trim() !== "" && !footer.adding && !footer.screen.checking
                onClicked: footer.send()
            }
            ActionButton {
                text: "Cancelar"
                enabled: !footer.adding
                onClicked: footer.close()
            }
        }
    }

    Rectangle {
        width: parent.width
        height: 1
        color: Theme.line
    }
}
