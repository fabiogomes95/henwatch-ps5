//! Os dados de verdade: o `Monitor` do núcleo e o que ele já respondeu.
use crate::view::{self, Known, Note, Screen};
use henwatch_core::{Checked, Error, GitHub, Http, Monitor, Project, Report, Result, default_projects};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

/// Além disso, o relógio do sistema andou para trás, e esperar não faz sentido.
const TOO_FAR: u64 = 2 * 60 * 60;

/// Uma notificação pronta e os resultados a confirmar depois que ela sair.
struct Pending {
    note: (String, String),
    checked: Vec<Checked>,
}

pub struct Live {
    /// Vazio se o arquivo com o que já foi visto não abriu.
    worker: Option<Worker>,
    known: Vec<Known>,
    pub checking: bool,
    checked_at: Option<u64>,
    next_check: u64,
    problem: Option<String>,
    /// Novidades que ainda não viraram notificação na tela.
    pending: Option<Pending>,
}

/// A parte que trabalha fora da linha da janela.
#[derive(Clone)]
pub struct Worker {
    monitor: Arc<Mutex<Monitor<Http>>>,
    projects: Vec<Project>,
}

/// O que volta de uma verificação.
pub struct Answer {
    checked: Result<Vec<Checked>>,
    checked_at: Option<u64>,
    next_check: u64,
}

impl Live {
    pub fn open() -> Self {
        let monitor = state_path().and_then(|path| Monitor::open(GitHub::new(None), path));
        let mut live = Self { worker: None, known: vec![], checking: false, checked_at: None, next_check: 0, problem: None, pending: None };
        match monitor {
            Ok(monitor) => {
                let projects = default_projects();
                live.checked_at = monitor.checked_at();
                live.known = projects
                    .iter()
                    .map(|project| Known {
                        project: project.clone(),
                        report: None,
                        failure: None,
                        past: vec![],
                        current: monitor.entry(&project.repo).map(|e| e.label.clone()).unwrap_or_default(),
                    })
                    .collect();
                live.worker = Some(Worker { monitor: Arc::new(Mutex::new(monitor)), projects });
            }
            Err(e) => live.problem = Some(e.to_string()),
        }
        live
    }

    pub fn screen(&self) -> Screen {
        let notification = self.pending.as_ref().map(|p| Note { title: p.note.0.clone(), body: p.note.1.clone() });
        Screen { checked_at: self.checked_at, problem: self.problem.clone(), notification, ..view::screen(&self.known, self.checking) }
    }

    /// Confirma que a notificação já saiu, para não avisar de novo o mesmo.
    pub fn notified(&mut self) {
        let Some(pending) = self.pending.take() else { return };
        let Some(worker) = self.worker.clone() else { return };
        let mut monitor = worker.lock();
        for checked in &pending.checked {
            if let Err(e) = monitor.confirm_notified(checked) {
                self.problem = Some(e.to_string());
            }
        }
    }

    pub fn is_time(&self) -> bool {
        let now = now();
        now >= self.next_check || self.next_check - now > TOO_FAR
    }

    /// Começa uma verificação, se der. Quem chama leva o trabalho para outra linha.
    pub fn start(&mut self) -> Option<Worker> {
        if self.checking {
            return None;
        }
        let worker = self.worker.clone()?;
        self.checking = true;
        Some(worker)
    }

    pub fn finish(&mut self, answer: Answer) {
        self.checking = false;
        self.checked_at = answer.checked_at;
        self.next_check = answer.next_check;
        match answer.checked {
            Ok(all) => {
                self.problem = None;
                for (known, checked) in self.known.iter_mut().zip(&all) {
                    update(known, checked);
                }
                self.pending = notification(&all).map(|note| Pending { note, checked: all });
            }
            Err(e) => self.problem = Some(e.to_string()),
        }
    }

    pub fn mark_seen(&mut self) {
        // O que estava para notificar já vai ser visto.
        self.pending = None;
        // Durante uma verificação o Monitor está ocupado, e esperar travaria a janela.
        let Some(worker) = self.worker.clone().filter(|_| !self.checking) else { return };
        let mut monitor = worker.lock();
        self.problem = None;
        for known in &mut self.known {
            let Some(report) = known.report.as_ref().filter(|r| r.rewritten || !r.changes.is_empty()) else { continue };
            match monitor.mark_seen(&known.project, report) {
                Ok(()) => known.see(),
                Err(e) => self.problem = Some(e.to_string()),
            }
        }
    }
}

impl Worker {
    fn lock(&self) -> MutexGuard<'_, Monitor<Http>> {
        self.monitor.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Demora: consulta o GitHub.
    pub fn check(&self) -> Answer {
        let mut monitor = self.lock();
        let checked = monitor.check(&self.projects, now());
        Answer { checked, checked_at: monitor.checked_at(), next_check: monitor.next_check() }
    }
}

fn update(known: &mut Known, checked: &Checked) {
    match &checked.result {
        Ok(report) => {
            known.failure = None;
            // Sem novidade, o ponto visto e o atual são o mesmo.
            if is_quiet(report) {
                known.current.clone_from(&report.label);
            }
            known.report = Some(report.clone());
            known.past.clone_from(&checked.past);
        }
        // O que já estava na tela continua.
        Err(e) => known.failure = Some(e.to_string()),
    }
}

/// Monta a notificação a partir do que chegou. `None` se não há nada a avisar.
fn notification(all: &[Checked]) -> Option<(String, String)> {
    let mut parts = vec![];
    for checked in all {
        let rewritten = matches!(&checked.result, Ok(r) if r.rewritten);
        let phrase = match (checked.fresh.len(), rewritten) {
            (0, false) => continue,
            (0, true) => "histórico reescrito".to_owned(),
            (1, _) => "1 novidade".to_owned(),
            (n, _) => format!("{n} novidades"),
        };
        parts.push(format!("{}: {phrase}", checked.project.name));
    }
    (!parts.is_empty()).then(|| ("HENwatch".to_owned(), parts.join("; ")))
}

fn is_quiet(report: &Report) -> bool {
    report.changes.is_empty() && !report.rewritten
}

/// `~/.local/share/henwatch/estado.json` no Linux e `%LOCALAPPDATA%\henwatch\estado.json` no Windows.
fn state_path() -> Result<PathBuf> {
    let folder = dirs::data_local_dir().ok_or_else(|| Error::Io(std::io::Error::other("o sistema não informou a pasta de dados")))?;
    Ok(folder.join("henwatch").join("estado.json"))
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
