// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "Hinny",
    platforms: [.macOS("15.5")],
    products: [.library(name: "Hinny", targets: ["Hinny"])],
    targets: [
        .systemLibrary(name: "CHinny", path: "crates/hinny-c/include"),
        .target(
            name: "Hinny",
            dependencies: ["CHinny"],
            path: "bindings/swift/Sources/Hinny",
            linkerSettings: [.linkedFramework("Accelerate", .when(platforms: [.macOS]))]
        ),
        .testTarget(name: "HinnyTests", dependencies: ["Hinny"], path: "bindings/swift/Tests/HinnyTests"),
    ]
)
