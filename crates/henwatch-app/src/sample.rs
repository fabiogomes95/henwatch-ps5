//! Dados de exemplo, para conferir as telas sem depender do GitHub. O histórico do ElNino é real, de
//! 22 a 27 de dezembro de 2026; as versões do nexHEN e do kstuff-ng são inventadas.
//!
//! `henwatch --exemplo normal|vazio|falha|longo|dia|ajustes|adicionar|console|mudancas`
use crate::{
    console::Desk,
    view::{self, Known, Screen},
};
use henwatch_core::{Answer, Asset, Change, Firmware, Kind, Mark, Project, Repo, Report, Settings, Source, Stored, parse_address};
use serde::Deserialize;

const HISTORY: &str = include_str!("../dados/elnino.json");

#[derive(Deserialize)]
struct Line {
    id: String,
    title: String,
    date: String,
    fresh: bool,
}

pub struct Sample {
    known: Vec<Known>,
    settings: Settings,
    page: &'static str,
    pub checking: bool,
    adding: bool,
    add_error: Option<String>,
    console: Desk,
}

impl Sample {
    /// O nome depois de `--exemplo`, se foi pedido.
    pub fn from_args(args: impl Iterator<Item = String>) -> Option<Self> {
        let args: Vec<String> = args.collect();
        let flag = args.iter().position(|a| a == "--exemplo")?;
        Some(Self::new(args.get(flag + 1).map(String::as_str).unwrap_or_default()))
    }

    fn new(which: &str) -> Self {
        let mut settings = Settings::default();
        let mut projects = settings.projects.clone().into_iter();
        let mut known = vec![];
        if which != "vazio" {
            known.extend(projects.next().map(elnino));
            known.extend(projects.next().map(|p| quiet(p, "v1.50")));
            known.extend(projects.next().map(|p| quiet(p, "v1.06")));
        }
        let page = match which {
            "ajustes" | "console" => "settings",
            "mudancas" => "changes",
            "adicionar" => "add",
            _ => "",
        };
        if which == "ajustes" {
            settings.set_firmware("14.23".parse().ok());
            settings.set_only_mine(true);
        }
        let mut sample = Self { known, settings, page, checking: false, adding: false, add_error: None, console: Desk::default() };
        match which {
            "dia" => sample.mark_seen(),
            "falha" => {
                for known in &mut sample.known {
                    known.failure = Some(henwatch_core::Error::Offline.to_string());
                }
            }
            "longo" => sample.stretch(),
            "console" => {
                sample.set_read_console(true);
                sample.search();
            }
            "adicionar" => {
                if let Some(repo) = sample.start_add("SiSTR0/GoldHEN") {
                    sample.finish_add(repo);
                }
            }
            _ => {}
        }
        sample.settings.projects = sample.known.iter().map(|k| k.project.clone()).collect();
        sample
    }

    pub fn screen(&self) -> Screen {
        let mut screen = Screen {
            sample: true,
            page: self.page,
            adding: self.adding,
            add_error: self.add_error.clone(),
            ..view::screen(&self.known, &self.settings, self.checking)
        };
        self.console.show(&mut screen, &self.known, &self.settings);
        screen
    }

    pub fn set_read_console(&mut self, on: bool) {
        self.settings.read_console = on;
    }

    pub fn set_console(&mut self, raw: &str) {
        match parse_address(raw) {
            Ok(ip) => self.settings.console = Some(ip),
            Err(e) => self.console.stop(Some(e.to_string())),
        }
    }

    /// Um console de mentira, com o kstuff-ng atrasado.
    pub fn search(&mut self) {
        self.set_console("192.168.0.10");
        let firmware = "14.42".parse().ok();
        let version = |v: &str| Stored::Version(v.into());
        let stored = [("itsjokerzz/nexhen".to_owned(), version("v1.50")), ("echostretch/kstuff-ng".to_owned(), version("v1.05"))].into();
        self.console.reading.update(&Answer { firmware, stored, open: true }, 1_798_585_200);
        self.console.simulate();
        self.settings.set_firmware(firmware);
    }

    pub fn set_firmware(&mut self, firmware: Option<Firmware>) {
        self.settings.set_firmware(firmware);
    }

    pub fn set_only_mine(&mut self, on: bool) {
        self.settings.set_only_mine(on);
    }

    pub fn start_add(&mut self, raw: &str) -> Option<Repo> {
        if self.adding || self.checking {
            return None;
        }
        let repo: Result<Repo, _> = raw.parse().and_then(|repo| self.settings.accepts(&repo).map(|()| repo));
        self.add_error = repo.as_ref().err().map(ToString::to_string);
        self.adding = repo.is_ok();
        repo.ok()
    }

    /// Nos exemplos, todo projeto existe.
    pub fn finish_add(&mut self, repo: Repo) {
        self.adding = false;
        match self.settings.add(Project { name: repo.name().into(), repo, source: Source::Releases }) {
            Ok(project) => self.known.push(quiet(project, "v1.00")),
            Err(e) => self.add_error = Some(e.to_string()),
        }
    }

    pub fn remove(&mut self, repo: &Repo) {
        self.settings.remove(repo);
        self.known.retain(|k| k.project.repo != *repo);
    }

    pub fn mark_seen(&mut self) {
        self.known.iter_mut().for_each(Known::see);
    }

