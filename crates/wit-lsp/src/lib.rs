//! WIT language server.
//!
//! GitHub Releases provides native server archives for Linux (glibc and musl), macOS,
//! and Windows on x86-64 and ARM64.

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

    match std::env::var("RUST_LOG") {
        Ok(value) => EnvFilter::new(log_directives(&value)),
        Err(std::env::VarError::NotPresent) => {
            EnvFilter::new("warn,wit_lsp=info,wit_compiler=info")
        }
        Err(std::env::VarError::NotUnicode(_)) => EnvFilter::new("error"),
    }
}

// Keep existing filters effective after moving the server and TCP transport.
// Only rewrite target prefixes, never span names, field values or other crates.
fn log_directives(value: &str) -> String {
    use itertools::Itertools;

    value
        .split(',')
        .map(|directive| {
            for (old, new) in [
                ("wit_language_server", "wit_lsp"),
                ("wit_cli::language_server", "wit_lsp::transport"),
            ] {
                if let Some(rest) = directive.strip_prefix(old)
                    && (rest.is_empty() || rest.starts_with("::") || rest.starts_with(['=', '[']))
                {
                    return format!("{new}{rest}");
                }
            }
            directive.to_owned()
        })
        .join(",")
}

#[test]
fn legacy_log_targets_only_change_at_module_boundaries() {
    assert_eq!(
        log_directives(
            "warn,wit_language_server::workspace_files=off,wit_cli::language_server=off"
        ),
        "warn,wit_lsp::workspace_files=off,wit_lsp::transport=off"
    );
    let unrelated = "wit_language_server_tools=info,other[span{key=wit_language_server}]=debug";
    assert_eq!(log_directives(unrelated), unrelated);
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
