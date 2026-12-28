// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathSampling",
    products: [
        .library(name: "RiceMathSampling", targets: ["RiceMathSampling"]),
        .executable(name: "RiceMathSamplingExample", targets: ["RiceMathSamplingExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSampling"),
        .target(name: "RiceMathSampling", dependencies: ["CRiceMathSampling"]),
        .executableTarget(name: "RiceMathSamplingExample", dependencies: ["RiceMathSampling"]),
        .testTarget(
            name: "RiceMathSamplingTests",
            dependencies: ["RiceMathSampling"],
            path: "tests/RiceMathSamplingTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
