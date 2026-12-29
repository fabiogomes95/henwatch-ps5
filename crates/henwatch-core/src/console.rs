//! O que dá para ler do PS5 pela rede de casa: o firmware e as versões guardadas dos projetos
//! que já vêm com o app. Só leitura. Guardado não é o mesmo que rodando.
use crate::{Error, Firmware, Repo, Result, ftp::Ftp, store, text};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    fmt::Write,
    io,
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
    path::Path,
    time::{Duration, Instant},
};

/// Um arquivo publicado numa versão, com a impressão digital que o GitHub informa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub version: String,
    pub prerelease: bool,
    pub size: u64,
    pub sha256: String,
}

/// Onde procurar um projeto no console.
struct Target {
    repo: &'static str,
    /// O nome dele no catálogo do Payload Manager.
    catalog: &'static str,
    /// O que o nome da pasta precisa ter, e o que não pode: `kstuff-lite` é outro projeto.
    folder: &'static str,
    not: &'static [&'static str],
    /// Pasta e nome de cópias em lugar fixo.
    fixed: &'static [(&'static str, &'static str)],
}

/// O ElNino fica de fora: é uma página da web, não um arquivo no console.
const TARGETS: [Target; 2] = [
    Target { repo: "itsjokerzz/nexhen", catalog: "nexhen", folder: "nexhen", not: &[], fixed: &[("/data/nexHEN", "latest.elf")] },
    Target {
        repo: "echostretch/kstuff-ng",
        catalog: "kstuff-ng",
        folder: "kstuff",
        not: &["lite", "toggle"],
        fixed: &[("/data/nexHEN/assets/services", "kstuff.elf")],
    },
];
/// Onde o Payload Manager guarda o que foi enviado e o que veio do catálogo.
const LIBRARIES: [&str; 2] = ["/data/pldmgr/payloads/local", "/data/pldmgr/payloads/repo"];

/// O que há de um projeto no console.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stored {
    Version(String),
    /// Tem um arquivo, mas não é nenhum dos publicados.
    Unknown,
    Missing,
}

/// A última leitura, guardada para mostrar com o console desligado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reading {
    pub firmware: Option<Firmware>,
    pub read_at: Option<u64>,
    stored: BTreeMap<String, Stored>,
    /// Quando as versões foram lidas: o firmware responde mesmo sem nada aberto no console.
    pub stored_at: Option<u64>,
}

impl Reading {
    /// Se o arquivo estragou, é só ler do console de novo.
    pub fn load(path: &Path) -> Self {
        store::load(path, Error::BadSettings).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        store::save(self, path)
    }

    pub fn stored(&self, repo: &Repo) -> Option<&Stored> {
        self.stored.get(&repo.key())
    }

    /// Junta o que acabou de chegar. O que não deu para ler agora continua como estava.
    pub fn update(&mut self, answer: &Answer, now: u64) {
        self.read_at = Some(now);
        self.firmware = answer.firmware.or(self.firmware);
        self.stored.extend(answer.stored.iter().map(|(k, v)| (k.clone(), v.clone())));
        if answer.open {
            self.stored_at = Some(now);
        }
    }
}

/// O que o console respondeu agora.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answer {
    pub firmware: Option<Firmware>,
    pub stored: BTreeMap<String, Stored>,
    /// O FTP respondeu: dá para confiar também no que não apareceu.
    pub open: bool,
}

/// As portas de cada serviço. Mudam só nos testes.
#[derive(Debug, Clone)]
struct Ports {
    discovery: u16,
    manager: u16,
    ftp: Vec<u16>,
}

impl Default for Ports {
    fn default() -> Self {
        // 2121 é a do ftpsrv e do nexHEN; 2120, a do zftpd.
        Self { discovery: 9302, manager: 8084, ftp: vec![2121, 2120] }
    }
}

/// Lê o console. Guarda a impressão digital do que já baixou, para não baixar de novo.
#[derive(Debug, Clone, Default)]
pub struct Console {
    ports: Ports,
    known: HashMap<(String, u64, String), String>,
}

