# WIT Language Server

Open a WIT file to start the bundled `wit-lsp` server over stdio.

## Extension settings

- `wit-language-server.server.path` overrides the bundled executable. Clear it
  to use the bundled server or set it to the full path of a standalone
  `wit-lsp` binary. For `wit` and `wit-cli` (including `.exe`), the extension
  adds the `language-server` subcommand. Custom wrappers must accept `--stdio`.
  Reload the window after changing the path.
- `wit-language-server.server.extraEnv` supplies environment variables to the
  server. To suppress workspace paths and socket addresses in logs, set
  `RUST_LOG` to `warn,wit_lsp::workspace_files=off,wit_lsp::transport=off`.
