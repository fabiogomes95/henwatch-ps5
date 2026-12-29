//! A ponte entre o Rust e o QML: um objeto só, com a tela pronta em JSON.
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("system_font.h");
        #[rust_name = "fixed_font_family"]
        fn fixedFontFamily() -> QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, screen, READ, NOTIFY)]
        #[qproperty(QString, mono_family, cxx_name = "monoFamily", READ, CONSTANT)]
        type Watcher = super::WatcherRust;

        /// Consulta de novo todos os projetos.
        #[qinvokable]
        #[cxx_name = "checkNow"]
        fn check_now(self: Pin<&mut Self>);

        /// Marca como visto o que está na tela.
        #[qinvokable]
        #[cxx_name = "markSeen"]
        fn mark_seen(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Watcher {}
}

use crate::{sample::Sample, view::Screen};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use std::{pin::Pin, time::Duration};

pub struct WatcherRust {
    screen: QString,
    mono_family: QString,
    sample: Sample,
}

impl Default for WatcherRust {
    fn default() -> Self {
        let sample = Sample::from_args(std::env::args());
        Self { screen: json(&sample.screen()), mono_family: qobject::fixed_font_family(), sample }
    }
}

impl qobject::Watcher {
    fn check_now(mut self: Pin<&mut Self>) {
        if self.sample.checking {
            return;
        }
        self.as_mut().rust_mut().sample.checking = true;
        self.as_mut().refresh();
        // Por enquanto só espera. Já é o caminho da consulta de verdade: fora da linha da janela.
        let window = self.qt_thread();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1200));
            // Só falha se a janela já fechou.
            window
                .queue(|mut watcher| {
                    watcher.as_mut().rust_mut().sample.checking = false;
                    watcher.refresh();
                })
                .ok();
        });
    }

    fn mark_seen(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().sample.mark_seen();
        self.refresh();
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let screen = json(&self.sample.screen());
        self.as_mut().rust_mut().screen = screen;
        self.screen_changed();
    }
}

fn json(screen: &Screen) -> QString {
    QString::from(&serde_json::to_string(screen).unwrap_or_default())
}
