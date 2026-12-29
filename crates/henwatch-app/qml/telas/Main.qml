import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import io.github.fabiogomes95.henwatch

Window {
    id: window

    readonly property var view: JSON.parse(watcher.screen)
    readonly property bool empty: view.projects.length === 0
    // Mostra o aviso da bandeja uma vez por sessão, no primeiro fechamento.
    property bool hintShown: false

    function showWindow() {
        window.show();
        window.raise();
        window.requestActivate();
    }

    // "Verificado às 17:20", ou com o dia se não foi hoje.
    function checkedText(seconds) {
        if (seconds === null)
            return "Ainda não verificado";
        const when = new Date(seconds * 1000);
        const locale = Qt.locale("pt_BR");
        const hour = when.toLocaleTimeString(locale, "HH:mm");
        return when.toDateString() === new Date().toDateString() ? "Verificado às " + hour : "Verificado em " + when.toLocaleDateString(locale, "d 'de' MMMM") + ", às " + hour;
    }

    width: 960
    height: 640
    minimumWidth: 720
    minimumHeight: 480
    visible: true
    title: "HENwatch"
    color: Theme.bg

    // Fechar a janela não fecha o app: ele continua na bandeja verificando.
    onClosing: (close) => {
        if (tray.available) {
            close.accepted = false;
            window.hide();
            if (!window.hintShown) {
                window.hintShown = true;
                tray.notify("HENwatch", "Continua rodando na bandeja. Para sair, use o menu do ícone.");
            }
        }
    }

    // Quando chega novidade, avisa pelo sistema (se a janela não estiver em foco) e confirma.
    onViewChanged: {
        const note = window.view.notification;
        if (note) {
            if (!window.active)
                tray.notify(note.title, note.body);
            watcher.notified();
        }
    }

    Watcher {
        id: watcher
        Component.onCompleted: {
            Theme.mono = monoFamily;
            tick();
        }
    }

    Tray {
        id: tray
        screen: window.view
        onOpenRequested: window.showWindow()
        onCheckRequested: watcher.checkNow()
        onQuitRequested: Qt.quit()
    }

    // O Rust decide se já é hora. Olhar a cada meio minuto também resolve quando o PC volta da suspensão.
    Timer {
        interval: 30000
        repeat: true
        running: true
        onTriggered: watcher.tick()
    }

    Shortcut {
        sequences: [StandardKey.Refresh]
        onActivated: watcher.checkNow()
    }
    Shortcut {
        sequences: [StandardKey.Quit]
        onActivated: Qt.quit()
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        TopBar {
            Layout.fillWidth: true
            visible: !window.empty
            screen: window.view
            onCheckRequested: watcher.checkNow()
            onSeenRequested: watcher.markSeen()
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: !window.empty
            spacing: 0

            ProjectList {
                id: list
                Layout.preferredWidth: Theme.list
                Layout.fillHeight: true
                projects: window.view.projects
            }
            Loader {
                Layout.fillWidth: true
                Layout.fillHeight: true
                active: list.current >= 0 && list.current < window.view.projects.length
                sourceComponent: Detail {
                    project: window.view.projects[Math.min(Math.max(list.current, 0), window.view.projects.length - 1)]
                }
            }
        }

        EmptyScreen {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: window.empty
            message: window.view.problem ?? "Nenhum projeto acompanhado."
        }

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: Math.max(Theme.statusBar, status.implicitHeight + 8)
            color: Theme.surface
            Rectangle {
                width: parent.width
                height: 1
                color: Theme.line
            }
            PlainText {
                id: status
                anchors { left: parent.left; right: parent.right; leftMargin: 16; rightMargin: 16; verticalCenter: parent.verticalCenter }
                text: window.view.checking ? "Verificando" : window.view.sample ? "Dados de exemplo" : window.empty ? "" : window.view.problem ?? window.checkedText(window.view.checkedAt)
                color: window.view.problem !== null && !window.view.checking ? Theme.danger : Theme.textMuted
                font.pointSize: Theme.sizeSmall
                elide: Text.ElideRight
                wrapMode: Text.NoWrap
            }
        }
    }
}
