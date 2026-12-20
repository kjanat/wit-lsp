# wit-lsp

[![Continuous Integration](https://github.com/kjanat/wit-lsp/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/kjanat/wit-lsp/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/kjanat/wit-lsp/branch/master/graph/badge.svg)](https://app.codecov.io/gh/kjanat/wit-lsp)

([API Docs][api-docs] | [Code Coverage][coverage] | [Error Code Index][error-codes])

An alternative Language Server implementation for [WIT][wit].

## Features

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

## Install

This fork renames the upstream `wit` command to `wit-cli` and adds a standalone
`wit-lsp` executable. Configure your editor to run `wit-lsp --stdio`
with `LISTEN`, `CONNECT`, and `STDIO` unset.

Prebuilt binaries are available from [GitHub Releases](https://github.com/kjanat/wit-lsp/releases).
You can also install either tool from source with Cargo.

```sh
cargo install --git https://github.com/kjanat/wit-lsp --branch master --locked wit-lsp
cargo install --git https://github.com/kjanat/wit-lsp --branch master --locked wit-cli
```

In VS Code, the extension downloads the server from GitHub Releases on first use.
Set `wit-language-server.server.path` to use a local executable. The extension
adds `language-server` for other executable names, including renamed CLIs and
wrappers. For a renamed
standalone server, set `wit-language-server.server.mode` to `standalone`.
Reload the window after changing either [setting](plugins/vscode/README.md).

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
[coverage]: https://kjanat.github.io/wit-lsp/coverage
[crev]: https://github.com/crev-dev/cargo-crev
[error-codes]: https://kjanat.github.io/wit-lsp/error-codes.html
[vscode-wit]: https://github.com/bytecodealliance/vscode-wit
[wit]: https://github.com/WebAssembly/component-model/blob/main/design/mvp/WIT.md

<!-- rumdl-disable-file -->
