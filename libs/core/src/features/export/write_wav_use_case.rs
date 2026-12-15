use std::path::Path;

use super::pcm16_mapper::pcm16_samples;

/// Makes the bytes of a mono 16-bit PCM WAV file.
///
/// # Parameters
///
/// - `samples`: the float samples, from -1 to 1.
/// - `sample_rate`: the sample rate in hertz.
///
/// # Returns
///
/// The file bytes.
pub fn wav_bytes(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data: Vec<u8> = pcm16_samples(samples)
        .iter()
        .flat_map(|s| s.to_le_bytes())
        .collect();
    let mut bytes = Vec::with_capacity(44 + data.len());
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1_u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&data);
    bytes
}

/// Writes a mono 16-bit PCM WAV file.
///
/// # Parameters
///
/// - `path`: the file to write.
/// - `samples`: the float samples, from -1 to 1.
/// - `sample_rate`: the sample rate in hertz.
///
/// # Errors
///
/// Returns the I/O error when the file cannot be written.
pub fn write_wav(path: &Path, samples: &[f32], sample_rate: u32) -> std::io::Result<()> {
    std::fs::write(path, wav_bytes(samples, sample_rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_44_byte_header() {
        let bytes = wav_bytes(&[0.0, 0.5], 24_000);
        assert_eq!(bytes.len(), 48);
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(
            u32::from_le_bytes(bytes[24..28].try_into().unwrap()),
            24_000
        );
    }
}
