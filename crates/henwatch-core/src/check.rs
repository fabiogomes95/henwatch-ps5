//! Compara um projeto com o que já foi visto.
use crate::{
    Entry, Firmware, GitHub, Kind, Mark, Project, Repo, Result, Source, Transport,
    github::{Commit, Release, is_sha},
    text,
};

/// Um arquivo publicado numa versão, com a impressão digital que o GitHub informa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub version: String,
    pub prerelease: bool,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// SHA do commit ou `id` da versão.
    pub id: String,
    /// Como aparece na tela: `c8f63be` ou `v1.50`.
    pub label: String,
    pub kind: Kind,
    /// Como o autor escreveu. Texto puro: a interface não interpreta.
    pub title: String,
    /// Notas da versão. Vazio em commit.
    pub notes: String,
    pub prerelease: bool,
    /// Data em ISO 8601, UTC.
    pub date: String,
    pub link: String,
}

impl Change {
    /// A mudança como interessa a quem está em `mine`. `None` se é só firmware de outras
    /// versões; se a mesma versão traz correção ou novidade, ela continua, com esse tipo.
    pub fn for_console(&self, mine: Firmware) -> Option<Self> {
        let lines = || std::iter::once(self.title.as_str()).chain(self.notes.lines());
        if self.kind != Kind::Firmware || lines().any(|l| Kind::of_title(l) == Kind::Firmware && mine.covered_by(l)) {
            return Some(self.clone());
        }
        // Numa linha de firmware, "add" e "support" falam do próprio firmware: só a correção conta.
        let rest = lines()
            .filter_map(|l| match (Kind::of_title(l), Kind::besides_firmware(l)) {
                (Kind::Firmware, Kind::Fix) => Some(Kind::Fix),
                (kind @ (Kind::Fix | Kind::Feature | Kind::Performance), _) => Some(kind),
                _ => None,
            })
            .min()?;
        Some(Self { kind: rest, ..self.clone() })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    UpToDate,
    /// Mudou, mas sem firmware nem correção.
    News,
    WorthUpdating,
    /// O autor reescreveu o histórico: não dá para dizer o que mudou.
    Rewritten,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Tudo o que chegou desde a última visita, do mais antigo ao mais novo.
    pub changes: Vec<Change>,
    /// Executáveis do PS5 que mudaram junto. Só no acompanhamento por commit.
    pub binaries: Vec<String>,
    /// Chegou mais do que o GitHub mostra de uma vez.
    pub truncated: bool,
    pub rewritten: bool,
    /// Página que mostra as mudanças.
    pub link: String,
    pub current: Mark,
    /// O ponto atual como aparece na tela: `c8f63be` ou `v1.50`. Vazio se não há versão.
    pub label: String,
    /// Os programas para PS5 de cada versão publicada, da mais antiga à mais nova.
    pub assets: Vec<Asset>,
}

impl Report {
    pub fn verdict(&self) -> Verdict {
        let best = self.changes.iter().map(|c| c.kind).min();
        match best {
            _ if self.rewritten => Verdict::Rewritten,
            Some(Kind::Firmware | Kind::Fix) => Verdict::WorthUpdating,
            _ if self.truncated => Verdict::News,
            None | Some(Kind::Docs) => Verdict::UpToDate,
            Some(_) => Verdict::News,
        }
    }

    /// O que ainda não virou notificação. Documentação não incomoda ninguém.
    pub fn unnotified<'a>(&'a self, entry: &'a Entry) -> impl Iterator<Item = &'a Change> {
        self.changes.iter().filter(|c| c.kind != Kind::Docs && !entry.notified.contains(&c.id))
    }

    /// O relatório sem o firmware que não serve para `mine`.
    pub fn for_console(&self, mine: Firmware) -> Self {
        Self { changes: self.changes.iter().filter_map(|c| c.for_console(mine)).collect(), ..self.clone() }
    }

