use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    // O tema fica numa pasta à parte: na mesma pasta, o QML o acharia como tipo comum, e não como único.
    let module =
        QmlModule::new("io.github.fabiogomes95.henwatch").qml_file(QmlFile::from("qml/theme/Theme.qml").singleton(true)).qml_files([
            "qml/Main.qml",
            "qml/TopBar.qml",
            "qml/ProjectList.qml",
            "qml/Detail.qml",
            "qml/Tide.qml",
            "qml/StateIcon.qml",
            "qml/ActionButton.qml",
            "qml/PlainText.qml",
            "qml/EmptyScreen.qml",
            "qml/ThinScrollBar.qml",
        ]);
    CxxQtBuilder::new_qml_module(module)
        // O macOS exige; nos outros não muda nada.
        .qt_module("Network")
        .include_dir("include")
        .files(["src/bridge.rs"])
        .build();
    println!("cargo::rerun-if-changed=include/system_font.h");
}
