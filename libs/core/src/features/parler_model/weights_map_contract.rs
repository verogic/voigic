use serde::Deserialize;

/// The format id of `weights-map.json`.
pub const WEIGHTS_MAP_FORMAT: &str = "voigic.parler-weights/1";

/// Where every weight of the Parler-TTS graphs comes from in the official `model.safetensors`.
/// `tools/make_parler_model.py` writes it.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightsMap {
    /// Always [`WEIGHTS_MAP_FORMAT`].
    pub format: String,
    /// The official file.
    pub source: WeightsSource,
    /// The weight files to build.
    pub files: Vec<WeightsFile>,
}

/// The official file that the weights come from.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightsSource {
    /// Its sha256. The map also names the repository and the file, for people.
    pub sha256: String,
}

/// One weight file.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightsFile {
    /// The file name, such as `decoder.weights`.
    pub name: String,
    /// Its size; the bytes between tensors are zero.
    pub size_bytes: u64,
    /// The sha256 that the built file must have, when known.
    #[serde(default)]
    pub sha256: Option<String>,
    /// The tensors, by offset.
    pub tensors: Vec<WeightsTensor>,
}

/// One tensor in a weight file.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightsTensor {
    /// Where it starts in the file.
    pub offset: u64,
    /// `f16` or `f32`.
    pub dtype: String,
    /// Its shape in the graph.
    pub shape: Vec<usize>,
    /// The tensor name in `model.safetensors`, or the prefix of a weight-norm pair.
    pub source: String,
    /// `none`, `transpose` or `weight_norm`.
    pub transform: String,
}
