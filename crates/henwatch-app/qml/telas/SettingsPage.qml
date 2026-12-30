// O firmware do console e o filtro por ele.
import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import QtQuick.Window
import io.github.fabiogomes95.henwatch

Rectangle {
    id: page

    required property var screen
    required property var firmwares

    signal firmwareChosen(string firmware)
    signal onlyMineChosen(bool on)
    signal readConsoleChosen(bool on)
    signal addressChosen(string address)
    signal searchRequested
    signal keepSavesChosen(bool on)

    readonly property var reading: screen.console
    readonly property var saves: screen.saves
    // Um firmware lido do console pode ser mais novo que a lista do app.
    readonly property var versions: screen.firmware === "" || firmwares.indexOf(screen.firmware) >= 0 ? firmwares : [screen.firmware].concat(firmwares)
    readonly property bool fromConsole: reading.on && reading.firmware !== ""

    readonly property string lastReading: reading.readAt === null ? "" : "Lido " + moment(reading.readAt) + (reading.firmware === "" ? "" : " · firmware " + reading.firmware)

    function moment(seconds) {
        const when = new Date(seconds * 1000);
        const hour = when.toLocaleTimeString(Qt.locale("pt_BR"), "HH:mm");
        return when.toDateString() === new Date().toDateString() ? "às " + hour : "em " + when.toLocaleDateString(Qt.locale("pt_BR"), "d 'de' MMMM") + ", às " + hour;
    }

    // "hoje, 21:17" ou "27/12, 20:00".
    function shortMoment(seconds) {
        const when = new Date(seconds * 1000);
        const locale = Qt.locale("pt_BR");
        const today = when.toDateString() === new Date().toDateString();
        return (today ? "hoje" : when.toLocaleDateString(locale, "dd/MM")) + ", " + when.toLocaleTimeString(locale, "HH:mm");
    }

    // O caminho pode ter espaço, acento ou, no Windows, barra invertida.
    function fileLink(path) {
        const parts = path.replace(/\\/g, "/").split("/").map(encodeURIComponent).join("/").replace(/^([A-Za-z])%3A/, "/$1:");
        return "file://" + parts;
    }

    color: Theme.bg

    Flickable {
        id: scroll

        // Pelo teclado, o controle em foco pode estar fora da vista.
        readonly property Item focused: Window.activeFocusItem
        onFocusedChanged: {
            let owner = focused;
            while (owner && owner !== column)
                owner = owner.parent;
            if (!owner)
                return;
            const top = focused.mapToItem(contentItem, 0, 0).y;
            const room = 24;
            if (top - room < contentY)
                contentY = Math.max(0, top - room);
            else if (top + focused.height + room > contentY + height)
                contentY = Math.min(contentHeight - height, top + focused.height + room - height);
        }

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
                model: ["Não informado"].concat(page.versions)
                currentIndex: Math.max(0, page.versions.indexOf(page.screen.firmware) + 1)
                enabled: !page.fromConsole
                onActivated: (index) => page.firmwareChosen(index > 0 ? page.versions[index - 1] : "")
            }
            PlainText {
                Layout.fillWidth: true
                Layout.topMargin: 10
                text: page.fromConsole ? "Lido do seu console. Serve para destacar o que te afeta." : "Só para destacar o que te afeta."
                color: Theme.textMuted
                font.pointSize: Theme.sizeSmall
            }
            Toggle {
                id: reader
                Layout.fillWidth: true
                Layout.topMargin: 20
                text: "Ler do console"
                checked: page.reading.on
                onToggled: {
                    page.readConsoleChosen(checked);
                    checked = Qt.binding(() => page.reading.on);
                }
            }
            PlainText {
                Layout.fillWidth: true
                Layout.topMargin: 8
                Layout.leftMargin: reader.leftPadding
                text: "Só lê o firmware e os arquivos guardados, pela rede de casa. Não envia nem muda nada. Guardado não quer dizer que está rodando."
                color: Theme.textMuted
                font.pointSize: Theme.sizeSmall
            }
            RowLayout {
                Layout.fillWidth: true
                Layout.topMargin: 12
                Layout.leftMargin: reader.leftPadding
                visible: page.reading.on
                spacing: 8
                Field {
                    id: address
                    placeholder: "IP do PS5"
                    maximumLength: 15
                    Component.onCompleted: text = shown = page.reading.address
                    readOnly: page.reading.busy !== null
                    Accessible.name: "Endereço IP do PS5"
                    onEditingFinished: if (text !== page.reading.address && text.trim() !== "") page.addressChosen(text)

                    // Sem ligação direta: a tela se atualiza sozinha e apagaria o que está sendo digitado.
                    property string shown: ""
                    Connections {
                        target: page
                        function onReadingChanged() {
                            if (page.reading.address !== address.shown) {
                                address.shown = page.reading.address;
                                address.text = address.shown;
                            }
                        }
                    }
                }
                ActionButton {
                    text: "Procurar na rede"
                    enabled: page.reading.busy === null
                    onClicked: page.searchRequested()
                }
            }
            PlainText {
                Layout.fillWidth: true
                Layout.topMargin: 8
                Layout.leftMargin: reader.leftPadding
                visible: page.reading.on && text !== ""
                text: page.reading.busy ?? page.reading.problem ?? [page.lastReading, page.reading.hint ?? ""].filter((part) => part !== "").join("\n")
                color: page.reading.busy === null && page.reading.problem !== null ? Theme.danger : Theme.textMuted
                font.pointSize: Theme.sizeSmall
            }
            Toggle {
                id: keeper
                Layout.fillWidth: true
                Layout.topMargin: 20
                text: "Guardar os saves neste computador"
                enabled: page.reading.on
                checked: page.saves.on
                onToggled: {
                    page.keepSavesChosen(checked);
                    checked = Qt.binding(() => page.saves.on);
                }
            }
            PlainText {
                Layout.fillWidth: true
                Layout.topMargin: 8
                Layout.leftMargin: keeper.leftPadding
                text: keeper.enabled ? "Copia o que mudou a cada 15 minutos, com o PS5 ligado e o FTP aberto. A cópia só serve no mesmo PS5 e no mesmo usuário. O app ainda não devolve o save ao console." : "Ligue a leitura do console para usar."
                color: Theme.textMuted
                font.pointSize: Theme.sizeSmall
            }
            ColumnLayout {
                Layout.fillWidth: true
                Layout.topMargin: 8
                Layout.leftMargin: keeper.leftPadding
                visible: page.saves.games.length > 0
                spacing: 0
                Repeater {
                    model: page.saves.games
                    RowLayout {
                        id: game
                        required property var modelData
                        Layout.fillWidth: true
                        Layout.topMargin: 4
                        spacing: 12
                        PlainText {
                            Layout.fillWidth: true
                            text: game.modelData.name
                            font.pointSize: Theme.sizeSmall
                            elide: Text.ElideRight
                            wrapMode: Text.NoWrap
                        }
                        PlainText {
                            text: page.shortMoment(game.modelData.at) + " · " + game.modelData.copies
                            color: Theme.textMuted
                            font.pointSize: Theme.sizeSmall
                            wrapMode: Text.NoWrap
                        }
                    }
                }
                ActionButton {
                    Layout.topMargin: 12
                    text: "Abrir a pasta"
                    onClicked: Qt.openUrlExternally(page.fileLink(page.saves.folder))
                }
            }
            PlainText {
                Layout.fillWidth: true
                Layout.topMargin: 8
                Layout.leftMargin: keeper.leftPadding
                visible: page.saves.on && page.reading.on && text !== ""
                text: page.saves.busy ? "Copiando os saves" : page.saves.problem ?? page.saves.hint ?? ""
                color: !page.saves.busy && page.saves.problem !== null ? Theme.danger : Theme.textMuted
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
