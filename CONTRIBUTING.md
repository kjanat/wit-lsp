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
using [Conventional Commits][conv]. Merge that PR to create the drafts. The
workflow saves the Release Please outputs as `release-please-outputs` and uses
their release IDs, versions, and commit SHAs in the downstream jobs. Pushing
a tag starts no builds.

Each changed binary (`wit-lsp` or `wit-cli`) gets archives for Linux, macOS,
and Windows on x86-64 and ARM64, with glibc and musl builds for Linux.
The VS Code extension gets one universal VSIX after the pinned server release
is public and all expected server archives have SHA-256 digests. The release
workflow attests each archive and the VSIX before upload. GitHub can create
the tag at publication. Only the newest stable server is promoted to Latest.
The compiler and syntax crates have source releases. The attestation records
the workflow invocation. For a run that publishes an earlier pending release,
use `release-please-outputs` to find the exact checkout SHA for each artifact.

GitHub Releases is the default destination. The `RELEASE_SETTINGS` Actions
variable accepts a JSON object with any of `PUBLISH_GITHUB_RELEASES`,
`PUBLISH_CRATES_IO`, `PUBLISH_VSCODE_MARKETPLACE` and `PUBLISH_OPEN_VSX`.
Turning off GitHub publication leaves drafts. The VSIX job still requires
its pinned server release to be public, and an installed extension keeps that
pin until the next extension update. Changing a setting does not start a
release. For first-time Cargo publication, BeepBoop must authorize
the crate operation on `refs/heads/master` in the `crates-io` environment.

### Recovering a release

Use **Re-run failed jobs** on the original Release Please run. **Re-run all
jobs** restores release IDs and commit SHAs from that run's
`release-please-outputs` artifact and rebuilds from those commits.

If draft creation finished before the artifact was saved and Release Please
already cleared the pending label, later runs pause planning at the drafts.
Recover the drafts manually from the original release PR's merge commit.
The same applies after the [30-day rerun window][rerun-workflows].
Check the commit and all expected files before publishing each draft. If
the recorded inputs are wrong, discard the affected unpublished draft and
use a new release PR with the corrected inputs.

- **GitHub.** Retries upload to the recorded draft ID. Public releases are
  skipped on retry. Correcting assets on an immutable release requires a
  new version.
- **crates.io.** Each job waits for the preceding crate in dependency order
  (syntax, compiler, server, CLI). Unchanged crates are skipped. First
  publication through BeepBoop requires the original run at the release
  commit. If a dependency is unavailable, confirm it is indexed
  before retrying. Existing versions are skipped. If cleanup
  failed or the job stopped early, check for unexpected uploads until the
  short-lived token expires.
- **VS Code Marketplace and Open VSX.** Check the universal VSIX version on
  each registry. Retry with the same VSIX. The publishers skip duplicate
  versions. If the pinned server is unpublished, finish publishing it before
  retrying. If the pin points to an immutable release with missing archives,
  release a new server version and package a new VSIX with the updated pin.
  A retry uses the original extension commit and its recorded pin.

### Testing release changes

Use mocked GitHub and registry responses with the packaged VSIX and Cargo
workspace metadata from the same commit.

| Input                                                      | Expected result                                                                         |
| ---------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Ordinary push with no pending release                      | Update the release PR without building packages.                                        |
| No settings, then each of the 16 flag combinations         | Only GitHub runs by default. Each flag controls its destination independently.          |
| Both binaries and the extension released                   | Sixteen archives and one VSIX use the corresponding release SHAs.                       |
| Full retry after a partial build                           | Restore the saved release IDs and build from the recorded commits.                      |
| Draft creation finished without a checkpoint or pending PR | Planning pauses until the stranded drafts are handled.                                  |
| Published release rerun                                    | Skip GitHub asset uploads for the published release.                                    |
| VSIX pin is missing a server archive                       | Packaging stops before any registry upload.                                             |
| Compiler and CLI only                                      | Compiler publishes first. Its failure blocks the CLI even though the server is skipped. |
| Unrelated GitHub publication fails, pinned server complete | VSIX packaging can proceed.                                                             |
| First publication from a later push                        | BeepBoop stops before requesting credentials.                                           |
| Token revocation fails after upload                        | The job fails. Retrying skips the published version.                                    |

[conv]: https://www.conventionalcommits.org/en/v1.0.0/
[rerun-workflows]: https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs
[fast-rust-builds]: https://matklad.github.io/2021/09/04/fast-rust-builds.html
[ls]: https://code.visualstudio.com/api/language-extensions/language-server-extension-guide
[release-please]: https://github.com/googleapis/release-please
[tree-sitter]: https://tree-sitter.github.io/tree-sitter/
[wit]: https://github.com/WebAssembly/component-model/blob/main/design/mvp/WIT.md
