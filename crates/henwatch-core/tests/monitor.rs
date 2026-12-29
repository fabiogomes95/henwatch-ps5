//! O caminho completo, sem internet.
#![allow(clippy::unwrap_used)]
use henwatch_core::*;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

const FROM: &str = "34bfec132ba5f9b212c2be34befdbd00964e2428";
const NOW: u64 = 1_798_600_000;
const HEAD: &str = "c8f63be06bd127b2af18460a9482a6ba1ca77199";

/// Um GitHub de mentira: endereço para resposta. O que não estiver aqui é 404.
#[derive(Clone, Default)]
struct Fake(Arc<Mutex<HashMap<String, Reply>>>);

fn before(sha: &str) -> String {
    format!("/repos/BreadJS/elnino/commits?sha={sha}&per_page=100")
}

impl Fake {
    fn set(&self, path: &str, status: u16, body: impl Into<Vec<u8>>) {
        self.0.lock().unwrap().insert(path.into(), Reply { status, body: body.into(), ..Default::default() });
    }
    fn releases(&self, list: &[Value]) {
        self.set("/repos/a/b/releases?per_page=30", 200, Value::from(list).to_string());
    }
    fn elnino(&self) {
        self.set("/repos/BreadJS/elnino/commits/HEAD", 200, include_str!("respostas/elnino-head.json"));
        self.set(&before(FROM), 200, include_str!("respostas/elnino-antes.json"));
        self.set(
            &format!("/repos/BreadJS/elnino/compare/{FROM}...{HEAD}?per_page=100"),
            200,
            include_str!("respostas/elnino-compare.json"),
        );
    }
}

impl Transport for Fake {
    fn get(&self, path: &str) -> Result<Reply> {
        let known = self.0.lock().unwrap().get(path).cloned();
        match known {
            Some(reply) if reply.status == 0 => Err(Error::Offline),
            Some(reply) => Ok(reply),
            None => Ok(Reply { status: 404, ..Default::default() }),
        }
    }
}

struct Desk {
    fake: Fake,
    file: PathBuf,
    _folder: tempfile::TempDir,
}

impl Desk {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self { fake: Fake::default(), file: folder.path().join("dados/estado.json"), _folder: folder }
    }
    /// Abre de novo a cada chamada, como quem fecha e abre o app.
    fn open(&self) -> Monitor<Fake> {
        Monitor::open(GitHub::with(self.fake.clone()), self.file.clone()).unwrap()
    }
    fn seen(&self, repo: &str, mark: Mark) {
        let mut state = State::load(&self.file).unwrap();
        state.see(&repo.parse().unwrap(), mark, String::new());
        state.save(&self.file).unwrap();
    }
}

fn elnino() -> Project {
    default_projects().remove(0)
}

fn versions() -> Project {
    Project { name: "B".into(), repo: "a/b".parse().unwrap(), source: Source::Releases }
}

fn release(id: u64, tag: &str, day: u8, notes: &str) -> Value {
    json!({"id": id, "tag_name": tag, "name": tag, "body": notes, "draft": false, "prerelease": false,
        "published_at": format!("2026-12-{day:02}T10:00:00Z"), "html_url": format!("https://github.com/a/b/releases/tag/{tag}")})
}

fn only(mut all: Vec<Checked>) -> Checked {
    assert_eq!(all.len(), 1);
    all.remove(0)
}

fn titles(changes: &[Change]) -> Vec<&str> {
    changes.iter().map(|c| c.title.as_str()).collect()
}

#[test]
fn a_primeira_vez_nao_avisa() {
    let desk = Desk::new();
    desk.fake.elnino();
    for _ in 0..2 {
        let checked = only(desk.open().check(&[elnino()], NOW).unwrap());
        assert_eq!(checked.result.unwrap().verdict(), Verdict::UpToDate);
        assert!(checked.fresh.is_empty());
    }
    assert_eq!(State::load(&desk.file).unwrap().get(&elnino().repo).unwrap().seen, Mark::Commit(HEAD.into()));
}

