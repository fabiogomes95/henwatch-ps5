//! Guarda no computador cópias dos saves do PS5, em várias versões. No console, só leitura.
//!
//! O save é um arquivo criptografado: a cópia só serve no mesmo console e no mesmo usuário.
use crate::{Error, Result, ftp::Ftp, store, text};
use chrono::{DateTime, Days, Local};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, ErrorKind, Write},
    net::{IpAddr, Ipv4Addr},
    path::{Path, PathBuf},
};

const USERS: &str = "/user/home";
/// Onde ficam os saves de cada usuário: os de PS5 e os de PS4.
const KINDS: [&str; 2] = ["savedata_prospero", "savedata"];
/// Quantas cópias ficam de cada jogo, além da última de cada dia da semana.
const LATEST: usize = 10;
const DAYS: u64 = 7;
/// Começo do nome das pastas que ainda não terminaram.
const UNFINISHED: &str = ".copiando-";
const MAX_NAME: u64 = 256 * 1024;

/// As cópias guardadas e o que o console tinha em cada uma.
#[derive(Debug, Clone)]
pub struct Saves {
    folder: PathBuf,
    index: PathBuf,
    ports: Vec<u16>,
    /// Pelo caminho no console: `usuário/tipo/código`.
    games: BTreeMap<String, Game>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Game {
    name: String,
    /// Dentro da pasta das cópias.
    folder: String,
    seen: Vec<Seen>,
    /// O servidor só diz a hora com minutos, e o save pode mudar de novo no mesmo minuto.
    /// Por isso toda cópia é conferida mais uma vez na visita seguinte.
    sure: bool,
    copies: Vec<SaveCopy>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Seen {
    name: String,
    size: u64,
    date: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SaveCopy {
    at: u64,
    /// O nome da pasta: `2026-12-29_211756`.
    label: String,
    files: BTreeMap<String, String>,
}

/// Um jogo com cópia guardada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedGame {
    pub name: String,
    pub at: u64,
    pub copies: usize,
}

/// O que aconteceu numa visita ao console.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Copied {
    pub new: usize,
    /// Jogos que gravaram durante a cópia. Ela foi descartada.
    pub moved: Vec<String>,
    /// Jogos que o console não deixou ler.
    pub refused: Vec<String>,
}

enum Failure {
    /// O console parou de responder: não adianta tentar os outros.
    Gone,
    Refused,
    Moved,
    Disk(io::Error),
}

impl Failure {
    fn from_console(e: &io::Error) -> Self {
        if e.kind() == ErrorKind::InvalidData { Self::Refused } else { Self::Gone }
    }
}

impl Saves {
    /// `folder` guarda as cópias e `index`, a lista delas.
    pub fn open(folder: PathBuf, index: PathBuf) -> Result<Self> {
        let games = store::load(&index, Error::BadSettings)?;
        let saves = Self { folder, index, ports: vec![2121, 2120], games };
        // O app pode ter fechado no meio de uma cópia.
        for entry in fs::read_dir(&saves.folder).into_iter().flatten().flatten() {
            if entry.file_name().to_string_lossy().starts_with(UNFINISHED) {
                fs::remove_dir_all(entry.path()).ok();
            }
        }
        Ok(saves)
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Do save mais novo ao mais antigo.
    pub fn games(&self) -> Vec<SavedGame> {
        let mut all: Vec<SavedGame> = self
            .games
            .values()
            .filter_map(|g| Some(SavedGame { name: g.name.clone(), at: g.copies.last()?.at, copies: g.copies.len() }))
            .collect();
        all.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.name.cmp(&b.name)));
        all
    }

    /// Copia o que mudou. Demora: cada save é baixado duas vezes.
    pub fn copy(&mut self, host: Ipv4Addr) -> Result<Copied> {
        let host = IpAddr::V4(host);
        let port = self.ports.iter().copied().find(|port| Ftp::open(host, *port).is_ok()).ok_or(Error::ConsoleSilent)?;
        let connect = || Ftp::open(host, port).map_err(|_| Error::ConsoleSilent);
        let found = look(&mut connect()?).map_err(|_| Error::ConsoleSilent)?;
        let mut done = Copied::default();
        for (key, seen) in found {
            let known = self.games.get(&key);
            if known.is_some_and(|g| g.sure && g.seen == seen) {
                continue;
            }
            let mut ftp = connect()?;
            let code = key.rsplit('/').next().unwrap_or(&key).to_owned();
            let name = known.map(|g| g.name.clone()).filter(|n| *n != code).or_else(|| ask_name(&mut ftp, &code)).unwrap_or(code);
            match self.keep(&mut ftp, &key, &name, seen) {
                Ok(new) => done.new += usize::from(new),
                Err(Failure::Moved) => done.moved.push(name),
                Err(Failure::Refused) => done.refused.push(name),
                Err(Failure::Gone) => return Err(Error::ConsoleSilent),
                Err(Failure::Disk(e)) => return Err(e.into()),
            }
        }
        Ok(done)
    }

