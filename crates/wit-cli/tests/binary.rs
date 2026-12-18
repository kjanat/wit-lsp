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
