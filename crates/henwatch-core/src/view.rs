//! O que aparece na tela, montado a partir do que o núcleo encontrou. Só texto e ordem;
//! as regras ficam nos outros módulos. Serve à janela e ao site.
use crate::{Change, Checked, Firmware, Kind, Project, Report, Settings, Source, Verdict};
use serde::Serialize;

/// Quantos traços cabem na linha da maré.
const TIDE: usize = 40;
/// Quantas mudanças já vistas aparecem no histórico.
const SEEN: usize = 8;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Screen {
    /// Projetos com novidade.
    pub news: usize,
    pub headline: String,
    pub checking: bool,
    /// Última verificação que funcionou, em segundos desde 1970. O QML escreve a hora local.
    pub checked_at: Option<u64>,
    /// São dados de exemplo.
    pub sample: bool,
    /// Algo que atrapalha o app inteiro, como não conseguir gravar.
    pub problem: Option<String>,
    /// Uma notificação do sistema a disparar. A janela dispara e confirma.
    pub notification: Option<Note>,
    /// O firmware informado, ou vazio.
    pub firmware: String,
    /// Avisar só do que afeta esse firmware.
    pub only_mine: bool,
    /// Procurando um projeto para adicionar.
    pub adding: bool,
    /// Por que o último projeto não entrou na lista.
    pub add_error: Option<String>,
    /// Tela em que a janela abre. Só os exemplos usam: `settings` ou `add`.
    pub page: &'static str,
    pub console: ConsoleView,
    pub projects: Vec<Row>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsoleView {
    pub on: bool,
    pub address: String,
    /// Procurando na rede ou lendo.
    pub busy: Option<&'static str>,
    pub read_at: Option<u64>,
    /// Firmware que o próprio console informou.
    pub firmware: String,
    /// O que precisa ser corrigido: endereço errado, busca sem resultado.
    pub problem: Option<String>,
    /// O que a última leitura não conseguiu. Console desligado é normal, não é erro.
    pub hint: Option<String>,
}

/// O que há do projeto no console.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InConsole {
    pub text: String,
    /// A versão mais nova no GitHub, se o console tem uma anterior.
    pub newer: Option<String>,
    /// Quando foi lido, se a última tentativa não conseguiu.
    pub since: Option<u64>,
}

/// O texto de uma notificação do sistema.
#[derive(Debug, Serialize)]
pub struct Note {
    pub title: String,
    pub body: String,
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
    pub repo: String,
    /// O que o app acompanha nele.
    pub mode: &'static str,
    /// O resumo da mudança mais nova.
    pub latest: Option<String>,
    pub state: State,
    pub state_text: &'static str,
    /// Versão ou intervalo de commits, em largura fixa.
    pub range: String,
    pub date: String,
    /// Aviso no alto do painel: falha ou histórico reescrito.
    pub notice: Option<String>,
    /// O que dizer quando não há mudança para listar.
    pub quiet: Option<&'static str>,
    /// Quantas mudanças o filtro do console tirou da tela.
    pub hidden: Option<String>,
    /// O que há dele no console, se a leitura estiver ligada.
    pub console: Option<InConsole>,
    pub tide: Vec<Tick>,
    pub fresh: usize,
    /// Da mais nova à mais antiga: tudo o que é novo e um pouco do que já foi visto.
    pub history: Vec<Item>,
    pub binaries: String,
    pub link: String,
    pub link_text: String,
}

/// Um traço da linha da maré.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tick {
    /// O tipo, no singular.
    pub kind: &'static str,
    /// Firmware e correção ficam acima da linha.
    pub above: bool,
    pub docs: bool,
    pub fresh: bool,
    pub title: String,
    pub date: String,
}

#[derive(Debug, Serialize)]
pub struct Item {
    /// Commit curto ou versão.
    pub label: String,
    pub title: String,
    /// As notas inteiras, só no que é novo.
    pub notes: String,
    pub kind: &'static str,
    /// Firmware ou correção.
    pub above: bool,
    pub fresh: bool,
    pub prerelease: bool,
    pub date: String,
    pub link: String,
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

impl Known {
    /// Um projeto que ainda não foi consultado.
    pub fn new(project: Project, current: String) -> Self {
        Self { project, report: None, failure: None, past: vec![], current }
    }

