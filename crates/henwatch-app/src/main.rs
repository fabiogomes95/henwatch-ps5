//! Janela do HENwatch PS5.
// No Windows, um app de janela não abre o terminal junto.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod bridge;
mod changes;
mod console;
mod live;
mod sample;
mod single;

use henwatch_core::view;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use cxx_qt_lib_extras::QApplication;

fn main() -> std::process::ExitCode {
    // Os exemplos não usam os dados do app. Se a trava falhar, melhor abrir do que não abrir.
    let sample = std::env::args().any(|a| a == "--exemplo");
    let mut door = if sample { None } else { live::data_folder().ok().and_then(|f| single::enter(&f).ok()) };
    match &mut door {
        Some(single::Door::Taken) => {
            eprintln!("O HENwatch já está aberto. A janela dele vai aparecer.");
            return std::process::ExitCode::SUCCESS;
        }
        Some(single::Door::Open(entry)) => {
            *bridge::KNOCKS.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = entry.knocks.take();
        }
        None => {}
    }
    // QApplication (não QGuiApplication): a bandeja nativa precisa do módulo Widgets.
    let mut app = QApplication::new();
    // É por este nome que o Plasma liga a janela ao ícone do menu.
    QGuiApplication::set_desktop_file_name(&QString::from("io.github.fabiogomes95.henwatch"));
    if let Some(mut app) = app.as_mut() {
        app.as_mut().set_application_name(&QString::from("HENwatch"));
        app.as_mut().set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
    }
    bridge::qobject::set_window_icon(&QString::from(":/henwatch/app.svg"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        // Sem a tela não há o que rodar: encerra em vez de ficar aberto e invisível.
        engine.as_mut().on_object_creation_failed(|_, _| std::process::exit(1)).release();
        // Caminho padrão só a partir do Qt 6.5.
        engine.as_mut().add_import_path(&QString::from("qrc:/qt/qml"));
        engine.load(&QUrl::from("qrc:/qt/qml/io/github/fabiogomes95/henwatch/qml/telas/Main.qml"));
    }
    let code = app.as_mut().map_or(1, |app| app.exec());
    std::process::ExitCode::from(u8::try_from(code).unwrap_or(1))
}
