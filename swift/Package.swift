// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathExtreme",
    products: [
        .library(name: "RiceMathExtreme", targets: ["RiceMathExtreme"]),
        .executable(name: "RiceMathExtremeExample", targets: ["RiceMathExtremeExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathExtreme", path: "Sources/CRiceMathExtreme"),
        .target(name: "RiceMathExtreme", dependencies: ["CRiceMathExtreme"]),
        .executableTarget(name: "RiceMathExtremeExample", dependencies: ["RiceMathExtreme"]),
        .testTarget(
            name: "RiceMathExtremeTests",
            dependencies: ["RiceMathExtreme"],
            path: "tests/RiceMathExtremeTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
