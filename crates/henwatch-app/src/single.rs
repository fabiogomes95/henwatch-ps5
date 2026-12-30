//! Um HENwatch por vez: dois mexeriam na mesma lista de cópias. O segundo pede ao primeiro para aparecer e sai.
use std::{
    fs::{self, File, TryLockError},
    io,
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::Path,
    time::Duration,
};

pub enum Door {
    /// Este é o primeiro. O arquivo fica preso enquanto existir.
    Open(Entry),
    /// Já há um aberto, e ele foi avisado.
    Taken,
}

pub struct Entry {
    _lock: File,
    /// Quem bate aqui quer ver a janela. Só atende este computador.
    pub knocks: Option<TcpListener>,
}

pub fn enter(folder: &Path) -> io::Result<Door> {
    fs::create_dir_all(folder)?;
    let port = folder.join("aberto.porta");
    let lock = File::options().create(true).append(true).open(folder.join("aberto.trava"))?;
    match lock.try_lock() {
        Ok(()) => {
            let knocks = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok();
            let number = knocks.as_ref().and_then(|k| k.local_addr().ok()).map(|a| a.port().to_string());
            fs::write(port, number.unwrap_or_default())?;
            Ok(Door::Open(Entry { _lock: lock, knocks }))
        }
        Err(TryLockError::WouldBlock) => {
            // O primeiro pode ainda estar abrindo.
            for _ in 0..10 {
                let number = fs::read_to_string(&port).ok().and_then(|p| p.trim().parse::<u16>().ok());
                let address = number.map(|n| SocketAddr::from((Ipv4Addr::LOCALHOST, n)));
                if address.is_some_and(|a| TcpStream::connect_timeout(&a, Duration::from_millis(500)).is_ok()) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Ok(Door::Taken)
        }
        Err(TryLockError::Error(e)) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_segundo_bate_na_porta_do_primeiro() {
        let folder = tempfile::tempdir().unwrap();
        let Door::Open(first) = enter(folder.path()).unwrap() else { panic!("devia ser o primeiro") };
        assert!(matches!(enter(folder.path()).unwrap(), Door::Taken));
        assert!(first.knocks.as_ref().unwrap().accept().is_ok());
        drop(first);
        assert!(matches!(enter(folder.path()).unwrap(), Door::Open(_)));
    }
}
