use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

use sha2::{Digest, Sha256};

use super::half_float_algorithm::f32_to_f16_bits;
use super::safetensors_client::SafetensorsFile;
use super::weights_map_contract::{WeightsMap, WeightsTensor, WEIGHTS_MAP_FORMAT};

/// The graphs of parler-tts-mini-v1 that voigic ships, without their weights.
const GRAPHS: [(&str, &[u8]); 5] = [
    (
        "text_encoder.onnx",
        include_bytes!("../../../assets/parler-mini-1/text_encoder.onnx"),
    ),
    (
        "prompt_embed.onnx",
        include_bytes!("../../../assets/parler-mini-1/prompt_embed.onnx"),
    ),
    (
        "decoder_start.onnx",
        include_bytes!("../../../assets/parler-mini-1/decoder_start.onnx"),
    ),
    (
        "decoder_step.onnx",
        include_bytes!("../../../assets/parler-mini-1/decoder_step.onnx"),
    ),
    (
        "dac.onnx",
        include_bytes!("../../../assets/parler-mini-1/dac.onnx"),
    ),
];

/// Where each weight comes from in the official file.
const WEIGHTS_MAP: &str = include_str!("../../../assets/parler-mini-1/weights-map.json");

/// The sha256 of the official `model.safetensors` that the weights map was made from.
///
/// # Returns
///
/// The sha256 in lower-case hex.
///
/// # Panics
///
/// Never: the map ships with voigic and its test reads it.
pub fn parler_source_sha256() -> String {
    weights_map().source.sha256
}

fn weights_map() -> WeightsMap {
    serde_json::from_str(WEIGHTS_MAP).expect("the shipped weights map is valid")
}

/// The values of one tensor, after its transform, in the order of the graph.
fn tensor_values(source: &mut SafetensorsFile, tensor: &WeightsTensor) -> Result<Vec<f32>, String> {
    let (values, shape) = match tensor.transform.as_str() {
        "none" => source.read_f32(&tensor.source)?,
        "transpose" => {
            let (values, shape) = source.read_f32(&tensor.source)?;
            let [rows, columns] = shape[..] else {
                return Err(format!("{} is not a matrix", tensor.source));
            };
            let mut out = vec![0.0; values.len()];
            for row in 0..rows {
                for column in 0..columns {
                    out[column * rows + row] = values[row * columns + column];
                }
            }
            (out, vec![columns, rows])
        }
        "weight_norm" => weight_norm(source, &tensor.source)?,
        other => return Err(format!("unknown transform {other}")),
    };
    if shape != tensor.shape {
        return Err(format!(
            "{} has the shape {shape:?}, not {:?}",
            tensor.source, tensor.shape
        ));
    }
    Ok(values)
}

/// The weight of a weight-normalised layer: `g * v / ||v||`, the norm over all axes but the
/// first. The sums run in order in 64-bit floats, so every computer gets the same bytes.
fn weight_norm(
    source: &mut SafetensorsFile,
    prefix: &str,
) -> Result<(Vec<f32>, Vec<usize>), String> {
    let (v, shape) = source.read_f32(&format!("{prefix}.weight_v"))?;
    let (g, _) = source.read_f32(&format!("{prefix}.weight_g"))?;
    let rows = shape.first().copied().unwrap_or(0);
    if rows == 0 || g.len() != rows || v.len() % rows != 0 {
        return Err(format!("{prefix} is not a weight-norm pair"));
    }
    let width = v.len() / rows;
    let mut out = Vec::with_capacity(v.len());
    for (row, gain) in v.chunks_exact(width).zip(&g) {
        let norm = row
            .iter()
            .fold(0.0_f64, |sum, &x| sum + f64::from(x) * f64::from(x))
            .sqrt();
        out.extend(
            row.iter()
                .map(|&x| (f64::from(*gain) * f64::from(x) / norm) as f32),
        );
    }
    Ok((out, shape))
}

