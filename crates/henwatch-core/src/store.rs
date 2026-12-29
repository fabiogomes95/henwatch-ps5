//! Leitura e gravação dos arquivos JSON do app.
use crate::{Error, Result};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::Path,
};

/// Arquivo que não existe é a primeira vez, não erro. `bad` diz qual arquivo está ilegível.
pub(crate) fn load<D: DeserializeOwned + Default>(path: &Path, bad: fn(String) -> Error) -> Result<D> {
    match fs::read(path) {
        Ok(raw) => serde_json::from_slice(&raw).map_err(|_| bad(path.display().to_string())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(D::default()),
        Err(e) => Err(e.into()),
    }
}

/// Troca atômica: se faltar luz no meio, fica o arquivo antigo inteiro.
pub(crate) fn save(value: &impl Serialize, path: &Path) -> Result<()> {
    let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(folder)?;
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(&serde_json::to_vec_pretty(value).map_err(std::io::Error::from)?)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}
