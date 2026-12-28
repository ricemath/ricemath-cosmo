// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathCosmo",
    products: [
        .library(name: "RiceMathCosmo", targets: ["RiceMathCosmo"]),
        .executable(name: "RiceMathCosmoExample", targets: ["RiceMathCosmoExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathCosmo", path: "Sources/CRiceMathCosmo"),
        .target(name: "RiceMathCosmo", dependencies: ["CRiceMathCosmo"]),
        .executableTarget(name: "RiceMathCosmoExample", dependencies: ["RiceMathCosmo"]),
        .testTarget(
            name: "RiceMathCosmoTests",
            dependencies: ["RiceMathCosmo"],
            path: "tests/RiceMathCosmoTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
