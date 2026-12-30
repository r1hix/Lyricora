// swift-tools-version: 5.10
import PackageDescription

let package = Package(
    name: "Lyricora",
    platforms: [
        .macOS(.v14)
    ],
    products: [
        .executable(
            name: "Lyricora",
            targets: ["Lyricora"]
        )
    ],
    dependencies: [],
    targets: [
        .binaryTarget(
            name: "lyricora_coreFFI",
            path: "bindings/LyricoraCoreFFI.xcframework"
        ),
        .target(
            name: "LyricoraCoreBindings",
            dependencies: ["lyricora_coreFFI"],
            path: "bindings/swift",
            linkerSettings: [
                .linkedFramework("Security"),
                .linkedFramework("CoreFoundation"),
                .linkedFramework("SystemConfiguration")
            ]
        ),
        .executableTarget(
            name: "Lyricora",
            dependencies: ["LyricoraCoreBindings"],
            path: "Sources/Lyricora"
        ),
        .testTarget(
            name: "LyricoraTests",
            dependencies: ["Lyricora", "LyricoraCoreBindings"],
            path: "Tests/LyricoraTests"
        )
    ]
)
