// A linha da maré: cada traço é uma mudança, na ordem em que chegou. Acima ficam firmware e
// correções; abaixo, o resto. Depois do tracejado está o que chegou desde a última visita.
import QtQuick
import QtQuick.Templates as T
import io.github.fabiogomes95.henwatch

FocusScope {
    id: tide

    required property var ticks
    required property int fresh

    readonly property int past: ticks.length - Math.min(fresh, ticks.length)
    readonly property bool split: past > 0 && past < ticks.length
    readonly property real slot: Math.min(12, width / Math.max(1, ticks.length + (split ? 1 : 0)))
    property int pointed: -1

    function place(index) {
        return (index + (split && index >= past ? 1 : 0) + 0.5) * slot;
    }
    function day(iso) {
        return new Date(iso).toLocaleDateString(Qt.locale("pt_BR"), "d 'de' MMMM");
    }

    // "Nesse dia: 5 mudanças, 2 de firmware ou correção". Vazio se foi a única do dia.
    function around(index) {
        const that = day(ticks[index].date);
        // O primeiro dia pode ter mudanças que não couberam no gráfico.
        if (ticks.length >= 40 && that === day(ticks[0].date))
            return "";
        const same = ticks.filter((tick) => day(tick.date) === that);
        const worth = same.filter((tick) => tick.above).length;
        return same.length < 2 ? "" : "Nesse dia: " + same.length + " mudanças" + (worth > 0 ? ", " + worth + " de firmware ou correção" : "");
    }

    implicitHeight: 44
    activeFocusOnTab: true
    onTicksChanged: pointed = -1
    onActiveFocusChanged: pointed = activeFocus ? ticks.length - 1 : -1
    Keys.onLeftPressed: pointed = Math.max(0, pointed - 1)
    Keys.onRightPressed: pointed = Math.min(ticks.length - 1, pointed + 1)

    Accessible.role: Accessible.Graphic
    Accessible.focusable: true
    Accessible.name: ticks.length === 0 ? "" : ticks.length + " mudanças desde " + day(ticks[0].date) + "; " + (fresh === 1 ? "1 nova" : fresh + " novas")
    Accessible.description: pointed < 0 ? "" : ticks[pointed].title + ", " + ticks[pointed].kind + ", " + day(ticks[pointed].date)

    Rectangle {
        y: 21
        width: (tide.ticks.length + (tide.split ? 1 : 0)) * tide.slot
        height: 1
        color: Theme.lineStrong
    }

    Repeater {
        model: tide.ticks.length
        Rectangle {
            required property int index
            readonly property var tick: tide.ticks[index]
            readonly property int size: tick.docs ? 9 : 18

            width: tick.fresh ? Math.min(4, Math.max(2, tide.slot - 2)) : 2
            height: size
            x: Math.round(tide.place(index) - width / 2)
            y: tick.above ? 21 - size : 22
            color: tick.fresh || tide.pointed === index ? Theme.strong : Theme.lineStrong
        }
    }

    Column {
        visible: tide.split
        x: Math.round((tide.past + 0.5) * tide.slot)
        y: 2
        spacing: 3
        Repeater {
            model: 7
            Rectangle {
                width: 1
                height: 3
                color: Theme.textMuted
            }
        }
    }

    Rectangle {
        anchors { fill: parent; margins: -4 }
        visible: tide.activeFocus
        color: "transparent"
        radius: Theme.radius
        border { width: 2; color: Theme.strong }
    }

    HoverHandler {
        id: mouse
        onPointChanged: {
            let slot = Math.floor(point.position.x / tide.slot);
            if (tide.split && slot === tide.past)
                slot = -1;
            else if (tide.split && slot > tide.past)
                slot -= 1;
            tide.pointed = slot >= 0 && slot < tide.ticks.length ? slot : -1;
        }
        onHoveredChanged: if (!hovered) tide.pointed = -1
    }

    T.ToolTip {
        id: tip
        readonly property var tick: tide.pointed >= 0 ? tide.ticks[tide.pointed] : null

        visible: tick !== null
        // Fica abaixo da linha e nunca sai do painel.
        x: Math.max(0, Math.min(tide.width - width, tide.pointed < 0 ? 0 : tide.place(tide.pointed) - width / 2))
        y: tide.height + 4
        width: Math.min(tide.width, Math.max(title.implicitWidth, date.implicitWidth, others.implicitWidth) + 20)
        height: words.implicitHeight + 16
        padding: 0

        contentItem: Item {
            Column {
                id: words
                anchors { fill: parent; margins: 8; leftMargin: 10; rightMargin: 10 }
                PlainText {
                    id: title
                    width: parent.width
                    text: tip.tick?.title ?? ""
                }
                PlainText {
                    id: date
                    width: parent.width
                    text: tip.tick ? tip.tick.kind + " · " + tide.day(tip.tick.date) : ""
                    color: Theme.textMuted
                    font.pointSize: Theme.sizeSmall
                }
                PlainText {
                    id: others
                    width: parent.width
                    visible: text !== ""
                    text: tip.tick ? tide.around(tide.pointed) : ""
                    color: Theme.textMuted
                    font.pointSize: Theme.sizeSmall
                }
            }
        }
        background: Rectangle {
            color: Theme.raised
            radius: Theme.radius
            border.color: Theme.lineStrong
        }
    }
}
