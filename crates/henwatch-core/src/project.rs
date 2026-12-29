//! Os projetos acompanhados.
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// Um repositório no formato `dono/projeto`, já conferido. Entra em endereço, então
/// nada fora dos caracteres que o GitHub aceita passa daqui.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Repo(String);

impl Repo {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Chave no estado. O GitHub não diferencia maiúsculas.
    pub fn key(&self) -> String {
        self.0.to_lowercase()
    }

    /// O nome do projeto, sem o dono.
    pub fn name(&self) -> &str {
        self.0.split_once('/').map_or(self.0.as_str(), |(_, name)| name)
    }

    pub fn page(&self) -> String {
        format!("https://github.com/{}", self.0)
    }
}

impl FromStr for Repo {
    type Err = Error;

    /// Aceita `dono/projeto` ou o link de qualquer página do repositório.
    fn from_str(raw: &str) -> Result<Self> {
        let raw = raw.trim();
        let path = ["https://github.com/", "http://github.com/", "https://www.github.com/", "github.com/"]
            .iter()
            .find_map(|p| raw.strip_prefix(p));
        let mut parts = path.unwrap_or(raw).split(['/', '?', '#']);
        let (Some(owner), Some(name)) = (parts.next(), parts.next()) else {
            return Err(Error::BadRepo);
        };
        // Sem ser link, "a/b/c" é engano de digitação.
        if path.is_none() && parts.next().is_some() {
            return Err(Error::BadRepo);
        }
        let name = name.strip_suffix(".git").unwrap_or(name);
        let owner_ok = !owner.is_empty() && owner.len() <= 39 && owner.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        let name_ok = !matches!(name, "" | "." | "..")
            && name.len() <= 100
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
        if owner_ok && name_ok { Ok(Self(format!("{owner}/{name}"))) } else { Err(Error::BadRepo) }
    }
}

impl TryFrom<String> for Repo {
    type Error = Error;
    fn try_from(raw: String) -> Result<Self> {
        raw.parse()
    }
}

impl From<Repo> for String {
    fn from(repo: Repo) -> Self {
        repo.0
    }
}

impl fmt::Display for Repo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// De onde vêm as novidades de um projeto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    /// Projeto que não publica versões: acompanha o ramo principal.
    Commits,
    Releases,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub repo: Repo,
    pub source: Source,
}

impl Project {
    /// Já vem com o app, em vez de ter sido adicionado pela pessoa.
    pub fn is_default(&self) -> bool {
        default_projects().iter().any(|p| p.repo.key() == self.repo.key())
    }
}

/// A lista de quem abre o app pela primeira vez.
pub fn default_projects() -> Vec<Project> {
    [
        ("ElNino", "BreadJS/elnino", Source::Commits),
        ("nexHEN", "ItsJokerZz/nexHEN", Source::Releases),
        ("kstuff-ng", "EchoStretch/kstuff-ng", Source::Releases),
    ]
    .into_iter()
    .map(|(name, repo, source)| Project { name: name.into(), repo: Repo(repo.into()), source })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aceita_nome_e_link() {
        for raw in [
            "BreadJS/elnino",
            " https://github.com/BreadJS/elnino/releases?q=1 ",
            "github.com/BreadJS/elnino.git",
            "https://github.com/BreadJS/elnino#readme",
        ] {
            assert_eq!(raw.parse::<Repo>().unwrap().as_str(), "BreadJS/elnino", "{raw}");
        }
    }

    #[test]
    fn recusa_o_que_nao_e_repositorio() {
        for raw in [
            "",
            "elnino",
            "a/b/c",
            "a/..",
            "/b",
            "a/b c",
            "a/b%2f",
            "https://exemplo.com/a/b",
            "https://github.com.exemplo.com/a/b",
            "https://github.com/a",
        ] {
            assert!(raw.parse::<Repo>().is_err(), "{raw}");
        }
        assert!(serde_json::from_str::<Repo>("\"../../user\"").is_err());
    }

    #[test]
    fn a_lista_inicial_passa_na_propria_regra() {
        for p in default_projects() {
            assert_eq!(p.repo.as_str().parse::<Repo>().unwrap(), p.repo);
        }
    }
}
