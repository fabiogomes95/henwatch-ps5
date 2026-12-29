//! O que já foi visto e avisado, num arquivo JSON.
use crate::{Error, Repo, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{ErrorKind, Write},
    path::Path,
};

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
    /// Arquivo que não existe é a primeira vez, não erro.
    pub fn load(path: &Path) -> Result<Self> {
        match fs::read(path) {
            Ok(raw) => serde_json::from_slice(&raw).map_err(|_| Error::BadState(path.display().to_string())),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    /// Troca atômica: se faltar luz no meio, fica o arquivo antigo inteiro.
    pub fn save(&self, path: &Path) -> Result<()> {
        let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        fs::create_dir_all(folder)?;
        let mut file = tempfile::NamedTempFile::new_in(folder)?;
        file.write_all(&serde_json::to_vec_pretty(self).map_err(std::io::Error::from)?)?;
        file.as_file().sync_all()?;
        file.persist(path).map_err(|e| e.error)?;
        Ok(())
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
