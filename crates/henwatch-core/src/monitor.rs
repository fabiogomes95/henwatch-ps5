//! Junta tudo: verifica os projetos e guarda o que já foi visto.
use crate::{Change, GitHub, Mark, Project, Report, Result, State, Transport, check::check};
use std::path::PathBuf;

/// O resultado de um projeto. A falha de um não atrapalha os outros.
pub struct Checked {
    pub project: Project,
    pub result: Result<Report>,
    /// O que ainda não virou notificação.
    pub fresh: Vec<Change>,
}

pub struct Monitor<T> {
    hub: GitHub<T>,
    path: PathBuf,
    state: State,
}

impl<T: Transport> Monitor<T> {
    pub fn open(hub: GitHub<T>, path: PathBuf) -> Result<Self> {
        let state = State::load(&path)?;
        Ok(Self { hub, path, state })
    }

    /// Verifica os projetos. Na primeira vez de cada um, registra o ponto de partida
    /// sem avisar. Só falha se não der para gravar.
    pub fn check(&mut self, projects: &[Project]) -> Result<Vec<Checked>> {
        let mut state = self.state.clone();
        let mut all = Vec::with_capacity(projects.len());
        for project in projects {
            let known = state.get(&project.repo).cloned();
            let result = check(&self.hub, project, known.as_ref().map(|e| &e.seen));
            let mut fresh = vec![];
            if let Ok(report) = &result {
                match &known {
                    Some(entry) if same_source(&entry.seen, &report.current) => fresh = report.unnotified(entry).cloned().collect(),
                    _ => state.see(&project.repo, report.current.clone()),
                }
            }
            all.push(Checked { project: project.clone(), result, fresh });
        }
        self.commit(state)?;
        Ok(all)
    }

    /// Chamar depois que a notificação saiu. Antes disso, um app fechado no meio avisa de novo.
    pub fn confirm_notified(&mut self, checked: &Checked) -> Result<()> {
        let mut state = self.state.clone();
        match &checked.result {
            // Sem como comparar com o ponto antigo, o atual vira o novo começo.
            Ok(report) if report.rewritten => state.see(&checked.project.repo, report.current.clone()),
            _ => state.notify(&checked.project.repo, checked.fresh.iter().map(|c| c.id.clone())),
        }
        self.commit(state)
    }

    /// Marca como visto até o que estava na tela. Recebe o relatório, e não "agora", para
    /// não engolir algo que chegou depois.
    pub fn mark_seen(&mut self, project: &Project, report: &Report) -> Result<()> {
        let mut state = self.state.clone();
        state.see(&project.repo, report.current.clone());
        self.commit(state)
    }

    /// Só troca o estado em memória se gravou.
    fn commit(&mut self, state: State) -> Result<()> {
        if state != self.state {
            state.save(&self.path)?;
            self.state = state;
        }
        Ok(())
    }
}

fn same_source(a: &Mark, b: &Mark) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}
