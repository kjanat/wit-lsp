use std::io::IsTerminal;

use clap::Parser;
use tracing_subscriber::EnvFilter;
use wit_language_server::ServerArgs;

/// WIT language server. Uses stdin and stdout by default.
#[derive(Parser)]
#[command(name = env!("CARGO_BIN_NAME"), version)]
struct Args {
    #[command(flatten)]
    server: ServerArgs,
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();
    // The builder drops malformed directives without inserting an implicit
    // ERROR directive. An empty filter means no user directives survived.
    let mut filter = EnvFilter::builder().from_env_lossy();
    if filter.to_string().is_empty() {
        filter = EnvFilter::new("warn,wit_language_server=info,wit_compiler=info");
    }
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .init();
    args.server.run()
}
