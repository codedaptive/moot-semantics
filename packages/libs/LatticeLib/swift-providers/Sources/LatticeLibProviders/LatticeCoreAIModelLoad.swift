#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders

/// The lattice classifier's load seam on ModelRuntimeKit's compute ladder
/// (`CoreAIModelLoad`).
public enum LatticeCoreAIModelLoad {
    /// A `LatticeModelLoad` that loads through `CoreAIModelLoad.model`, from
    /// the preferred unit down, with each placement recorded in `placements`.
    /// A missing asset fails at once with `RuntimeFailure.unavailableBackend`,
    /// on no unit.
    public static func onLadder(recordingIn placements: ModelPlacements = .shared) -> LatticeModelLoad {
        { url, unit, name in
            try await CoreAIModelLoad.model(contentsOf: url, preferring: unit, name: name, recordingIn: placements)
        }
    }
}
#endif
