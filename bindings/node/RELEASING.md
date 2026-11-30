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

1. In the npm settings for `hinny`, add a GitHub Actions trusted publisher for
   `janekwunderlich/hinny`, workflow `node-packages.yml`, environment `npm`. Enable
   **Allow npm publish**. The workflow obtains short-lived credentials from GitHub Actions.
2. Set `version` in `bindings/node/Cargo.toml` and `bindings/node/package.json`.
3. Commit and push a `v<version>` or `node-v<version>` tag. CI installs the packed
   tarball in a new project, checks for all four binaries, and runs a write and query
   before publishing the tested file.

Running `gh workflow run node-packages.yml` manually builds and tests the selected ref.
To retry publishing an existing release, supply its tag explicitly, for example
`gh workflow run node-packages.yml -f release_tag=node-v0.4.0`. This rebuilds the tagged
source with the selected workflow and verifies that the package version matches the tag.
