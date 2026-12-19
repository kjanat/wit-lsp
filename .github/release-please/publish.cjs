const { createHash } = require('node:crypto');
const { readFile, readdir } = require('node:fs/promises');
const { join } = require('node:path');

function assetNames(tag) {
    if (tag.startsWith('vscode-plugin-v')) {
        return ['linux-x64', 'darwin-x64', 'darwin-arm64', 'win32-x64']
            .map(platform => `${tag}-${platform}.vsix`);
    }
    const [binary] = tag.split('-v');
    return [
        `${binary}-x86_64-unknown-linux-gnu.tar.gz`,
        `${binary}-x86_64-apple-darwin.tar.gz`,
        `${binary}-aarch64-apple-darwin.tar.gz`,
        `${binary}-x86_64-pc-windows-msvc.zip`,
    ];
}

function missingAssets(assets, expected) {
    const remaining = new Map(expected);
    for (const asset of assets) {
        const file = remaining.get(asset.name);
        if (!file || asset.state !== 'uploaded' || asset.size !== file.data.length ||
            asset.digest !== file.digest) {
            throw new Error(`Unexpected, incomplete or mismatched release asset: ${asset.name}`);
        }
        remaining.delete(asset.name);
    }
    return remaining;
}

module.exports = async function publish({ github, context, core }, directory = 'archives') {
    const tag = context.ref.slice('refs/tags/'.length);
    if (!/^refs\/tags\/(wit-cli|wit-lsp|vscode-plugin)-v\d+\.\d+\.\d+([+-][\w.+-]+)?$/.test(context.ref)) {
        throw new Error(`Unexpected release ref: ${context.ref}`);
    }
    const { repos } = github.rest;
    // The by-tag endpoint only returns published releases. Drafts are visible to writers.
    const releases = await github.paginate(repos.listReleases, { ...context.repo, per_page: 100 });
    const matches = releases.filter(release => release.tag_name === tag);
    if (matches.length !== 1) throw new Error(`Expected one release for ${tag}, found ${matches.length}`);
    const [release] = matches;
    const target = { ...context.repo, release_id: release.id };
    const names = assetNames(tag);
    const files = await readdir(directory);
    if (files.length !== names.length || names.some(name => !files.includes(name))) {
        throw new Error(`Expected exactly these files for ${tag}: ${names.join(', ')}`);
    }

    const expected = new Map();
    for (const name of names) {
        const data = await readFile(join(directory, name));
        if (!data.length) throw new Error(`Empty release asset: ${name}`);
        const digest = 'sha256:' + createHash('sha256').update(data).digest('hex');
        expected.set(name, { data, digest });
    }

    // A retry can reuse a previous upload only if the bytes match this build.
    const missing = missingAssets(release.assets, expected);
    if (!release.draft) {
        if (missing.size) throw new Error(`${tag} was published incomplete`);
        core.info(`${tag} has already been published`);
        return;
    }
    for (const [name, { data }] of missing) {
        await repos.uploadReleaseAsset({
            ...target, name, data,
            headers: { 'content-type': 'application/octet-stream', 'content-length': data.length },
        });
    }

    // Publishing locks the assets. Re-read GitHub's copy before making that transition.
    const { data: draft } = await repos.getRelease(target);
    if (!draft.draft || draft.tag_name !== tag || missingAssets(draft.assets, expected).size) {
        throw new Error(`Expected a complete draft for ${tag}`);
    }
    const { data: commit } = await repos.getCommit({ ...context.repo, ref: `tags/${tag}` });
    if (commit.sha !== context.sha) throw new Error(`${tag} moved during the build`);
    const latest = /^wit-lsp-v\d+\.\d+\.\d+$/.test(tag) && !draft.prerelease;
    await repos.updateRelease({ ...target, draft: false, make_latest: String(latest) });
};
