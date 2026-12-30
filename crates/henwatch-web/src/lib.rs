//! O site do HENwatch: recebe um pedido da página em JSON e devolve a tela pronta, também em JSON.
//!
//! O núcleo consulta o GitHub de forma direta, e no navegador só a página pode consultar. Por isso,
//! quando falta uma resposta, o pedido volta com os endereços em `want`: a página busca e repete o
//! mesmo pedido com as respostas junto.
use henwatch_core::{
    Checked, Error, Firmware, GitHub, Monitor, Reply, Repo, Result, Settings, State, Transport,
    view::{self, Known, Screen},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

#[cfg(target_arch = "wasm32")]
mod wasm;

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
enum Ask {
    /// O que o navegador guardou da última vez.
    Open {
        saved: Option<String>,
    },
    Show {
        checking: bool,
    },
    Check {
        now: u64,
        replies: HashMap<String, Answer>,
    },
    Add {
        address: String,
        now: u64,
        replies: HashMap<String, Answer>,
    },
    Remove {
        repo: String,
    },
    Seen,
    Firmware {
        version: String,
    },
    OnlyMine {
        on: bool,
    },
}

/// Uma resposta do GitHub trazida pela página. `status` zero é sem resposta.
#[derive(Deserialize)]
struct Answer {
    status: u16,
    body: String,
    remaining: Option<u64>,
    reset: Option<u64>,
    #[serde(rename = "retryAfter")]
    retry_after: Option<u64>,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Told {
    /// Endereços a buscar antes de repetir o pedido.
    want: Vec<String>,
    screen: Option<Screen>,
    /// O que o navegador deve guardar.
    save: Option<String>,
    next_check: u64,
    firmwares: Vec<String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    settings: Settings,
    state: State,
}

/// As respostas que a página já trouxe e as que faltam.
#[derive(Clone, Default)]
struct Page(Arc<Mutex<Pile>>);

#[derive(Default)]
struct Pile {
    replies: HashMap<String, Reply>,
    missing: BTreeSet<String>,
}

impl Page {
    fn pile(&self) -> MutexGuard<'_, Pile> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn bring(&self, replies: HashMap<String, Answer>, now: u64) {
        let mut pile = self.pile();
        pile.missing.clear();
        pile.replies = replies
            .into_iter()
            .map(|(path, a)| {
                // O limite por excesso de pressa vem em segundos de espera, e não em horário.
                let reset = a.retry_after.map(|wait| now.saturating_add(wait)).or(a.reset);
                let reply =
                    Reply { status: a.status, body: a.body.into_bytes(), remaining: a.remaining, reset, retry_after: a.retry_after };
                (path, reply)
            })
            .collect();
    }

    fn missing(&self) -> Vec<String> {
        std::mem::take(&mut self.pile().missing).into_iter().collect()
    }
}

impl Transport for Page {
    fn get(&self, path: &str) -> Result<Reply> {
        let mut pile = self.pile();
        match pile.replies.get(path) {
            Some(reply) if reply.status == 0 => Err(Error::Offline),
            Some(reply) => Ok(reply.clone()),
            None => {
                pile.missing.insert(path.into());
                Err(Error::Offline)
            }
        }
    }
}

pub struct Session {
    page: Page,
    monitor: Monitor<Page>,
    settings: Settings,
    known: Vec<Known>,
    checking: bool,
    add_error: Option<String>,
}

impl Default for Session {
    fn default() -> Self {
        Self::open(Saved::default())
    }
}

impl Session {
    fn open(saved: Saved) -> Self {
        let page = Page::default();
        let Saved { settings, state } = saved;
        let label = |repo: &Repo| state.get(repo).map(|e| e.label.clone()).unwrap_or_default();
        let known = settings.projects.iter().map(|p| Known::new(p.clone(), label(&p.repo))).collect();
        Self { monitor: Monitor::resume(GitHub::with(page.clone()), state), page, settings, known, checking: false, add_error: None }
    }

    /// Responde a um pedido em JSON, com JSON.
    pub fn answer(&mut self, ask: &str) -> String {
        let told = match serde_json::from_str(ask) {
            Ok(ask) => self.obey(ask),
            Err(_) => self.told(),
        };
        serde_json::to_string(&told).unwrap_or_default()
    }

    fn obey(&mut self, ask: Ask) -> Told {
        match ask {
            Ask::Open { saved } => {
                // Guardado ilegível: recomeça. No navegador não há arquivo para a pessoa consertar.
                *self = Self::open(saved.and_then(|raw| serde_json::from_str(&raw).ok()).unwrap_or_default());
                return Told { firmwares: Firmware::known().map(|f| f.to_string()).collect(), ..self.told() };
            }
            Ask::Show { checking } => self.checking = checking,
            Ask::Check { now, replies } => {
                self.page.bring(replies, now);
                // Numa cópia: se faltar resposta, a tentativa não deixa rastro.
                let mut monitor = self.monitor.clone();
                let found = monitor.check(&self.settings.projects, now);
                if let Some(told) = self.wait() {
                    return told;
                }
                self.monitor = monitor;
                self.checking = false;
                for checked in found.unwrap_or_default() {
                    self.update(&checked);
                }
            }
            Ask::Add { address, now, replies } => {
                self.page.bring(replies, now);
                let mut monitor = self.monitor.clone();
                let found = address.parse().and_then(|repo| {
                    self.settings.accepts(&repo)?;
                    monitor.add(&repo, now)
                });
                if let Some(told) = self.wait() {
                    return told;
                }
                self.monitor = monitor;
                let added = found.and_then(|checked| Ok((self.settings.add(checked.project.clone())?, checked)));
                self.add_error = added.as_ref().err().map(ToString::to_string);
                if let Ok((project, checked)) = added {
                    let mut known = Known::new(project, String::new());
                    known.update(&checked);
                    self.known.push(known);
                }
            }
            Ask::Remove { repo } => {
                if let Ok(repo) = repo.parse::<Repo>() {
                    self.settings.remove(&repo);
                    self.known.retain(|k| k.project.repo.key() != repo.key());
                }
            }
            Ask::Seen => {
                for known in &mut self.known {
                    let Some(report) = known.report.as_ref().filter(|r| r.rewritten || !r.changes.is_empty()) else { continue };
                    if self.monitor.mark_seen(&known.project, report).is_ok() {
                        known.see();
                    }
                }
            }
            Ask::Firmware { version } => self.settings.set_firmware(version.parse().ok()),
            Ask::OnlyMine { on } => self.settings.set_only_mine(on),
        }
        self.told()
    }

    fn wait(&self) -> Option<Told> {
        let want = self.page.missing();
        (!want.is_empty()).then(|| Told { want, ..Told::default() })
    }

    fn update(&mut self, checked: &Checked) {
        if let Some(known) = self.known.iter_mut().find(|k| k.project.repo == checked.project.repo) {
            known.update(checked);
        }
    }

    fn told(&self) -> Told {
        let save = serde_json::json!({ "settings": self.settings, "state": self.monitor.state() });
        let screen = Screen {
            checked_at: self.monitor.checked_at(),
            add_error: self.add_error.clone(),
            ..view::screen(&self.known, &self.settings, self.checking)
        };
        Told { screen: Some(screen), save: Some(save.to_string()), next_check: self.monitor.next_check(), ..Told::default() }
    }
}

#[cfg(test)]
mod tests;
