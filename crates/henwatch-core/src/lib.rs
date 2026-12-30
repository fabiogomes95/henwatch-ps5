//! Regras do HENwatch PS5, sem nada de interface nem de um sistema específico.
//!
//! O caminho normal é um [`Monitor`]: ele verifica os projetos, a interface mostra o
//! aviso e só então confirma, para nenhum aviso se perder se o app fechar no meio.
mod check;
mod console;
mod error;
#[cfg(test)]
mod fake_ftp;
mod firmware;
mod ftp;
mod github;
mod kind;
mod monitor;
mod project;
mod saves;
mod settings;
mod state;
mod store;
mod text;

pub use check::{Change, Report, Verdict};
pub use console::{Answer, Asset, Console, Reading, Stored, find_console, is_readable, newer_than, parse_address};
pub use error::{Error, Result};
pub use firmware::Firmware;
pub use github::{GitHub, Http, Reply, Transport};
pub use kind::Kind;
pub use monitor::{Checked, Monitor};
pub use project::{Project, Repo, Source, default_projects};
pub use saves::{Copied, SavedGame, Saves};
pub use settings::Settings;
pub use state::{Entry, Mark, State};
