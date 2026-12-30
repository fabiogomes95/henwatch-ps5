//! As cópias dos saves na tela, e a hora de copiar de novo.
use henwatch_core::{Copied, Error, Result, SavedGame, Saves, Settings};
use serde::Serialize;
use std::{net::Ipv4Addr, path::PathBuf};

const EVERY: u64 = 15 * 60;
/// Um jogo gravou bem na hora: não vale esperar tanto.
const SOON: u64 = 2 * 60;

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavesView {
    pub on: bool,
    pub busy: bool,
    pub games: Vec<GameView>,
    pub folder: String,
    /// O que precisa ser corrigido, como falta de espaço.
    pub problem: Option<String>,
    /// O que ficou para depois. Console desligado é normal.
    pub hint: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GameView {
    pub name: String,
    pub at: u64,
    pub copies: String,
}

#[derive(Default)]
pub struct SaveDesk {
    saves: Option<Saves>,
    /// Só os exemplos usam.
    pub sample: Vec<SavedGame>,
    busy: bool,
    next: u64,
    problem: Option<String>,
    hint: Option<String>,
}

/// Uma cópia para fazer fora da linha da janela.
pub struct SaveJob {
    saves: Saves,
    host: Ipv4Addr,
}

pub struct SaveDone {
    saves: Saves,
    copied: Result<Copied>,
}

impl SaveJob {
    /// Demora: baixa os saves do console.
    pub fn run(mut self) -> SaveDone {
        let copied = self.saves.copy(self.host);
        SaveDone { saves: self.saves, copied }
    }
}

impl SaveDesk {
    /// Sem a lista, copiar perderia a conta das cópias antigas: aí só mostra o problema.
    pub fn open(folder: PathBuf, index: PathBuf) -> Self {
        match Saves::open(folder, index) {
            Ok(saves) => Self { saves: Some(saves), ..Self::default() },
            Err(e) => Self { problem: Some(e.to_string()), ..Self::default() },
        }
    }

    /// Na próxima olhada, copia sem esperar.
    pub fn hurry(&mut self) {
        self.next = 0;
    }

    /// Começa uma cópia, se estiver ligada e for hora.
    pub fn start(&mut self, settings: &Settings, now: u64) -> Option<SaveJob> {
        // Com o relógio voltando, a próxima ficaria longe demais.
        let waiting = now < self.next && self.next - now <= EVERY;
        let host = settings.console.filter(|_| settings.read_console && settings.keep_saves && !self.busy && !waiting)?;
        let saves = self.saves.clone()?;
        self.busy = true;
        Some(SaveJob { saves, host })
    }

    pub fn finish(&mut self, done: SaveDone, now: u64) {
        self.busy = false;
        self.saves = Some(done.saves);
        self.next = now + EVERY;
        self.problem = None;
        self.hint = None;
        match done.copied {
            Ok(copied) => {
                if !copied.moved.is_empty() {
                    self.next = now + SOON;
                }
                let moved = names(&copied.moved, "gravou durante a cópia. Tento de novo em alguns minutos.");
                let refused = names(&copied.refused, "não deu para ler.");
                self.hint = moved.into_iter().chain(refused).reduce(|a, b| format!("{a}\n{b}"));
            }
            Err(Error::ConsoleSilent) => self.hint = Some("Para copiar, ligue o PS5 e abra o FTP nele.".into()),
            Err(e) => self.problem = Some(e.to_string()),
        }
    }

    pub fn view(&self, settings: &Settings) -> SavesView {
        let games = self.saves.as_ref().map_or_else(|| self.sample.clone(), Saves::games);
        let copies = |n| if n == 1 { "1 cópia".into() } else { format!("{n} cópias") };
        SavesView {
            on: settings.keep_saves,
            busy: self.busy,
            games: games.into_iter().map(|g| GameView { name: g.name, at: g.at, copies: copies(g.copies) }).collect(),
            folder: self.saves.as_ref().map(|s| s.folder().display().to_string()).unwrap_or_default(),
            problem: self.problem.clone(),
            hint: self.hint.clone(),
        }
    }
}

fn names(all: &[String], what: &str) -> Option<String> {
    (!all.is_empty()).then(|| format!("{}: {what}", all.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copia_so_ligada_e_na_hora() {
        let folder = tempfile::tempdir().unwrap();
        let mut desk = SaveDesk::open(folder.path().join("saves"), folder.path().join("saves.json"));
        let mut settings = Settings::default();
        settings.console = Some(Ipv4Addr::new(192, 168, 0, 10));
        settings.keep_saves = true;
        // Sem a leitura do console, não fala com ele.
        assert!(desk.start(&settings, 1000).is_none());
        settings.read_console = true;
        let job = desk.start(&settings, 1000).unwrap();
        assert!(desk.start(&settings, 1000).is_none() && desk.view(&settings).busy);

        desk.finish(SaveDone { saves: job.saves.clone(), copied: Err(Error::ConsoleSilent) }, 1000);
        assert!(desk.view(&settings).hint.is_some() && desk.view(&settings).problem.is_none());
        assert!(desk.start(&settings, 1000 + EVERY - 1).is_none());
        assert!(desk.start(&settings, 1000 + EVERY).is_some());

        let moved = Copied { moved: vec!["Hades II".into()], ..Copied::default() };
        desk.finish(SaveDone { saves: job.saves, copied: Ok(moved) }, 5000);
        assert!(desk.start(&settings, 5000 + SOON - 1).is_none());
        desk.hurry();
        assert!(desk.start(&settings, 5001).is_some());
    }
}
