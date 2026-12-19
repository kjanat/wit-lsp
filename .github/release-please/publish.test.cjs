const assert = require('node:assert/strict');
const { createHash } = require('node:crypto');
const { mkdtemp, rm, writeFile } = require('node:fs/promises');
const { tmpdir } = require('node:os');
const { join } = require('node:path');
const { test } = require('node:test');
const publish = require('./publish.cjs');

async function fixture(t, component = 'wit-lsp') {
    const dir = await mkdtemp(join(tmpdir(), 'wit-release-'));
    t.after(() => rm(dir, { recursive: true, force: true }));
    const tag = `${component}-v0.2.1`;
    const names = component === 'vscode-plugin'
        ? ['linux-x64', 'darwin-x64', 'darwin-arm64', 'win32-x64'].map(p => `${tag}-${p}.vsix`)
        : ['x86_64-unknown-linux-gnu.tar.gz', 'x86_64-apple-darwin.tar.gz',
            'aarch64-apple-darwin.tar.gz', 'x86_64-pc-windows-msvc.zip'].map(p => `${component}-${p}`);
    for (const name of names) await writeFile(join(dir, name), name);

    const context = { ref: 'refs/tags/' + tag, sha: 'abc', repo: { owner: 'kjanat', repo: 'wit-lsp' } };
    const release = { id: 8, tag_name: tag, draft: true, assets: [] };
    const updates = [];
    const repos = {
        async getCommit() { return { data: { sha: 'abc' } }; },
        async getRelease() { return { data: structuredClone(release) }; },
        async uploadReleaseAsset({ name, data }) {
            assert.ok(release.draft);
            assert.ok(!release.assets.some(asset => asset.name === name));
            const digest = 'sha256:' + createHash('sha256').update(data).digest('hex');
            release.assets.push({ name, digest, size: data.length, state: 'uploaded' });
        },
        async updateRelease(update) {
            assert.ok(release.draft);
            assert.equal(update.release_id, release.id);
            assert.equal(update.draft, false);
            assert.deepEqual(release.assets.map(a => a.name).sort(), [...names].sort());
            release.draft = false;
            updates.push(update.make_latest);
        },
    };
    const github = { rest: { repos }, paginate: async () => [structuredClone(release)] };
    const run = () => publish({ github, context, core: { info() {} } }, dir);
    return { run, release, repos, updates, dir, names, context };
}

for (const component of ['wit-lsp', 'wit-cli', 'vscode-plugin']) {
    test(`${component} publishes once with all four verified assets`, async t => {
        const { run, updates } = await fixture(t, component);
        await run();
        await run();
        assert.deepEqual(updates, [String(component === 'wit-lsp')]);
    });
}

test('a prerelease never becomes latest', async t => {
    const { run, release, updates } = await fixture(t);
    release.prerelease = true;
    await run();
    assert.deepEqual(updates, ['false']);
});

test('missing build output prevents every upload', async t => {
    const { run, release, dir, names } = await fixture(t);
    await rm(join(dir, names[0]));
    await assert.rejects(run, /Expected exactly/);
    assert.deepEqual(release.assets, []);
    assert.ok(release.draft);
});

test('a failed upload leaves a resumable draft and retries reject changed files', async t => {
    const { run, release, repos, dir, updates } = await fixture(t);
    const upload = repos.uploadReleaseAsset;
    repos.uploadReleaseAsset = async args => {
        if (release.assets.length === 2) throw new Error('upload interrupted');
        await upload(args);
    };
    await assert.rejects(run, /upload interrupted/);
    assert.ok(release.draft);
    repos.uploadReleaseAsset = upload;
    const { name } = release.assets[0];
    await writeFile(join(dir, name), 'x'.repeat(name.length));
    await assert.rejects(run, /mismatched/);
    await writeFile(join(dir, name), name);
    await run();
    assert.deepEqual(updates, ['true']);
});

test('rechecks the remote assets before publishing', async t => {
    const { run, repos, release } = await fixture(t);
    repos.getRelease = async () => {
        release.assets[0].state = 'starter';
        return { data: release };
    };
    await assert.rejects(run, /incomplete/);
    assert.ok(release.draft);
});

test('a moved tag cannot publish an older build', async t => {
    const { run, context, release } = await fixture(t);
    context.sha = 'old';
    await assert.rejects(run, /moved/);
    assert.ok(release.draft);
});

test('never adds files to an already published release', async t => {
    const { run, release } = await fixture(t);
    release.draft = false;
    await assert.rejects(run, /published incomplete/);
    assert.deepEqual(release.assets, []);
});

test('release-please creates tags for all three draft builds and leaves libraries public', () => {
    const config = require('./config.json');
    assert.equal(config['make-latest'], false);
    for (const pkg of Object.values(config.packages)) {
        const shipsFiles = ['wit-lsp', 'wit-cli', 'vscode-plugin'].includes(pkg.component);
        assert.equal(!!pkg.draft, shipsFiles, pkg.component);
        assert.equal(!!pkg['force-tag-creation'], shipsFiles, pkg.component);
    }
});
