//! Regras do HENwatch PS5, sem nada de interface nem de um sistema específico.
//!
//! O caminho normal é um [`Monitor`]: ele verifica os projetos, a interface mostra o
//! aviso e só então confirma, para nenhum aviso se perder se o app fechar no meio.
//!
//! No navegador não há disco nem rede local: ficam de fora os arquivos, o `Http` e a leitura do console.
mod check;
#[cfg(not(target_arch = "wasm32"))]
mod console;
mod error;
#[cfg(test)]
mod fake_ftp;
mod firmware;
#[cfg(not(target_arch = "wasm32"))]
mod ftp;
mod github;
mod kind;
mod monitor;
mod project;
mod settings;
mod state;
#[cfg(not(target_arch = "wasm32"))]
mod store;
mod text;
pub mod view;

pub use check::{Asset, Change, Report, Verdict};
#[cfg(not(target_arch = "wasm32"))]
pub use console::{Answer, Console, Reading, Stored, find_console, is_readable, newer_than, parse_address};
pub use error::{Error, Result};
pub use firmware::Firmware;
#[cfg(not(target_arch = "wasm32"))]
pub use github::Http;
pub use github::{GitHub, Reply, Transport};
pub use kind::Kind;
pub use monitor::{Checked, Monitor};
pub use project::{Project, Repo, Source, default_projects};
pub use settings::Settings;
pub use state::{Entry, Mark, State};
