// Área que rola e, pelo teclado, traz para a vista o controle em foco.
import QtQuick
import QtQuick.Window
import io.github.fabiogomes95.henwatch

Flickable {
    id: scroll

    readonly property Item focused: Window.activeFocusItem
    property Item target: null

    onFocusedChanged: {
        let owner = focused;
        while (owner && owner !== contentItem)
            owner = owner.parent;
        if (owner) {
            target = focused;
            settle.restart();
        }
    }

    boundsBehavior: Flickable.StopAtBounds
    clip: true

    // Um aviso que aparece muda a altura do que está em volta: espera a tela se arrumar.
    Timer {
        id: settle
        interval: 50
        onTriggered: {
            if (!scroll.target)
                return;
            const top = scroll.target.mapToItem(scroll.contentItem, 0, 0).y;
            const end = top + scroll.target.height;
            const room = 24;
            if (top - room < scroll.contentY)
                scroll.contentY = Math.max(0, top - room);
            else if (end + room > scroll.contentY + scroll.height)
                scroll.contentY = Math.min(scroll.contentHeight - scroll.height, end + room - scroll.height);
            scroll.target = null;
        }
    }
}
