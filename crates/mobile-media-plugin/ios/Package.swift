// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "tauri-plugin-veditor-mobile-media",
    platforms: [.iOS(.v13)],
    products: [
        .library(
            name: "tauri-plugin-veditor-mobile-media",
            type: .static,
            targets: ["tauri-plugin-veditor-mobile-media"]
        )
    ],
    dependencies: [
        .package(name: "Tauri", path: "../.tauri/tauri-api")
    ],
    targets: [
        .binaryTarget(name: "ffmpegkit", path: "Frameworks/ffmpegkit.xcframework"),
        .binaryTarget(name: "libavcodec", path: "Frameworks/libavcodec.xcframework"),
        .binaryTarget(name: "libavdevice", path: "Frameworks/libavdevice.xcframework"),
        .binaryTarget(name: "libavfilter", path: "Frameworks/libavfilter.xcframework"),
        .binaryTarget(name: "libavformat", path: "Frameworks/libavformat.xcframework"),
        .binaryTarget(name: "libavutil", path: "Frameworks/libavutil.xcframework"),
        .binaryTarget(name: "libswresample", path: "Frameworks/libswresample.xcframework"),
        .binaryTarget(name: "libswscale", path: "Frameworks/libswscale.xcframework"),
        .target(
            name: "tauri-plugin-veditor-mobile-media",
            dependencies: [
                .byName(name: "Tauri"),
                "ffmpegkit", "libavcodec", "libavdevice", "libavfilter",
                "libavformat", "libavutil", "libswresample", "libswscale"
            ],
            path: "Sources"
        )
    ]
)
