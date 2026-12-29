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

    color: Theme.bg

    Flickable {
        id: page
        anchors { top: parent.top; left: parent.left; right: parent.right; bottom: footer.top }
        contentHeight: column.implicitHeight + 40
        boundsBehavior: Flickable.StopAtBounds
        clip: true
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
                PlainText {
                    Layout.fillWidth: true
                    text: panel.project.name
                    font { pointSize: Theme.sizeTitle; weight: Font.DemiBold }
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

            Repeater {
                model: panel.project.groups.length
                ColumnLayout {
                    id: group
                    required property int index
                    readonly property var content: panel.project.groups[index]
                    Layout.fillWidth: true
                    spacing: 4
                    PlainText {
                        Layout.fillWidth: true
                        text: group.content.name
                        font.weight: Font.DemiBold
                        Accessible.role: Accessible.Heading
                    }
                    Repeater {
                        model: group.content.items.length
                        ColumnLayout {
                            id: item
                            required property int index
                            readonly property var content: group.content.items[index]
                            Layout.fillWidth: true
                            spacing: 2
                            PlainText {
                                Layout.fillWidth: true
                                text: item.content.title + (item.content.prerelease ? " (pré-lançamento)" : "")
                            }
                            PlainText {
                                Layout.fillWidth: true
                                visible: text !== ""
                                text: item.content.notes
                                color: Theme.textMuted
                            }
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

    Item {
        id: footer
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 20; rightMargin: 20 }
        height: remove.implicitHeight + 28
        Rectangle {
            width: parent.width
            height: 1
            color: Theme.line
        }
        PlainText {
            anchors { left: parent.left; right: remove.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
            visible: panel.project.added
            text: "Projeto adicionado por você"
            color: Theme.textMuted
            font.pointSize: Theme.sizeSmall
            elide: Text.ElideRight
            wrapMode: Text.NoWrap
        }
        ActionButton {
            id: remove
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            danger: true
            text: "Remover projeto"
            Accessible.description: panel.project.name
            onClicked: panel.removeRequested()
        }
    }
}
