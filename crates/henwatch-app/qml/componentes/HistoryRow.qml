// Uma mudança do histórico, numa linha: versão ou commit, título, tipo e data. Clicar abre no GitHub.
import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

T.AbstractButton {
    id: row

    required property var change
    // Largura da primeira coluna, igual em todas as linhas da lista.
    property real labelWidth: 0
    readonly property string day: change.date === "" ? "" : new Date(change.date).toLocaleDateString(Qt.locale("pt_BR"), "d MMM").replace(".", "")
    readonly property color ink: change.fresh ? Theme.text : Theme.textMuted

    implicitHeight: Math.max(28, line.implicitHeight + 8)
    hoverEnabled: true
    Accessible.role: Accessible.Link
    Accessible.name: [change.label, change.title, change.kind, day].filter((part) => part !== "").join(", ")
    // O núcleo já monta o endereço; esta é a última conferência antes de abrir o navegador.
    onClicked: if (change.link.startsWith("https://github.com/")) Qt.openUrlExternally(change.link)

    background: Rectangle {
        anchors { fill: parent; leftMargin: -8; rightMargin: -8 }
        radius: Theme.radius
        color: row.hovered ? Theme.surface : "transparent"
        FocusRing {
            visible: row.visualFocus
        }
    }
    contentItem: RowLayout {
        id: line
        spacing: 12
        PlainText {
            Layout.preferredWidth: row.labelWidth
            text: row.change.label
            color: row.ink
            font { family: Theme.mono; pointSize: Theme.sizeSmall }
            elide: Text.ElideRight
            wrapMode: Text.NoWrap
        }
        PlainText {
            Layout.fillWidth: true
            text: row.change.title + (row.change.prerelease ? " (pré-lançamento)" : "")
            color: row.hovered ? Theme.text : row.ink
            elide: Text.ElideRight
            wrapMode: Text.NoWrap
        }
        PlainText {
            text: row.change.kind
            color: row.change.fresh && row.change.above ? Theme.text : Theme.textMuted
            font { pointSize: Theme.sizeSmall; weight: row.change.fresh && row.change.above ? Font.DemiBold : Font.Normal }
            wrapMode: Text.NoWrap
        }
        PlainText {
            Layout.preferredWidth: Math.max(implicitWidth, widest.advanceWidth)
            text: row.day
            color: Theme.textMuted
            font { family: Theme.mono; pointSize: Theme.sizeSmall }
            horizontalAlignment: Text.AlignRight
            wrapMode: Text.NoWrap
        }
    }
    TextMetrics {
        id: widest
        font { family: Theme.mono; pointSize: Theme.sizeSmall }
        text: "00 mmm"
    }
}
