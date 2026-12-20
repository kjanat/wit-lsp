# WIT Language Server

Open a WIT file to start the language server over stdio. On first use, the
extension downloads the matching `wit-lsp` archive from GitHub Releases and
checks its SHA-256 digest. The extension host caches the server for later use.
Prebuilt servers are available for Linux x64, Windows x64, Intel macOS, and
Apple Silicon. The host needs `tar` to unpack the archive.

## Extension settings

- `wit-language-server.server.path` selects a local executable. Set it for an
  offline first launch or a platform without a release binary.
- `wit-language-server.server.mode` controls how an override starts. In
  `auto` mode (the default), `wit-lsp` and `wit-lsp.exe` run directly. All other
  overrides receive the `language-server` subcommand, including `wit`, `wit-cli`,
  renamed CLIs and wrappers. Choose `standalone` for a renamed server that
  accepts stdio connections directly, or `cli` to force the subcommand. Reload
  the window after changing the path or mode.
- `wit-language-server.server.extraEnv` supplies environment variables to the
  server. Set `RUST_LOG` to `warn,wit_lsp::workspace_files=off,wit_lsp::transport=off`
  to suppress workspace scan and read warnings and transport logs. Other
  warnings, such as rejected edits, can still include paths. Use `RUST_LOG=off`
  to disable tracing entirely.
