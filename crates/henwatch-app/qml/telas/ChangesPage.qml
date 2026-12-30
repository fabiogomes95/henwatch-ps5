// As mudanças de cada versão do app, da mais nova à mais antiga.
import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

Rectangle {
    id: page

    required property var versions

    function longDate(iso) {
        const parts = iso.split("-");
        return new Date(parts[0], parts[1] - 1, parts[2]).toLocaleDateString(Qt.locale("pt_BR"), "d 'de' MMMM 'de' yyyy");
    }

    color: Theme.bg
    Component.onCompleted: list.forceActiveFocus()

    ListView {
        id: list
        anchors { fill: parent; leftMargin: 24 }
        model: page.versions
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        T.ScrollBar.vertical: ThinScrollBar {}
        header: Item {
            width: 1
            height: 24
        }
        // As setas rolam o texto: não há o que escolher aqui.
        highlightFollowsCurrentItem: false
        Keys.onPressed: (event) => {
            const step = { [Qt.Key_Down]: 60, [Qt.Key_Up]: -60, [Qt.Key_PageDown]: height * 0.9, [Qt.Key_PageUp]: -height * 0.9 }[event.key];
            if (step === undefined)
                return;
            contentY = Math.max(originY, Math.min(originY + Math.max(0, contentHeight - height), contentY + step));
            event.accepted = true;
        }

        delegate: Column {
            id: entry
            required property var modelData
            required property int index
            width: Math.min(ListView.view.width - 24, 560)
            bottomPadding: 28

            PlainText {
                text: entry.modelData.version
                font { pointSize: Theme.sizeTitle; weight: Font.DemiBold }
                Accessible.role: Accessible.Heading
            }
            PlainText {
                text: page.longDate(entry.modelData.date) + (entry.index === 0 ? " · a versão deste app" : "")
                color: Theme.textMuted
                font.pointSize: Theme.sizeSmall
                bottomPadding: 4
            }
            Repeater {
                model: entry.modelData.blocks
                Item {
                    id: block
                    required property var modelData
                    readonly property bool item: modelData.shape === "item"
                    width: entry.width
                    height: words.height + words.y
                    PlainText {
                        visible: block.item
                        y: words.y
                        text: "•"
                        color: Theme.textMuted
                    }
                    PlainText {
                        id: words
                        x: block.item ? 16 : 0
                        y: block.item ? 4 : 10
                        width: parent.width - x
                        text: block.modelData.text
                        color: block.modelData.shape === "text" ? Theme.textMuted : Theme.text
                        font.weight: block.modelData.shape === "heading" ? Font.DemiBold : Font.Normal
                    }
                }
            }
        }
    }
}
