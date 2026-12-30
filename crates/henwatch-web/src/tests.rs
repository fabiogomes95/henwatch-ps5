#![allow(clippy::unwrap_used)]
use super::*;
use serde_json::{Value, json};

const NOW: u64 = 1_798_600_000;

/// Faz o papel da página: busca o que falta em `hub` até o pedido terminar.
fn talk(session: &mut Session, hub: &HashMap<&str, Value>, mut ask: Value) -> Value {
    for _ in 0..10 {
        let told: Value = serde_json::from_str(&session.answer(&ask.to_string())).unwrap();
        let want = told["want"].as_array().unwrap();
        if want.is_empty() {
            return told;
        }
        for path in want {
            let path = path.as_str().unwrap();
            assert!(ask["replies"][path].is_null(), "pediu de novo: {path}");
            ask["replies"][path] = hub.get(path).cloned().unwrap_or(json!({"status": 404, "body": ""}));
        }
    }
    panic!("não terminou");
}

fn ok(body: &Value) -> Value {
    json!({"status": 200, "body": body.to_string()})
}

fn release(tag: &str, day: u8) -> Value {
    json!({"id": day, "tag_name": tag, "name": tag, "body": "- Fix crash", "draft": false, "prerelease": false,
        "published_at": format!("2026-12-{day:02}T10:00:00Z"), "html_url": "https://github.com/a/b/releases/tag/x"})
}

fn check() -> Value {
    json!({"do": "check", "now": NOW, "replies": {}})
}

const LIST: &str = "/repos/a/b/releases?per_page=30";

fn hub() -> HashMap<&'static str, Value> {
    HashMap::from([("/repos/A/B", ok(&json!({"full_name": "a/b"}))), (LIST, ok(&json!([release("v1", 1)])))])
}

/// Uma sessão só com o projeto `a/b`.
fn session(hub: &HashMap<&str, Value>) -> (Session, Value) {
    let mut session = Session::default();
    for repo in ["BreadJS/elnino", "ItsJokerZz/nexHEN", "EchoStretch/kstuff-ng"] {
        talk(&mut session, hub, json!({"do": "remove", "repo": repo}));
    }
    let told = talk(&mut session, hub, json!({"do": "add", "address": "https://github.com/A/B", "now": NOW, "replies": {}}));
    (session, told)
}

#[test]
fn adiciona_e_guarda() {
    let hub = hub();
    let (mut session, told) = session(&hub);
    assert_eq!((&told["screen"]["projects"][0]["name"], &told["screen"]["addError"]), (&json!("b"), &Value::Null));
    assert_eq!(told["screen"]["projects"][0]["history"][0]["label"], "v1");
    let again = talk(&mut session, &hub, json!({"do": "add", "address": "a/B", "now": NOW, "replies": {}}));
    assert_eq!(again["screen"]["addError"], "b já está na lista.");
    let other = talk(&mut session, &hub, json!({"do": "add", "address": "a/nada", "now": NOW, "replies": {}}));
    assert_eq!(other["screen"]["addError"], "O repositório a/nada não existe ou é privado.");
}

#[test]
fn a_novidade_sobrevive_a_recarregar_e_some_ao_marcar() {
    let mut hub = hub();
    let (_, told) = session(&hub);
    hub.insert(LIST, ok(&json!([release("v2", 2), release("v1", 1)])));

    let mut session = Session::default();
    let open = talk(&mut session, &hub, json!({"do": "open", "saved": told["save"]}));
    assert_eq!(open["firmwares"][0], "14.42");
    let told = talk(&mut session, &hub, check());
    assert_eq!((&told["screen"]["news"], &told["screen"]["projects"][0]["range"]), (&json!(1), &json!("v1 → v2")));
    assert_eq!(told["screen"]["checkedAt"], NOW);
    let told = talk(&mut session, &hub, json!({"do": "seen"}));
    assert_eq!(told["screen"]["news"], 0);
    talk(&mut session, &hub, json!({"do": "open", "saved": told["save"]}));
    assert_eq!(talk(&mut session, &hub, check())["screen"]["news"], 0);
}

#[test]
fn sem_internet_e_com_limite_diz_o_motivo() {
    let mut hub = hub();
    let (mut session, _) = session(&hub);
    hub.insert(LIST, json!({"status": 0, "body": ""}));
    let told = talk(&mut session, &hub, check());
    let row = &told["screen"]["projects"][0];
    assert_eq!((&row["state"], &row["history"][0]["label"]), (&json!("failed"), &json!("v1")));
    hub.insert(LIST, json!({"status": 403, "body": "", "remaining": 0, "reset": NOW + 3000}));
    let told = talk(&mut session, &hub, check());
    assert!(told["screen"]["projects"][0]["notice"].as_str().unwrap().contains("limitou"));
    assert_eq!(told["nextCheck"], NOW + 3000);
}

#[test]
fn guardado_estragado_recomeca() {
    let mut session = Session::default();
    let told = talk(&mut session, &HashMap::new(), json!({"do": "open", "saved": "{quebrado"}));
    assert_eq!(told["screen"]["projects"].as_array().unwrap().len(), 3);
}
