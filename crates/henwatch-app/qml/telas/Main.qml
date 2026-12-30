import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import QtQuick.Window
import io.github.fabiogomes95.henwatch

Window {
    id: window

    readonly property var view: JSON.parse(watcher.screen)
    readonly property bool empty: view.projects.length === 0
    // Algum arquivo do app não abriu: não há lista nem configurações para mostrar.
    readonly property bool broken: empty && view.problem !== null
    // Vazio é a lista de projetos; os outros são "settings" e "changes".
    property string page: ""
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
            if (window.view.page === "add")
                list.startAdding();
            else
                window.page = window.view.page;
            tick();
            listen();
        }
        onShowRequested: window.showWindow()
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

    Shortcut {
        sequences: [StandardKey.Cancel]
        enabled: window.page !== ""
        onActivated: window.page = ""
    }

    Component {
        id: settingsPage
        SettingsPage {
            screen: window.view
            firmwares: JSON.parse(watcher.firmwares)
            onFirmwareChosen: (firmware) => watcher.setFirmware(firmware)
            onOnlyMineChosen: (on) => watcher.setOnlyMine(on)
            onReadConsoleChosen: (on) => watcher.setReadConsole(on)
            onAddressChosen: (address) => watcher.setConsole(address)
            onSearchRequested: watcher.findConsole()
        }
    }
    Component {
        id: changesPage
        ChangesPage {
            versions: JSON.parse(watcher.changes)
        }
    }
    Component {
        id: emptyPage
        EmptyScreen {
            canAdd: true
            onAddRequested: list.startAdding()
        }
    }
    Component {
        id: detailPage
        Detail {
            // Ao remover o último, a lista esvazia antes de esta tela sair: segura o que tinha.
            property var last: null
            readonly property int index: Math.min(Math.max(list.current, 0), window.view.projects.length - 1)
            project: window.view.projects[index] ?? last
            onProjectChanged: last = project
            onRemoveRequested: {
                const next = Math.min(index, window.view.projects.length - 2);
                watcher.removeProject(project.repo);
                if (next >= 0)
                    list.show(Math.min(next, window.view.projects.length - 1));
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        TopBar {
            Layout.fillWidth: true
            visible: !window.broken
            page: window.page
            onSettingsRequested: window.page = window.page === "settings" ? "" : "settings"
            screen: window.view
            onCheckRequested: watcher.checkNow()
            onSeenRequested: watcher.markSeen()
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: !window.broken
            spacing: 0

            ProjectList {
                id: list
                Layout.preferredWidth: Theme.list
                Layout.fillHeight: true
                screen: window.view
                detached: window.page !== ""
                onPicked: window.page = ""
                onAddRequested: (address) => watcher.addProject(address)
            }
            Loader {
                Layout.fillWidth: true
                Layout.fillHeight: true
                sourceComponent: window.page === "settings" ? settingsPage : window.page === "changes" ? changesPage : window.empty ? emptyPage : detailPage
            }
        }

        EmptyScreen {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: window.broken
            message: window.view.problem ?? ""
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
                anchors { left: parent.left; right: version.left; leftMargin: 16; rightMargin: 8; verticalCenter: parent.verticalCenter }
                text: window.view.checking ? "Verificando" : window.view.sample ? "Dados de exemplo" : window.view.problem ?? window.checkedText(window.view.checkedAt)
                color: window.view.problem !== null && !window.view.checking ? Theme.danger : Theme.textMuted
                font.pointSize: Theme.sizeSmall
                elide: Text.ElideRight
                wrapMode: Text.NoWrap
            }
            T.AbstractButton {
                id: version
                anchors { right: parent.right; rightMargin: 8; top: parent.top; topMargin: 1; bottom: parent.bottom }
                implicitWidth: contentItem.implicitWidth + 16
                leftPadding: 8
                rightPadding: 8
                hoverEnabled: true
                visible: !window.broken
                text: "Versão " + watcher.version
                Accessible.name: text + ", ver as mudanças"
                onClicked: window.page = window.page === "changes" ? "" : "changes"
                contentItem: PlainText {
                    text: version.text
                    color: version.hovered || window.page === "changes" ? Theme.text : Theme.textMuted
                    font { pointSize: Theme.sizeSmall; underline: version.hovered }
                    verticalAlignment: Text.AlignVCenter
                    wrapMode: Text.NoWrap
                }
                background: Rectangle {
                    color: "transparent"
                    radius: Theme.radius
                    border { width: version.visualFocus ? 2 : 0; color: Theme.strong }
                }
            }
        }
    }
}
