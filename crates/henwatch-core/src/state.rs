//! O que já foi visto e avisado, num arquivo JSON.
use crate::Repo;
#[cfg(not(target_arch = "wasm32"))]
use crate::{Error, Result, store};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

/// Até onde a pessoa já viu um projeto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mark {
    Commit(String),
    /// A data de publicação da versão mais nova, ou vazio se não havia nenhuma. A data serve
    /// porque um rascunho antigo publicado hoje tem `id` menor que o das versões já vistas.
    Release(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Anda quando a pessoa clica em `Marcar como visto`.
    pub seen: Mark,
    /// Como mostrar esse ponto na tela: `c8f63be` ou `v1.50`.
    #[serde(default)]
    pub label: String,
    /// Mudanças depois de `seen` que já viraram notificação, para não avisar duas vezes.
    #[serde(default)]
    pub notified: BTreeSet<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    projects: BTreeMap<String, Entry>,
    /// Última verificação que funcionou, em segundos desde 1970.
    #[serde(default)]
    pub checked_at: Option<u64>,
}

impl State {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(path: &Path) -> Result<Self> {
        store::load(path, Error::BadState)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&self, path: &Path) -> Result<()> {
        store::save(self, path)
    }

    pub fn get(&self, repo: &Repo) -> Option<&Entry> {
        self.projects.get(&repo.key())
    }

    /// Avança até `mark` e esquece os avisos de antes.
    pub fn see(&mut self, repo: &Repo, mark: Mark, label: String) {
        self.projects.insert(repo.key(), Entry { seen: mark, label, notified: BTreeSet::new() });
    }

    pub fn notify(&mut self, repo: &Repo, ids: impl IntoIterator<Item = String>) {
        if let Some(entry) = self.projects.get_mut(&repo.key()) {
            entry.notified.extend(ids);
        }
    }
}
