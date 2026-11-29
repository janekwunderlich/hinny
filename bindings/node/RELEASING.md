# Releasing the Node.js package

`hinny` uses `@napi-rs/cli` to build prebuilt N-API 6 native addons (`hinny.darwin-arm64.node`,
`hinny.darwin-x64.node`, `hinny.linux-x64-gnu.node`, `hinny.linux-arm64-gnu.node`) and bundles
them directly inside the `hinny` npm package so `native.js` loads the matching binary locally.

## What gets built

- **macOS:** Apple Silicon (`aarch64-apple-darwin`) and Intel (`x86_64-apple-darwin`,
  cross-compiled on `macos-15`).
- **Linux (glibc):** `x86_64-unknown-linux-gnu` (`ubuntu-24.04`) and `aarch64-unknown-linux-gnu`
  (`ubuntu-24.04-arm`).

All builds use Cargo's `node` profile (release optimization with `panic = "unwind"` so panics
become JavaScript exceptions instead of aborting the Node process).

## Building and testing locally

```bash
cd bindings/node
npm ci
npm run build
npm test
```

## Publishing in CI

`.github/workflows/node-packages.yml` runs on `v*` and `node-v*` tags (or manually via
`gh workflow run node-packages.yml` without publishing):

1. Configure npm Trusted Publishing or add `NPM_TOKEN` in the GitHub Actions `npm` environment.
2. Bump `version` in `bindings/node/Cargo.toml` and `bindings/node/package.json`.
3. Commit, tag `v<version>` (or `node-v<version>`), and push the tag.
