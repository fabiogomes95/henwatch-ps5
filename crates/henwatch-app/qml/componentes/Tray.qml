// Ícone na bandeja do sistema e as notificações. Usa a integração nativa (no KDE, o
// StatusNotifierItem), por isso o app liga o módulo Widgets do Qt.
import QtQuick
import Qt.labs.platform as Platform
import io.github.fabiogomes95.henwatch

Platform.SystemTrayIcon {
    id: tray

    // O que a tela mostra, para o ícone saber se há novidade.
    property var screen: null

    signal openRequested
    signal checkRequested
    signal quitRequested

    visible: true
    tooltip: "HENwatch"
    icon.source: screen && screen.news > 0 ? "qrc:/henwatch/alert.svg" : "qrc:/henwatch/idle.svg"

    onActivated: (reason) => {
        if (reason === Platform.SystemTrayIcon.Trigger || reason === Platform.SystemTrayIcon.DoubleClick)
            tray.openRequested();
    }
    onMessageClicked: tray.openRequested()

    menu: Platform.Menu {
        Platform.MenuItem {
            text: "Abrir HENwatch"
            onTriggered: tray.openRequested()
        }
        Platform.MenuItem {
            text: "Verificar agora"
            onTriggered: tray.checkRequested()
        }
        Platform.MenuSeparator {}
        Platform.MenuItem {
            text: "Sair"
            onTriggered: tray.quitRequested()
        }
    }

    // Só notifica se a bandeja existir de verdade.
    function notify(title, body) {
        if (available)
            showMessage(title, body);
    }
}
