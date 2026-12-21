# wit-lsp

[![Continuous Integration](https://github.com/kjanat/wit-lsp/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/kjanat/wit-lsp/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/kjanat/wit-lsp/branch/master/graph/badge.svg)](https://app.codecov.io/gh/kjanat/wit-lsp)

([API Docs][api-docs] | [Code Coverage][coverage] | [Error Code Index][error-codes])

A language server for [WIT][wit], the interface definition language of the
WebAssembly Component Model. This is a fork of
[Michael-F-Bryan's wit-lsp][upstream].

## Install

Use `wit-lsp` in your editor. Install `wit-cli` if you also want the WIT command-line
tool. The fork ships them as separate executables; the upstream CLI was named
`wit`.

### mise

Add this to `mise.toml` to install both tools from [GitHub Releases][releases]:

```toml
[tools]
wit-cli = "latest"
wit-lsp = "latest"

[tool_alias]
wit-cli = "github:kjanat/wit-lsp[version_prefix='wit-cli-v']"
wit-lsp = "github:kjanat/wit-lsp[version_prefix='wit-lsp-v']"
```

```sh
mise install
mise exec -- wit-lsp --version
mise exec -- wit-cli --version
```

### Cargo

To build from source, for example on a platform without a release archive:

```sh
cargo install --git https://github.com/kjanat/wit-lsp --branch master --locked wit-lsp
cargo install --git https://github.com/kjanat/wit-lsp --branch master --locked wit-cli
```

## Editors

### VS Code

Install the fork's WIT Language Server VSIX from [GitHub Releases][releases]. It
downloads the matching server on first use. Set `wit-language-server.server.path`
to use an installed binary instead. If you renamed the standalone server, set
`wit-language-server.server.mode` to `standalone`. Reload the window after changing
either [setting](plugins/vscode/README.md).

### Zed

Install the [WIT extension][zed-wit] and choose one of these examples for
`.zed/settings.json`. The server ID is `wit`. Without an override, the extension
looks for `wit` on PATH and runs `wit serve`.

If `wit-lsp` is already on Zed's PATH:

```jsonc
{
  "lsp": {
    "wit": {
      "binary": {
        "path": "wit-lsp",
        "arguments": ["--stdio"]
      }
    }
  }
}
```

To use the installed CLI instead, set `"path": "wit-cli"` and
`"arguments": ["language-server", "--stdio"]`. If Zed cannot find an executable
on PATH, use its absolute path.

If mise manages the binary for the project, let Zed invoke mise directly:

```jsonc
{
  "lsp": {
    "wit": {
      "binary": {
        "path": "mise",
        "arguments": [
          "exec",
          "github:kjanat/wit-lsp[version_prefix='wit-lsp-v']",
          "--",
          "wit-lsp",
          "--stdio"
        ]
        // this also works:
        // "arguments": ["exec", "github:kjanat/wit-lsp[version_prefix='wit-cli-v']", "--", "wit-cli", "language-server", "--stdio"]
      }
    }
  }
}
```

Without the alias in `mise.toml`, replace the first `wit-cli` in the arguments
with `github:kjanat/wit-lsp[version_prefix='wit-cli-v']`. To launch the standalone
server through mise, use `["exec", "wit-lsp", "--", "wit-lsp", "--stdio"]`
with the `wit-lsp` alias above.

[chiploom/zed-wit][chiploom-zed-wit] is a separate development extension with its
own server.

### Other LSP clients

Run `wit-lsp --stdio` with `LISTEN`, `CONNECT`, and `STDIO` unset.

## Features

The fork adds alias-aware navigation and rename, hover with declarations and docs,
hierarchical document symbols, and workspace-wide symbol and reference search.
Definition lookup follows imports, versioned package paths, and world includes.
It also discovers unopened WIT files and handles incremental editor updates.

The parser uses the [Bytecode Alliance WIT grammar][grammar]. The compiler
represents fallible resource constructors, async functions, futures, streams,
maps, and fixed-length lists.

- [x] Basic Syntax Highlighting
- [x] Code Folding
- [x] Show Syntax Tree
- [x] Selection range
- [x] Diagnostic reporting
- [x] Semantic Syntax Highlighting
- [x] Semantic Autocomplete
- [x] Jump to Definition
- [x] Jump to Declaration
- [x] Hover
- [x] Document Symbols
- [ ] View Memory Layout
- [ ] Show Dependency Tree
- [x] Find All References
- [x] Document Highlights
- [x] Workspace Symbol
- [ ] Assists
  - [x] Extract type alias
  - [ ] Generate documentation template
  - [ ] Autoimport
  - [x] Rename
  - [ ] Inline type alias
  - [ ] Merge imports
  - [ ] Sort items

## Logging

Both commands write logs to stderr. With `RUST_LOG` unset, they log warnings
and server and compiler info. An empty value or one with no valid directives
limits logging to errors. Valid directives still apply alongside invalid ones.
To see the bound address when using `--listen`, enable
`RUST_LOG=warn,wit_lsp::transport=debug`.

Both commands accept the old `wit_language_server` and `wit_cli::language_server`
log targets as aliases for `wit_lsp` and `wit_lsp::transport`, respectively.
This includes module filters such as `wit_language_server::workspace_files`.
To suppress workspace scan and read warnings that include local paths as well
as transport logs that include socket addresses, use
`RUST_LOG=warn,wit_lsp::workspace_files=off,wit_lsp::transport=off`.

## Workspace files

The server discovers `.wit` files in workspace folders, including WIT dependency
folders, so navigation, completion, and hover work without opening every file.
It skips symlinked subtrees and common build, version-control, and dependency-cache
directories such as `target`, `.git`, and `node_modules`.

Unsaved editor buffers take precedence over disk contents. Closing a document
reloads its saved contents, or removes it if it no longer exists in the workspace.
Disk updates use the editor's `workspace/didChangeWatchedFiles` support. Clients
without dynamic file watching still get initial discovery and open-buffer updates.

## License

This project is licensed under either of

- Apache License, Version 2.0, ([LICENSE-APACHE](./LICENSE_APACHE.md) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](./LICENSE_MIT.md) or
  <http://opensource.org/licenses/MIT>)

at your option.

It is recommended to always use [`cargo crev`][crev] to verify the
trustworthiness of each of your dependencies, including this one.

> **Note:** The language configuration, code snippets, and TextMate grammar for
> the VS Code extension have been copied from
> [`bytecodealliance/vscode-wit`][vscode-wit] and are made available under the
> same Apache-2.0 license.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.

The intent of this crate is to be free of soundness bugs. The developers will
do their best to avoid them, and welcome help in analysing and fixing them.

[api-docs]: https://kjanat.github.io/wit-lsp/crate-docs
[chiploom-zed-wit]: https://github.com/chiploom/zed-wit
[coverage]: https://kjanat.github.io/wit-lsp/coverage
[crev]: https://github.com/crev-dev/cargo-crev
[error-codes]: https://kjanat.github.io/wit-lsp/error-codes.html
[grammar]: https://github.com/bytecodealliance/tree-sitter-wit
[releases]: https://github.com/kjanat/wit-lsp/releases
[upstream]: https://github.com/Michael-F-Bryan/wit-lsp
[vscode-wit]: https://github.com/bytecodealliance/vscode-wit
[wit]: https://github.com/WebAssembly/component-model/blob/main/design/mvp/WIT.md
[zed-wit]: https://zed.dev/extensions/wit

<!-- rumdl-disable-file -->
