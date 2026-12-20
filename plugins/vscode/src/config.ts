import { win32 } from "node:path";

export interface Config {
    server: ServerConfig;
    checkOnSave: boolean;
};

export interface ServerConfig {
    /**
     * Extra environment variables to be passed to the language server.
     */
    extraEnv: Record<string, string> | null;
    /**
     * The server binary to use.
     */
    path?: string | null;
    mode?: "auto" | "cli" | "standalone";
};

export function serverArgs(config?: Partial<ServerConfig>): string[] {
    // The downloaded server is standalone. Preserve the old CLI invocation for
    // custom paths unless they name wit-lsp or explicitly opt out.
    if (!config?.path || config.mode === "standalone") {
        return [];
    }
    const name = win32.basename(config.path).toLowerCase();
    if (config.mode !== "cli" && (name === "wit-lsp" || name === "wit-lsp.exe")) {
        return [];
    }
    return ["language-server"];
}
