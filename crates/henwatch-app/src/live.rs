//! Os dados de verdade: o `Monitor` do núcleo e o que ele já respondeu.
use crate::{
    console::{Desk, Done, Job},
    saves::{SaveDesk, SaveDone, SaveJob},
    view::{self, Known, Note, Screen},
};
use henwatch_core::{Checked, Error, Firmware, GitHub, Http, Monitor, Project, Repo, Report, Result, Settings, parse_address};
use std::{
    net::Ipv4Addr,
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
    /// Vazio se um dos arquivos do app não abriu.
    worker: Option<Worker>,
    settings: Settings,
    settings_path: PathBuf,
    known: Vec<Known>,
    checking: bool,
    adding: bool,
    add_error: Option<String>,
    checked_at: Option<u64>,
    next_check: u64,
    problem: Option<String>,
    /// Novidades que ainda não viraram notificação na tela.
    pending: Option<Pending>,
    console: Desk,
    saves: SaveDesk,
}

/// A parte que trabalha fora da linha da janela.
#[derive(Clone)]
pub struct Worker {
    monitor: Arc<Mutex<Monitor<Http>>>,
}

/// O que volta de uma verificação.
pub struct Answer {
    checked: Result<Vec<Checked>>,
    checked_at: Option<u64>,
    next_check: u64,
}

impl Live {
    pub fn open() -> Self {
        let mut live = Self {
            worker: None,
            settings: Settings::default(),
            settings_path: PathBuf::new(),
            known: vec![],
            checking: false,
            adding: false,
            add_error: None,
            checked_at: None,
            next_check: 0,
            problem: None,
            pending: None,
            console: Desk::default(),
            saves: SaveDesk::default(),
        };
        if let Err(e) = live.load() {
            live.problem = Some(e.to_string());
        }
        live
    }

    fn load(&mut self) -> Result<()> {
        let folder = data_folder()?;
        self.settings_path = folder.join("ajustes.json");
        self.settings = Settings::load(&self.settings_path)?;
        let monitor = Monitor::open(GitHub::new(None), folder.join("estado.json"))?;
        self.checked_at = monitor.checked_at();
        let label = |project: &Project| monitor.entry(&project.repo).map(|e| e.label.clone()).unwrap_or_default();
        self.known = self.settings.projects.iter().map(|p| Known::new(p.clone(), label(p))).collect();
        self.worker = Some(Worker { monitor: Arc::new(Mutex::new(monitor)) });
        self.console = Desk::open(folder.join("console.json"));
        self.saves = SaveDesk::open(folder.join("saves"), folder.join("saves.json"));
        Ok(())
    }

    pub fn screen(&self) -> Screen {
        let notification = self.pending.as_ref().map(|p| Note { title: p.note.0.clone(), body: p.note.1.clone() });
        let mut screen = Screen {
            checked_at: self.checked_at,
            problem: self.problem.clone(),
            notification,
            adding: self.adding,
            add_error: self.add_error.clone(),
            ..view::screen(&self.known, &self.settings, self.checking)
        };
        self.console.show(&mut screen, &self.known, &self.settings);
        screen.saves = self.saves.view(&self.settings);
        screen
    }

    pub fn set_keep_saves(&mut self, on: bool) {
        self.apply(|s| s.keep_saves = on);
        self.saves.hurry();
    }

    /// Quem pediu para verificar agora também quer os saves de agora.
    pub fn hurry_saves(&mut self) {
        self.saves.hurry();
    }

    pub fn start_saving(&mut self) -> Option<SaveJob> {
        self.saves.start(&self.settings, now())
    }

    pub fn finish_saving(&mut self, done: SaveDone) {
        self.saves.finish(done, now());
    }

    pub fn set_read_console(&mut self, on: bool) {
        self.apply(|s| s.read_console = on);
    }

    /// Guarda o endereço digitado, se for da rede de casa.
    pub fn set_console(&mut self, raw: &str) {
        match parse_address(raw) {
            Ok(ip) => self.use_console(ip),
            Err(e) => self.console.stop(Some(e.to_string())),
        }
    }

    fn use_console(&mut self, ip: Ipv4Addr) {
        if self.settings.console != Some(ip) {
            self.apply(|s| s.console = Some(ip));
            self.console.forget();
            self.saves.hurry();
        }
    }

    pub fn start_search(&mut self) -> bool {
        self.worker.is_some() && self.console.start_search()
    }

    pub fn finish_search(&mut self, found: Result<Ipv4Addr>) {
        self.console.stop(found.as_ref().err().map(ToString::to_string));
        if let Ok(ip) = found {
            self.use_console(ip);
        }
    }

    pub fn start_reading(&mut self) -> Option<Job> {
        self.console.start(&self.settings, &self.known)
    }

