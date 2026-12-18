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
