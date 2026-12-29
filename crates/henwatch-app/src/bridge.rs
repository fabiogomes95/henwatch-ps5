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

        /// Consulta se já for hora. A janela chama de tempos em tempos.
        #[qinvokable]
        fn tick(self: Pin<&mut Self>);

        /// Marca como visto o que está na tela.
        #[qinvokable]
        #[cxx_name = "markSeen"]
        fn mark_seen(self: Pin<&mut Self>);

        /// Confirma que a notificação de novidades já saiu.
        #[qinvokable]
        fn notified(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Watcher {}
}

use crate::{live::Live, sample::Sample, view::Screen};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use std::{pin::Pin, time::Duration};

pub struct WatcherRust {
    screen: QString,
    mono_family: QString,
    data: Data,
}

/// O GitHub, ou os exemplos de `--exemplo`.
enum Data {
    Live(Box<Live>),
    Sample(Sample),
}

impl Data {
    fn screen(&self) -> Screen {
        match self {
            Self::Live(live) => live.screen(),
            Self::Sample(sample) => sample.screen(),
        }
    }
}

impl Default for WatcherRust {
    fn default() -> Self {
        let data = Sample::from_args(std::env::args()).map_or_else(|| Data::Live(Box::new(Live::open())), Data::Sample);
        Self { screen: json(&data.screen()), mono_family: qobject::fixed_font_family(), data }
    }
}

impl qobject::Watcher {
    fn check_now(mut self: Pin<&mut Self>) {
        // O `queue` só falha se a janela já fechou, e aí não há o que atualizar.
        let window = self.qt_thread();
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => {
                let Some(worker) = live.start() else { return };
                std::thread::spawn(move || {
                    let answer = worker.check();
                    window
                        .queue(move |mut watcher| {
                            if let Data::Live(live) = &mut watcher.as_mut().rust_mut().data {
                                live.finish(answer);
                            }
                            watcher.refresh();
                        })
                        .ok();
                });
            }
            Data::Sample(sample) if sample.checking => return,
            Data::Sample(sample) => {
                sample.checking = true;
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(1200));
                    window
                        .queue(|mut watcher| {
                            if let Data::Sample(sample) = &mut watcher.as_mut().rust_mut().data {
                                sample.checking = false;
                            }
                            watcher.refresh();
                        })
                        .ok();
                });
            }
        }
        self.refresh();
    }

    fn tick(self: Pin<&mut Self>) {
        if matches!(&self.data, Data::Live(live) if live.is_time()) {
            self.check_now();
        }
    }

    fn mark_seen(mut self: Pin<&mut Self>) {
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => live.mark_seen(),
            Data::Sample(sample) => sample.mark_seen(),
        }
        self.refresh();
    }

    fn notified(mut self: Pin<&mut Self>) {
        if let Data::Live(live) = &mut self.as_mut().rust_mut().data {
            live.notified();
        }
        self.refresh();
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let screen = json(&self.data.screen());
        self.as_mut().rust_mut().screen = screen;
        self.screen_changed();
    }
}

fn json(screen: &Screen) -> QString {
    QString::from(&serde_json::to_string(screen).unwrap_or_default())
}
