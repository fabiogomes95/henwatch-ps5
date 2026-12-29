//! O que aparece na tela, montado a partir do que o núcleo encontrou. Só texto e ordem;
//! as regras ficam no `henwatch-core`.
use henwatch_core::{Change, Kind, Mark, Project, Report, Verdict};
use serde::Serialize;

/// Quantos traços cabem na linha da maré.
const TIDE: usize = 40;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Screen {
    /// Projetos com novidade.
    pub news: usize,
    pub checking: bool,
    /// Texto do rodapé.
    pub status: String,
    pub projects: Vec<Row>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    UpToDate,
    News,
    Worth,
    Checking,
    Failed,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub name: String,
    pub state: State,
    pub state_text: &'static str,
    /// Versão ou intervalo de commits, em largura fixa.
    pub range: String,
    pub date: String,
    /// Aviso no alto do painel: falha ou histórico reescrito.
    pub notice: Option<String>,
    pub tide: Vec<Tick>,
    pub fresh: usize,
    pub groups: Vec<Group>,
    pub binaries: String,
    pub link: String,
    pub link_text: String,
}

/// Um traço da linha da maré.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tick {
    /// Firmware e correção ficam acima da linha.
    pub above: bool,
    pub docs: bool,
    pub fresh: bool,
    pub title: String,
    pub date: String,
}

#[derive(Debug, Serialize)]
pub struct Group {
    pub name: &'static str,
    pub items: Vec<Item>,
}

#[derive(Debug, Serialize)]
pub struct Item {
    pub title: String,
    pub notes: String,
    pub prerelease: bool,
}

/// O que se sabe de um projeto no momento.
pub struct Known {
    pub project: Project,
    /// A última consulta que funcionou.
    pub report: Option<Report>,
    /// O motivo, se a última consulta falhou.
    pub failure: Option<String>,
    /// O que já tinha sido visto, do mais antigo ao mais novo.
    pub past: Vec<Change>,
    /// O que mostrar como versão atual quando não há novidade.
    pub current: String,
}

pub fn screen(all: &[Known], checking: bool, status: String) -> Screen {
    let projects: Vec<Row> = all.iter().map(|known| row(known, checking)).collect();
    let news = all.iter().filter(|k| k.report.as_ref().is_some_and(|r| r.verdict() != Verdict::UpToDate)).count();
    Screen { news, checking, status, projects }
}

fn row(known: &Known, checking: bool) -> Row {
    let report = known.report.as_ref();
    let verdict = report.map_or(Verdict::UpToDate, Report::verdict);
    let (state, state_text) = match verdict {
        _ if checking => (State::Checking, "Verificando"),
        _ if known.failure.is_some() => (State::Failed, "Não deu certo"),
        Verdict::UpToDate => (State::UpToDate, "Em dia"),
        Verdict::News => (State::News, "Tem novidade"),
        Verdict::Rewritten => (State::News, "Histórico reescrito"),
        Verdict::WorthUpdating => (State::Worth, "Vale atualizar"),
    };
    let changes = report.map(|r| r.changes.as_slice()).unwrap_or_default();
    let rewritten = "O autor reescreveu o histórico, e não dá para dizer o que mudou. Confira no GitHub.";
    let link = report.map_or_else(|| known.project.repo.page(), |r| r.link.clone());
    Row {
        name: known.project.name.clone(),
        state,
        state_text,
        range: range(&known.current, report),
        // A maior, e não a última: um commit antigo pode ter chegado agora por um PR.
        date: if changes.is_empty() { &known.past } else { changes }.iter().map(|c| c.date.clone()).max().unwrap_or_default(),
        notice: known.failure.clone().or_else(|| (verdict == Verdict::Rewritten).then(|| rewritten.into())),
        tide: tide(&known.past, changes),
        fresh: changes.len(),
        groups: groups(changes),
        binaries: report.map(|r| r.binaries.join(", ")).unwrap_or_default(),
        link,
        link_text: match changes.len() {
            0 | 1 => "Ver no GitHub".into(),
            n if report.is_some_and(|r| r.truncated) => format!("Ver os {n} e os anteriores no GitHub"),
            n => format!("Ver os {n} no GitHub"),
        },
    }
}

/// `v1.50`, ou `d4d069d → c8f63be` quando chegou algo.
fn range(current: &str, report: Option<&Report>) -> String {
    let Some((report, last)) = report.and_then(|r| Some((r, r.changes.last()?))) else {
        return current.into();
    };
    match &report.current {
        // O commit atual pode ser um merge, que não está na lista de mudanças.
        Mark::Commit(sha) => format!("{current} → {}", short(sha)),
        Mark::Release(_) => format!("{current} → {}", last.title),
    }
}

