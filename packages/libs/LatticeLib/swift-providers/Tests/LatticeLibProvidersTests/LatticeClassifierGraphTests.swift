import ModelRuntimeKit
import Testing
@testable import LatticeLibProviders

/// Pinned graph identity shared with the `lattice-lib-providers` crate.
@Suite struct LatticeClassifierGraphTests {
    @Test("the pinned float32 graph identity and preferred unit")
    func pinnedGraphIdentity() {
        #expect(LatticeClassifierGraph.preferredUnit == .gpu)
        #expect(LatticeClassifierGraph.architecture == "fdc-lattice-gliclass-coreai")
        #expect(LatticeClassifierGraph.loadLabel == "gliclass classifier")
        #expect(LatticeClassifierGraph.entrypoint == "main")
    }
}
