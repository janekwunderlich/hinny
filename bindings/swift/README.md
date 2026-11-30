# Hinny for Swift

Open a local database, upsert text by field, and search it from Swift. The package uses the C ABI and links a native library at build time. This quickstart has been exercised on Apple silicon macOS with the v0.4.0 static library.

## Build a macOS executable

Use a Swift 6 toolchain and a checkout containing the root `Package.swift`. From the checkout, download the native archive (requires the GitHub CLI):

```sh
native=$(mktemp -d)
gh release download v0.4.0 -R janekwunderlich/hinny \
  -p hinny-c-hinny-darwin-arm64.tar.gz -D "$native"
tar -xzf "$native/hinny-c-hinny-darwin-arm64.tar.gz" -C "$native"
swift test -Xlinker "-L$native"
```

For a source build, run `cargo build --locked --profile c -p hinny-c` and copy `target/c/libhinny_c.a` to the empty directory named by `$native`. Keeping just the static library there ensures the linker selects it.

In a sibling directory, create an executable package with the following manifest. The path assumes the checkout is named `hinny`.

```swift
// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "SearchDemo",
    platforms: [.macOS("15.5")],
    dependencies: [.package(path: "../hinny")],
    targets: [
        .executableTarget(name: "SearchDemo", dependencies: [
            .product(name: "Hinny", package: "hinny")
        ])
    ]
)
```

Save this as `Sources/SearchDemo/main.swift`:

```swift
import Hinny

let db = try Database(path: "data")
let docs = try db.namespace("docs", textFields: ["body"])
try docs.upsert(key: 1, text: ["body": "The lease for the flat"])
docs.close()
db.close()

let reopened = try Database(path: "data")
let index = try reopened.namespace("docs")
for hit in try index.query("lease") {
    print(hit.key, hit.text?["body"] ?? "")
}
index.close()
reopened.close()
```

Run `swift run -Xlinker "-L$native" SearchDemo` from the executable package in the same shell. It prints `1 The lease for the flat`.

Handles close on deinitialization. Call `close()` to release a namespace's writer lock at a specific point. Repeated closes are safe. Confine each handle to one concurrency domain. Native failures throw `HinnyError.native` with the engine's message.

iOS device and simulator archives and an XCFramework remain future work.
