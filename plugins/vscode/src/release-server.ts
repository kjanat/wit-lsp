import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { access, mkdir, mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

const extract = promisify(execFile);
const repository = "kjanat/wit-lsp";
const architectures = new Map<NodeJS.Architecture, string>([
    ["x64", "x86_64"],
    ["arm64", "aarch64"],
]);

const platforms = {
    darwin: "apple-darwin",
    linux: "unknown-linux",
    win32: "pc-windows-msvc",
} as const;

type LinuxLibc = "gnu" | "musl";

function archiveName(platform: keyof typeof platforms, arch: string, libc?: LinuxLibc): string {
    const abi = platform === "linux" ? `-${libc ?? "gnu"}` : "";
    const format = platform === "win32" ? "zip" : "tar.gz";
    return `wit-lsp-${arch}-${platforms[platform]}${abi}.${format}`;
}

const serverReleaseArchives = (Object.keys(platforms) as (keyof typeof platforms)[])
    .flatMap(platform =>
        Array.from(architectures.values()).flatMap(arch =>
            platform === "linux" ? [archiveName(platform, arch, "gnu"), archiveName(platform, arch, "musl")] : [archiveName(platform, arch)]
        )
    );

function linuxLibc(): LinuxLibc {
    const { header } = process.report.getReport() as { header: { glibcVersionRuntime?: string } };
    return header.glibcVersionRuntime ? "gnu" : "musl";
}

interface Release {
    tag_name: string;
    draft: boolean;
    assets: { name: string; digest: string | null; state: string }[];
}

export function checkServerRelease(release: Release): void {
    const uploaded = new Set(
        release.assets.filter(asset => asset.state === "uploaded" && asset.digest && /^sha256:[a-f0-9]{64}$/.test(asset.digest))
            .map(asset => asset.name),
    );
    const missing = serverReleaseArchives.filter(name => !uploaded.has(name));
    if (release.draft || missing.length) {
        throw new Error(`Release ${release.tag_name} must be public with all expected server archives. Missing: ${missing.join(", ")}`);
    }
}

export function serverReleaseAsset(
    version: string,
    platform = process.platform,
    arch = process.arch,
    libc?: LinuxLibc,
) {
    if (!/^\d+\.\d+\.\d+(?:-[\w.-]+)?$/.test(version)) {
        throw new Error(`Invalid WIT language server version ${version}`);
    }

    const targetArch = architectures.get(arch);
    if (!targetArch || (platform !== "darwin" && platform !== "linux" && platform !== "win32")) {
        throw new Error(`No WIT language server release for ${platform}-${arch}`);
    }

    const windows = platform === "win32";
    return {
        tag: `wit-lsp-v${version}`,
        archive: archiveName(platform, targetArch, platform === "linux" ? libc ?? linuxLibc() : undefined),
        executable: windows ? "wit-lsp.exe" : "wit-lsp",
    };
}

async function download(url: string) {
    const response = await fetch(url, { signal: AbortSignal.timeout(60_000) });
    if (!response.ok) {
        throw new Error(`GitHub returned HTTP ${response.status} for ${url}`);
    }
    return response;
}

export async function provisionServer(version: string, storagePath: string): Promise<string> {
    const { tag, archive, executable } = serverReleaseAsset(version);
    const directory = join(storagePath, tag, archive);
    const binary = join(directory, executable);

    try {
        await access(binary);
        return binary;
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") {
            throw error;
        }
    }

    const releaseResponse = await download(`https://api.github.com/repos/${repository}/releases/tags/${tag}`);
    const release = await releaseResponse.json() as Release;
    const asset = release.assets.find(item => item.name === archive);
    if (release.tag_name !== tag || !asset) {
        throw new Error(`Release ${tag} does not include ${archive}`);
    }
    if (!asset.digest) {
        throw new Error(`Release ${tag} has no SHA-256 digest for ${archive}`);
    }

    const archiveResponse = await download(`https://github.com/${repository}/releases/download/${tag}/${archive}`);
    const contents = Buffer.from(await archiveResponse.arrayBuffer());
    const digest = createHash("sha256").update(contents).digest("hex");
    if (asset.digest !== `sha256:${digest}`) {
        throw new Error(`SHA-256 mismatch for ${archive}`);
    }

    await mkdir(directory, { recursive: true });
    const staging = await mkdtemp(join(directory, "download-"));
    try {
        const archivePath = join(staging, archive);
        await writeFile(archivePath, contents);
        const tar = process.platform === "win32"
            ? join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe")
            : "tar";
        // Write only the expected executable. Never extract archive paths to disk.
        const { stdout } = await extract(tar, ["-xOf", archivePath, executable], {
            encoding: "buffer",
            maxBuffer: 128 * 1024 * 1024,
        });
        if (stdout.length === 0) {
            throw new Error(`Release archive ${archive} contains an empty executable`);
        }
        const temporaryBinary = join(staging, executable);
        await writeFile(temporaryBinary, stdout, { mode: 0o755 });
        try {
            await rename(temporaryBinary, binary);
        } catch (error) {
            // Another extension host may have installed and started this version.
            try {
                await access(binary);
            } catch {
                throw error;
            }
        }
        return binary;
    } finally {
        await rm(staging, { recursive: true, force: true });
    }
}
