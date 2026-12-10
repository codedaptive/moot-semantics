#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

/// Loads the pinned lattice classifier: a Core AI checkpoint
/// (`LatticeClassifierGraph`) with label tokens supplied afresh for each
/// request, at `LatticeClassifierShape.pinned`. `computeUnit` is the unit the
/// asset prefers, nil meaning `LatticeClassifierGraph.preferredUnit`; `load`
/// places the graph from there.
public struct LatticeClassifierFactory: ModelRuntimeBackendFactory {
    public let modelURL: URL
    public let tokenizerURL: URL
    public let computeUnit: ModelComputeUnit?
    private let load: LatticeModelLoad
    public init(modelURL: URL, tokenizerURL: URL, computeUnit: ModelComputeUnit? = nil, load: @escaping LatticeModelLoad) {
        self.modelURL = modelURL; self.tokenizerURL = tokenizerURL; self.computeUnit = computeUnit; self.load = load
    }

    /// Checks the descriptor, its asset coverage and the tokenizer before the
    /// graph is loaded.
    ///
    /// - Throws: `RuntimeFailure.unsupportedPackage` when the descriptor is not
    ///   a classification package of `LatticeClassifierGraph.architecture`;
    ///   `RuntimeFailure.assetMismatch` when it does not list the model and
    ///   tokenizer or the tokenizer cannot be read; what the load throws.
    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        guard descriptor.supportedTaskKinds.contains("classification"),
              descriptor.architecture == LatticeClassifierGraph.architecture else { throw RuntimeFailure.unsupportedPackage }
        do {
            try descriptor.validateAssetCoverage(roots: [modelURL, tokenizerURL])
        } catch let failure as RuntimeFailure {
            throw failure
        } catch {
            throw RuntimeFailure.assetMismatch
        }
        return LatticeClassifierBackend(encoder: try LatticePromptEncoder(tokenizerURL: tokenizerURL), shape: .pinned,
            scorer: try await CoreAILatticeWindowScorer(modelURL: modelURL, shape: .pinned,
                unit: computeUnit ?? LatticeClassifierGraph.preferredUnit, load: load))
    }
}
#endif
