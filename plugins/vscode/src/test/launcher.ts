import { deepStrictEqual } from "node:assert";
import { test } from "node:test";
import { serverArgs } from "../config";

test("standalone servers and custom wrappers receive no subcommand", () => {
    for (const path of ["wit-lsp", "/bin/wit-lsp", "C:\\Tools\\wit-lsp.exe", "/bin/my-wit"]) {
        deepStrictEqual(serverArgs(path), [], path);
    }
});

test("CLI overrides keep the language-server subcommand", () => {
    for (const path of ["wit", "/bin/wit", "wit-cli", "C:\\WIT tools\\wit.exe", "WIT-CLI.EXE"]) {
        deepStrictEqual(serverArgs(path), ["language-server"], path);
    }
});