/// The sha256 of a file.
fn file_sha256(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut block = vec![0_u8; 1 << 20];
    loop {
        let read = file
            .read(&mut block)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&block[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Builds the Parler-TTS model folder from the official `model.safetensors`: the graphs that
/// voigic ships, the weight files (float16, converted on this computer), the tokenizer and
/// `manifest.json` with the sha256 and size of every file.
///
/// # Parameters
///
/// - `safetensors`: the official `model.safetensors` of parler-tts-mini-v1.
/// - `tokenizer`: its `tokenizer.json`.
/// - `out`: the model folder to write.
/// - `progress`: called with the bytes written and the bytes to write; it returns `false` to stop.
///
/// # Errors
///
/// Returns a message when a file does not read or write, a tensor does not fit the map, the
/// build stops, or a built file does not have the sha256 that the map names.
pub fn build_parler_model(
    safetensors: &Path,
    tokenizer: &Path,
    out: &Path,
    progress: &dyn Fn(u64, u64) -> bool,
) -> Result<(), String> {
    let map = weights_map();
    if map.format != WEIGHTS_MAP_FORMAT {
        return Err(format!(
            "the weights map is {}, not {WEIGHTS_MAP_FORMAT}",
            map.format
        ));
    }
    let write_error =
        |path: &Path, e: std::io::Error| format!("cannot write {}: {e}", path.display());
    std::fs::create_dir_all(out).map_err(|e| write_error(out, e))?;
    for (name, bytes) in GRAPHS {
        let path = out.join(name);
        std::fs::write(&path, bytes).map_err(|e| write_error(&path, e))?;
    }
    let mut source = SafetensorsFile::open(safetensors)?;
    let total: u64 = map.files.iter().map(|f| f.size_bytes).sum();
    let mut done = 0_u64;
    for weights in &map.files {
        let path = out.join(&weights.name);
        let file = File::create(&path).map_err(|e| write_error(&path, e))?;
        file.set_len(weights.size_bytes)
            .map_err(|e| write_error(&path, e))?;
        let mut writer = BufWriter::with_capacity(1 << 20, file);
        for tensor in &weights.tensors {
            let values = tensor_values(&mut source, tensor)?;
            let bytes: Vec<u8> = match tensor.dtype.as_str() {
                "f16" => values
                    .iter()
                    .flat_map(|&v| f32_to_f16_bits(v).to_le_bytes())
                    .collect(),
                "f32" => values.iter().flat_map(|v| v.to_le_bytes()).collect(),
                other => return Err(format!("unknown dtype {other}")),
            };
            if tensor.offset + bytes.len() as u64 > weights.size_bytes {
                return Err(format!(
                    "{} does not fit in {}",
                    tensor.source, weights.name
                ));
            }
            writer
                .seek(SeekFrom::Start(tensor.offset))
                .and_then(|_| writer.write_all(&bytes))
                .map_err(|e| write_error(&path, e))?;
            done += bytes.len() as u64;
            if !progress(done, total) {
                return Err("the build was stopped".into());
            }
        }
        writer.flush().map_err(|e| write_error(&path, e))?;
        drop(writer);
        if let Some(expected) = &weights.sha256 {
            let found = file_sha256(&path)?;
            if &found != expected {
                return Err(format!(
                    "{} was built with the sha256 {found}, not {expected}",
                    weights.name
                ));
            }
        }
    }
    // The installer downloads the tokenizer into the model folder already.
    let tokenizer_out = out.join("tokenizer.json");
    if tokenizer != tokenizer_out {
        std::fs::copy(tokenizer, &tokenizer_out).map_err(|e| write_error(&tokenizer_out, e))?;
    }
    write_manifest(out)
}

/// Writes `manifest.json`: the sha256 and size of every model file, by name.
fn write_manifest(out: &Path) -> Result<(), String> {
    let mut names: Vec<String> = GRAPHS.iter().map(|(name, _)| (*name).to_string()).collect();
    names.extend(weights_map().files.into_iter().map(|f| f.name));
    names.push("tokenizer.json".into());
    names.sort();
    let mut files = serde_json::Map::new();
    for name in names {
        let path = out.join(&name);
        let size = std::fs::metadata(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?
            .len();
        files.insert(
            name,
            serde_json::json!({ "sha256": file_sha256(&path)?, "sizeBytes": size }),
        );
    }
    let path = out.join("manifest.json");
    let text = serde_json::to_string_pretty(&serde_json::Value::Object(files))
        .map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_map_covers_every_weight_file() {
        let map = weights_map();
        assert_eq!(map.format, WEIGHTS_MAP_FORMAT);
        let names: Vec<&str> = map.files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "dac.weights",
                "decoder.weights",
                "prompt_embed.weights",
                "text_encoder.weights"
            ]
        );
        for file in &map.files {
            for tensor in &file.tensors {
                let width = if tensor.dtype == "f16" { 2 } else { 4 };
                let size = tensor.shape.iter().product::<usize>() as u64 * width;
                assert!(tensor.offset + size <= file.size_bytes, "{}", tensor.source);
            }
        }
        assert_eq!(parler_source_sha256().len(), 64);
    }
}
