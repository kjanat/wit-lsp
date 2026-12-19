# WIT Language Server

Open a WIT file to start the bundled `wit-lsp` server over stdio.

## Extension settings

- `wit-language-server.server.path` overrides the bundled executable. Clear it
  to use the bundle. The extension passes `--stdio` to the server.
- `wit-language-server.server.mode` controls how an override starts. In
  `auto` mode (the default), `wit-lsp` and `wit-lsp.exe` run directly. All other
  overrides receive the `language-server` subcommand, including `wit`, `wit-cli`,
  renamed CLIs and wrappers. Choose `standalone` for a renamed server that
  accepts `--stdio` directly, or `cli` to force the subcommand. Reload the
  window after changing the path or mode.
- `wit-language-server.server.extraEnv` supplies environment variables to the
  server. Set `RUST_LOG` to `warn,wit_lsp::workspace_files=off,wit_lsp::transport=off`
  to suppress workspace scan and read warnings and transport logs. Other
  warnings, such as rejected edits, can still include paths. Use `RUST_LOG=off`
  to disable tracing entirely.
