import { deepStrictEqual, throws } from "node:assert";
import { test } from "node:test";
import { serverArgs } from "../config";
import { serverReleaseAsset } from "../release-server";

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

test("paths and unsupported platforms cannot select a release archive", () => {
    throws(() => serverReleaseAsset("../main", "linux", "x64"), /Invalid WIT/);
    throws(() => serverReleaseAsset("0.2.1", "linux", "s390x"), /No WIT/);
    throws(() => serverReleaseAsset("0.2.1", "freebsd", "x64"), /No WIT/);
});