    /// Devolve se o conteúdo era mesmo novo.
    fn keep(&mut self, ftp: &mut Ftp, key: &str, name: &str, seen: Vec<Seen>) -> std::result::Result<bool, Failure> {
        let from = format!("{USERS}/{key}");
        fs::create_dir_all(&self.folder).map_err(Failure::Disk)?;
        let draft = tempfile::Builder::new().prefix(UNFINISHED).tempdir_in(&self.folder).map_err(Failure::Disk)?;
        let mut files = BTreeMap::new();
        for file in &seen {
            let out = File::create(draft.path().join(&file.name)).map_err(Failure::Disk)?;
            files.insert(file.name.clone(), download(ftp, &from, file, Some(out))?);
        }
        // Uma gravação no meio deixaria a cópia com metade de cada save.
        for file in &seen {
            if files.get(&file.name) != Some(&download(ftp, &from, file, None)?) {
                return Err(Failure::Moved);
            }
        }
        if list(ftp, &from).map_err(|e| Failure::from_console(&e))? != seen {
            return Err(Failure::Moved);
        }

        let mut game = self.games.get(key).cloned().unwrap_or_default();
        game.sure = game.seen == seen;
        game.seen = seen;
        if game.folder.is_empty() {
            game.folder = folder_for(key, name);
        }
        name.clone_into(&mut game.name);
        let new = game.copies.last().is_none_or(|last| last.files != files);
        let mut old = vec![];
        if new {
            let now = Local::now();
            let home = self.folder.join(&game.folder);
            fs::create_dir_all(&home).map_err(Failure::Disk)?;
            let label = free_label(&home, now);
            let copy = SaveCopy { at: now.timestamp().try_into().unwrap_or_default(), label, files };
            // Junto da cópia, para ela se explicar mesmo sem a lista do app.
            let about = serde_json::json!({ "jogo": name, "caminho": from, "sha256": copy.files });
            store::save(&about, &draft.path().join("copia.json")).map_err(|e| Failure::Disk(io::Error::other(e)))?;
            fs::rename(draft.keep(), home.join(&copy.label)).map_err(Failure::Disk)?;
            game.copies.push(copy);
            old = expired(&game.copies, now);
            game.copies.retain(|c| !old.contains(&c.label));
        }
        let home = self.folder.join(&game.folder);
        self.games.insert(key.into(), game);
        // Primeiro a lista: se faltar luz aqui, sobra uma pasta, mas não falta cópia.
        store::save(&self.games, &self.index).map_err(|e| Failure::Disk(io::Error::other(e)))?;
        for label in old.iter().filter(|l| is_plain(l)) {
            fs::remove_dir_all(home.join(label)).ok();
        }
        Ok(new)
    }
}

/// Os saves que há no console, por jogo.
fn look(ftp: &mut Ftp) -> io::Result<BTreeMap<String, Vec<Seen>>> {
    let mut found = BTreeMap::new();
    for user in ftp.list(USERS)?.into_iter().filter(|i| i.folder && is_plain(&i.name)) {
        for kind in KINDS {
            let games = ftp.list(&format!("{USERS}/{}/{kind}", user.name))?;
            // As pastas `sce_` são do sistema.
            for game in games.into_iter().filter(|i| i.folder && is_plain(&i.name) && !i.name.starts_with("sce_")) {
                let key = format!("{}/{kind}/{}", user.name, game.name);
                let seen = list(ftp, &format!("{USERS}/{key}"))?;
                if !seen.is_empty() {
                    found.insert(key, seen);
                }
            }
        }
    }
    Ok(found)
}

fn list(ftp: &mut Ftp, folder: &str) -> io::Result<Vec<Seen>> {
    let mut seen: Vec<Seen> = ftp
        .list(folder)?
        .into_iter()
        // `sce_bu_` é a segunda cópia que o próprio console faz. O save principal basta para voltar.
        .filter(|i| !i.folder && !i.name.starts_with("sdimg_sce_bu_") && !i.name.starts_with("sce_bu_"))
        .map(|i| Seen { name: i.name, size: i.size, date: i.date })
        .collect();
    seen.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(seen)
}

