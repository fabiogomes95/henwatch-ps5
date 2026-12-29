//! Os dados de verdade: o `Monitor` do núcleo e o que ele já respondeu.
use crate::view::{self, Known, Screen};
use henwatch_core::{Checked, Error, GitHub, Http, Monitor, Project, Report, Result, default_projects};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

/// Além disso, o relógio do sistema andou para trás, e esperar não faz sentido.
const TOO_FAR: u64 = 2 * 60 * 60;

pub struct Live {
    /// Vazio se o arquivo com o que já foi visto não abriu.
    worker: Option<Worker>,
    known: Vec<Known>,
    pub checking: bool,
    checked_at: Option<u64>,
    next_check: u64,
    problem: Option<String>,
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
        let mut live = Self { worker: None, known: vec![], checking: false, checked_at: None, next_check: 0, problem: None };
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
        Screen { checked_at: self.checked_at, problem: self.problem.clone(), ..view::screen(&self.known, self.checking) }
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
                for (known, checked) in self.known.iter_mut().zip(all) {
                    update(known, checked);
                }
            }
            Err(e) => self.problem = Some(e.to_string()),
        }
    }

    pub fn mark_seen(&mut self) {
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

fn update(known: &mut Known, checked: Checked) {
    match checked.result {
        Ok(report) => {
            known.failure = None;
            // Sem novidade, o ponto visto e o atual são o mesmo.
            if is_quiet(&report) {
                known.current.clone_from(&report.label);
            }
            known.report = Some(report);
            known.past = checked.past;
        }
        // O que já estava na tela continua.
        Err(e) => known.failure = Some(e.to_string()),
    }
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