    /// O firmware que o console informa vale mais que o escolhido à mão.
    pub fn finish_reading(&mut self, done: Done) {
        let read = self.console.finish(done, &self.settings, now());
        if read.is_some() && read != self.settings.firmware() {
            self.set_firmware(read);
        }
    }

    /// O Monitor está ocupado em outra linha, e esperar por ele travaria a janela.
    fn busy(&self) -> bool {
        self.checking || self.adding
    }

    /// Só troca as configurações em memória se gravou.
    fn change<R>(&mut self, edit: impl FnOnce(&mut Settings) -> Result<R>) -> Result<R> {
        let mut settings = self.settings.clone();
        let done = edit(&mut settings)?;
        settings.save(&self.settings_path)?;
        self.settings = settings;
        Ok(done)
    }

    /// Para as mudanças que só falham se não der para gravar.
    fn apply(&mut self, edit: impl FnOnce(&mut Settings)) {
        // Sem o arquivo aberto, gravar apagaria o que está nele.
        if self.worker.is_none() {
            return;
        }
        self.problem = self
            .change(|s| {
                edit(s);
                Ok(())
            })
            .err()
            .map(|e| e.to_string());
    }

    pub fn set_firmware(&mut self, firmware: Option<Firmware>) {
        self.apply(|s| s.set_firmware(firmware));
    }

    pub fn set_only_mine(&mut self, on: bool) {
        self.apply(|s| s.set_only_mine(on));
    }

    /// Começa a procurar um projeto, se o endereço servir e ele ainda não estiver na lista.
    pub fn start_add(&mut self, raw: &str) -> Option<(Worker, Repo)> {
        if self.busy() {
            return None;
        }
        let worker = self.worker.clone()?;
        let repo = raw.parse().and_then(|repo| self.settings.accepts(&repo).map(|()| repo));
        self.add_error = repo.as_ref().err().map(Error::to_string);
        let repo = repo.ok()?;
        self.adding = true;
        Some((worker, repo))
    }

    pub fn finish_add(&mut self, found: Result<Checked>) {
        self.adding = false;
        let added = found.and_then(|checked| Ok((self.change(|s| s.add(checked.project.clone()))?, checked)));
        match added {
            Ok((project, checked)) => {
                let mut known = Known::new(project, String::new());
                update(&mut known, &checked);
                self.known.push(known);
            }
            Err(e) => self.add_error = Some(e.to_string()),
        }
    }

