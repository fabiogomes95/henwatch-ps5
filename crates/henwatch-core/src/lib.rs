//! Regras do HENwatch PS5, sem nada de interface nem de um sistema específico.
//!
//! O caminho normal é um [`Monitor`]: ele verifica os projetos, a interface mostra o
//! aviso e só então confirma, para nenhum aviso se perder se o app fechar no meio.
mod check;
mod error;
mod github;
mod kind;
mod monitor;
mod project;
mod state;
mod text;

pub use check::{Change, Report, Verdict};
pub use error::{Error, Result};
pub use github::{GitHub, Http, Reply, Transport};
pub use kind::Kind;
pub use monitor::{Checked, Monitor};
pub use project::{Project, Repo, Source, default_projects};
pub use state::{Entry, Mark, State};
