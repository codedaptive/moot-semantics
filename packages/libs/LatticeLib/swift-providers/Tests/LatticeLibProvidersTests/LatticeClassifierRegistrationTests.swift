#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit
import Testing
@testable import LatticeLibProviders

/// The name and match rule of `LatticeClassifierRegistration.registration`.
@Suite struct LatticeClassifierRegistrationTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let architecture: String; let precision: String; let matches: Bool
        var testDescription: String { "\(architecture) \(precision)" }
    }

    @Test("matches the lattice architecture only", arguments: [
        Row(architecture: "fdc-lattice-gliclass-coreai", precision: "fp32", matches: true),
        Row(architecture: "gliclass-coreai", precision: "fp32", matches: false),
        Row(architecture: "gliclass-coreai", precision: "fp16", matches: false),
        Row(architecture: "arctic-finder-member-coreai", precision: "fp32", matches: false),
        Row(architecture: "arctic-template-selector-coreai", precision: "fp32", matches: false),
    ])
    func registration(_ row: Row) {
        let registration = LatticeClassifierRegistration.registration
        let descriptor = LatticeProvidersTestSupport.descriptor(architecture: row.architecture,
            tasks: ["classification"], assets: [], precision: row.precision)
        #expect(registration.name == "fdc-lattice-gliclass-coreai")
        #expect(registration.matches(descriptor) == row.matches)
    }
}
#endif
