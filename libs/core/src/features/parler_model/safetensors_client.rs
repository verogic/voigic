use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde::Deserialize;

/// Where one tensor is in a safetensors file.
#[derive(Debug, Clone, Deserialize)]
struct TensorEntry {
    dtype: String,
    shape: Vec<usize>,
    data_offsets: [u64; 2],
}

/// A safetensors file, open for reading one tensor at a time: an 8-byte header length, a JSON
/// header with the place of each tensor, then the data.
pub struct SafetensorsFile {
    file: File,
    data_start: u64,
    tensors: HashMap<String, TensorEntry>,
}

impl SafetensorsFile {
    /// Opens a safetensors file and reads its header.
    ///
    /// # Parameters
    ///
    /// - `path`: the file.
    ///
    /// # Returns
    ///
    /// The open file.
    ///
    /// # Errors
    ///
    /// Returns a message when the file does not open or its header is not valid.
    pub fn open(path: &Path) -> Result<Self, String> {
        let fail = |e: std::io::Error| format!("cannot read {}: {e}", path.display());
        let mut file = File::open(path).map_err(fail)?;
        let mut length = [0_u8; 8];
        file.read_exact(&mut length).map_err(fail)?;
        let length = u64::from_le_bytes(length);
        if length > 100 << 20 {
            return Err(format!(
                "{} has no valid safetensors header",
                path.display()
            ));
        }
        let mut header = vec![0_u8; length as usize];
        file.read_exact(&mut header).map_err(fail)?;
        let mut tensors: HashMap<String, serde_json::Value> = serde_json::from_slice(&header)
            .map_err(|e| format!("{} has no valid safetensors header: {e}", path.display()))?;
        tensors.remove("__metadata__");
        let tensors = tensors
            .into_iter()
            .map(|(name, value)| {
                serde_json::from_value::<TensorEntry>(value)
                    .map(|entry| (name.clone(), entry))
                    .map_err(|e| format!("the tensor {name} has no valid entry: {e}"))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            file,
            data_start: 8 + length,
            tensors,
        })
    }

    /// Reads one 32-bit float tensor.
    ///
    /// # Parameters
    ///
    /// - `name`: the tensor's name.
    ///
    /// # Returns
    ///
    /// The values and the shape.
    ///
    /// # Errors
    ///
    /// Returns a message when the tensor is missing, is not F32, or does not read.
    pub fn read_f32(&mut self, name: &str) -> Result<(Vec<f32>, Vec<usize>), String> {
        let entry = self
            .tensors
            .get(name)
            .ok_or_else(|| format!("the model has no tensor {name}"))?
            .clone();
        if entry.dtype != "F32" {
            return Err(format!("the tensor {name} is {}, not F32", entry.dtype));
        }
        let [start, end] = entry.data_offsets;
        let count: usize = entry.shape.iter().product();
        if end - start != count as u64 * 4 {
            return Err(format!("the tensor {name} has the wrong size"));
        }
        let mut bytes = vec![0_u8; (end - start) as usize];
        self.file
            .seek(SeekFrom::Start(self.data_start + start))
            .and_then(|_| self.file.read_exact(&mut bytes))
            .map_err(|e| format!("cannot read the tensor {name}: {e}"))?;
        let values = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&b| f32::from_le_bytes(b))
            .collect();
        Ok((values, entry.shape))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_tensor_from_a_small_file() {
        let header = br#"{"__metadata__":{"format":"pt"},"a.weight":{"dtype":"F32","shape":[2],"data_offsets":[0,8]}}"#;
        let mut bytes = (header.len() as u64).to_le_bytes().to_vec();
        bytes.extend_from_slice(header);
        bytes.extend_from_slice(&1.5_f32.to_le_bytes());
        bytes.extend_from_slice(&(-2.0_f32).to_le_bytes());
        let path =
            std::env::temp_dir().join(format!("voigic-st-{}.safetensors", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        let mut file = SafetensorsFile::open(&path).unwrap();
        assert_eq!(
            file.read_f32("a.weight").unwrap(),
            (vec![1.5, -2.0], vec![2])
        );
        assert!(file.read_f32("b").is_err());
        let _ = std::fs::remove_file(path);
    }
}