/// Baixa um arquivo, gravando em `out` se houver, e devolve a impressão digital.
fn download(ftp: &mut Ftp, folder: &str, file: &Seen, mut out: Option<File>) -> std::result::Result<String, Failure> {
    // Pular o arquivo deixaria a cópia incompleta sem ninguém saber.
    if !is_plain(&file.name) {
        return Err(Failure::Refused);
    }
    let (mut hash, mut size, mut disk) = (Sha256::new(), 0, Ok(()));
    ftp.download(&format!("{folder}/{}", file.name), file.size + 1, |piece| {
        hash.update(piece);
        size += piece.len() as u64;
        if let Some(out) = &mut out
            && disk.is_ok()
        {
            disk = out.write_all(piece);
        }
    })
    .map_err(|e| Failure::from_console(&e))?;
    disk.and_then(|()| out.map_or(Ok(()), |out| out.sync_all())).map_err(Failure::Disk)?;
    if size == file.size { Ok(text::hex(&hash.finalize())) } else { Err(Failure::Moved) }
}

/// O nome do jogo, se ele estiver instalado.
fn ask_name(ftp: &mut Ftp, code: &str) -> Option<String> {
    let folder = format!("/user/appmeta/{code}");
    ftp.list(&folder).ok()?.iter().find(|i| i.name == "param.json" && i.size <= MAX_NAME)?;
    let mut raw = vec![];
    ftp.download(&format!("{folder}/param.json"), MAX_NAME, |piece| raw.extend_from_slice(piece)).ok()?;
    let param: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    let names = param.get("localizedParameters")?;
    let name = names.get(names.get("defaultLanguage")?.as_str()?)?.get("titleName")?.as_str()?;
    Some(text::line(name, 80)).filter(|n| !n.is_empty())
}

/// Nome que serve de pasta ou arquivo em qualquer sistema, sem sair do lugar.
fn is_plain(name: &str) -> bool {
    let good = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
    !name.is_empty() && name.len() <= 200 && !name.starts_with('.') && !name.ends_with('.') && name.chars().all(good)
}

/// `10000001/Nome do jogo - PPSA00001`.
fn folder_for(key: &str, name: &str) -> String {
    let mut parts = key.split('/');
    let (user, code) = (parts.next().unwrap_or_default(), parts.next_back().unwrap_or_default());
    let clean: String = name.chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')).collect();
    match clean.trim() {
        "" => format!("{user}/{code}"),
        clean if clean == code => format!("{user}/{code}"),
        clean => format!("{user}/{clean} - {code}"),
    }
}

fn label(when: DateTime<Local>) -> String {
    when.format("%Y-%m-%d_%H%M%S").to_string()
}

fn free_label(home: &Path, now: DateTime<Local>) -> String {
    let first = label(now);
    let next = (2..).map(|n| format!("{first}-{n}"));
    std::iter::once(first.clone()).chain(next).find(|l| !home.join(l).exists()).unwrap_or(first)
}

