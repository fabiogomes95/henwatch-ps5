//! Um FTP de mentira para os testes. Anota os comandos e responde com os arquivos que recebeu.
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
};

const HERE: Ipv4Addr = Ipv4Addr::LOCALHOST;

#[derive(Default)]
struct Shared {
    files: BTreeMap<String, (Vec<u8>, String)>,
    log: Vec<String>,
    /// Troca o conteúdo de um arquivo assim que ele for baixado.
    trap: Option<(String, Vec<u8>)>,
}

pub(crate) struct FakeFtp {
    pub port: u16,
    shared: Arc<Mutex<Shared>>,
}

/// Uma porta em que ninguém atende.
pub(crate) fn closed() -> u16 {
    TcpListener::bind((HERE, 0)).unwrap().local_addr().unwrap().port()
}

impl FakeFtp {
    pub fn start() -> Self {
        let listener = TcpListener::bind((HERE, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let seen = shared.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let seen = seen.clone();
                thread::spawn(move || serve(stream.unwrap(), &seen));
            }
        });
        Self { port, shared }
    }

    pub fn put(&self, path: &str, body: &[u8], date: &str) {
        self.shared.lock().unwrap().files.insert(path.into(), (body.into(), date.into()));
    }

    pub fn remove(&self, path: &str) {
        self.shared.lock().unwrap().files.remove(path);
    }

    pub fn after_download(&self, path: &str, body: &[u8]) {
        self.shared.lock().unwrap().trap = Some((path.into(), body.into()));
    }

    pub fn count(&self, verb: &str) -> usize {
        self.shared.lock().unwrap().log.iter().filter(|l| l.starts_with(verb)).count()
    }

    pub fn only_read(&self) -> bool {
        let verb = |l: &String| ["USER", "PASS", "TYPE", "PASV", "CWD", "LIST", "RETR"].contains(&l.split(' ').next().unwrap());
        self.shared.lock().unwrap().log.iter().all(verb)
    }
}

fn serve(mut out: TcpStream, shared: &Mutex<Shared>) {
    let input = BufReader::new(out.try_clone().unwrap());
    // Quem testa a porta fecha sem se despedir.
    let mut say = |text: &str| out.write_all(format!("{text}\r\n").as_bytes()).ok();
    say("220-oi\r\n220 pronto");
    let (mut here, mut data) = (String::new(), None::<TcpListener>);
    for line in input.lines().map_while(Result::ok) {
        shared.lock().unwrap().log.push(line.clone());
        let (verb, arg) = line.split_once(' ').unwrap_or((&line, ""));
        let files = shared.lock().unwrap().files.clone();
        match verb {
            "USER" => say("331 senha"),
            "PASS" | "TYPE" => say("200 ok"),
            "CWD" if files.keys().any(|p| p.starts_with(&format!("{arg}/"))) => {
                here = format!("{arg}/");
                say("250 ok")
            }
            "PASV" => {
                let listener = TcpListener::bind((HERE, 0)).unwrap();
                let [high, low] = listener.local_addr().unwrap().port().to_be_bytes();
                data = Some(listener);
                // Endereço errado de propósito: o cliente só pode usar a porta.
                say(&format!("227 ok (8,8,8,8,{high},{low})"))
            }
            "LIST" => {
                say("150 vai");
                let mut to = data.take().unwrap().accept().unwrap().0;
                let mut names: Vec<String> = vec![];
                for (path, (body, date)) in &files {
                    let Some(rest) = path.strip_prefix(&here) else { continue };
                    let row = match rest.split_once('/') {
                        Some((folder, _)) => format!("drwxrwxrwx 2 0 0 65536 Dec 29 07:38 {folder}\r\n"),
                        None => format!("-rw-r--r-- 1 0 0 {} {date} {rest}\r\n", body.len()),
                    };
                    if !names.contains(&row) {
                        to.write_all(row.as_bytes()).unwrap();
                        names.push(row);
                    }
                }
                drop(to);
                say("226 fim")
            }
            "RETR" => {
                say("150 vai");
                data.take().unwrap().accept().unwrap().0.write_all(&files[arg].0).unwrap();
                let mut shared = shared.lock().unwrap();
                if let Some((path, body)) = shared.trap.take_if(|(path, _)| path == arg)
                    && let Some(file) = shared.files.get_mut(&path)
                {
                    file.0 = body;
                }
                say("226 fim")
            }
            _ => say("550 nao"),
        };
    }
}
