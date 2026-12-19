import { execFileSync } from "node:child_process";
import { defineConfig } from "tsdown";

export default defineConfig(({ env, watch }) => {
    const release = env?.NODE_ENV === "production";

    return {
        entry: ["src/extension.ts"],
        format: "cjs",
        fixedExtension: false,
        platform: "node",
        // VS Code 1.87, our minimum supported version, embeds Node 18.
        target: "node18",
        dts: { generator: "tsrs", typecheck: true },
        clean: !watch,
        copy: process.platform === "win32" ? "out/bin/wit-lsp.exe" : "out/bin/wit-lsp",
        minify: release,
        sourcemap: release ? "hidden" : true,
        // VS Code provides its own API. The VSIX excludes node_modules.
        deps: {
            neverBundle: ["vscode"],
            alwaysBundle: ["markdown-it", "vscode-languageclient/node"],
            onlyBundle: false,
            onlyImport: ["vscode"],
        },
        hooks: {
            "build:prepare"() {
                execFileSync(process.env.CARGO || "cargo", [
                    "install", "--locked", "--path", "../../crates/wit-lsp",
                    "--root", "out", "--no-track", "--force",
                    ...(release ? [] : ["--debug"]),
                ], { stdio: "inherit" });
            },
            "build:done"() {
                // VS Code waits for this line before launching the extension host.
                if (watch) {
                    console.log("WIT extension ready");
                }
            },
        },
    };
});
