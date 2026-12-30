//! O que a pessoa escolheu: os projetos, o firmware do console e o filtro.
#[cfg(not(target_arch = "wasm32"))]
use crate::store;
use crate::{Error, Firmware, Project, Repo, Result, default_projects};
use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_projects")]
    pub projects: Vec<Project>,
    /// Escolhido na lista ou lido do console.
    #[serde(default)]
    firmware: Option<Firmware>,
    #[serde(default)]
    only_mine: bool,
    /// Ler do console é escolha de quem usa: vem desligado.
    #[serde(default)]
    pub read_console: bool,
    #[serde(default)]
    pub console: Option<Ipv4Addr>,
}

impl Default for Settings {
    fn default() -> Self {
        Self { projects: default_projects(), firmware: None, only_mine: false, read_console: false, console: None }
    }
}

impl Settings {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(path: &Path) -> Result<Self> {
        store::load(path, Error::BadSettings)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&self, path: &Path) -> Result<()> {
        store::save(self, path)
    }

    pub fn firmware(&self) -> Option<Firmware> {
        self.firmware
    }

    /// Sem firmware não há o que filtrar, então o filtro desliga junto.
    pub fn set_firmware(&mut self, firmware: Option<Firmware>) {
        self.firmware = firmware;
        self.only_mine &= firmware.is_some();
    }

    pub fn set_only_mine(&mut self, on: bool) {
        self.only_mine = on && self.firmware.is_some();
    }

    /// O firmware pelo qual filtrar, se o filtro estiver ligado.
    pub fn filter(&self) -> Option<Firmware> {
        self.firmware.filter(|_| self.only_mine)
    }

    /// Recusa o que já está na lista, com maiúsculas ou sem.
    pub fn accepts(&self, repo: &Repo) -> Result<()> {
        match self.projects.iter().find(|p| p.repo.key() == repo.key()) {
            Some(known) => Err(Error::AlreadyAdded(known.name.clone())),
            None => Ok(()),
        }
    }

    /// Põe no fim da lista. Cópias de um projeto têm o mesmo nome: aí entra o dono também.
    pub fn add(&mut self, mut project: Project) -> Result<Project> {
        self.accepts(&project.repo)?;
        if self.projects.iter().any(|p| p.name.eq_ignore_ascii_case(&project.name)) {
            project.name = project.repo.to_string();
        }
        self.projects.push(project.clone());
        Ok(project)
    }

    pub fn remove(&mut self, repo: &Repo) {
        self.projects.retain(|p| p.repo.key() != repo.key());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Source;

    fn project(repo: &str) -> Project {
        let repo: Repo = repo.parse().unwrap();
        Project { name: repo.name().into(), repo, source: Source::Releases }
    }

    #[test]
    fn guarda_e_le_de_volta() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("ajustes.json");
        let mut settings = Settings::load(&path).unwrap();
        assert_eq!(settings, Settings::default());
        settings.add(project("SiSTR0/GoldHEN")).unwrap();
        settings.remove(&"breadjs/ELNINO".parse().unwrap());
        settings.set_firmware(Some("14.42".parse().unwrap()));
        settings.set_only_mine(true);
        settings.save(&path).unwrap();
        let again = Settings::load(&path).unwrap();
        assert_eq!(again, settings);
        assert_eq!(again.projects.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["nexHEN", "kstuff-ng", "GoldHEN"]);
    }

    #[test]
    fn lista_vazia_continua_vazia() {
        let settings: Settings = serde_json::from_str(r#"{"projects": []}"#).unwrap();
        assert!(settings.projects.is_empty());
    }

    #[test]
    fn arquivo_ilegivel_nao_e_trocado() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("ajustes.json");
        std::fs::write(&path, "{quebrado").unwrap();
        assert!(matches!(Settings::load(&path), Err(Error::BadSettings(_))));
    }

    #[test]
    fn nao_repete_projeto_e_separa_as_copias() {
        let mut settings = Settings::default();
        assert!(matches!(settings.add(project("BREADJS/elnino")), Err(Error::AlreadyAdded(name)) if name == "ElNino"));
        assert_eq!(settings.add(project("outro/elnino")).unwrap().name, "outro/elnino");
    }

    #[test]
    fn o_filtro_depende_do_firmware() {
        let mut settings = Settings::default();
        settings.set_only_mine(true);
        assert_eq!(settings.filter(), None);
        settings.set_firmware(Some("9.00".parse().unwrap()));
        assert_eq!(settings.filter(), None);
        settings.set_only_mine(true);
        assert_eq!(settings.filter(), settings.firmware());
        settings.set_firmware(None);
        settings.set_firmware(Some("9.00".parse().unwrap()));
        assert_eq!(settings.filter(), None);
    }
}
