//! A ponte entre o Rust e o QML: um objeto só, com a tela pronta em JSON.
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("system_font.h");
        #[rust_name = "fixed_font_family"]
        fn fixedFontFamily() -> QString;

        include!("window_icon.h");
        #[rust_name = "set_window_icon"]
        fn setWindowIcon(path: &QString);
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, screen, READ, NOTIFY)]
        #[qproperty(QString, mono_family, cxx_name = "monoFamily", READ, CONSTANT)]
        #[qproperty(QString, firmwares, READ, CONSTANT)]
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

        /// O firmware do console. Vazio para não informar.
        #[qinvokable]
        #[cxx_name = "setFirmware"]
        fn set_firmware(self: Pin<&mut Self>, firmware: &QString);

        #[qinvokable]
        #[cxx_name = "setOnlyMine"]
        fn set_only_mine(self: Pin<&mut Self>, on: bool);

        /// Procura `dono/projeto`, ou o link dele, e põe na lista.
        #[qinvokable]
        #[cxx_name = "addProject"]
        fn add_project(self: Pin<&mut Self>, raw: &QString);

        #[qinvokable]
        #[cxx_name = "removeProject"]
        fn remove_project(self: Pin<&mut Self>, repo: &QString);

        /// Liga a leitura do console. Desligada, o app não fala com ele.
        #[qinvokable]
        #[cxx_name = "setReadConsole"]
        fn set_read_console(self: Pin<&mut Self>, on: bool);

        #[qinvokable]
        #[cxx_name = "setConsole"]
        fn set_console(self: Pin<&mut Self>, address: &QString);

        /// Procura um PS5 ligado na rede.
        #[qinvokable]
        #[cxx_name = "findConsole"]
        fn find_console(self: Pin<&mut Self>);

        /// Liga a cópia dos saves para este computador.
        #[qinvokable]
        #[cxx_name = "setKeepSaves"]
        fn set_keep_saves(self: Pin<&mut Self>, on: bool);
    }

    impl cxx_qt::Threading for Watcher {}
}

use crate::{live::Live, sample::Sample, view::Screen};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use henwatch_core::Firmware;
use std::{pin::Pin, time::Duration};

pub struct WatcherRust {
    screen: QString,
    mono_family: QString,
    /// As versões para escolher, em JSON, da mais nova à mais antiga.
    firmwares: QString,
    data: Data,
}

/// O GitHub, ou os exemplos de `--exemplo`.
enum Data {
    Live(Box<Live>),
    Sample(Box<Sample>),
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
        let data =
            Sample::from_args(std::env::args()).map_or_else(|| Data::Live(Box::new(Live::open())), |sample| Data::Sample(Box::new(sample)));
        let firmwares: Vec<String> = Firmware::known().map(|f| f.to_string()).collect();
        Self { screen: json(&data.screen()), mono_family: qobject::fixed_font_family(), firmwares: json(&firmwares), data }
    }
}

impl qobject::Watcher {
    fn check_now(mut self: Pin<&mut Self>) {
        if let Data::Live(live) = &mut self.as_mut().rust_mut().data {
            live.hurry_saves();
        }
        self.as_mut().save_games();
        self.check_projects();
    }

