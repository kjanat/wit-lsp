import { deepStrictEqual, throws } from "node:assert";
import { test } from "node:test";
import { serverArgs } from "../config";
import { serverReleaseArchives, serverReleaseAsset } from "../release-server";

test("the default server and wit-lsp receive no subcommand", () => {
    deepStrictEqual(serverArgs(), []);
    deepStrictEqual(serverArgs({ path: null, mode: "cli" }), []);
    for (const path of ["wit-lsp", "/bin/wit-lsp", "C:\\Tools\\WIT-LSP.EXE"]) {
        deepStrictEqual(serverArgs({ path, mode: "auto" }), [], path);
    }
});

test("existing CLI overrides, renamed binaries and wrappers keep the subcommand", () => {
    for (const path of ["wit", "/bin/wit", "wit-cli", "C:\\WIT tools\\wit.exe", "WIT-CLI.EXE", "/bin/my-wit", "wit-wrapper.cmd"]) {
        deepStrictEqual(serverArgs({ path }), ["language-server"], path);
    }
});

test("explicit modes override the executable name", () => {
    deepStrictEqual(serverArgs({ path: "/bin/my-wit", mode: "standalone" }), []);
    deepStrictEqual(serverArgs({ path: "wit-lsp.exe", mode: "cli" }), ["language-server"]);
});

test("the VSIX selects the published archive for the extension host", () => {
    const archives = [];
    for (const [platform, arch, triple, format, executable, libc] of [
        ["linux", "x64", "x86_64-unknown-linux-gnu", "tar.gz", "wit-lsp", "gnu"],
        ["linux", "arm64", "aarch64-unknown-linux-gnu", "tar.gz", "wit-lsp", "gnu"],
        ["linux", "x64", "x86_64-unknown-linux-musl", "tar.gz", "wit-lsp", "musl"],
        ["linux", "arm64", "aarch64-unknown-linux-musl", "tar.gz", "wit-lsp", "musl"],
        ["darwin", "x64", "x86_64-apple-darwin", "tar.gz", "wit-lsp"],
        ["darwin", "arm64", "aarch64-apple-darwin", "tar.gz", "wit-lsp"],
        ["win32", "x64", "x86_64-pc-windows-msvc", "zip", "wit-lsp.exe"],
        ["win32", "arm64", "aarch64-pc-windows-msvc", "zip", "wit-lsp.exe"],
    ] as const) {
        const archive = `wit-lsp-${triple}.${format}`;
        archives.push(archive);
        deepStrictEqual(serverReleaseAsset("0.2.1", platform, arch, libc), {
            tag: "wit-lsp-v0.2.1",
            archive,
            executable,
        });
    }
    deepStrictEqual([...serverReleaseArchives].sort(), archives.sort());
});

test("paths and unsupported platforms cannot select a release archive", () => {
    throws(() => serverReleaseAsset("../main", "linux", "x64"), /Invalid WIT/);
    throws(() => serverReleaseAsset("0.2.1", "linux", "s390x"), /No WIT/);
    throws(() => serverReleaseAsset("0.2.1", "freebsd", "x64"), /No WIT/);
});