pub fn short(sha: &str) -> String {
    sha.chars().take(7).collect()
}

/// Os últimos traços. Se só o que é novo já não cabe, ficam os mais recentes.
fn tide(past: &[Change], fresh: &[Change]) -> Vec<Tick> {
    let all = past.iter().map(|c| (c, false)).chain(fresh.iter().map(|c| (c, true)));
    all.skip((past.len() + fresh.len()).saturating_sub(TIDE))
        .map(|(c, fresh)| Tick {
            above: matches!(c.kind, Kind::Firmware | Kind::Fix),
            docs: c.kind == Kind::Docs,
            fresh,
            title: c.title.clone(),
            date: c.date.clone(),
        })
        .collect()
}

/// As mudanças por tipo, do mais importante ao menos. Documentação só entra na contagem.
fn groups(changes: &[Change]) -> Vec<Group> {
    [
        (Kind::Firmware, "Firmware"),
        (Kind::Fix, "Correções"),
        (Kind::Feature, "Novidades"),
        (Kind::Performance, "Desempenho"),
        (Kind::Other, "Outras mudanças"),
    ]
    .into_iter()
    .filter_map(|(kind, name)| {
        // A mais nova primeiro.
        let items: Vec<Item> = changes
            .iter()
            .rev()
            .filter(|c| c.kind == kind)
            .map(|c| Item { title: c.title.clone(), notes: c.notes.clone(), prerelease: c.prerelease })
            .collect();
        (!items.is_empty()).then_some(Group { name, items })
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use henwatch_core::default_projects;

    fn change(n: usize, kind: Kind) -> Change {
        Change {
            id: format!("{n:040}"),
            kind,
            title: format!("mudança {n}"),
            notes: String::new(),
            prerelease: false,
            date: format!("2026-12-01T00:{:02}:00Z", n % 60),
            link: String::new(),
        }
    }

    fn known(past: usize, fresh: &[Kind]) -> Known {
        let changes: Vec<Change> = fresh.iter().enumerate().map(|(i, k)| change(past + i, *k)).collect();
        Known {
            project: default_projects().remove(0),
            report: Some(Report {
                changes,
                binaries: vec![],
                truncated: false,
                rewritten: false,
                link: "https://github.com/a/b".into(),
                current: Mark::Commit("c8f63be0".into()),
            }),
            failure: None,
            past: (0..past).map(|n| change(n, Kind::Other)).collect(),
            current: "abc1234".into(),
        }
    }

    #[test]
    fn a_mare_guarda_os_mais_recentes() {
        let row = row(&known(50, &[Kind::Fix, Kind::Docs]), false);
        assert_eq!(row.tide.len(), TIDE);
        assert_eq!(row.tide[0].title, "mudança 12");
        assert_eq!(row.tide.iter().filter(|t| t.fresh).count(), 2);
        assert!(row.tide[38].above && !row.tide[39].above && row.tide[39].docs);
    }

    #[test]
    fn mais_novidade_do_que_cabe_nao_quebra_a_mare() {
        let row = row(&known(3, &[Kind::Other; 60]), false);
        assert_eq!(row.tide.len(), TIDE);
        assert!(row.tide.iter().all(|t| t.fresh));
        assert_eq!(row.fresh, 60);
    }

    #[test]
    fn falha_nao_apaga_o_que_ja_se_sabia() {
        let mut known = known(2, &[Kind::Fix]);
        known.failure = Some("Sem resposta do GitHub.".into());
        let screen = screen(&[known], false, String::new());
        let row = &screen.projects[0];
        assert_eq!(row.state, State::Failed);
        assert_eq!(row.groups[0].name, "Correções");
        assert_eq!(screen.news, 1);
    }

    #[test]
    fn documentacao_nao_vira_grupo() {
        let row = row(&known(0, &[Kind::Docs]), false);
        assert_eq!(row.state, State::UpToDate);
        assert!(row.groups.is_empty());
        assert_eq!(row.fresh, 1);
    }

    #[test]
    fn projeto_sem_nada_nao_quebra() {
        let mut known = known(0, &[]);
        known.report = None;
        let row = row(&known, true);
        assert_eq!(row.state, State::Checking);
        assert_eq!((row.range.as_str(), row.date.as_str(), row.tide.len()), ("abc1234", "", 0));
        assert!(row.link.starts_with("https://github.com/"));
    }

    #[test]
    fn o_intervalo_vai_ate_o_commit_atual() {
        let mut known = known(1, &[Kind::Fix]);
        assert_eq!(row(&known, false).range, "abc1234 → c8f63be");
        if let Some(report) = &mut known.report {
            report.current = Mark::Release(String::new());
        }
        assert_eq!(row(&known, false).range, "abc1234 → mudança 1");
    }
}