/// As cópias que já podem sair: ficam as últimas e a última de cada dia da semana.
fn expired(copies: &[SaveCopy], now: DateTime<Local>) -> Vec<String> {
    let day = |label: &str| label.get(..10).unwrap_or_default().to_owned();
    let since = now.checked_sub_days(Days::new(DAYS - 1)).map(|d| day(&label(d))).unwrap_or_default();
    let mut days = BTreeSet::new();
    let newest_first = copies.iter().rev().enumerate();
    newest_first
        .filter(|(at, copy)| {
            let today = day(&copy.label);
            let last_of_day = days.insert(today.clone()) && today >= since;
            *at >= LATEST && !last_of_day
        })
        .map(|(_, copy)| copy.label.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_ftp::FakeFtp;

    const HERE: Ipv4Addr = Ipv4Addr::LOCALHOST;
    const GAME: &str = "/user/home/10000001/savedata_prospero/PPSA00001";

    fn console() -> FakeFtp {
        let ftp = FakeFtp::start();
        ftp.put(&format!("{GAME}/sdimg_Save"), b"um", "Dec 29 21:17");
        ftp.put(&format!("{GAME}/sdimg_sce_bu_Save"), b"segunda", "Dec 29 21:17");
        ftp.put("/user/home/10000001/savedata_prospero/sce_backup/x", b"sistema", "Dec 29 21:17");
        let param = r#"{"localizedParameters":{"defaultLanguage":"en-US","en-US":{"titleName":"Jogo: Um/Dois"}}}"#;
        ftp.put("/user/appmeta/PPSA00001/param.json", param.as_bytes(), "Dec 29 08:18");
        ftp
    }

    fn open(folder: &Path, ftp: &FakeFtp) -> Saves {
        let mut saves = Saves::open(folder.join("saves"), folder.join("saves.json")).unwrap();
        saves.ports = vec![ftp.port];
        saves
    }

    fn contents(saves: &Saves) -> Vec<Vec<u8>> {
        let game = saves.games.values().next().unwrap();
        game.copies.iter().map(|c| fs::read(saves.folder.join(&game.folder).join(&c.label).join("sdimg_Save")).unwrap()).collect()
    }

    #[test]
    fn copia_o_que_mudou_e_guarda_o_antigo() {
        let desk = tempfile::tempdir().unwrap();
        let ftp = console();
        let mut saves = open(desk.path(), &ftp);
        assert_eq!(saves.copy(HERE).unwrap(), Copied { new: 1, ..Copied::default() });
        // A segunda visita confere, e da terceira em diante não baixa mais nada.
        assert_eq!(saves.copy(HERE).unwrap().new, 0);
        let before = ftp.count("RETR");
        assert_eq!(saves.copy(HERE).unwrap().new, 0);
        assert_eq!(ftp.count("RETR"), before);

        ftp.put(&format!("{GAME}/sdimg_Save"), b"dois", "Dec 29 21:23");
        assert_eq!(saves.copy(HERE).unwrap().new, 1);
        assert_eq!(contents(&saves), [b"um".to_vec(), b"dois".to_vec()]);
        // Reaberto, continua sabendo. O save apagado no console fica aqui.
        ftp.remove(&format!("{GAME}/sdimg_Save"));
        let mut saves = open(desk.path(), &ftp);
        assert_eq!(saves.copy(HERE).unwrap(), Copied::default());
        let games = saves.games();
        assert_eq!((games.len(), games[0].name.as_str(), games[0].copies), (1, "Jogo: Um/Dois", 2));
        assert!(saves.folder().join("10000001/Jogo UmDois - PPSA00001").is_dir());
        assert!(ftp.only_read());
    }

    #[test]
    fn mudanca_no_mesmo_minuto_nao_passa_batida() {
        let desk = tempfile::tempdir().unwrap();
        let ftp = console();
        let mut saves = open(desk.path(), &ftp);
        saves.copy(HERE).unwrap();
        ftp.put(&format!("{GAME}/sdimg_Save"), b"UM", "Dec 29 21:17");
        assert_eq!(saves.copy(HERE).unwrap().new, 1);
        assert_eq!(contents(&saves), [b"um".to_vec(), b"UM".to_vec()]);
    }

    #[test]
    fn save_gravado_durante_a_copia_e_descartado() {
        let desk = tempfile::tempdir().unwrap();
        let ftp = console();
        let mut saves = open(desk.path(), &ftp);
        // Muda depois da primeira leitura, com a mesma data e o mesmo tamanho.
        ftp.after_download(&format!("{GAME}/sdimg_Save"), b"UM");
        let done = saves.copy(HERE).unwrap();
        assert_eq!((done.new, done.moved), (0, vec!["Jogo: Um/Dois".to_owned()]));
        assert!(saves.games().is_empty());
        assert_eq!(fs::read_dir(saves.folder()).unwrap().count(), 0);
        assert_eq!(saves.copy(HERE).unwrap().new, 1);
        assert_eq!(contents(&saves), [b"UM".to_vec()]);
    }

    #[test]
    fn console_desligado_e_nome_estranho() {
        let desk = tempfile::tempdir().unwrap();
        let ftp = console();
        ftp.put(&format!("{GAME}/..\\fora"), b"x", "Dec 29 21:17");
        let mut saves = open(desk.path(), &ftp);
        let done = saves.copy(HERE).unwrap();
        assert_eq!((done.new, done.refused.len()), (0, 1));
        saves.ports = vec![crate::fake_ftp::closed()];
        assert!(matches!(saves.copy(HERE), Err(Error::ConsoleSilent)));
    }

    #[test]
    fn copia_pela_metade_some_ao_abrir() {
        let desk = tempfile::tempdir().unwrap();
        let ftp = console();
        let left = desk.path().join("saves/.copiando-abc");
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(desk.path().join("saves/minha pasta")).unwrap();
        open(desk.path(), &ftp);
        assert!(!left.exists() && desk.path().join("saves/minha pasta").exists());
    }

    #[test]
    fn ficam_as_ultimas_e_uma_por_dia() {
        let now = Local::now();
        let at = |days: u64, n: u32| {
            let day = label(now.checked_sub_days(Days::new(days)).unwrap())[..10].to_owned();
            SaveCopy { at: 0, label: format!("{day}_{n:06}"), files: BTreeMap::new() }
        };
        let mut copies = vec![at(9, 1), at(6, 1), at(6, 2), at(3, 1)];
        copies.extend((1..=12).map(|n| at(0, n)));
        let gone: Vec<String> = [&copies[5], &copies[4], &copies[1], &copies[0]].iter().map(|c| c.label.clone()).collect();
        assert_eq!(expired(&copies, now), gone);
        // Quem ficou meses sem jogar não perde nada.
        assert!(expired(&[at(90, 1), at(80, 1)], now).is_empty());
    }
}
