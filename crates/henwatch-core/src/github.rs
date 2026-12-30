//! Conversa com a API do GitHub. Só leitura.
use crate::{Error, Project, Repo, Result, Source};
use serde::{Deserialize, de::DeserializeOwned};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(not(target_arch = "wasm32"))]
/// Uma comparação grande traz o conteúdo dos arquivos junto.
const MAX_BODY: u64 = 30 * 1024 * 1024;

/// A resposta crua, com o que interessa dos cabeçalhos.
#[derive(Debug, Clone, Default)]
pub struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
    pub remaining: Option<u64>,
    pub reset: Option<u64>,
    pub retry_after: Option<u64>,
}

/// Quem busca a resposta. Separado para os testes não usarem a internet.
pub trait Transport: Send + Sync {
    /// `path` começa com `/`. Só falha quando não houve resposta.
    fn get(&self, path: &str) -> Result<Reply>;
}

#[cfg(not(target_arch = "wasm32"))]
/// O transporte de verdade. Bloqueia: a interface chama fora da linha principal.
pub struct Http {
    agent: ureq::Agent,
    base: String,
    token: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Http {
    pub fn new(token: Option<String>) -> Self {
        // Só na compilação de teste, para abrir a janela contra um servidor local.
        #[cfg(debug_assertions)]
        if let Ok(base) = std::env::var("HENWATCH_API") {
            return Self::at(&base, None, Duration::from_secs(10));
        }
        Self::at("https://api.github.com", token, Duration::from_secs(30))
    }

    fn at(base: &str, token: Option<String>, timeout: Duration) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .https_only(base.starts_with("https://"))
            .user_agent(concat!("henwatch-ps5/", env!("CARGO_PKG_VERSION")))
            .build()
            .new_agent();
        Self { agent, base: base.into(), token }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Transport for Http {
    fn get(&self, path: &str) -> Result<Reply> {
        let mut call = self
            .agent
            .get(format!("{}{path}", self.base))
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(token) = &self.token {
            call = call.header("Authorization", format!("Bearer {token}"));
        }
        let mut reply = call.call().map_err(|_| Error::Offline)?;
        let number = |name: &str| reply.headers().get(name)?.to_str().ok()?.parse().ok();
        let (remaining, reset, retry_after) = (number("x-ratelimit-remaining"), number("x-ratelimit-reset"), number("retry-after"));
        // O limite por excesso de pressa vem em segundos de espera, e não em horário.
        let reset = retry_after.map(|wait: u64| unix_now().saturating_add(wait)).or(reset);
        let status = reply.status().as_u16();
        let body = match reply.body_mut().with_config().limit(MAX_BODY).read_to_vec() {
            Ok(body) => body,
            Err(ureq::Error::BodyExceedsLimit(_)) => return Err(Error::BadReply),
            Err(_) => return Err(Error::Offline),
        };
        Ok(Reply { status, body, remaining, reset, retry_after })
    }
}

#[derive(Deserialize)]
pub(crate) struct Commit {
    pub sha: String,
    pub commit: CommitText,
    #[serde(default)]
    pub parents: Vec<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
pub(crate) struct CommitText {
    pub message: String,
    pub committer: Option<Signature>,
}

#[derive(Deserialize)]
pub(crate) struct Signature {
    pub date: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct Comparison {
    pub total_commits: usize,
    pub commits: Vec<Commit>,
    #[serde(default)]
    pub files: Vec<File>,
}

#[derive(Deserialize)]
pub(crate) struct File {
    pub filename: String,
}

#[derive(Deserialize)]
pub(crate) struct Release {
    pub id: u64,
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub html_url: String,
    pub draft: bool,
    pub prerelease: bool,
    pub published_at: Option<String>,
    #[serde(default)]
    pub assets: Vec<ReleaseFile>,
}

#[derive(Deserialize)]
pub(crate) struct ReleaseFile {
    pub name: String,
    pub size: u64,
    /// `sha256:...`. Falta nos arquivos mais antigos.
    pub digest: Option<String>,
}

#[derive(Deserialize)]
struct RepoInfo {
    full_name: Repo,
}

#[derive(Clone)]
pub struct GitHub<T> {
    transport: T,
}

#[cfg(not(target_arch = "wasm32"))]
impl GitHub<Http> {
    pub fn new(token: Option<String>) -> Self {
        Self { transport: Http::new(token) }
    }
}

impl<T: Transport> GitHub<T> {
    pub fn with(transport: T) -> Self {
        Self { transport }
    }

    /// O commit atual do ramo principal, seja qual for o nome do ramo.
    pub(crate) fn head(&self, repo: &Repo) -> Result<String> {
        let commit: Commit = self.fetch(repo, "/commits/HEAD")?;
        // Vai para um endereço depois: só passa o que tem cara de commit.
        if is_sha(&commit.sha) { Ok(commit.sha) } else { Err(Error::BadReply) }
    }

    /// Os commits até `sha`, do mais novo ao mais antigo, com os merges.
    pub(crate) fn commits(&self, repo: &Repo, sha: &str) -> Result<Vec<Commit>> {
        self.fetch(repo, &format!("/commits?sha={sha}&per_page=100"))
    }

    /// `None` se o commit de partida sumiu, sinal de histórico reescrito.
    pub(crate) fn compare(&self, repo: &Repo, from: &str, to: &str) -> Result<Option<Comparison>> {
        match self.fetch(repo, &format!("/compare/{from}...{to}?per_page=100")) {
            Ok(comparison) => Ok(Some(comparison)),
            Err(Error::NotFound(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub(crate) fn releases(&self, repo: &Repo) -> Result<Vec<Release>> {
        self.fetch(repo, "/releases?per_page=30")
    }

    /// Acha o projeto e como acompanhá-lo: por versões, se já publicou alguma, ou por commits.
    pub(crate) fn discover(&self, repo: &Repo) -> Result<Project> {
        // O nome vem do GitHub: a pessoa pode ter digitado sem as maiúsculas, ou o projeto mudou de dono.
        let RepoInfo { full_name: repo } = self.fetch(repo, "")?;
        let source = if self.releases(&repo)?.iter().any(|r| !r.draft) {
            Source::Releases
        } else {
            match self.head(&repo) {
                Err(Error::Server(409)) => return Err(Error::EmptyRepo(repo.to_string())),
                head => _ = head?,
            }
            Source::Commits
        };
        Ok(Project { name: repo.name().into(), repo, source })
    }

    fn fetch<D: DeserializeOwned>(&self, repo: &Repo, path: &str) -> Result<D> {
        let reply = self.transport.get(&format!("/repos/{repo}{path}"))?;
        match reply.status {
            200 => serde_json::from_slice(&reply.body).map_err(|_| Error::BadReply),
            401 => Err(Error::BadToken),
            429 => Err(Error::RateLimited { reset: reply.reset }),
            // O 403 também serve para outras recusas; o limite se entrega pelos cabeçalhos.
            403 if reply.remaining == Some(0) || reply.retry_after.is_some() => Err(Error::RateLimited { reset: reply.reset }),
            404 => Err(Error::NotFound(repo.to_string())),
            other => Err(Error::Server(other)),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Segundos desde 1970. Relógio antes disso conta como zero.
pub(crate) fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub(crate) fn is_sha(raw: &str) -> bool {
    matches!(raw.len(), 40 | 64) && raw.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    /// Um servidor de uma resposta só. Devolve o endereço e o pedido recebido.
    fn serve(answer: &'static str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0; 4096];
            let read = stream.read(&mut buffer).unwrap();
            if answer.is_empty() {
                thread::sleep(Duration::from_millis(600));
            }
            stream.write_all(answer.as_bytes()).ok();
            String::from_utf8_lossy(&buffer[..read]).into_owned()
        });
        (base, handle)
    }

    fn local(base: &str, token: Option<&str>) -> Http {
        let mut http = Http::at(base, token.map(Into::into), Duration::from_millis(300));
        // Um proxy da máquina não pode entrar no meio do teste.
        http.agent = ureq::Agent::config_builder()
            .proxy(None)
            .timeout_global(Some(Duration::from_millis(300)))
            .http_status_as_error(false)
            .user_agent("teste")
            .build()
            .new_agent();
        http
    }

    #[test]
    fn manda_o_token_e_le_os_cabecalhos() {
        let (base, server) =
            serve("HTTP/1.1 403 Forbidden\r\nX-RateLimit-Remaining: 0\r\nX-RateLimit-Reset: 1798572900\r\nContent-Length: 2\r\n\r\n{}");
        let hub = GitHub::with(local(&base, Some("segredo")));
        let error = hub.head(&"a/b".parse().unwrap()).unwrap_err();
        assert!(matches!(error, Error::RateLimited { reset: Some(1_798_572_900) }), "{error:?}");
        let request = server.join().unwrap().to_lowercase();
        assert!(request.starts_with("get /repos/a/b/commits/head "), "{request}");
        assert!(request.contains("authorization: bearer segredo"));
        assert!(!error.to_string().contains("segredo"));
    }

    #[test]
    fn demora_demais_vira_sem_resposta() {
        let (base, server) = serve("");
        let hub = GitHub::with(local(&base, None));
        assert!(matches!(hub.head(&"a/b".parse().unwrap()), Err(Error::Offline)));
        assert!(!server.join().unwrap().to_lowercase().contains("authorization"));
    }
}