#[test]
fn le_o_historico_real_do_elnino() {
    let desk = Desk::new();
    desk.fake.elnino();
    desk.seen("breadjs/ELNINO", Mark::Commit(FROM.into()));
    let checked = only(desk.open().check(&[elnino()], NOW).unwrap());
    let report = checked.result.unwrap();
    assert_eq!(report.verdict(), Verdict::WorthUpdating);
    assert!(!report.truncated);
    assert_eq!(report.binaries, ["elfldr.elf", "payloads/pldmgr_v0.6.6.elf"]);
    assert!(titles(&report.changes).iter().all(|t| !t.starts_with("Merge ")));
    // Commit de 23/12 que só entrou no dia 27, por um PR. Filtrar por data perderia este.
    let late = report.changes.iter().find(|c| c.title.starts_with("perf(native)")).unwrap();
    assert!(late.date.starts_with("2026-12-23"), "{}", late.date);
    assert_eq!(late.link, format!("https://github.com/BreadJS/elnino/commit/{}", late.id));
    // Documentação aparece no relatório, mas não vira aviso.
    assert!(report.changes.iter().any(|c| c.kind == Kind::Docs));
    assert!(checked.fresh.iter().all(|c| c.kind != Kind::Docs));
}

#[test]
fn so_para_de_avisar_depois_de_confirmar() {
    let desk = Desk::new();
    desk.fake.releases(&[release(1, "v1", 1, "")]);
    desk.open().check(&[versions()], NOW).unwrap();
    desk.fake.releases(&[release(2, "v2", 2, "fixed crash"), release(1, "v1", 1, "")]);

    // O app fechou antes de a notificação sair: avisa de novo.
    for _ in 0..2 {
        assert_eq!(titles(&only(desk.open().check(&[versions()], NOW).unwrap()).fresh), ["v2"]);
    }
    let mut monitor = desk.open();
    let checked = only(monitor.check(&[versions()], NOW).unwrap());
    monitor.confirm_notified(&checked).unwrap();

    // Avisado, mas ainda não visto: continua na tela.
    let again = only(desk.open().check(&[versions()], NOW).unwrap());
    assert!(again.fresh.is_empty());
    assert_eq!(again.result.unwrap().verdict(), Verdict::WorthUpdating);

    // Chegou outra: só ela é novidade, e as duas ficam na tela.
    desk.fake.releases(&[release(3, "v3", 3, ""), release(2, "v2", 2, "fixed crash"), release(1, "v1", 1, "")]);
    let third = only(desk.open().check(&[versions()], NOW).unwrap());
    assert_eq!(titles(&third.fresh), ["v3"]);
    assert_eq!(titles(&third.result.unwrap().changes), ["v2", "v3"]);
}

#[test]
fn marcar_como_visto_nao_engole_o_que_chegou_depois() {
    let desk = Desk::new();
    desk.fake.releases(&[release(1, "v1", 1, "")]);
    let mut monitor = desk.open();
    monitor.check(&[versions()], NOW).unwrap();
    desk.fake.releases(&[release(2, "v2", 2, ""), release(1, "v1", 1, "")]);
    let on_screen = only(monitor.check(&[versions()], NOW).unwrap()).result.unwrap();
    desk.fake.releases(&[release(3, "v3", 3, ""), release(2, "v2", 2, ""), release(1, "v1", 1, "")]);
    monitor.mark_seen(&versions(), &on_screen).unwrap();
    assert_eq!(titles(&only(desk.open().check(&[versions()], NOW).unwrap()).fresh), ["v3"]);
}

#[test]
fn rascunho_antigo_publicado_hoje_conta() {
    let desk = Desk::new();
    desk.fake.releases(&[release(9, "v9", 5, "")]);
    desk.open().check(&[versions()], NOW).unwrap();
    let mut draft = release(10, "v10", 7, "");
    draft["draft"] = json!(true);
    draft["published_at"] = Value::Null;
    desk.fake.releases(&[draft, release(4, "v4-corrigida", 6, ""), release(9, "v9", 5, "")]);
    assert_eq!(titles(&only(desk.open().check(&[versions()], NOW).unwrap()).fresh), ["v4-corrigida"]);
}

