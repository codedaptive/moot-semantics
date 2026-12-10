#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

/// The step that loads the Core AI asset at `url`, preferring the unit, under
/// the label `name`; `CoreAILatticeWindowScorer` passes
/// `LatticeClassifierGraph.loadLabel`. Placement, fallback to other units and
/// the refusal of a missing asset are the loader's.
public typealias LatticeModelLoad = @Sendable (_ url: URL, _ preferring: ModelComputeUnit, _ name: String) async throws -> AIModel
#endif