    /// Nomes e listas grandes, para ver se a tela aguenta.
    fn stretch(&mut self) {
        let mut extra = vec![];
        for known in &mut self.known {
            if let Some(report) = &mut known.report {
                let again: Vec<Change> = std::iter::repeat_n(&report.changes, 6).flatten().cloned().collect();
                report.changes = again;
            }
        }
        for n in 1..=20 {
            if let Ok(repo) = format!("autor/projeto-{n}").parse() {
                let name = format!("Projeto {n} com um nome comprido demais para a coluna");
                extra.push(quiet(Project { name, repo, source: Source::Releases }, "v2026.12.29-beta.14+compilacao"));
            }
        }
        self.known.extend(extra);
    }
}

fn elnino(project: Project) -> Known {
    let lines: Vec<Line> = serde_json::from_str(HISTORY).unwrap_or_default();
    let (fresh, past): (Vec<Line>, Vec<Line>) = lines.into_iter().partition(|l| l.fresh);
    let changes: Vec<Change> = fresh.into_iter().map(change).collect();
    let from = "d4d069d";
    let to = "c8f63be06bd127b2af18460a9482a6ba1ca77199";
    Known {
        report: Some(Report {
            changes,
            binaries: vec![],
            truncated: false,
            rewritten: false,
            link: format!("{}/compare/{from}...{to}", project.repo.page()),
            current: Mark::Commit(to.into()),
            label: to[..7].into(),
            assets: vec![],
        }),
        project,
        failure: None,
        past: past.into_iter().map(change).collect(),
        current: from.into(),
    }
}

fn quiet(project: Project, version: &str) -> Known {
    let link = format!("{}/releases", project.repo.page());
    let report = Report {
        changes: vec![],
        binaries: vec![],
        truncated: false,
        rewritten: false,
        link,
        current: Mark::Release(String::new()),
        label: version.into(),
        // O bastante para o exemplo do console saber o que veio antes.
        assets: ["v1.05", version].map(|v| Asset { version: v.into(), prerelease: false, size: 0, sha256: String::new() }).into(),
    };
    // Inventadas, só para a tela ter o que mostrar.
    let notes = ["- Exemplo: suporte a mais um firmware", "- Exemplo: corrige um travamento ao iniciar", "- Exemplo: melhora o menu"];
    let past = (1..).zip(notes).map(|(n, notes)| Change {
        id: n.to_string(),
        label: if n == 3 { version.into() } else { format!("v0.{n}0") },
        kind: [Kind::Firmware, Kind::Fix, Kind::Other][n - 1],
        title: if n == 3 { version.into() } else { format!("v0.{n}0") },
        notes: notes.into(),
        prerelease: false,
        date: format!("2026-12-{}T12:00:00Z", 10 + n * 5),
        link: format!("{}/releases", project.repo.page()),
    });
    Known { past: past.collect(), project, report: Some(report), failure: None, current: version.into() }
}

fn change(line: Line) -> Change {
    Change {
        kind: Kind::of_title(&line.title),
        label: line.id.chars().take(7).collect(),
        link: format!("https://github.com/BreadJS/elnino/commit/{}", line.id),
        id: line.id,
        title: line.title,
        notes: String::new(),
        prerelease: false,
        date: line.date,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::State;

    #[test]
    fn o_exemplo_tem_o_historico_do_elnino() {
        let screen = Sample::new("").screen();
        assert_eq!(screen.news, 1);
        assert_eq!(screen.projects[0].state, State::Worth);
        assert_eq!((screen.projects[0].tide.len(), screen.projects[0].fresh), (40, 7));
    }

    #[test]
    fn marcar_como_visto_deixa_tudo_em_dia() {
        let mut sample = Sample::new("");
        sample.mark_seen();
        let screen = sample.screen();
        assert_eq!(screen.news, 0);
        assert!(screen.projects.iter().all(|p| p.state == State::UpToDate && p.fresh == 0));
        assert_eq!(screen.projects[0].tide.len(), 40);
    }

    #[test]
    fn a_tela_vazia_nao_tem_projeto() {
        assert!(Sample::new("vazio").screen().projects.is_empty());
    }

    #[test]
    fn adicionar_e_remover_mexem_na_lista() {
        let mut sample = Sample::new("adicionar");
        let screen = sample.screen();
        assert_eq!((screen.page, screen.projects.len(), screen.projects[3].mode), ("add", 4, "releases"));
        sample.remove(&"SiSTR0/GoldHEN".parse().unwrap());
        assert_eq!(sample.screen().projects.len(), 3);
        assert!(sample.start_add("breadjs/elnino").is_none());
        assert_eq!(sample.screen().add_error.as_deref(), Some("ElNino já está na lista."));
    }

    #[test]
    fn o_console_aparece_so_em_quem_da_para_ler() {
        let screen = Sample::new("console").screen();
        assert_eq!((screen.firmware.as_str(), screen.console.address.as_str()), ("14.42", "192.168.0.10"));
        assert_eq!(screen.projects[0].console, None);
        let kstuff = screen.projects[2].console.as_ref().unwrap();
        assert_eq!((kstuff.text.as_str(), kstuff.newer.as_deref(), kstuff.since), ("v1.05", Some("v1.06"), None));
        assert_eq!(screen.projects[1].console.as_ref().unwrap().newer, None);
        assert!(Sample::new("").screen().projects.iter().all(|p| p.console.is_none()));
    }
}