#[test]
fn versao_apagada_nao_faz_voltar_no_tempo() {
    let desk = Desk::new();
    desk.fake.releases(&[release(2, "v2", 2, ""), release(1, "v1", 1, "")]);
    desk.open().check(&[versions()], NOW).unwrap();
    desk.fake.releases(&[release(1, "v1", 1, "")]);
    let mut monitor = desk.open();
    let report = only(monitor.check(&[versions()], NOW).unwrap()).result.unwrap();
    assert_eq!(report.verdict(), Verdict::UpToDate);
    monitor.mark_seen(&versions(), &report).unwrap();
    desk.fake.releases(&[release(2, "v2", 2, ""), release(1, "v1", 1, "")]);
    assert!(only(desk.open().check(&[versions()], NOW).unwrap()).fresh.is_empty());
}

#[test]
fn projeto_que_ganha_a_primeira_versao_avisa() {
    let desk = Desk::new();
    desk.fake.releases(&[]);
    desk.open().check(&[versions()], NOW).unwrap();
    desk.fake.releases(&[release(1, "v1", 1, "")]);
    assert_eq!(titles(&only(desk.open().check(&[versions()], NOW).unwrap()).fresh), ["v1"]);
}

#[test]
fn historico_reescrito_avisa_uma_vez_e_recomeca() {
    let desk = Desk::new();
    desk.fake.elnino();
    desk.seen("BreadJS/elnino", Mark::Commit("0".repeat(40)));
    let mut monitor = desk.open();
    let checked = only(monitor.check(&[elnino()], NOW).unwrap());
    assert_eq!(checked.result.as_ref().unwrap().verdict(), Verdict::Rewritten);
    monitor.confirm_notified(&checked).unwrap();
    assert_eq!(only(desk.open().check(&[elnino()], NOW).unwrap()).result.unwrap().verdict(), Verdict::UpToDate);
}

#[test]
fn a_falha_de_um_nao_atrapalha_o_outro() {
    let desk = Desk::new();
    desk.fake.elnino();
    desk.seen("BreadJS/elnino", Mark::Commit(FROM.into()));
    desk.seen("a/b", Mark::Release("2026-12-01T10:00:00Z".into()));
    desk.fake.set("/repos/a/b/releases?per_page=30", 0, "");
    let old = State::load(&desk.file).unwrap();
    let all = desk.open().check(&[versions(), elnino()], NOW).unwrap();
    assert!(matches!(all[0].result, Err(Error::Offline)));
    assert!(all[1].result.is_ok());
    let new = State::load(&desk.file).unwrap();
    assert_eq!(new.get(&versions().repo), old.get(&versions().repo));
    assert_eq!(new.checked_at, Some(NOW));
}

#[test]
fn cada_recusa_vira_o_erro_certo() {
    let desk = Desk::new();
    let ask = |status, body: &str| {
        desk.fake.set("/repos/a/b/releases?per_page=30", status, body);
        only(desk.open().check(&[versions()], NOW).unwrap()).result.unwrap_err()
    };
    assert!(matches!(ask(401, ""), Error::BadToken));
    assert!(matches!(ask(403, ""), Error::Server(403)));
    assert!(matches!(ask(404, ""), Error::NotFound(_)));
    assert!(matches!(ask(429, ""), Error::RateLimited { .. }));
    assert!(matches!(ask(502, ""), Error::Server(502)));
    assert!(matches!(ask(200, "<html>"), Error::BadReply));
    assert!(!desk.file.exists());
}

#[test]
fn link_de_fora_nao_passa() {
    let desk = Desk::new();
    desk.seen("a/b", Mark::Release(String::new()));
    let mut fake = release(1, "v1", 1, "<b>oi</b>");
    fake["html_url"] = json!("https://github.com.exemplo.com/a/b/releases/tag/v1");
    desk.fake.releases(&[fake]);
    let change = only(desk.open().check(&[versions()], NOW).unwrap()).fresh.remove(0);
    assert_eq!(change.link, "https://github.com/a/b/releases");
    assert_eq!(change.notes, "<b>oi</b>");
}

