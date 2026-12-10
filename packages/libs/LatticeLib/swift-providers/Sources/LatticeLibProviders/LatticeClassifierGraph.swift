import ModelRuntimeKit

/// The pinned lattice classifier's Core AI graph: float32, function `main` over
/// Int32 `input_ids`, `attention_mask` and `segment_ids` and a float32
/// `label_pool`, giving float32 `logits` at the label capacity.
public enum LatticeClassifierGraph {
    /// The descriptor architecture `LatticeClassifierFactory` accepts.
    public static let architecture = "fdc-lattice-gliclass-coreai"
    /// The unit the graph prefers unless the factory names one: the Neural
    /// Engine refuses float32 and Int32, so the GPU.
    public static let preferredUnit: ModelComputeUnit = .gpu
    /// The label the graph is loaded under.
    public static let loadLabel = "gliclass classifier"
    /// The graph function each window runs.
    public static let entrypoint = "main"
}
