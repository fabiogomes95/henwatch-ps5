// O painel de um projeto: o que mudou por último, o gráfico e o histórico.
import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

Rectangle {
    id: panel

    required property var project

    signal removeRequested

    function day(iso) {
        return new Date(iso).toLocaleDateString(Qt.locale("pt_BR"), "d 'de' MMMM");
    }

    readonly property string repo: project.repo
    property bool removing: false
    onRepoChanged: {
        removing = false;
        page.contentY = 0;
    }

    color: Theme.bg

    FocusFlickable {
        id: page
        anchors.fill: parent
        contentHeight: column.implicitHeight + 40
        T.ScrollBar.vertical: ThinScrollBar {}

        ColumnLayout {
            id: column
            x: 20
            y: 18
            width: page.width - 40
            spacing: 16

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    PlainText {
                        Layout.fillWidth: true
                        Layout.maximumWidth: Math.ceil(implicitWidth) + 1
                        text: panel.project.name
                        font { pointSize: Theme.sizeTitle; weight: Font.DemiBold }
                        Accessible.role: Accessible.Heading
                    }
                    MoreMenu {
                        id: more
                        name: panel.project.name
                        onRemoveRequested: {
                            panel.removing = true;
                            keep.forceActiveFocus(Qt.TabFocusReason);
                        }
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    PlainText {
                        Layout.fillWidth: true
                        Layout.maximumWidth: Math.ceil(implicitWidth) + 1
                        text: panel.project.range
                        color: Theme.textMuted
                        font { family: Theme.mono; pointSize: Theme.sizeSmall }
                        elide: Text.ElideRight
                        wrapMode: Text.NoWrap
                    }
                    PlainText {
                        visible: panel.project.date !== ""
                        text: visible ? panel.day(panel.project.date) : ""
                        color: Theme.textMuted
                        font.pointSize: Theme.sizeSmall
                        wrapMode: Text.NoWrap
                    }
                    PlainText {
                        text: "· " + panel.project.mode
                        color: Theme.textMuted
                        font { family: Theme.mono; pointSize: Theme.sizeSmall }
                        wrapMode: Text.NoWrap
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }
                RowLayout {
                    id: stored
                    readonly property var content: panel.project.console
                    readonly property bool old: content !== null && content.newer !== null
                    Layout.fillWidth: true
                    Layout.topMargin: 2
                    visible: content !== null
                    spacing: 6
                    StateIcon {
                        visible: stored.old
                        kind: "worth"
                    }
                    PlainText {
                        Layout.fillWidth: true
                        text: stored.content === null ? "" : "No seu console: " + stored.content.text + (stored.old ? " · no GitHub: " + stored.content.newer : "") + (stored.content.since === null ? "" : " (lido em " + panel.day(stored.content.since * 1000) + ")")
                        color: stored.old ? Theme.warning : Theme.textMuted
                        font.pointSize: Theme.sizeSmall
                    }
                }
            }

            Rectangle {
                Layout.fillWidth: true
                visible: panel.removing
                implicitHeight: question.implicitHeight + 24
                radius: Theme.radius
                color: Theme.surface
                border.color: Theme.line
                ColumnLayout {
                    id: question
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: 12 }
                    spacing: 4
                    Keys.onEscapePressed: keep.clicked()
                    PlainText {
                        Layout.fillWidth: true
                        text: "Remover " + panel.project.name + " da lista?"
                        font.weight: Font.DemiBold
                    }
                    PlainText {
                        Layout.fillWidth: true
                        text: "O app deixa de avisar sobre ele. Para trazer de volta, adicione " + panel.project.repo + "."
                        color: Theme.textMuted
                    }
                    Flow {
                        Layout.fillWidth: true
                        Layout.topMargin: 8
                        spacing: 8
                        ActionButton {
                            id: keep
                            text: "Cancelar"
                            onClicked: {
                                panel.removing = false;
                                more.forceActiveFocus(Qt.OtherFocusReason);
                            }
                        }
                        ActionButton {
                            text: "Remover projeto"
                            danger: true
                            onClicked: {
                                panel.removing = false;
                                panel.removeRequested();
                            }
                        }
                    }
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                visible: panel.project.latest !== null
                spacing: 2
                PlainText {
                    text: panel.project.mode === "releases" ? "Última versão" : "Último commit"
                    color: Theme.textMuted
                    font.pointSize: Theme.sizeSmall
                }
                PlainText {
                    Layout.fillWidth: true
                    text: panel.project.latest ?? ""
                    font.weight: Font.DemiBold
                    maximumLineCount: 3
                    elide: Text.ElideRight
                }
            }

            RowLayout {
                Layout.fillWidth: true
                visible: panel.project.notice !== null
                spacing: 10
                StateIcon {
                    Layout.alignment: Qt.AlignTop
                    Layout.topMargin: 2
                    kind: panel.project.state === "failed" ? "failed" : "news"
                }
                PlainText {
                    Layout.fillWidth: true
                    text: panel.project.notice ?? ""
                    color: panel.project.state === "failed" ? Theme.danger : Theme.text
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                visible: panel.project.tide.length > 0
                spacing: 4
                Tide {
                    id: tide
                    Layout.fillWidth: true
                    ticks: panel.project.tide
                    fresh: panel.project.fresh
                }
                Item {
                    Layout.fillWidth: true
                    implicitHeight: since.implicitHeight
                    PlainText {
                        id: since
                        text: tide.ticks.length > 0 ? "Desde " + panel.day(tide.ticks[0].date) : ""
                        color: Theme.textMuted
                        font.pointSize: Theme.sizeSmall
                    }
                    PlainText {
                        visible: panel.project.fresh > 0
                        // Embaixo do tracejado, sem encostar na data nem sair do painel.
                        x: Math.min(parent.width - width, Math.max(since.width + 12, tide.split ? (tide.past + 0.5) * tide.slot : 0))
                        text: panel.project.fresh === 1 ? "1 novo" : panel.project.fresh + " novos"
                        font { pointSize: Theme.sizeSmall; weight: Font.DemiBold }
                    }
                }
                PlainText {
                    Layout.fillWidth: true
                    text: "Traço para cima: firmware ou correção. Para baixo: outras mudanças."
                    color: Theme.textMuted
                    font.pointSize: Theme.sizeSmall
                }
            }

            PlainText {
                Layout.fillWidth: true
                visible: panel.project.quiet !== null
                text: panel.project.quiet ?? ""
            }

            PlainText {
                Layout.fillWidth: true
                visible: panel.project.hidden !== null
                text: panel.project.hidden ?? ""
                color: Theme.textMuted
            }

            ColumnLayout {
                id: history
                readonly property var items: panel.project.history
                readonly property int fresh: items.filter((item) => item.fresh).length
                Layout.fillWidth: true
                visible: items.length > 0
                spacing: 0

                TextMetrics {
                    id: longest
                    font { family: Theme.mono; pointSize: Theme.sizeSmall }
                    // Em largura fixa, o texto com mais letras é o mais largo.
                    text: history.items.reduce((most, item) => item.label.length > most.length ? item.label : most, "")
                }
                Repeater {
                    model: history.items.length
                    ColumnLayout {
                        id: entry
                        required property int index
                        // A lista pode encolher antes de esta linha sair.
                        readonly property var change: history.items[index] ?? { label: "", title: "", notes: "", kind: "", date: "", link: "" }
                        readonly property bool firstSeen: index === history.fresh
                        Layout.fillWidth: true
                        spacing: 0

                        Rectangle {
                            Layout.fillWidth: true
                            Layout.topMargin: 10
                            Layout.bottomMargin: 12
                            visible: entry.firstSeen && history.fresh > 0
                            implicitHeight: 1
                            color: Theme.line
                        }
                        PlainText {
                            Layout.fillWidth: true
                            Layout.bottomMargin: 4
                            visible: entry.index === 0 || entry.firstSeen
                            text: entry.index < history.fresh ? "Novo desde a última visita" : "Histórico recente"
                            color: entry.index < history.fresh ? Theme.text : Theme.textMuted
                            font.weight: Font.DemiBold
                            Accessible.role: Accessible.Heading
                        }
                        HistoryRow {
                            Layout.fillWidth: true
                            change: entry.change
                            labelWidth: Math.min(Math.ceil(longest.advanceWidth) + 1, 120)
                        }
                        PlainText {
                            Layout.fillWidth: true
                            Layout.bottomMargin: 8
                            visible: text !== ""
                            text: entry.change.notes
                            color: Theme.textMuted
                        }
                    }
                }
            }

            PlainText {
                Layout.fillWidth: true
                visible: panel.project.binaries !== ""
                text: "Executáveis alterados: " + panel.project.binaries
            }

            ActionButton {
                text: panel.project.linkText
                Accessible.role: Accessible.Link
                // O núcleo já monta o endereço; esta é a última conferência antes de abrir o navegador.
                onClicked: if (panel.project.link.startsWith("https://github.com/")) Qt.openUrlExternally(panel.project.link)
            }
        }
    }
}
