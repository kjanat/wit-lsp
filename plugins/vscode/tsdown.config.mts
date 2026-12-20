import { defineConfig } from "tsdown";

export default defineConfig(({ env, watch }) => {
    const release = env?.NODE_ENV === "production";

    return {
        entry: ["src/extension.ts"],
        format: "cjs",
        fixedExtension: false,
        platform: "node",
        target: "node24",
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
            "build:done"() {
                // VS Code waits for this line before launching the extension host.
                if (watch) {
                    console.log("WIT extension ready");
                }
            },
        },
    };
});
