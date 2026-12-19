use std::{
    io::Write,
    process::{Command, Stdio},
};

use serde_json::Value;

fn wit_lsp() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_wit-lsp"));
    command
        .env_remove("CONNECT")
        .env_remove("LISTEN")
        .env_remove("STDIO");
    command
}

#[test]
fn starts_language_server_over_stdio() {
    let request = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"capabilities":{}}}"#;
    for args in [&[][..], &["--stdio"]] {
        let mut child = wit_lsp()
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        write!(
            child.stdin.take().unwrap(),
            "Content-Length: {}\r\n\r\n{request}",
            request.len()
        )
        .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{args:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let (header, body) = stdout.split_once("\r\n\r\n").unwrap();
        assert_eq!(header, format!("Content-Length: {}", body.len()));
        let response: Value = serde_json::from_str(body).unwrap();
        assert_eq!(response["id"], 1);
        assert_eq!(response["result"]["serverInfo"]["name"], "wit-lsp");
        assert!(response["result"]["capabilities"].is_object(), "{response}");
    }
}

#[test]
fn version_uses_the_executable_name() {
    let output = wit_lsp().arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        concat!("wit-lsp ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn log_filter_only_uses_application_defaults_when_unset() {
    let output = wit_lsp().env_remove("RUST_LOG").output().unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Starting server"));

    let cases: &[(std::ffi::OsString, bool)] = &[
        ("wit_lsp=info".into(), true),
        ("off,invalid=notalevel".into(), false),
        ("error".into(), false),
        ("invalid=notalevel".into(), false),
        ("".into(), false),
        ("info,wit_lsp::transport=off".into(), false),
        ("info,wit_cli::language_server=off".into(), false),
        ("info,wit_language_server=off".into(), false),
        #[cfg(unix)]
        (std::os::unix::ffi::OsStringExt::from_vec(vec![0xff]), false),
    ];
    for (filter, expect_startup) in cases {
        let output = wit_lsp().env("RUST_LOG", filter).output().unwrap();
        assert!(output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            stderr.contains("Starting server"),
            *expect_startup,
            "{filter:?}: {stderr}"
        );
    }
}