    /// O mesmo projeto, sem o firmware que não serve para `mine`.
    fn for_console(&self, mine: Firmware) -> Self {
        Self {
            project: self.project.clone(),
            report: self.report.as_ref().map(|r| r.for_console(mine)),
            failure: self.failure.clone(),
            past: self.past.iter().filter_map(|c| c.for_console(mine)).collect(),
            current: self.current.clone(),
        }
    }

    /// Recebe o resultado de uma verificação. Se ela falhou, o que já estava na tela continua.
    pub fn update(&mut self, checked: &Checked) {
        match &checked.result {
            Ok(report) => {
                self.failure = None;
                // Sem novidade, o ponto visto e o atual são o mesmo.
                if report.changes.is_empty() && !report.rewritten {
                    self.current.clone_from(&report.label);
                }
                self.report = Some(report.clone());
                self.past.clone_from(&checked.past);
            }
            Err(e) => self.failure = Some(e.to_string()),
        }
    }

    /// Depois de `Marcar como visto`: o que era novo vira histórico.
    pub fn see(&mut self) {
        let Some(report) = &mut self.report else { return };
        self.current.clone_from(&report.label);
        self.past.append(&mut report.changes);
        report.binaries.clear();
        report.truncated = false;
        if std::mem::take(&mut report.rewritten) {
            // Os traços antigos são de um histórico que não existe mais.
            self.past.clear();
        }
    }
}

pub fn screen(all: &[Known], settings: &Settings, checking: bool) -> Screen {
    let filtered: Option<Vec<Known>> = settings.filter().map(|mine| all.iter().map(|known| known.for_console(mine)).collect());
    let shown = filtered.as_deref().unwrap_or(all);
    let mut projects: Vec<Row> = shown.iter().map(|known| row(known, checking)).collect();
    if let Some(mine) = settings.filter() {
        for (row, known) in projects.iter_mut().zip(all) {
            hide(row, known, mine);
        }
    }
    let all = shown;
    let news = all.iter().filter(|k| k.report.as_ref().is_some_and(|r| r.verdict() != Verdict::UpToDate)).count();
    let headline = match news {
        // Antes da primeira resposta não dá para dizer que não há nada.
        0 if all.iter().all(|k| k.report.is_none()) => String::new(),
        0 => "Nada novo".into(),
        1 => "1 novidade".into(),
        n => format!("{n} novidades"),
    };
    Screen {
        news,
        headline,
        checking,
        checked_at: None,
        sample: false,
        problem: None,
        notification: None,
        firmware: settings.firmware().map(|f| f.to_string()).unwrap_or_default(),
        only_mine: settings.filter().is_some(),
        adding: false,
        add_error: None,
        page: "",
        console: ConsoleView::default(),
        projects,
    }
}

/// Diz o que o filtro escondeu: sem isso, a tela afirmaria que não chegou nada.
fn hide(row: &mut Row, known: &Known, mine: Firmware) {
    let total = known.report.as_ref().map_or(0, |r| r.changes.len());
    row.hidden = match total - row.fresh {
        0 => return,
        1 => Some(format!("1 mudança de firmware escondida: não cita o {mine}.")),
        n => Some(format!("{n} mudanças de firmware escondidas: não citam o {mine}.")),
    };
    if row.fresh == 0 {
        row.quiet = None;
    }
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
        repo: known.project.repo.to_string(),
        mode: match known.project.source {
            Source::Commits => "commits · ramo principal",
            Source::Releases => "releases",
        },
        latest: changes.last().or(known.past.last()).map(summary).filter(|s| !s.is_empty()),
        state,
        state_text,
        range: range(&known.current, report),
        // A maior, e não a última: um commit antigo pode ter chegado agora por um PR.
        date: if changes.is_empty() { &known.past } else { changes }.iter().map(|c| c.date.clone()).max().unwrap_or_default(),
        notice: known.failure.clone().or_else(|| (verdict == Verdict::Rewritten).then(|| rewritten.into())),
        quiet: match report {
            Some(r) if r.changes.is_empty() && !r.rewritten => Some("Nada novo desde a última visita."),
            Some(r) if r.changes.iter().all(|c| c.kind == Kind::Docs) && !r.rewritten => {
                Some("Só a documentação mudou desde a última visita.")
            }
            _ => None,
        },
        hidden: None,
        console: None,
        tide: tide(&known.past, changes),
        fresh: changes.len(),
        history: history(&known.past, changes),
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
    let next = report.filter(|r| !r.changes.is_empty() || r.rewritten).map(|r| r.label.as_str());
    // A primeira versão de um projeto não tem ponto anterior.
    [Some(current), next].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" → ")
}

