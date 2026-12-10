#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit

/// The lattice classifier's loader, collected by mootx01's `mootai` host.
public enum LatticeClassifierRegistration {
    /// The registration named `fdc-lattice-gliclass-coreai`: the packages whose
    /// architecture is exactly `LatticeClassifierGraph.architecture`, and no
    /// other (a model two registrations match is not loaded). The load runs
    /// through `MootAIWire.backendLoader`, which hashes the listed assets
    /// again, then `LatticeClassifierFactory` on the compute ladder from
    /// `LatticeClassifierGraph.preferredUnit`, the placement recorded under
    /// `LatticeClassifierGraph.loadLabel`.
    public static let registration = ModelBackendRegistration(
        name: "fdc-lattice-gliclass-coreai",
        matches: { $0.architecture == LatticeClassifierGraph.architecture },
        load: MootAIWire.backendLoader { descriptor, _ in try await backend(descriptor) })

    /// The classifier's backend from the model and tokenizer the descriptor
    /// lists.
    ///
    /// - Throws: `RuntimeFailure.assetMismatch` when the model or tokenizer is
    ///   not listed; what `LatticeClassifierFactory.load(descriptor:)` throws.
    private static func backend(_ descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        let (model, tokenizer) = try descriptor.modelLocations()
        return try await LatticeClassifierFactory(modelURL: model, tokenizerURL: tokenizer,
            load: LatticeCoreAIModelLoad.onLadder()).load(descriptor: descriptor)
    }
}
#endif
