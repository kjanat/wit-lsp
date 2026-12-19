# Contributing

## Project Architecture

This project contains several releasable components,

- `tree-sitter-wit` - the [Tree Sitter][tree-sitter] parser for [the WIT format][wit], [pinned to Bytecode Alliance upstream](https://github.com/bytecodealliance/tree-sitter-wit) in `Cargo.toml`
- `crates/wit-compiler` - an incremental compiler for the WIT language
- `crates/wit-lsp` - the [Language Server][ls] implementation and standalone `wit-lsp` executable
- `crates/wit-cli` - the `wit-cli` tool with `parse` and `language-server` subcommands
- `plugins/vscode` - an extension for VS Code which uses the language server

It also contains a `crates/xtask` crate for running useful internal commands.

## Development

Use the Rust toolchain pinned in `rust-toolchain.toml`.

| Command           | Release binary           |
| ----------------- | ------------------------ |
| `cargo build-ls`  | `target/release/wit-lsp` |
| `cargo build-cli` | `target/release/wit-cli` |

Configure your editor to run `target/release/wit-lsp --stdio`. Unset `LISTEN`,
`CONNECT`, and `STDIO` in the server process so inherited transport settings
cannot conflict with the editor. Rebuild and restart the server after changes.

The server crate is now `wit-lsp`. Update Rust imports and `RUST_LOG` targets
from `wit_language_server` to `wit_lsp`. See [logging](README.md#logging) for
workspace and transport filters shared by both binaries.

On Windows, the workspace symlink test requires Developer Mode or permission
to create symbolic links. It exercises file links, directory links and a cycle.

Before submitting a change, run:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
cargo test --doc --workspace --locked
```

The test command requires `cargo-nextest`, as used in CI. Regenerate syntax wrappers
with `cargo xtask codegen ast` when changing their generator rather than editing
`crates/wit-syntax/src/generated.rs` directly.

## Design Goals

### Goal 1: Fast Build Times

A clean debug build of the entire workspace shouldn't take any longer than 30
seconds and the entire CI workflow should finish within 10 minutes.

This isn't actually too difficult to achieve as long as you follow some
guidelines:

- Don't add dependencies unless you absolutely need to
- Trim out unnecessary features
- Periodically use `cargo clean && cargo build --timings` to see where compile
  time is spent
- Don't use dependencies that pull in half of crates.io

The rationale behind this is simple - [**a short edit-compile-test cycle is a
force multiplier**][fast-rust-builds]. If you have fast compile times then
developers can recompile and re-run the test suite after every change.

On the other hand, if CI takes 30 minutes to complete, developers will avoid
your project like the plague because getting even the most trivial changes
merged becomes a multi-hour chore.

## Testing the VS Code Extension

You can test the VS Code extension is by using the _"Run Extension"_ launch
command found in the _"Run and Debug"_ panel down the side.

This should automatically compile the extension and open a new VS Code window
with the extension installed.

## Releasing

[Release Please][release-please] updates the release PR on pushes to `master`
using [Conventional Commits][conv]. Merging the release PR creates GitHub
releases for the changed components.

Tags for `wit-lsp` and `wit-cli` build binary archives. Tags for `vscode-plugin`
build VSIX packages. Each release includes downloads for Linux x86-64, macOS
x86-64 and arm64, and Windows x86-64. The upload job verifies all four files
before publishing the draft. Only the newest stable `wit-lsp` release is
promoted to Latest. `wit-compiler` and `wit-syntax` have source releases.

GitHub Releases is the default destination. The `RELEASE_SETTINGS` Actions
variable accepts a JSON object with any of `PUBLISH_GITHUB_RELEASES`,
`PUBLISH_CRATES_IO`, `PUBLISH_VSCODE_MARKETPLACE` and `PUBLISH_OPEN_VSX`.
Changing a setting does not replay a tag push.

### Recovering a release

The maintainer handling the release should compare the tag and Actions run
SHA with the merged release PR before retrying. Stop on a mismatch. Keep
published tags in place and cut a corrected version. Restrict tag and draft
writes to release maintainers and automation. Leave the draft and tag alone
while a job runs because the uploader verifies and publishes in separate requests.

Check each enabled destination in the tag run and on the destination itself.
Keep the original archives and VSIX files until all uploads are confirmed.
Use **Re-run failed jobs** to reuse them. If artifacts expired or a
destination was skipped, use **Re-run all jobs** on the original tag run
while it is available. If the run has expired, rebuild from the verified
commit and publish only the missing destinations.

- **GitHub.** The uploader waits one minute for the draft. If it is still
  missing, select the existing tag and choose **Save draft**. Leave it
  unpublished and retry. The job fills gaps and verifies SHA-256 digests.
  If a rebuild changed the bytes, remove only stale or incomplete files
  from the draft and retry the upload with that build. Published releases
  are read-only on retry. Missing or incorrect immutable downloads require
  a new version. For `wit-compiler` and `wit-syntax`, verify the tag and
  publish the source draft manually if GitHub publication was disabled.
- **crates.io.** If the ten-minute wait expires, confirm that dependency
  versions are indexed and approvals are complete before retrying. Check
  the crate version even if token cleanup failed. A retry skips an existing
  version. If cleanup failed or the job stopped early, the release maintainer
  should check for unexpected uploads until the short-lived token expires.
- **VS Code Marketplace and Open VSX.** Check all four targets independently
  on each registry. Retry the missing destination with the same VSIX files.
  The publishers skip duplicate versions.

### Testing release changes

Use mocked GitHub and registry responses for these regression cases. Use
the packaged VSIX and Cargo workspace metadata from the same commit.

| Input                                                       | Expected result                                                                |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------ |
| No settings, then each of the 16 flag combinations          | Only GitHub runs by default. Each flag controls its destination independently. |
| Existing tag on another commit, or tag moved during a build | Publication stops.                                                             |
| Draft appears after three polls, or never appears           | Upload resumes, or fails after six waits with recovery instructions.           |
| Partial draft, then a rebuild with different bytes          | Missing files upload. A digest mismatch leaves the draft unpublished.          |
| Published release with one file missing or changed          | Retry fails without writing. Matching files pass.                              |
| VSIX with a different publisher, name or version            | Publishing stops before any registry upload.                                   |
| Cargo cannot resolve a transitive workspace crate           | Retry until indexed. An unrelated dependency error fails immediately.          |
| Token revocation fails after upload                         | The job fails. Retrying skips the published version.                           |

[conv]: https://www.conventionalcommits.org/en/v1.0.0/
[fast-rust-builds]: https://matklad.github.io/2021/09/04/fast-rust-builds.html
[ls]: https://code.visualstudio.com/api/language-extensions/language-server-extension-guide
[release-please]: https://github.com/googleapis/release-please
[tree-sitter]: https://tree-sitter.github.io/tree-sitter/
[wit]: https://github.com/WebAssembly/component-model/blob/main/design/mvp/WIT.md
