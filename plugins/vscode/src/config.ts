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
};

// win32.basename handles both separator styles, including Windows overrides.
export function serverArgs(executable: string): string[] {
    const name = win32.basename(executable).toLowerCase();
    return /^wit(?:-cli)?(?:\.exe)?$/.test(name) ? ["language-server"] : [];
}
