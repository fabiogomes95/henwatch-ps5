//! Junta tudo: verifica os projetos e guarda o que já foi visto.
use crate::{
    Change, Entry, Error, GitHub, Mark, Project, Repo, Report, Result, State, Transport,
    check::{self, PAST},
};
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

/// De quanto em quanto tempo verificar, em segundos.
const INTERVAL: u64 = 60 * 60;
/// Espera depois de uma falha, que também é o menor intervalo aceito.
const RETRY: u64 = 10 * 60;

/// O resultado de um projeto. A falha de um não atrapalha os outros.
pub struct Checked {
    pub project: Project,
    pub result: Result<Report>,
    /// O que ainda não virou notificação.
    pub fresh: Vec<Change>,
    /// O que já estava visto, do mais antigo ao mais novo.
    pub past: Vec<Change>,
}

#[derive(Clone)]
pub struct Monitor<T> {
    hub: GitHub<T>,
    /// Vazio quando quem chama guarda o estado.
    #[cfg(not(target_arch = "wasm32"))]
    path: Option<PathBuf>,
    state: State,
    /// Histórico de cada projeto até o ponto visto. Só muda quando esse ponto anda.
    past: HashMap<String, (Mark, Vec<Change>)>,
    /// Até quando o GitHub pediu para esperar.
    limited_until: u64,
    next_check: u64,
}

impl<T: Transport> Monitor<T> {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open(hub: GitHub<T>, path: PathBuf) -> Result<Self> {
        let state = State::load(&path)?;
        Ok(Self { path: Some(path), ..Self::resume(hub, state) })
    }

    /// Sem arquivo: o estado vem de fora e volta por [`Monitor::state`].
    pub fn resume(hub: GitHub<T>, state: State) -> Self {
        Self {
            hub,
            #[cfg(not(target_arch = "wasm32"))]
            path: None,
            state,
            past: HashMap::new(),
            limited_until: 0,
            next_check: 0,
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn entry(&self, repo: &Repo) -> Option<&Entry> {
        self.state.get(repo)
    }

    /// Última verificação que funcionou, em segundos desde 1970.
    pub fn checked_at(&self) -> Option<u64> {
        self.state.checked_at
    }

    /// Quando verificar de novo. Antes da primeira vez é zero: já.
    pub fn next_check(&self) -> u64 {
        self.next_check
    }

    /// Verifica os projetos. Na primeira vez de cada um, registra o ponto de partida
    /// sem avisar. Só falha se não der para gravar. `now` em segundos desde 1970.
    pub fn check(&mut self, projects: &[Project], now: u64) -> Result<Vec<Checked>> {
        // Marcado antes de tudo: se a gravação falhar, não fica tentando sem parar.
        self.next_check = now + RETRY;
        let mut state = self.state.clone();
        let mut all = Vec::with_capacity(projects.len());
        for project in projects {
            all.push(self.look(project, &mut state, now));
        }
        if all.iter().any(|c| c.result.is_ok()) {
            state.checked_at = Some(now);
        }
        self.commit(state)?;
        let wait = if all.iter().any(|c| c.result.is_err()) { RETRY } else { INTERVAL };
        self.next_check = (now + wait).max(self.limited_until);
        Ok(all)
    }

    /// Consulta um projeto e anota em `state` o ponto de partida, se for a primeira vez.
    fn look(&mut self, project: &Project, state: &mut State, now: u64) -> Checked {
        let known = state.get(&project.repo).cloned();
        let found = if now < self.limited_until {
            // Insistir durante a espera só aumenta o castigo.
            Err(Error::RateLimited { reset: Some(self.limited_until) })
        } else {
            check::check(&self.hub, project, known.as_ref().map(|e| &e.seen))
        };
        if let Err(Error::RateLimited { reset }) = &found {
            self.limited_until = self.limited_until.max(reset.unwrap_or(now + 60));
        }
        let mut fresh = vec![];
        let mut past = self.past.get(&project.repo.key()).map(|p| p.1.clone()).unwrap_or_default();
        let result = found.map(|(report, older)| {
            match &known {
                Some(entry) if same_source(&entry.seen, &report.current) => fresh = report.unnotified(entry).cloned().collect(),
                _ => state.see(&project.repo, report.current.clone(), report.label.clone()),
            }
            if let Some(entry) = state.get(&project.repo) {
                past = self.past_of(&project.repo, &entry.seen, older);
            }
            report
        });
        Checked { project: project.clone(), result, fresh, past }
    }

    /// Acha um projeto pelo repositório e faz a primeira consulta dele. Não mexe no horário
    /// da próxima verificação nem no da última, que são dos outros também.
    pub fn add(&mut self, repo: &Repo, now: u64) -> Result<Checked> {
        if now < self.limited_until {
            return Err(Error::RateLimited { reset: Some(self.limited_until) });
        }
        let project = self.hub.discover(repo).inspect_err(|e| {
            if let Error::RateLimited { reset } = e {
                self.limited_until = reset.unwrap_or(now + 60);
            }
        })?;
        let mut state = self.state.clone();
        let checked = self.look(&project, &mut state, now);
        self.commit(state)?;
        Ok(checked)
    }

    /// O histórico é enfeite útil: se não vier, a verificação vale do mesmo jeito.
    fn past_of(&mut self, repo: &Repo, seen: &Mark, older: Option<Vec<Change>>) -> Vec<Change> {
        let key = repo.key();
        if older.is_none()
            && let Some((mark, past)) = self.past.get(&key)
            && mark == seen
        {
            return past.clone();
        }
        let found = older.map_or_else(|| check::past(&self.hub, repo, seen), Ok);
        let Ok(mut past) = found else { return vec![] };
        past.drain(..past.len().saturating_sub(PAST));
        self.past.insert(key, (seen.clone(), past.clone()));
        past
    }

    /// Chamar depois que a notificação saiu. Antes disso, um app fechado no meio avisa de novo.
    pub fn confirm_notified(&mut self, checked: &Checked) -> Result<()> {
        let mut state = self.state.clone();
        match &checked.result {
            // Sem como comparar com o ponto antigo, o atual vira o novo começo.
            Ok(report) if report.rewritten => state.see(&checked.project.repo, report.current.clone(), report.label.clone()),
            _ => state.notify(&checked.project.repo, checked.fresh.iter().map(|c| c.id.clone())),
        }
        self.commit(state)
    }

    /// Marca como visto até o que estava na tela. Recebe o relatório, e não "agora", para
    /// não engolir algo que chegou depois.
    pub fn mark_seen(&mut self, project: &Project, report: &Report) -> Result<()> {
        let mut state = self.state.clone();
        state.see(&project.repo, report.current.clone(), report.label.clone());
        self.commit(state)?;
        // O que era novo passa a ser histórico, sem perguntar de novo ao GitHub.
        match self.past.get_mut(&project.repo.key()) {
            Some((mark, past)) if !report.rewritten => {
                *mark = report.current.clone();
                past.extend(report.changes.iter().cloned());
                past.drain(..past.len().saturating_sub(PAST));
            }
            _ => _ = self.past.remove(&project.repo.key()),
        }
        Ok(())
    }

    /// Só troca o estado em memória se gravou.
    fn commit(&mut self, state: State) -> Result<()> {
        if state != self.state {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(path) = &self.path {
                state.save(path)?;
            }
            self.state = state;
        }
        Ok(())
    }
}

fn same_source(a: &Mark, b: &Mark) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}