/// Endereço da rede de casa. Fora dela, não há PS5 para ler.
pub fn parse_address(raw: &str) -> Result<Ipv4Addr> {
    raw.trim().parse().ok().filter(|ip: &Ipv4Addr| ip.is_private() || ip.is_link_local()).ok_or(Error::BadAddress)
}

/// Se um projeto pode ser procurado no console.
pub fn is_readable(repo: &Repo) -> bool {
    TARGETS.iter().any(|t| t.repo == repo.key())
}

/// A versão estável mais nova, se for depois de `mine`. Os arquivos vêm do mais antigo ao mais novo.
pub fn newer_than<'a>(assets: &'a [Asset], mine: &str) -> Option<&'a str> {
    let at = assets.iter().rposition(|a| a.version == mine)?;
    assets[at..].iter().rev().find(|a| !a.prerelease).map(|a| a.version.as_str()).filter(|v| *v != mine)
}

impl Console {
    /// `wanted` traz os arquivos publicados de cada projeto. Sem eles não há com o que comparar.
    pub fn read(&mut self, host: Ipv4Addr, wanted: &[(Repo, Vec<Asset>)]) -> Result<Answer> {
        let firmware = ask_firmware(host, self.ports.discovery);
        let mut answer = Answer { firmware, ..Answer::default() };
        let targets: Vec<(&Target, &[Asset])> = wanted
            .iter()
            .filter(|(_, assets)| !assets.is_empty())
            .filter_map(|(repo, assets)| Some((TARGETS.iter().find(|t| t.repo == repo.key())?, assets.as_slice())))
            .collect();
        if !targets.is_empty() {
            let ftp = self.ports.ftp.iter().find_map(|port| Ftp::open(IpAddr::V4(host), *port).ok());
            if let Some(mut ftp) = ftp
                && let Ok(stored) = self.look(&mut ftp, &targets)
            {
                answer.stored = stored;
                answer.open = true;
            }
            for (target, _) in &targets {
                // O que veio do catálogo tem versão anotada, e isso não depende do FTP.
                if !matches!(answer.stored.get(target.repo), Some(Stored::Version(_)))
                    && let Some(version) = ask_manager(host, self.ports.manager, target.catalog)
                {
                    answer.stored.insert(target.repo.into(), Stored::Version(version));
                }
            }
        }
        if answer == Answer::default() { Err(Error::ConsoleSilent) } else { Ok(answer) }
    }

    fn look(&mut self, ftp: &mut Ftp, targets: &[(&Target, &[Asset])]) -> io::Result<BTreeMap<String, Stored>> {
        let mut folders = vec![];
        for library in LIBRARIES {
            folders.extend(ftp.list(library)?.into_iter().filter(|i| i.folder).map(|i| (library, i.name)));
        }
        let mut found = BTreeMap::new();
        for (target, assets) in targets {
            let mut files = vec![];
            for (library, folder) in &folders {
                let lower = folder.to_lowercase();
                if lower.contains(target.folder) && !target.not.iter().any(|n| lower.contains(n)) {
                    let path = format!("{library}/{folder}");
                    let programs = ftp.list(&path)?.into_iter().filter(|i| !i.folder && i.name.to_lowercase().ends_with(".elf"));
                    files.extend(programs.map(|i| (format!("{path}/{}", i.name), i)));
                }
            }
            for (folder, name) in target.fixed {
                files.extend(ftp.list(folder)?.into_iter().filter(|i| i.name == *name).map(|i| (format!("{folder}/{name}"), i)));
            }
            let mut best = None;
            for (path, item) in &files {
                // Com outro tamanho não é nenhum dos publicados, e nem precisa baixar.
                if !assets.iter().any(|a| a.size == item.size) {
                    continue;
                }
                let sha = self.fingerprint(ftp, path, item.size, &item.date)?;
                best = best.max(assets.iter().rposition(|a| a.sha256 == sha));
            }
            let stored = match best {
                Some(at) => Stored::Version(assets[at].version.clone()),
                None if files.is_empty() => Stored::Missing,
                None => Stored::Unknown,
            };
            found.insert(target.repo.to_owned(), stored);
        }
        Ok(found)
    }

