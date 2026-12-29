// O firmware do console e o filtro por ele.
import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

Rectangle {
    id: page

    required property var screen
    required property var firmwares

    signal firmwareChosen(string firmware)
    signal onlyMineChosen(bool on)

    color: Theme.bg

    Flickable {
        anchors.fill: parent
        contentHeight: column.implicitHeight + 48
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        T.ScrollBar.vertical: ThinScrollBar {}

        ColumnLayout {
            id: column
            x: 24
            y: 24
            width: Math.min(page.width - 48, 480)
            spacing: 0

            PlainText {
                text: "Configurações"
                font { pointSize: Theme.sizeTitle; weight: Font.DemiBold }
                Accessible.role: Accessible.Heading
            }
            PlainText {
                Layout.topMargin: 20
                text: "Meu console"
                font.weight: Font.DemiBold
                Accessible.role: Accessible.Heading
            }
            PlainText {
                id: label
                Layout.topMargin: 12
                text: "Firmware do seu PlayStation 5"
                color: Theme.textMuted
                font.pointSize: Theme.sizeSmall
            }
            Choice {
                Layout.topMargin: 8
                Accessible.name: label.text
                model: ["Não informado"].concat(page.firmwares)
                currentIndex: Math.max(0, page.firmwares.indexOf(page.screen.firmware) + 1)
                onActivated: (index) => page.firmwareChosen(index > 0 ? page.firmwares[index - 1] : "")
            }
            PlainText {
                Layout.fillWidth: true
                Layout.topMargin: 10
                text: "Só para destacar o que te afeta. O app não sabe o que está instalado no console — ele lê o GitHub, não o PS5."
                color: Theme.textMuted
                font.pointSize: Theme.sizeSmall
            }
            Rectangle {
                Layout.fillWidth: true
                Layout.topMargin: 20
                implicitHeight: 1
                color: Theme.line
            }
            Toggle {
                id: filter
                Layout.fillWidth: true
                Layout.topMargin: 20
                text: "Avisar só do que afeta meu console"
                enabled: page.screen.firmware !== ""
                checked: page.screen.onlyMine
                onToggled: {
                    page.onlyMineChosen(checked);
                    // O clique desfaz a ligação; assim, se não gravou, volta ao que vale.
                    checked = Qt.binding(() => page.screen.onlyMine);
                }
            }
            PlainText {
                Layout.fillWidth: true
                Layout.topMargin: 8
                Layout.leftMargin: filter.leftPadding
                text: filter.enabled ? "Esconde as novidades de firmware que não cobrem a sua versão. As correções e o resto continuam aparecendo." : "Informe o firmware para usar."
                color: Theme.textMuted
                font.pointSize: Theme.sizeSmall
            }
        }
    }
}