/// Os últimos traços. Se só o que é novo já não cabe, ficam os mais recentes.
fn tide(past: &[Change], fresh: &[Change]) -> Vec<Tick> {
    let all = past.iter().map(|c| (c, false)).chain(fresh.iter().map(|c| (c, true)));
    all.skip((past.len() + fresh.len()).saturating_sub(TIDE))
        .map(|(c, fresh)| Tick {
            kind: kind_name(c.kind),
            above: is_worth(c.kind),
            docs: c.kind == Kind::Docs,
            fresh,
            title: c.title.clone(),
            date: c.date.clone(),
        })
        .collect()
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Firmware => "Firmware",
        Kind::Fix => "Correção",
        Kind::Feature => "Novidade",
        Kind::Performance => "Desempenho",
        Kind::Other => "Outra mudança",
        Kind::Docs => "Documentação",
    }
}

fn is_worth(kind: Kind) -> bool {
    matches!(kind, Kind::Firmware | Kind::Fix)
}

fn history(past: &[Change], fresh: &[Change]) -> Vec<Item> {
    let new = fresh.iter().rev().take(TIDE).map(|c| (c, true));
    new.chain(past.iter().rev().take(SEEN).map(|c| (c, false)))
        .map(|(c, fresh)| Item {
            label: c.label.clone(),
            // As notas de uma versão nova já vêm inteiras embaixo: não repete a primeira linha.
            title: if fresh && !c.notes.is_empty() { own_title(c).into() } else { summary(c) },
            notes: if fresh { c.notes.clone() } else { String::new() },
            kind: kind_name(c.kind),
            above: is_worth(c.kind),
            fresh,
            prerelease: c.prerelease,
            date: c.date.clone(),
            link: c.link.clone(),
        })
        .collect()
}

/// O título sem o número da versão, que já aparece ao lado. Vazio se não sobra nada.
fn own_title(c: &Change) -> &str {
    let rest = c.title.strip_prefix(&c.label).unwrap_or(&c.title);
    let rest = if rest.len() == c.title.len() { rest } else { rest.trim_start_matches([':', '-', '–', '—', ' ']) };
    if rest.eq_ignore_ascii_case("release") { "" } else { rest }
}

