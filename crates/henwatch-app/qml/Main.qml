import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import io.github.fabiogomes95.henwatch

Window {
    id: window

    readonly property var view: JSON.parse(watcher.screen)
    readonly property bool empty: view.projects.length === 0

    width: 960
    height: 640
    minimumWidth: 720
    minimumHeight: 480
    visible: true
    title: "HENwatch"
    color: Theme.bg

    Watcher {
        id: watcher
        Component.onCompleted: Theme.mono = monoFamily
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
                text: window.view.checking ? "Verificando" : window.view.status
                color: Theme.textMuted
                font.pointSize: Theme.sizeSmall
                elide: Text.ElideRight
                wrapMode: Text.NoWrap
            }
        }
    }
}
