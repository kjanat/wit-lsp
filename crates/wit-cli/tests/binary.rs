use std::process::Command;

#[test]
fn cli_exposes_parser_and_language_server() {
    for subcommand in ["parse", "language-server", "serve"] {
        let output = Command::new(env!("CARGO_BIN_EXE_wit-cli"))
            .args([subcommand, "--help"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{subcommand}");
    }
    let output = Command::new(env!("CARGO_BIN_EXE_wit-cli"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stdout.starts_with(b"wit-cli "));
}

#[test]
fn language_server_respects_log_restrictions() {
    for (filter, startup) in [
        (None, true),
        (Some(""), false),
        (Some("invalid=notalevel"), false),
        (Some("off,invalid=notalevel"), false),
        (Some("info,wit_lsp::transport=off"), false),
        (Some("info,wit_cli::language_server=off"), false),
        (Some("info,wit_language_server=off"), false),
        (Some("wit_lsp=info"), true),
    ] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_wit-cli"));
        cmd.args(["language-server", "--stdio"])
            .env_remove("CONNECT")
            .env_remove("LISTEN")
            .env_remove("STDIO")
            .env_remove("RUST_LOG");
        if let Some(value) = filter {
            cmd.env("RUST_LOG", value);
        }
        let output = cmd.output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stderr}");
        assert_eq!(
            stderr.contains("Starting server"),
            startup,
            "{filter:?}: {stderr}"
        );
    }
}
