//! Um cliente de FTP que só lê: entra, lista pastas e baixa. Não há como mandar outro comando daqui.
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{IpAddr, SocketAddr, TcpStream},
    time::Duration,
};

const TIMEOUT: Duration = Duration::from_secs(5);
/// Nenhuma lista de pasta chega perto disso.
const MAX_LIST: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Item {
    pub name: String,
    pub folder: bool,
    pub size: u64,
    /// Como o servidor escreveu. Serve só para saber se o arquivo mudou.
    pub date: String,
}

/// Tudo o que este cliente sabe pedir.
enum Ask<'a> {
    User,
    Pass,
    Binary,
    Passive,
    Enter(&'a str),
    List,
    Download(&'a str),
}

pub(crate) struct Ftp {
    host: IpAddr,
    control: BufReader<TcpStream>,
}

impl Ftp {
    pub fn open(host: IpAddr, port: u16) -> io::Result<Self> {
        let stream = connect(host, port)?;
        let mut ftp = Self { host, control: BufReader::new(stream) };
        expect(ftp.reply()?, 200..300)?;
        // Os servidores do PS5 aceitam qualquer nome.
        if (300..400).contains(&ftp.ask(&Ask::User)?.0) {
            expect(ftp.ask(&Ask::Pass)?, 200..300)?;
        }
        expect(ftp.ask(&Ask::Binary)?, 200..300)?;
        Ok(ftp)
    }

    /// Pasta que não existe é uma pasta vazia.
    pub fn list(&mut self, folder: &str) -> io::Result<Vec<Item>> {
        if !(200..300).contains(&self.ask(&Ask::Enter(folder))?.0) {
            return Ok(vec![]);
        }
        let mut raw = vec![];
        self.receive(&Ask::List, |data| data.take(MAX_LIST).read_to_end(&mut raw).map(drop))?;
        Ok(String::from_utf8_lossy(&raw).lines().filter_map(item).collect())
    }

    /// Entrega o conteúdo em pedaços a `eat`, até `max` bytes.
    pub fn download(&mut self, path: &str, max: u64, mut eat: impl FnMut(&[u8])) -> io::Result<()> {
        self.receive(&Ask::Download(path), |data| {
            let mut data = data.take(max);
            let mut piece = [0; 16 * 1024];
            loop {
                match data.read(&mut piece)? {
                    0 => return Ok(()),
                    n => eat(&piece[..n]),
                }
            }
        })
    }

    fn receive(&mut self, ask: &Ask, read: impl FnOnce(TcpStream) -> io::Result<()>) -> io::Result<()> {
        let (code, text) = self.ask(&Ask::Passive)?;
        let port = passive_port(&text).filter(|_| code == 227).ok_or_else(strange)?;
        // Só a porta interessa: o endereço da resposta poderia apontar para outra máquina.
        let data = connect(self.host, port)?;
        expect(self.ask(ask)?, 100..200)?;
        read(data)?;
        expect(self.reply()?, 200..300)
    }

    fn ask(&mut self, ask: &Ask) -> io::Result<(u16, String)> {
        let line = match ask {
            Ask::User => "USER anonymous".into(),
            Ask::Pass => "PASS henwatch".into(),
            Ask::Binary => "TYPE I".into(),
            Ask::Passive => "PASV".into(),
            Ask::Enter(path) => format!("CWD {path}"),
            Ask::List => "LIST".into(),
            Ask::Download(path) => format!("RETR {path}"),
        };
        // Uma quebra de linha num nome de arquivo viraria outro comando.
        if line.chars().any(char::is_control) {
            return Err(strange());
        }
        self.control.get_mut().write_all(format!("{line}\r\n").as_bytes())?;
        self.reply()
    }

    fn reply(&mut self) -> io::Result<(u16, String)> {
        // Uma resposta pode ter várias linhas; a última tem espaço depois do código.
        for _ in 0..100 {
            let mut line = String::new();
            if (&mut self.control).take(4096).read_line(&mut line)? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            if let Some(code) = line.get(..3).and_then(|c| c.parse().ok())
                && line.as_bytes().get(3) == Some(&b' ')
            {
                return Ok((code, line));
            }
        }
        Err(strange())
    }
}

fn connect(host: IpAddr, port: u16) -> io::Result<TcpStream> {
    let stream = TcpStream::connect_timeout(&SocketAddr::new(host, port), TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    Ok(stream)
}

fn expect((code, _): (u16, String), good: std::ops::Range<u16>) -> io::Result<()> {
    if good.contains(&code) { Ok(()) } else { Err(strange()) }
}

fn strange() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

/// `227 Entering Passive Mode (192,168,0,6,200,13)`.
fn passive_port(text: &str) -> Option<u16> {
    let numbers = text.split_once('(')?.1.split_once(')')?.0;
    let numbers: Vec<u8> = numbers.split(',').map(|n| n.trim().parse().ok()).collect::<Option<_>>()?;
    let [_, _, _, _, high, low] = numbers.as_slice() else { return None };
    Some(u16::from_be_bytes([*high, *low]))
}

/// `-rw-r--r-- 1 0 0 2338304 Dec 29 03:55 nexHEN-PS5.elf`.
fn item(line: &str) -> Option<Item> {
    let mut rest = line;
    let mut next = || {
        let word = rest.trim_start();
        let (word, after) = word.split_once(' ')?;
        rest = after;
        Some(word)
    };
    let mode = next()?;
    for _ in 0..3 {
        next()?;
    }
    let size = next()?.parse().ok()?;
    let date = [next()?, next()?, next()?].join(" ");
    let name = rest.trim_start().trim_end();
    (!matches!(name, "" | "." | "..") && !name.contains('/')).then(|| Item { name: name.into(), folder: mode.starts_with('d'), size, date })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_a_lista_do_ftpsrv() {
        let found = item("-rw-r--r-- 1 0 0 2338304 Dec 29 03:55 nexHEN PS5.elf\r").unwrap();
        assert_eq!(
            (found.name.as_str(), found.folder, found.size, found.date.as_str()),
            ("nexHEN PS5.elf", false, 2_338_304, "Dec 29 03:55")
        );
        assert!(item("drwxrwxrwx 2 0 0 65536 Dec 29 03:58 nexhen@local").unwrap().folder);
        for bad in ["", "total 3", "drwxrwxrwx 2 0 0 65536 Dec 29 07:38 ..", "-rw- 1 0 0 1 Dec 29 07:38 ../../x"] {
            assert_eq!(item(bad), None, "{bad}");
        }
    }

    #[test]
    fn acha_a_porta() {
        assert_eq!(passive_port("227 Entering Passive Mode (192,168,0,6,200,13).\r\n"), Some(51213));
        assert_eq!(passive_port("227 (1,2,3)"), None);
        assert_eq!(passive_port("227 (1,2,3,4,999,1)"), None);
    }
}
