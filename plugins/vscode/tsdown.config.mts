import { execFileSync } from "node:child_process";
import { defineConfig } from "tsdown";

export default defineConfig(({ env, watch }) => {
    const release = env?.NODE_ENV === "production";
    const binary = process.platform === "win32" ? "wit-lsp.exe" : "wit-lsp";

    return {
        entry: ["src/extension.ts"],
        format: "cjs",
        fixedExtension: false,
        platform: "node",
        target: "node18",
        dts: { generator: "tsrs", typecheck: true },
        clean: !watch,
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
                const args = ["build", "--locked", "--bin", "wit-lsp"];
                if (release) args.push("--release");
                execFileSync(process.env.CARGO || "cargo", args, { stdio: "inherit" });
            },
        },
        copy: [`../../target/${release ? "release" : "debug"}/${binary}`],
    };
});
