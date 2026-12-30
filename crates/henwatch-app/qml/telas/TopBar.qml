import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

Rectangle {
    id: bar

    required property var screen
    // A tela aberta por cima da lista de projetos.
    property string page: ""
    readonly property bool settings: page === "settings"
    readonly property string subtitle: settings ? "Configurações" : page === "changes" ? "Mudanças" : screen.headline

    signal settingsRequested
    signal checkRequested
    signal seenRequested

    implicitHeight: Math.max(Theme.topBar, buttons.implicitHeight + 16)
    color: Theme.surface

    RowLayout {
        id: buttons
        anchors { fill: parent; leftMargin: 16; rightMargin: 12 }
        spacing: 8

        RowLayout {
            Layout.fillWidth: true
            spacing: 4
            PlainText {
                text: "HENwatch"
                font.weight: Font.DemiBold
                wrapMode: Text.NoWrap
            }
            PlainText {
                Layout.fillWidth: true
                text: bar.subtitle === "" ? "" : "· " + bar.subtitle
                color: Theme.textMuted
                elide: Text.ElideRight
                wrapMode: Text.NoWrap
            }
        }
        // Antes da engrenagem: assim, ao sumir, não tira os outros do lugar.
        ActionButton {
            text: "Marcar como visto"
            visible: bar.page === "" && bar.screen.news > 0
            enabled: !bar.screen.checking && !bar.screen.adding
            onClicked: bar.seenRequested()
        }
        T.Button {
            id: gear
            implicitWidth: Theme.control
            implicitHeight: Theme.control
            hoverEnabled: true
            Accessible.name: "Configurações"
            Accessible.checked: bar.settings
            onClicked: bar.settingsRequested()
            contentItem: Item {
                LineIcon {
                    anchors.centerIn: parent
                    kind: "gear"
                    ink: bar.settings || gear.hovered ? Theme.text : Theme.textMuted
                }
            }
            background: Rectangle {
                radius: Theme.radius
                color: bar.settings || gear.hovered ? Theme.raised : "transparent"
                border { width: bar.settings ? 1 : 0; color: Theme.strong }
                FocusRing {
                    visible: gear.visualFocus
                }
            }
        }
        ActionButton {
            text: "Verificar agora"
            primary: true
            enabled: !bar.screen.checking && !bar.screen.adding && bar.screen.projects.length > 0
            onClicked: bar.checkRequested()
        }
    }

    Rectangle {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 1
        color: Theme.line
    }
}