    fn quiet(link: String, current: Mark, label: String) -> Self {
        Self { changes: vec![], binaries: vec![], truncated: false, rewritten: false, link, current, label, assets: vec![] }
    }
}

/// Sem `seen`, só registra o ponto de partida.
/// Quantas mudanças antigas guardar para o histórico na tela.
pub(crate) const PAST: usize = 40;

/// O relatório e, quando já veio na mesma resposta, o que estava visto antes.
type Found = (Report, Option<Vec<Change>>);

pub(crate) fn check<T: Transport>(hub: &GitHub<T>, project: &Project, seen: Option<&Mark>) -> Result<Found> {
    match (project.source, seen) {
        (Source::Commits, Some(Mark::Commit(from))) => commits(hub, &project.repo, Some(from)),
        (Source::Releases, Some(Mark::Release(from))) => releases(hub, &project.repo, Some(from)),
        // Primeira vez, ou o projeto trocou de commit para versão: recomeça.
        (Source::Commits, _) => commits(hub, &project.repo, None),
        (Source::Releases, _) => releases(hub, &project.repo, None),
    }
}

/// O que já estava visto em `mark`, do mais antigo ao mais novo. Só o acompanhamento por
/// commit precisa perguntar; o de versões já recebe tudo junto.
pub(crate) fn past<T: Transport>(hub: &GitHub<T>, repo: &Repo, mark: &Mark) -> Result<Vec<Change>> {
    let Mark::Commit(sha) = mark else { return Ok(vec![]) };
    let single = hub.commits(repo, sha)?.into_iter().filter(|c| c.parents.len() < 2);
    let mut found: Vec<Change> = single.filter_map(|c| from_commit(repo, c)).take(PAST).collect();
    found.reverse();
    Ok(found)
}

fn commits<T: Transport>(hub: &GitHub<T>, repo: &Repo, from: Option<&str>) -> Result<Found> {
    let to = hub.head(repo)?;
    let label: String = to.chars().take(7).collect();
    let page = format!("{}/commits", repo.page());
    let Some(from) = from.filter(|from| *from != to) else {
        return Ok((Report::quiet(page, Mark::Commit(to), label), None));
    };
    // Compara por SHA, não por data: um PR antigo aceito hoje traz commits com data velha.
    let comparison = if is_sha(from) { hub.compare(repo, from, &to)? } else { None };
    let Some(comparison) = comparison else {
        return Ok((Report { rewritten: true, ..Report::quiet(page, Mark::Commit(to), label) }, None));
    };
    let link = format!("{}/compare/{from}...{to}", repo.page());
    let report = Report {
        truncated: comparison.total_commits > comparison.commits.len(),
        // Merge não conta: os commits dele já vêm na lista.
        changes: comparison.commits.into_iter().filter(|c| c.parents.len() < 2).filter_map(|c| from_commit(repo, c)).collect(),
        binaries: comparison.files.iter().filter(|f| is_binary(&f.filename)).map(|f| text::line(&f.filename, 200)).collect(),
        rewritten: false,
        link,
        current: Mark::Commit(to),
        label,
        assets: vec![],
    };
    Ok((report, None))
}

fn releases<T: Transport>(hub: &GitHub<T>, repo: &Repo, from: Option<&str>) -> Result<Found> {
    let mut found: Vec<(String, Release)> =
        hub.releases(repo)?.into_iter().filter(|r| !r.draft).filter_map(|r| Some((r.published_at.clone()?, r))).collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let newest = found.last().map(|r| r.0.clone()).unwrap_or_default();
    let label = found.last().map(|r| text::line(&r.1.tag_name, 100)).unwrap_or_default();
    let page = format!("{}/releases", repo.page());
    let total = found.len();
    let assets = found.iter().flat_map(|(_, r)| programs(r)).collect();
    let fresh = match from {
        Some(from) => found.split_off(found.partition_point(|r| r.0.as_str() <= from)),
        None => vec![],
    };
    let convert = |list: Vec<(String, Release)>| list.into_iter().map(|(date, r)| from_release(repo, date, r)).collect();
    let report = Report {
        // A página inteira é nova, então pode haver mais atrás.
        truncated: total >= 30 && fresh.len() == total,
        changes: convert(fresh),
        assets,
        // Se a versão mais nova foi apagada, não volta no tempo.
        ..Report::quiet(page, Mark::Release(newest.max(from.unwrap_or_default().to_owned())), label)
    };
    Ok((report, Some(convert(found))))
}

/// Só o que serve para reconhecer uma cópia no PS5.
fn programs(r: &Release) -> impl Iterator<Item = Asset> {
    r.assets.iter().filter_map(|file| {
        let name = file.name.to_lowercase();
        let sha256 = file.digest.as_deref()?.strip_prefix("sha256:")?.to_lowercase();
        (name.ends_with(".elf") && !name.contains("ps4")).then(|| Asset {
            version: text::line(&r.tag_name, 100),
            prerelease: r.prerelease,
            size: file.size,
            sha256,
        })
    })
}

fn from_commit(repo: &Repo, c: Commit) -> Option<Change> {
    let title = text::line(&c.commit.message, 200);
    is_sha(&c.sha).then(|| Change {
        kind: Kind::of_title(&title),
        title,
        notes: String::new(),
        prerelease: false,
        date: c.commit.committer.and_then(|s| s.date).unwrap_or_default(),
        link: format!("{}/commit/{}", repo.page(), c.sha),
        label: c.sha.chars().take(7).collect(),
        id: c.sha,
    })
}

fn from_release(repo: &Repo, date: String, r: Release) -> Change {
    let tag = text::line(&r.tag_name, 100);
    let name = text::line(r.name.as_deref().unwrap_or_default(), 200);
    let notes = text::block(r.body.as_deref().unwrap_or_default(), 4000);
    // O endereço vem na resposta: só vale se for mesmo deste repositório.
    let page = format!("{}/releases", repo.page());
    let ours = r.html_url.to_lowercase().starts_with(&format!("{}/", page.to_lowercase()));
    Change {
        id: r.id.to_string(),
        label: tag.clone(),
        kind: Kind::of_release(&name, &notes),
        title: if name.is_empty() || name == tag {
            tag
        } else if name.contains(&tag) {
            name
        } else {
            format!("{tag}: {name}")
        },
        notes,
        prerelease: r.prerelease,
        date,
        link: if ours { r.html_url } else { page },
    }
}

fn is_binary(path: &str) -> bool {
    let lower = path.to_lowercase();
    [".elf", ".bin", ".prx", ".sprx"].iter().any(|end| lower.ends_with(end))
}
