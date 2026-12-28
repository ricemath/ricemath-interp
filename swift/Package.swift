// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathInterp",
    products: [
        .library(name: "RiceMathInterp", targets: ["RiceMathInterp"]),
        .executable(name: "RiceMathInterpExample", targets: ["RiceMathInterpExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathInterp", path: "Sources/CRiceMathInterp"),
        .target(name: "RiceMathInterp", dependencies: ["CRiceMathInterp"]),
        .executableTarget(name: "RiceMathInterpExample", dependencies: ["RiceMathInterp"]),
        .testTarget(
            name: "RiceMathInterpTests",
            dependencies: ["RiceMathInterp"],
            path: "tests/RiceMathInterpTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