/// Uma linha sobre a mudança: o título ou, se ele é só o número da versão, o começo das notas.
fn summary(c: &Change) -> String {
    let title = own_title(c);
    if !title.is_empty() {
        return title.into();
    }
    // Título de seção ("## What's Changed") não diz nada: procura a primeira linha de texto.
    let lines = || c.notes.lines().map(str::trim).filter(|l| !l.is_empty());
    let line = lines().find(|l| !l.starts_with('#')).or_else(|| lines().next()).unwrap_or_default();
    line.trim_start_matches(['#', '*', '-', '>', ' ']).replace(['`', '*'], "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Mark, default_projects};

    fn change(n: usize, kind: Kind) -> Change {
        Change {
            id: format!("{n:040}"),
            label: format!("{n:07}"),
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
                label: "c8f63be".into(),
                assets: vec![],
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
        assert_eq!([row.tide[0].kind, row.tide[38].kind, row.tide[39].kind], ["Outra mudança", "Correção", "Documentação"]);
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
        let screen = screen(&[known], &Settings::default(), false);
        let row = &screen.projects[0];
        assert_eq!(row.state, State::Failed);
        assert_eq!((row.history[0].kind, row.history[0].fresh), ("Correção", true));
        assert_eq!(screen.news, 1);
    }

    #[test]
    fn so_documentacao_continua_em_dia() {
        let row = row(&known(0, &[Kind::Docs]), false);
        assert_eq!(row.state, State::UpToDate);
        assert_eq!((row.fresh, row.history[0].kind), (1, "Documentação"));
    }

    #[test]
    fn o_historico_separa_o_novo_do_ja_visto() {
        let news = row(&known(20, &[Kind::Fix, Kind::Other]), false);
        assert_eq!(news.latest.as_deref(), Some("mudança 21"));
        assert_eq!(news.history.len(), 2 + SEEN);
        assert_eq!(news.history.iter().take_while(|i| i.fresh).count(), 2);
        assert_eq!((news.history[1].title.as_str(), news.history[2].title.as_str()), ("mudança 20", "mudança 19"));
        let calm = row(&known(3, &[]), false);
        assert_eq!((calm.latest.as_deref(), calm.history.len(), calm.mode), (Some("mudança 2"), 3, "commits · ramo principal"));
        assert!(calm.history.iter().all(|i| !i.fresh));
    }

    #[test]
    fn versao_sem_titulo_usa_as_notas() {
        let mut one = change(1, Kind::Fix);
        one.label = "v1.50".into();
        for (title, notes, says) in [
            ("v1.50", "## What's Changed\n\n* Fix `boot` on 14.42\n* x", "Fix boot on 14.42"),
            ("v1.50: Boot fix", "x", "Boot fix"),
            ("v1.50 RELEASE", "Adds cheats", "Adds cheats"),
            ("nexHEN v1.50", "x", "nexHEN v1.50"),
            ("v1.50", "# Fixes", "Fixes"),
            ("v1.50", "", ""),
        ] {
            (one.title, one.notes) = (title.into(), notes.into());
            assert_eq!(summary(&one), says, "{title}");
        }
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
    fn o_intervalo_vai_do_visto_ao_atual() {
        let mut known = known(1, &[Kind::Fix]);
        assert_eq!(row(&known, false).range, "abc1234 → c8f63be");
        known.current.clear();
        assert_eq!(row(&known, false).range, "c8f63be");
    }

    #[test]
    fn sem_resposta_ainda_nao_diz_que_nao_ha_nada() {
        let mut known = known(0, &[]);
        known.report = None;
        let screen = screen(&[known], &Settings::default(), true);
        assert_eq!(screen.headline, "");
        assert_eq!(screen.projects[0].quiet, None);
    }

    #[test]
    fn historico_reescrito_some_depois_de_visto() {
        let mut known = known(5, &[]);
        if let Some(report) = &mut known.report {
            report.rewritten = true;
        }
        assert_eq!(row(&known, false).state_text, "Histórico reescrito");
        assert!(row(&known, false).notice.is_some());
        known.see();
        let row = row(&known, false);
        assert_eq!((row.state, row.notice, row.tide.len(), row.range.as_str()), (State::UpToDate, None, 0, "c8f63be"));
    }

    #[test]
    fn o_filtro_esconde_e_diz_que_escondeu() {
        let mut settings = Settings::default();
        settings.set_firmware(Some("9.00".parse().unwrap()));
        let mut one = known(1, &[Kind::Firmware]);
        one.report.as_mut().unwrap().changes[0].title = "firmware: add 14.42".into();
        let mut two = known(1, &[Kind::Firmware, Kind::Fix]);
        two.report.as_mut().unwrap().changes[0].title = "firmware: add 14.42".into();
        let all = [one, two];
        assert_eq!(screen(&all, &settings, false).news, 2);

        settings.set_only_mine(true);
        let view = screen(&all, &settings, false);
        assert_eq!((view.news, view.only_mine, view.firmware.as_str()), (1, true, "9.00"));
        let row = &view.projects[0];
        assert_eq!((row.state, row.fresh, row.quiet), (State::UpToDate, 0, None));
        assert_eq!(row.hidden.as_deref(), Some("1 mudança de firmware escondida: não cita o 9.00."));
        assert_eq!((view.projects[1].fresh, view.projects[1].history[0].kind), (1, "Correção"));
    }
}
