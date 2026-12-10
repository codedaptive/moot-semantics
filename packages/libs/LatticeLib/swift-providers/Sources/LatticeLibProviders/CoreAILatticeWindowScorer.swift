#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

/// Scores windows on the pinned float32 graph (`LatticeClassifierGraph`),
/// one run of its entrypoint per window under `LatticeExecutionGate.shared`.
actor CoreAILatticeWindowScorer: LatticeWindowScorer {
    private var model: AIModel?
    private var main: InferenceFunction?
    private let shape: LatticeClassifierShape

    /// - Throws: what `load` throws; `RuntimeFailure.unavailableBackend` when
    ///   the loaded model has no `LatticeClassifierGraph.entrypoint` function.
    init(modelURL: URL, shape: LatticeClassifierShape, unit: ModelComputeUnit, load: LatticeModelLoad) async throws {
        self.shape = shape
        let loaded = try await load(modelURL, unit, LatticeClassifierGraph.loadLabel)
        guard let function = try loaded.loadFunction(named: LatticeClassifierGraph.entrypoint) else {
            throw RuntimeFailure.unavailableBackend
        }
        main = function
        model = loaded
    }

    func logits(for window: LatticeClassifierWindow) async throws -> [Float] {
        guard let main else { throw RuntimeFailure.unavailableBackend }
        let inputs = try LatticeWindowInputs(window: window, shape: shape)
        let length = shape.sequenceLength, capacity = shape.labelCapacity
        await LatticeExecutionGate.shared.acquire()
        defer { LatticeExecutionGate.shared.release() }
        var result = try await main.run(inputs: [
            "input_ids": NDArray(scalars: inputs.ids, shape: [1, length]),
            "attention_mask": NDArray(scalars: inputs.attentionMask, shape: [1, length]),
            "segment_ids": NDArray(scalars: inputs.segments, shape: [1, length]),
            "label_pool": NDArray(scalars: inputs.pool, shape: [1, capacity, length])])
        guard let logits = result.remove("logits")?.ndArray,
              let values = logits.view(as: Float.self).contiguousElements,
              values.count == capacity else {
            throw RuntimeFailure.inferenceFailed
        }
        // `values` is a borrowed span that cannot escape; copy the rows the request used.
        var used: [Float] = []
        for row in 0..<window.labelSpans.count { used.append(values[row]) }
        return used
    }

    func unload() async { main = nil; model = nil }
}
#endif