    fn check_projects(mut self: Pin<&mut Self>) {
        // O `queue` só falha se a janela já fechou, e aí não há o que atualizar.
        let window = self.qt_thread();
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => {
                let Some((worker, projects)) = live.start() else { return };
                std::thread::spawn(move || {
                    let answer = worker.check(&projects);
                    window
                        .queue(move |mut watcher| {
                            if let Data::Live(live) = &mut watcher.as_mut().rust_mut().data {
                                live.finish(answer);
                            }
                            // Depois do GitHub, porque é com ele que a leitura compara.
                            watcher.read_console();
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

    fn tick(mut self: Pin<&mut Self>) {
        if matches!(&self.data, Data::Live(live) if live.is_time()) {
            self.as_mut().check_projects();
        }
        self.save_games();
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

    fn set_firmware(mut self: Pin<&mut Self>, firmware: &QString) {
        let firmware = firmware.to_string().parse().ok();
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => live.set_firmware(firmware),
            Data::Sample(sample) => sample.set_firmware(firmware),
        }
        self.refresh();
    }

    fn set_only_mine(mut self: Pin<&mut Self>, on: bool) {
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => live.set_only_mine(on),
            Data::Sample(sample) => sample.set_only_mine(on),
        }
        self.refresh();
    }

    fn add_project(mut self: Pin<&mut Self>, raw: &QString) {
        let window = self.qt_thread();
        let raw = raw.to_string();
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => {
                if let Some((worker, repo)) = live.start_add(&raw) {
                    std::thread::spawn(move || {
                        let found = worker.add(&repo);
                        window
                            .queue(move |mut watcher| {
                                if let Data::Live(live) = &mut watcher.as_mut().rust_mut().data {
                                    live.finish_add(found);
                                }
                                watcher.refresh();
                            })
                            .ok();
                    });
                }
            }
            Data::Sample(sample) => {
                if let Some(repo) = sample.start_add(&raw) {
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(1200));
                        window
                            .queue(move |mut watcher| {
                                if let Data::Sample(sample) = &mut watcher.as_mut().rust_mut().data {
                                    sample.finish_add(repo);
                                }
                                watcher.refresh();
                            })
                            .ok();
                    });
                }
            }
        }
        self.refresh();
    }

    fn remove_project(mut self: Pin<&mut Self>, repo: &QString) {
        // Veio da própria tela, então sempre é um repositório.
        let Ok(repo) = repo.to_string().parse() else { return };
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => live.remove(&repo),
            Data::Sample(sample) => sample.remove(&repo),
        }
        self.refresh();
    }

    fn set_read_console(mut self: Pin<&mut Self>, on: bool) {
        let search = match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => {
                live.set_read_console(on);
                on && live.screen().console.address.is_empty()
            }
            Data::Sample(sample) => {
                sample.set_read_console(on);
                false
            }
        };
        if search {
            self.find_console();
        } else {
            self.read_console();
        }
    }

    fn set_console(mut self: Pin<&mut Self>, address: &QString) {
        let address = address.to_string();
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => live.set_console(&address),
            Data::Sample(sample) => sample.set_console(&address),
        }
        self.read_console();
    }

    fn find_console(mut self: Pin<&mut Self>) {
        let window = self.qt_thread();
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => {
                if live.start_search() {
                    std::thread::spawn(move || {
                        let found = henwatch_core::find_console();
                        window
                            .queue(move |mut watcher| {
                                if let Data::Live(live) = &mut watcher.as_mut().rust_mut().data {
                                    live.finish_search(found);
                                }
                                watcher.read_console();
                            })
                            .ok();
                    });
                }
            }
            Data::Sample(sample) => sample.search(),
        }
        self.refresh();
    }

    fn set_keep_saves(mut self: Pin<&mut Self>, on: bool) {
        match &mut self.as_mut().rust_mut().data {
            Data::Live(live) => live.set_keep_saves(on),
            Data::Sample(sample) => sample.set_keep_saves(on),
        }
        self.as_mut().save_games();
        self.refresh();
    }

    /// Copia os saves, se estiver ligado e for hora.
    fn save_games(mut self: Pin<&mut Self>) {
        let window = self.qt_thread();
        let Data::Live(live) = &mut self.as_mut().rust_mut().data else { return };
        let Some(job) = live.start_saving() else { return };
        std::thread::spawn(move || {
            let done = job.run();
            window
                .queue(move |mut watcher| {
                    if let Data::Live(live) = &mut watcher.as_mut().rust_mut().data {
                        live.finish_saving(done);
                    }
                    watcher.refresh();
                })
                .ok();
        });
        self.refresh();
    }

    /// Lê o console, se estiver ligado e não houver outra leitura em andamento.
    fn read_console(mut self: Pin<&mut Self>) {
        let window = self.qt_thread();
        if let Data::Live(live) = &mut self.as_mut().rust_mut().data
            && let Some(job) = live.start_reading()
        {
            std::thread::spawn(move || {
                let done = job.run();
                window
                    .queue(move |mut watcher| {
                        if let Data::Live(live) = &mut watcher.as_mut().rust_mut().data {
                            live.finish_reading(done);
                        }
                        watcher.refresh();
                    })
                    .ok();
            });
        }
        self.refresh();
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let screen = json(&self.data.screen());
        self.as_mut().rust_mut().screen = screen;
        self.screen_changed();
    }
}

fn json(value: &impl serde::Serialize) -> QString {
    QString::from(&serde_json::to_string(value).unwrap_or_default())
}