#[test]
fn estado_ilegivel_nao_e_apagado() {
    let desk = Desk::new();
    fs::create_dir_all(desk.file.parent().unwrap()).unwrap();
    fs::write(&desk.file, "{quebrado").unwrap();
    assert!(matches!(Monitor::open(GitHub::with(desk.fake.clone()), desk.file.clone()), Err(Error::BadState(_))));
    assert_eq!(fs::read_to_string(&desk.file).unwrap(), "{quebrado");
}

#[test]
fn o_historico_vem_uma_vez_e_acompanha_o_que_foi_visto() {
    let desk = Desk::new();
    desk.fake.elnino();
    desk.seen("BreadJS/elnino", Mark::Commit(FROM.into()));
    let mut monitor = desk.open();
    let first = only(monitor.check(&[elnino()], NOW).unwrap());
    assert!(!first.past.is_empty() && first.past.len() <= 40);
    assert!(titles(&first.past).iter().all(|t| !t.starts_with("Merge ")));

    // Sem a resposta do histórico, a segunda verificação usa o que já tem.
    desk.fake.set(&before(FROM), 500, "");
    let second = only(monitor.check(&[elnino()], NOW).unwrap());
    assert_eq!(second.past, first.past);

    // Marcado como visto, o que era novo entra no fim do histórico, sem outra consulta.
    let report = second.result.unwrap();
    monitor.mark_seen(&elnino(), &report).unwrap();
    let third = only(monitor.check(&[elnino()], NOW).unwrap());
    assert_eq!(third.past.last(), report.changes.last());
    assert!(third.past.len() <= 40);
}

#[test]
fn sem_historico_a_verificacao_vale_do_mesmo_jeito() {
    let desk = Desk::new();
    desk.fake.elnino();
    desk.fake.set(&before(FROM), 500, "");
    desk.seen("BreadJS/elnino", Mark::Commit(FROM.into()));
    let checked = only(desk.open().check(&[elnino()], NOW).unwrap());
    assert!(checked.past.is_empty());
    assert_eq!(checked.result.unwrap().verdict(), Verdict::WorthUpdating);
}

#[test]
fn versoes_ja_trazem_o_historico_e_o_nome_atual() {
    let desk = Desk::new();
    desk.fake.releases(&[release(3, "v3", 3, ""), release(2, "v2", 2, ""), release(1, "v1", 1, "")]);
    desk.seen("a/b", Mark::Release("2026-12-02T10:00:00Z".into()));
    let checked = only(desk.open().check(&[versions()], NOW).unwrap());
    assert_eq!(titles(&checked.past), ["v1", "v2"]);
    assert_eq!(checked.result.unwrap().label, "v3");
}

#[test]
fn no_limite_do_github_o_app_para_de_perguntar() {
    let desk = Desk::new();
    let answer = |status, remaining| {
        let reply = Reply { status, remaining: Some(remaining), reset: Some(NOW + 1800), body: b"[]".to_vec(), ..Default::default() };
        desk.fake.0.lock().unwrap().insert("/repos/a/b/releases?per_page=30".into(), reply);
    };
    answer(403, 0);
    let mut monitor = desk.open();
    assert!(matches!(only(monitor.check(&[versions()], NOW).unwrap()).result, Err(Error::RateLimited { .. })));
    assert_eq!(monitor.next_check(), NOW + 1800);

    // Já funcionaria, mas ainda não é hora.
    answer(200, 60);
    assert!(only(monitor.check(&[versions()], NOW + 60).unwrap()).result.is_err());
    assert!(only(monitor.check(&[versions()], NOW + 1800).unwrap()).result.is_ok());
}

#[test]
fn a_proxima_e_em_uma_hora_ou_em_dez_minutos_se_falhou() {
    let desk = Desk::new();
    desk.fake.releases(&[]);
    let mut monitor = desk.open();
    assert_eq!(monitor.next_check(), 0);
    monitor.check(&[versions()], NOW).unwrap();
    assert_eq!(monitor.next_check(), NOW + 3600);
    desk.fake.set("/repos/a/b/releases?per_page=30", 0, "");
    monitor.check(&[versions()], NOW + 5).unwrap();
    assert_eq!(monitor.next_check(), NOW + 605);
    assert_eq!(monitor.checked_at(), Some(NOW));
}

