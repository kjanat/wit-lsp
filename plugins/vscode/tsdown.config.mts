import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { basename, join } from "node:path";
import { defineConfig } from "tsdown";

// Cargo knows the target directory, target triple and platform-specific suffix.
function buildServer(release: boolean): string {
    const args = [
        "build", "--locked", "--bin", "wit-lsp",
        "--message-format=json-render-diagnostics",
    ];
    if (release) {
        args.push("--release");
    }
    const output = execFileSync(process.env.CARGO || "cargo", args, {
        encoding: "utf8",
        stdio: ["ignore", "pipe", "inherit"],
    });
    for (const line of output.split("\n")) {
        if (!line.startsWith("{")) {
            continue;
        }
        const artifact = JSON.parse(line);
        if (
            artifact.reason === "compiler-artifact" &&
            artifact.target.name === "wit-lsp" &&
            artifact.executable
        ) {
            return artifact.executable;
        }
    }
    throw new Error("Cargo did not report a wit-lsp executable");
}

export default defineConfig(({ env, watch }) => {
    const release = env?.NODE_ENV === "production";
    let executable: string | undefined;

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
                executable = buildServer(release);
            },
            "build:done"({ options }) {
                // In watch mode both the JS and declaration builds must succeed.
                if (executable) {
                    copyFileSync(executable, join(options.outDir, basename(executable)));
                    executable = undefined;
                }
                if (watch) {
                    console.log("WIT extension ready");
                }
            },
        },
    };
});
