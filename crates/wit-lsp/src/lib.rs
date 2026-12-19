#![recursion_limit = "256"]

#[cfg(test)]
#[macro_use]
extern crate pretty_assertions;

pub mod code_actions;
mod database;
mod middleware;
mod ops;
mod server;
mod transport;
mod utils;
mod workspace_files;

pub(crate) use crate::database::{Database, Db, Jar};

pub use crate::middleware::{CatchPanicError, LanguageServerService, PanicMessage};

pub use crate::transport::ServerArgs;

/// Shared log policy for the standalone server and the CLI.
///
/// A supplied `RUST_LOG` takes precedence even when empty. Keep valid directives
/// and fall back to errors only if none are usable.
pub fn log_filter() -> tracing_subscriber::EnvFilter {
    use tracing_subscriber::EnvFilter;

    if std::env::var_os("RUST_LOG").is_some() {
        EnvFilter::from_default_env()
    } else {
        EnvFilter::new("warn,wit_lsp=info,wit_compiler=info")
    }
}

/// The changelog for this crate.
pub(crate) const CHANGELOG: &str = include_str!("../CHANGELOG.md");

/// Create a new [`LanguageServerService`] that you can run with
/// [`tower_lsp::Server`].
pub fn service() -> (impl LanguageServerService, tower_lsp::ClientSocket) {
    let (service, socket) = crate::server::LanguageServer::service();
    let service = crate::middleware::wrap(service);

    (service, socket)
}
