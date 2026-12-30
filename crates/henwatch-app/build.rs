use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    // O tema precisa de uma pasta só dele: ao lado de quem usa, o QML o acharia como tipo comum, e não como único.
    let module =
        QmlModule::new("io.github.fabiogomes95.henwatch").qml_file(QmlFile::from("qml/tema/Theme.qml").singleton(true)).qml_files([
            "qml/telas/Main.qml",
            "qml/telas/TopBar.qml",
            "qml/telas/ProjectList.qml",
            "qml/telas/Detail.qml",
            "qml/telas/SettingsPage.qml",
            "qml/telas/ChangesPage.qml",
            "qml/telas/AddProject.qml",
            "qml/componentes/FocusRing.qml",
            "qml/componentes/FocusFlickable.qml",
            "qml/componentes/HistoryRow.qml",
            "qml/componentes/LineIcon.qml",
            "qml/componentes/MoreMenu.qml",
            "qml/componentes/Choice.qml",
            "qml/componentes/Field.qml",
            "qml/componentes/Toggle.qml",
            "qml/componentes/Tide.qml",
            "qml/componentes/StateIcon.qml",
            "qml/componentes/ActionButton.qml",
            "qml/componentes/PlainText.qml",
            "qml/telas/EmptyScreen.qml",
            "qml/componentes/ThinScrollBar.qml",
            "qml/componentes/Tray.qml",
        ]);
    CxxQtBuilder::new_qml_module(module)
        // O macOS exige; nos outros não muda nada.
        .qt_module("Network")
        // A bandeja nativa (Qt.labs.platform) pede o módulo Widgets.
        .qt_module("Widgets")
        .include_dir("include")
        .qrc("qml/icones/icones.qrc")
        .files(["src/bridge.rs"])
        .build();
    println!("cargo::rerun-if-changed=../../CHANGELOG.md");
    println!("cargo::rerun-if-changed=include/system_font.h");
    println!("cargo::rerun-if-changed=include/window_icon.h");
}