    fn fingerprint(&mut self, ftp: &mut Ftp, path: &str, size: u64, date: &str) -> io::Result<String> {
        let key = (path.to_owned(), size, date.to_owned());
        if let Some(sha) = self.known.get(&key) {
            return Ok(sha.clone());
        }
        let mut hash = Sha256::new();
        ftp.download(path, size + 1, |piece| hash.update(piece))?;
        let mut sha = String::with_capacity(64);
        for byte in hash.finalize() {
            _ = write!(sha, "{byte:02x}");
        }
        self.known.insert(key, sha.clone());
        Ok(sha)
    }
}

/// Procura um PS5 ligado na rede. Primeiro pergunta a todos de uma vez; se um firewall barrar
/// as respostas, pergunta a cada endereço da mesma faixa.
pub fn find_console() -> Result<Ipv4Addr> {
    let port = Ports::default().discovery;
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.set_broadcast(true)?;
    // Não manda nada: só faz o sistema dizer qual é o endereço deste computador.
    let mine = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).and_then(|s| s.connect(("192.0.2.1", 9)).and_then(|()| s.local_addr()));
    let neighbours: Vec<Ipv4Addr> = match mine.map(|a| a.ip()) {
        Ok(IpAddr::V4(ip)) if ip.is_private() => {
            let [a, b, c, me] = ip.octets();
            (1..255).filter(|n| *n != me).map(|n| Ipv4Addr::new(a, b, c, n)).collect()
        }
        _ => vec![],
    };
    for hosts in [&[Ipv4Addr::BROADCAST][..], &neighbours] {
        for _ in 0..2 {
            for host in hosts {
                socket.send_to(QUESTION, (*host, port)).ok();
            }
            if let Some((host, _)) = listen(&socket, Duration::from_millis(1200), |_| true) {
                return Ok(host);
            }
        }
    }
    Err(Error::NoConsole)
}

/// A pergunta padrão do PS5, a mesma do Uso Remoto. Ele responde sem nada instalado.
const QUESTION: &[u8] = b"SRCH * HTTP/1.1\ndevice-discovery-protocol-version:00030010\n\0";

fn ask_firmware(host: Ipv4Addr, port: u16) -> Option<Firmware> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // Na rede sem fio uma pergunta pode se perder.
    (0..3).find_map(|_| {
        socket.send_to(QUESTION, (host, port)).ok()?;
        listen(&socket, Duration::from_millis(700), |from| from == host)?.1
    })
}

/// Espera a resposta de um PS5. O firmware pode não vir.
fn listen(socket: &UdpSocket, wait: Duration, from: impl Fn(Ipv4Addr) -> bool) -> Option<(Ipv4Addr, Option<Firmware>)> {
    let end = Instant::now() + wait;
    let mut raw = [0; 2048];
    loop {
        let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        socket.set_read_timeout(Some(left)).ok()?;
        let Ok((size, SocketAddr::V4(sender))) = socket.recv_from(&mut raw) else { continue };
        let text = String::from_utf8_lossy(&raw[..size]);
        let field = |name: &str| text.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(':')).map(str::trim);
        if from(*sender.ip()) && field("host-type") == Some("PS5") {
            return Some((*sender.ip(), field("system-version").and_then(from_system)));
        }
    }
}

/// `14420001` é o 14.42.
fn from_system(raw: &str) -> Option<Firmware> {
    let digits = raw.get(..4).filter(|_| raw.len() == 8)?;
    let (major, minor) = digits.split_at(2);
    format!("{}.{minor}", major.parse::<u8>().ok()?).parse().ok()
}