#[test]
fn adicionar_descobre_como_acompanhar() {
    let desk = Desk::new();
    desk.fake.set("/repos/A/B", 200, r#"{"full_name": "a/b"}"#);
    desk.fake.releases(&[release(1, "v1", 1, "")]);
    let mut monitor = desk.open();
    let checked = monitor.add(&"A/B".parse().unwrap(), NOW).unwrap();
    assert_eq!((checked.project.repo.as_str(), checked.project.source), ("a/b", Source::Releases));
    assert_eq!(titles(&checked.past), ["v1"]);
    assert!(checked.fresh.is_empty());
    // Os outros projetos não foram verificados agora.
    assert_eq!((monitor.checked_at(), monitor.next_check()), (None, 0));

    desk.fake.elnino();
    desk.fake.set("/repos/breadjs/elnino", 200, r#"{"full_name": "BreadJS/elnino"}"#);
    desk.fake.set("/repos/BreadJS/elnino/releases?per_page=30", 200, "[]");
    let checked = monitor.add(&"breadjs/elnino".parse().unwrap(), NOW).unwrap();
    assert_eq!((checked.project.repo.as_str(), checked.project.source), ("BreadJS/elnino", Source::Commits));
}

#[test]
fn adicionar_diz_por_que_nao_deu() {
    let desk = Desk::new();
    let repo: Repo = "a/b".parse().unwrap();
    assert!(matches!(desk.open().add(&repo, NOW), Err(Error::NotFound(_))));
    desk.fake.set("/repos/a/b", 200, r#"{"full_name": "a/b"}"#);
    desk.fake.releases(&[]);
    desk.fake.set("/repos/a/b/commits/HEAD", 409, "");
    assert!(matches!(desk.open().add(&repo, NOW), Err(Error::EmptyRepo(_))));
    desk.fake.set("/repos/a/b", 429, "");
    let mut monitor = desk.open();
    assert!(matches!(monitor.add(&repo, NOW), Err(Error::RateLimited { .. })));
    // Durante a espera nem pergunta.
    desk.fake.set("/repos/a/b", 404, "");
    assert!(matches!(monitor.add(&repo, NOW + 1), Err(Error::RateLimited { .. })));
    assert!(!desk.file.exists());
}

#[test]
fn o_filtro_do_console_so_tira_firmware_de_outra_versao() {
    let desk = Desk::new();
    desk.seen("a/b", Mark::Release(String::new()));
    desk.fake.releases(&[
        release(1, "v1", 1, "Support for 14.42"),
        release(2, "v2", 2, "Support for 14.42\nfixed crash"),
        release(3, "v3", 3, "fixed crash on 14.42"),
        release(5, "v5", 5, "Add support for 14.42"),
        release(4, "v4", 4, "Supports firmware 1.00-14.42"),
    ]);
    let report = only(desk.open().check(&[versions()], NOW).unwrap()).result.unwrap();
    let kinds = |fw: &str| -> Vec<(String, Kind)> {
        report.for_console(fw.parse().unwrap()).changes.into_iter().map(|c| (c.title, c.kind)).collect()
    };
    assert_eq!(kinds("9.00"), [("v2".into(), Kind::Fix), ("v3".into(), Kind::Fix), ("v4".into(), Kind::Firmware)]);
    assert_eq!(kinds("14.42").len(), 5);
    assert_eq!(kinds("14.42")[1].1, Kind::Firmware);
}

#[test]
fn as_versoes_trazem_os_programas_do_ps5() {
    let desk = Desk::new();
    let mut one = release(1, "v1", 1, "");
    one["assets"] = json!([
        {"name": "App-PS4.elf", "size": 1, "digest": "sha256:AA"},
        {"name": "App-PS5.elf", "size": 2, "digest": "sha256:BB"},
        {"name": "antigo.elf", "size": 3, "digest": null},
        {"name": "App-PS5.elf.sha256", "size": 4, "digest": "sha256:CC"},
    ]);
    desk.fake.releases(&[release(2, "v2", 2, ""), one]);
    let report = only(desk.open().check(&[versions()], NOW).unwrap()).result.unwrap();
    assert_eq!(report.assets, [Asset { version: "v1".into(), prerelease: false, size: 2, sha256: "bb".into() }]);
}
