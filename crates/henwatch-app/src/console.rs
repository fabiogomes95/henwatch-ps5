//! O console na tela: a última leitura e o que está em andamento.
use crate::view::{Known, Screen};
use henwatch_core::{Answer, Asset, Console, Firmware, Reading, Repo, Result, Settings, Stored, is_readable, newer_than};
use serde::Serialize;
use std::{net::Ipv4Addr, path::PathBuf};

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsoleView {
    pub on: bool,
    pub address: String,
    /// Procurando na rede ou lendo.
    pub busy: Option<&'static str>,
    pub read_at: Option<u64>,
    /// Firmware que o próprio console informou.
    pub firmware: String,
    /// O que precisa ser corrigido: endereço errado, busca sem resultado.
    pub problem: Option<String>,
    /// O que a última leitura não conseguiu. Console desligado é normal, não é erro.
    pub hint: Option<String>,
}

/// O que há do projeto no console.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InConsole {
    pub text: String,
    /// A versão mais nova no GitHub, se o console tem uma anterior.
    pub newer: Option<String>,
    /// Quando foi lido, se a última tentativa não conseguiu.
    pub since: Option<u64>,
}

#[derive(Default)]
pub struct Desk {
    path: Option<PathBuf>,
    pub reading: Reading,
    reader: Console,
    busy: Option<&'static str>,
    problem: Option<String>,
    /// As versões vieram da última tentativa, e não de uma anterior.
    current: bool,
    tried: bool,
    /// Por que o console não respondeu na última tentativa.
    silent: Option<String>,
}

/// Uma leitura para fazer fora da linha da janela.
pub struct Job {
    reader: Console,
    host: Ipv4Addr,
    wanted: Vec<(Repo, Vec<Asset>)>,
}

pub struct Done {
    reader: Console,
    host: Ipv4Addr,
    answer: Result<Answer>,
}

impl Job {
    /// Demora: conversa com o console.
    pub fn run(mut self) -> Done {
        let answer = self.reader.read(self.host, &self.wanted);
        Done { reader: self.reader, host: self.host, answer }
    }
}

impl Desk {
    pub fn open(path: PathBuf) -> Self {
        Self { reading: Reading::load(&path), path: Some(path), ..Self::default() }
    }

    pub fn start_search(&mut self) -> bool {
        let free = self.busy.is_none();
        if free {
            self.busy = Some("Procurando na rede");
            self.problem = None;
        }
        free
    }

    pub fn stop(&mut self, problem: Option<String>) {
        self.busy = None;
        self.problem = problem;
    }

    /// Outro endereço pode ser outro console: o que se sabia não vale mais.
    pub fn forget(&mut self) {
        self.reading = Reading::default();
        self.problem = None;
        self.tried = false;
        self.silent = None;
        self.save();
    }

    pub fn start(&mut self, settings: &Settings, known: &[Known]) -> Option<Job> {
        let host = settings.console.filter(|_| settings.read_console && self.busy.is_none())?;
        self.busy = Some("Lendo o console");
        let assets = |k: &Known| k.report.as_ref().map(|r| r.assets.clone()).unwrap_or_default();
        let wanted = known.iter().filter(|k| is_readable(&k.project.repo)).map(|k| (k.project.repo.clone(), assets(k))).collect();
        Some(Job { reader: self.reader.clone(), host, wanted })
    }

    /// Devolve o firmware lido. O que chegou de um endereço que já foi trocado não vale.
    pub fn finish(&mut self, done: Done, settings: &Settings, now: u64) -> Option<Firmware> {
        self.busy = None;
        self.reader = done.reader;
        if !settings.read_console || settings.console != Some(done.host) {
            return None;
        }
        self.tried = true;
        self.problem = None;
        self.silent = None;
        match done.answer {
            Ok(answer) => {
                self.current = answer.open;
                self.reading.update(&answer, now);
                self.save();
                answer.firmware
            }
            Err(e) => {
                self.current = false;
                self.silent = Some(e.to_string());
                None
            }
        }
    }

    /// Para os exemplos: como se a leitura tivesse acabado de dar certo.
    pub fn simulate(&mut self) {
        self.tried = true;
        self.current = true;
    }

    fn save(&mut self) {
        if let Some(path) = &self.path
            && let Err(e) = self.reading.save(path)
        {
            self.problem = Some(e.to_string());
        }
    }

    /// Completa a tela. As linhas estão na mesma ordem de `known`.
    pub fn show(&self, screen: &mut Screen, known: &[Known], settings: &Settings) {
        screen.console = ConsoleView {
            on: settings.read_console,
            address: settings.console.map(|ip| ip.to_string()).unwrap_or_default(),
            busy: self.busy,
            read_at: self.reading.read_at,
            firmware: self.reading.firmware.map(|f| f.to_string()).unwrap_or_default(),
            problem: self.problem.clone(),
            hint: self
                .silent
                .clone()
                .or_else(|| (self.tried && !self.current).then(|| "Para ler as versões guardadas, abra o FTP no PS5.".into())),
        };
        if settings.read_console {
            for (row, known) in screen.projects.iter_mut().zip(known) {
                row.console = self.stored(known);
            }
        }
    }

    fn stored(&self, known: &Known) -> Option<InConsole> {
        let assets = known.report.as_ref().map(|r| r.assets.as_slice()).unwrap_or_default();
        let (text, newer) = match self.reading.stored(&known.project.repo)? {
            Stored::Version(version) => (version.clone(), newer_than(assets, version).map(Into::into)),
            Stored::Unknown => ("versão não reconhecida".into(), None),
            Stored::Missing => ("não encontrado".into(), None),
        };
        Some(InConsole { text, newer, since: self.reading.stored_at.filter(|_| !self.current) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use henwatch_core::Error;

    #[test]
    fn console_desligado_nao_e_erro_e_mantem_a_leitura() {
        let mut settings = Settings::default();
        settings.read_console = true;
        settings.console = Some(Ipv4Addr::new(192, 168, 0, 10));
        let mut desk = Desk::default();
        let done = |answer| Done { reader: Console::default(), host: Ipv4Addr::new(192, 168, 0, 10), answer };
        let firmware = "14.42".parse().ok();
        assert_eq!(desk.finish(done(Ok(Answer { firmware, open: true, ..Answer::default() })), &settings, 10), firmware);
        assert_eq!(desk.finish(done(Err(Error::ConsoleSilent)), &settings, 20), None);
        let mut screen = crate::view::screen(&[], &settings, false);
        desk.show(&mut screen, &[], &settings);
        assert_eq!((screen.console.problem, screen.console.read_at, screen.console.firmware.as_str()), (None, Some(10), "14.42"));
        assert!(screen.console.hint.is_some());
        // Resposta de um endereço que já foi trocado não vale.
        settings.console = Some(Ipv4Addr::new(192, 168, 0, 11));
        assert_eq!(desk.finish(done(Ok(Answer { firmware, ..Answer::default() })), &settings, 30), None);
        assert_eq!(desk.reading.read_at, Some(10));
    }
}
