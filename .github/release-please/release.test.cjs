const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const test = require("node:test");

const workflow = readFileSync(join(__dirname, "../workflows/release-please.yml"), "utf8");

// Execute the actual github-script bodies with local substitutes for the Actions APIs.
function step(marker, bindings) {
  const block = workflow.split(marker)[1]?.split("script: |")[1];
  assert.ok(block, `Missing script for ${marker}`);
  const body = block.split(/\n {0,11}\S/)[0];
  const AsyncFunction = (async () => {}).constructor;
  return new AsyncFunction(...Object.keys(bindings), body)(...Object.values(bindings));
}

function candidate(sha, version) {
  const tag = { version, toString: () => `wit-lsp-v${version}` };
  return { path: "server", tag, sha };
}

function planner(sha, pending) {
  const files = new Map();
  const published = [];
  const outputs = {};
  const client = {
    async *tagIterator() {},
    async createRelease(r) {
      const tagName = r.tag.toString();
      published.push({ tag_name: tagName, target_commitish: r.sha, id: 1 });
      return { tagName, id: 1 };
    },
  };
  const manifest = {
    repositoryConfig: { server: { component: "wit-lsp" } },
    buildReleases: async () => pending,
    async createReleases() {
      assert.ok(files.has("release-inputs.json"));
      return Promise.all((await this.buildReleases()).map((r) => client.createRelease(r)));
    },
  };
  const bindings = {
    context: { sha },
    process: { env: {} },
    core: { info() {}, setOutput: (key, value) => (outputs[key] = value) },
    github: { rest: { repos: {} }, paginate: async () => published },
    require: (name) =>
      name === "node:fs"
        ? {
            existsSync: (key) => files.has(key),
            writeFileSync: (key, value) => files.set(key, value),
            readFileSync: (key) => files.get(key),
          }
        : { GitHub: { create: async () => client }, Manifest: { fromManifest: async () => manifest } },
  };
  return {
    published,
    outputs,
    select: () => step("id: inputs", bindings),
    plan: () => step("id: plan", bindings),
  };
}

test("two pending server versions belong to separate push runs", async () => {
  const pending = [candidate("A", "1.0.0"), candidate("B", "1.1.0")];
  for (const sha of ["A", "B", "C"]) {
    const run = planner(sha, pending);
    await run.select();
    await run.plan();
    assert.deepEqual(
      run.outputs.binary_releases.map((r) => r.sha),
      sha === "C" ? [] : [sha],
    );
    assert.deepEqual(
      run.published.map((r) => r.target_commitish),
      sha === "C" ? [] : [sha],
    );
  }
});

test("after label removal the saved inputs require every planned release", async () => {
  const pending = [candidate("A", "1.0.0")];
  const run = planner("A", pending);
  await run.select();
  pending.length = 0;
  await assert.rejects(run.plan(), /Missing releases: wit-lsp-v1.0.0/);
  run.published.push({ tag_name: "wit-lsp-v1.0.0", target_commitish: "A", id: 42 });
  await run.plan();
  assert.equal(run.outputs.binary_releases[0].id, 42);
});

async function publish(change, file = "wit-lsp-linux.tar.gz") {
  const release = { id: 1, component: "wit-lsp", tag: "wit-lsp-v1.0.0", sha: "A" };
  const state = { draft: true, target_commitish: "A", tag_name: release.tag, assets: [] };
  const git = { listMatchingRefs: "tags" };
  const repos = {
    getRelease: async () => ({ data: structuredClone(state) }),
    getCommit: async () => ({ data: { sha: change === "moved" ? "B" : "A" } }),
    uploadReleaseAsset({ name, data }) {
      const digest = "sha256:" + require("node:crypto").hash("sha256", data);
      state.assets.push({ name, digest, state: "uploaded", size: data.length });
    },
    updateRelease() {
      state.draft = change === "draft";
      if (change === "digest") state.assets[0].digest = "changed";
    },
  };
  return step("with: &uploadAssets", {
    require: (name) =>
      name === "node:fs/promises" ? { readFile: async () => Buffer.from("archive") } : require(name),
    context: {},
    process: { env: { release: JSON.stringify(release), platforms: '[{"rust_target":"linux"}]' } },
    glob: { create: () => ({ glob: () => [file] }) },
    github: {
      rest: { repos, git },
      paginate: async (api) =>
        api === "tags" && !state.draft && change !== "missing" ? [{ ref: "refs/tags/" + release.tag }] : [],
    },
  });
}

test("check the platform, then read back the published release, tag and digest", async () => {
  await publish();
  await assert.rejects(publish(null, "wit-lsp-other.tar.gz"), /Missing archive/);
  await assert.rejects(publish("draft"), /still a draft/);
  await assert.rejects(publish("missing"), /Release target changed/);
  await assert.rejects(publish("moved"), /different commit/);
  await assert.rejects(publish("digest"), /mismatched assets/);
});
