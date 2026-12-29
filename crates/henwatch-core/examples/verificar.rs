//! Verifica os projetos de verdade e mostra no terminal. Serve para testar o núcleo sem a janela.
//!
//! cargo run --example verificar                   grava em target/estado.json
//! cargo run --example verificar -- --desde SHA    mostra o que mudou no ElNino desde esse commit
use henwatch_core::{Entry, GitHub, Mark, Monitor, Verdict, default_projects};
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    path::PathBuf,
    process::ExitCode,
    time::{SystemTime, UNIX_EPOCH},
};

/// Sai com erro se algum projeto falhou.
fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut path = PathBuf::from("target/estado.json");
    let mut projects = default_projects();
    if let [flag, sha] = args.as_slice()
        && flag == "--desde"
    {
        projects.truncate(1);
        path = PathBuf::from("target/estado-desde.json");
        let entry = Entry { seen: Mark::Commit(sha.clone()), label: String::new(), notified: Default::default() };
        let state = BTreeMap::from([("projects", BTreeMap::from([(projects[0].repo.key(), entry)]))]);
        fs::create_dir_all("target")?;
        fs::write(&path, serde_json::to_vec(&state)?)?;
    }

    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let mut monitor = Monitor::open(GitHub::new(env::var("GITHUB_TOKEN").ok()), path)?;
    let mut code = ExitCode::SUCCESS;
    for checked in monitor.check(&projects, now)? {
        let report = match &checked.result {
            Ok(report) => report,
            Err(e) => {
                println!("{}: {e}", checked.project.name);
                code = ExitCode::FAILURE;
                continue;
            }
        };
        let verdict = match report.verdict() {
            Verdict::UpToDate => "Em dia",
            Verdict::News => "Tem novidade",
            Verdict::WorthUpdating => "Vale atualizar",
            Verdict::Rewritten => "O histórico foi reescrito",
        };
        println!("{}: {verdict} ({}, {} no histórico)", checked.project.name, report.label, checked.past.len());
        for change in &report.changes {
            println!("  [{:?}] {}", change.kind, change.title);
        }
        if !report.binaries.is_empty() {
            println!("  Executáveis alterados: {}", report.binaries.join(", "));
        }
        println!("  {}", report.link);
        monitor.confirm_notified(&checked)?;
    }
    Ok(code)
}