    /// Tira da lista. O que já foi visto fica guardado: se o projeto voltar, continua de onde parou.
    pub fn remove(&mut self, repo: &Repo) {
        self.apply(|s| s.remove(repo));
        if self.problem.is_none() {
            self.known.retain(|k| k.project.repo.key() != repo.key());
        }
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
    pub fn start(&mut self) -> Option<(Worker, Vec<Project>)> {
        if self.busy() {
            return None;
        }
        let worker = self.worker.clone()?;
        self.checking = true;
        Some((worker, self.settings.projects.clone()))
    }

    pub fn finish(&mut self, answer: Answer) {
        self.checking = false;
        self.checked_at = answer.checked_at;
        self.next_check = answer.next_check;
        match answer.checked {
            Ok(mut all) => {
                self.problem = None;
                // A lista pode ter mudado durante a consulta: quem foi removido não volta nem avisa.
                all.retain(|checked| {
                    let known = self.known.iter_mut().find(|k| k.project.repo == checked.project.repo);
                    known.map(|known| update(known, checked)).is_some()
                });
                if let Some(mine) = self.settings.filter() {
                    for checked in &mut all {
                        checked.fresh = checked.fresh.iter().filter_map(|c| c.for_console(mine)).collect();
                    }
                }
                self.pending = notification(&all).map(|note| Pending { note, checked: all });
            }
            Err(e) => self.problem = Some(e.to_string()),
        }
    }

    pub fn mark_seen(&mut self) {
        // O que estava para notificar já vai ser visto.
        self.pending = None;
        let Some(worker) = self.worker.clone().filter(|_| !self.busy()) else { return };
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
    pub fn check(&self, projects: &[Project]) -> Answer {
        let mut monitor = self.lock();
        let checked = monitor.check(projects, now());
        Answer { checked, checked_at: monitor.checked_at(), next_check: monitor.next_check() }
    }

    /// Demora: procura o projeto no GitHub.
    pub fn add(&self, repo: &Repo) -> Result<Checked> {
        self.lock().add(repo, now())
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

/// `~/.local/share/henwatch` no Linux e `%LOCALAPPDATA%\henwatch` no Windows.
fn data_folder() -> Result<PathBuf> {
    let folder = dirs::data_local_dir().ok_or_else(|| Error::Io(std::io::Error::other("o sistema não informou a pasta de dados")))?;
    Ok(folder.join("henwatch"))
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use henwatch_core::{Change, Kind, Mark, Source};

    fn live(folder: &std::path::Path) -> Live {
        let monitor = Monitor::open(GitHub::new(None), folder.join("estado.json")).unwrap();
        let settings = Settings::default();
        Live {
            worker: Some(Worker { monitor: Arc::new(Mutex::new(monitor)) }),
            settings_path: folder.join("ajustes.json"),
            known: settings.projects.iter().map(|p| Known::new(p.clone(), String::new())).collect(),
            settings,
            checking: false,
            adding: false,
            add_error: None,
            checked_at: None,
            next_check: 0,
            problem: None,
            pending: None,
            console: Desk::default(),
            saves: SaveDesk::default(),
        }
    }

    fn checked(project: Project, title: &str) -> Checked {
        let change = Change {
            id: "1".into(),
            kind: Kind::of_title(title),
            title: title.into(),
            notes: String::new(),
            prerelease: false,
            date: String::new(),
            link: String::new(),
        };
        let report = Report {
            changes: vec![change.clone()],
            binaries: vec![],
            truncated: false,
            rewritten: false,
            link: String::new(),
            current: Mark::Release(String::new()),
            label: "v2".into(),
            assets: vec![],
        };
        Checked { project, result: Ok(report), fresh: vec![change], past: vec![] }
    }

    fn answer(checked: Vec<Checked>) -> Answer {
        Answer { checked: Ok(checked), checked_at: Some(1), next_check: 2 }
    }

    #[test]
    fn remover_durante_a_verificacao_nao_troca_os_projetos() {
        let folder = tempfile::tempdir().unwrap();
        let mut live = live(folder.path());
        let (_, projects) = live.start().unwrap();
        live.remove(&projects[0].repo);
        live.finish(answer(
            projects
                .into_iter()
                .map(|p| {
                    let name = p.name.clone();
                    checked(p, &name)
                })
                .collect(),
        ));
        let screen = live.screen();
        assert_eq!(screen.projects.len(), 2);
        for row in &screen.projects {
            assert_eq!(row.groups[0].items[0].title, row.name);
        }
        assert_eq!(screen.notification.unwrap().body, "nexHEN: 1 novidade; kstuff-ng: 1 novidade");
        assert_eq!(Settings::load(&live.settings_path).unwrap().projects.len(), 2);
    }

    #[test]
    fn o_filtro_vale_para_a_notificacao() {
        let folder = tempfile::tempdir().unwrap();
        let mut live = live(folder.path());
        live.set_firmware("9.00".parse().ok());
        live.set_only_mine(true);
        let (_, projects) = live.start().unwrap();
        live.finish(answer(vec![checked(projects[0].clone(), "firmware: add 14.42"), checked(projects[1].clone(), "fix crash")]));
        assert_eq!(live.screen().notification.unwrap().body, "nexHEN: 1 novidade");
    }

    #[test]
    fn adicionar_recusa_antes_de_perguntar_e_guarda_o_que_achou() {
        let folder = tempfile::tempdir().unwrap();
        let mut live = live(folder.path());
        assert!(live.start_add("qualquer coisa").is_none());
        assert!(live.screen().add_error.unwrap().contains("dono/projeto"));
        assert!(live.start_add("https://github.com/breadjs/elnino").is_none());
        assert_eq!(live.screen().add_error.as_deref(), Some("ElNino já está na lista."));

        let (_, repo) = live.start_add("SiSTR0/GoldHEN").unwrap();
        assert!(live.start().is_none());
        live.finish_add(Ok(checked(Project { name: "GoldHEN".into(), repo, source: Source::Releases }, "fix")));
        let screen = live.screen();
        assert_eq!((screen.adding, screen.add_error), (false, None));
        assert!(screen.projects[3].added && !screen.projects[0].added);
        assert_eq!(Settings::load(&live.settings_path).unwrap().projects[3].name, "GoldHEN");
    }

    #[test]
    fn so_le_o_console_se_estiver_ligado() {
        let folder = tempfile::tempdir().unwrap();
        let mut live = live(folder.path());
        live.set_console("8.8.8.8");
        assert!(live.screen().console.problem.is_some());
        live.set_console("192.168.0.10");
        assert_eq!((live.screen().console.address.as_str(), live.screen().console.problem), ("192.168.0.10", None));
        assert!(live.start_reading().is_none());
        live.set_read_console(true);
        assert!(live.start_reading().is_some());
        // Uma leitura por vez.
        assert!(live.start_reading().is_none() && !live.start_search());
    }
}