/// A versão que o Payload Manager anotou, se a cópia veio do catálogo dele.
fn ask_manager(host: Ipv4Addr, port: u16, catalog: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Status {
        slots: Vec<Slot>,
    }
    #[derive(Deserialize)]
    struct Slot {
        kind: String,
        #[serde(default)]
        installed_version: String,
    }
    let agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(5))).proxy(None).max_redirects(0).build().new_agent();
    let mut reply = agent.get(format!("http://{host}:{port}/api/v1/status?id={catalog}")).call().ok()?;
    let body = reply.body_mut().with_config().limit(64 * 1024).read_to_vec().ok()?;
    let status: Status = serde_json::from_slice(&body).ok()?;
    let slot = status.slots.into_iter().find(|s| s.kind == "repo")?;
    Some(text::line(&slot.installed_version, 40)).filter(|v| !v.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::{TcpListener, TcpStream},
        sync::{Arc, Mutex},
        thread,
    };

    const HERE: Ipv4Addr = Ipv4Addr::LOCALHOST;

    /// Um FTP de mentira. Anota os comandos e responde com o que está em `files`.
    fn ftp(files: &'static [(&'static str, &'static [u8])]) -> (u16, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind((HERE, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let log = Arc::new(Mutex::new(vec![]));
        let seen = log.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                serve(stream.unwrap(), files, &seen);
            }
        });
        (port, log)
    }

    fn serve(mut out: TcpStream, files: &[(&str, &[u8])], seen: &Mutex<Vec<String>>) {
        let input = BufReader::new(out.try_clone().unwrap());
        let mut say = |text: &str| out.write_all(format!("{text}\r\n").as_bytes()).unwrap();
        say("220-oi\r\n220 pronto");
        let (mut here, mut data) = (String::new(), None::<TcpListener>);
        for line in input.lines().map_while(io::Result::ok) {
            seen.lock().unwrap().push(line.clone());
            let (verb, arg) = line.split_once(' ').unwrap_or((&line, ""));
            match verb {
                "USER" => say("331 senha"),
                "PASS" | "TYPE" => say("200 ok"),
                "CWD" if files.iter().any(|(p, _)| p.starts_with(&format!("{arg}/"))) => {
                    here = format!("{arg}/");
                    say("250 ok");
                }
                "PASV" => {
                    let listener = TcpListener::bind((HERE, 0)).unwrap();
                    let [high, low] = listener.local_addr().unwrap().port().to_be_bytes();
                    data = Some(listener);
                    // Endereço errado de propósito: o cliente só pode usar a porta.
                    say(&format!("227 ok (8,8,8,8,{high},{low})"));
                }
                "LIST" => {
                    say("150 vai");
                    let mut to = data.take().unwrap().accept().unwrap().0;
                    let mut names: Vec<String> = vec![];
                    for (path, body) in files {
                        let Some(rest) = path.strip_prefix(&here) else { continue };
                        let row = match rest.split_once('/') {
                            Some((folder, _)) => format!("drwxrwxrwx 2 0 0 65536 Dec 29 07:38 {folder}\r\n"),
                            None => format!("-rw-r--r-- 1 0 0 {} Dec 29 03:55 {rest}\r\n", body.len()),
                        };
                        if !names.contains(&row) {
                            to.write_all(row.as_bytes()).unwrap();
                            names.push(row);
                        }
                    }
                    drop(to);
                    say("226 fim");
                }
                "RETR" => {
                    say("150 vai");
                    let body = files.iter().find(|(p, _)| *p == arg).unwrap().1;
                    data.take().unwrap().accept().unwrap().0.write_all(body).unwrap();
                    say("226 fim");
                }
                _ => say("550 nao"),
            }
        }
    }

    /// Uma porta em que ninguém atende.
    fn closed() -> u16 {
        TcpListener::bind((HERE, 0)).unwrap().local_addr().unwrap().port()
    }

    fn asset(version: &str, body: &[u8]) -> Asset {
        let sha256 = Sha256::digest(body).iter().map(|b| format!("{b:02x}")).collect();
        Asset { version: version.into(), prerelease: false, size: body.len() as u64, sha256 }
    }

    fn wanted() -> Vec<(Repo, Vec<Asset>)> {
        vec![
            ("ItsJokerZz/nexHEN".parse().unwrap(), vec![asset("v1.10", b"nex velho"), asset("v1.50", b"nex novo!")]),
            ("EchoStretch/kstuff-ng".parse().unwrap(), vec![asset("v1.05", b"kst5"), asset("v1.06", b"kst6")]),
        ]
    }

    fn console(ftp: u16) -> Console {
        Console { ports: Ports { discovery: closed(), manager: closed(), ftp: vec![closed(), ftp] }, known: HashMap::new() }
    }

    #[test]
    fn reconhece_pelo_conteudo_e_so_le() {
        let (port, log) = ftp(&[
            ("/data/pldmgr/payloads/local/nexhen@local/nexHEN-PS5.elf", b"nex velho"),
            ("/data/pldmgr/payloads/local/nexhen@local/meta.json", b"{}"),
            ("/data/pldmgr/payloads/repo/kstuff-lite@1/kstuff.elf", b"kst6"),
            ("/data/pldmgr/payloads/repo/kstuff-ng-p2k/kstuff.elf", b"outro tamanho"),
        ]);
        let mut console = console(port);
        for _ in 0..2 {
            let answer = console.read(HERE, &wanted()).unwrap();
            assert!(answer.open);
            assert_eq!(answer.stored["itsjokerzz/nexhen"], Stored::Version("v1.10".into()));
            assert_eq!(answer.stored["echostretch/kstuff-ng"], Stored::Unknown);
        }
        let log = log.lock().unwrap();
        // Baixou uma vez só, e nunca o que não podia ser.
        assert_eq!(log.iter().filter(|l| l.starts_with("RETR")).count(), 1);
        assert!(log.iter().all(|l| ["USER", "PASS", "TYPE", "PASV", "CWD", "LIST", "RETR"].contains(&l.split(' ').next().unwrap())));
    }

    #[test]
    fn vale_a_copia_mais_nova_e_o_que_falta_e_dito() {
        let (port, _) = ftp(&[("/data/pldmgr/payloads/local/nexhen@local/a.elf", b"nex velho"), ("/data/nexHEN/latest.elf", b"nex novo!")]);
        let answer = console(port).read(HERE, &wanted()).unwrap();
        assert_eq!(answer.stored["itsjokerzz/nexhen"], Stored::Version("v1.50".into()));
        assert_eq!(answer.stored["echostretch/kstuff-ng"], Stored::Missing);
    }

    #[test]
    fn console_desligado_nao_apaga_o_que_se_sabia() {
        assert!(matches!(console(closed()).read(HERE, &wanted()), Err(Error::ConsoleSilent)));
        let mut reading = Reading::default();
        let stored = BTreeMap::from([("itsjokerzz/nexhen".to_owned(), Stored::Unknown)]);
        reading.update(&Answer { firmware: None, stored, open: true }, 10);
        reading.update(&Answer { firmware: "14.42".parse().ok(), ..Answer::default() }, 20);
        assert_eq!((reading.read_at, reading.stored_at), (Some(20), Some(10)));
        assert_eq!(reading.stored(&"ItsJokerZz/nexHEN".parse().unwrap()), Some(&Stored::Unknown));
    }

    #[test]
    fn le_o_firmware_da_resposta() {
        let ps5 = UdpSocket::bind((HERE, 0)).unwrap();
        let port = ps5.local_addr().unwrap().port();
        thread::spawn(move || {
            let mut raw = [0; 256];
            let (_, from) = ps5.recv_from(&mut raw).unwrap();
            ps5.send_to(b"HTTP/1.1 200 Ok\nhost-type:PS4\nsystem-version:11000001\n", from).unwrap();
            ps5.send_to(b"HTTP/1.1 620 Server Standby\nhost-type:PS5\nsystem-version:09600001\n", from).unwrap();
        });
        assert_eq!(ask_firmware(HERE, port), "9.60".parse().ok());
        assert_eq!(from_system("14420001"), "14.42".parse().ok());
        assert_eq!([from_system(""), from_system("1442"), from_system("ação0001")], [None; 3]);
    }

    #[test]
    fn so_aceita_endereco_de_casa() {
        assert!(parse_address(" 192.168.0.10 ").is_ok());
        for bad in ["", "8.8.8.8", "127.0.0.1", "192.168.0", "ps5.local", "192.168.0.10:21"] {
            assert!(parse_address(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn so_avisa_de_versao_estavel_mais_nova() {
        let mut all = vec![asset("v1", b"1"), asset("v2", b"2"), asset("v2", b"2b"), asset("v3", b"3")];
        all[3].prerelease = true;
        assert_eq!(newer_than(&all, "v1"), Some("v2"));
        assert_eq!(newer_than(&all, "v2"), None);
        assert_eq!(newer_than(&all, "v3"), None);
        assert_eq!(newer_than(&all, "v9"), None);
    }
}
