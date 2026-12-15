/// Reads a little-endian `float32` array from the bytes of a `.npy` file.
///
/// # Parameters
///
/// - `bytes`: the whole `.npy` file.
///
/// # Returns
///
/// The shape and the values in C order.
///
/// # Errors
///
/// Returns a message when the bytes are not a C-order `<f4` array of `.npy` version 1, 2 or 3.
pub fn f32_array_from_npy(bytes: &[u8]) -> Result<(Vec<usize>, Vec<f32>), String> {
    if bytes.len() < 10 || &bytes[..6] != b"\x93NUMPY" {
        return Err("not a .npy file".into());
    }
    let (header_len, start) = match bytes[6] {
        1 => (u16::from_le_bytes([bytes[8], bytes[9]]) as usize, 10),
        2 | 3 if bytes.len() >= 12 => (
            u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize,
            12,
        ),
        version => return Err(format!(".npy version {version} is not known")),
    };
    let header = bytes
        .get(start..start + header_len)
        .and_then(|raw| std::str::from_utf8(raw).ok())
        .ok_or("the .npy header is cut or not text")?;
    if !header.contains("'descr': '<f4'") {
        return Err("the values are not little-endian float32".into());
    }
    if !header.contains("'fortran_order': False") {
        return Err("the values are not in C order".into());
    }
    let shape_text = header
        .split("'shape': (")
        .nth(1)
        .and_then(|rest| rest.split(')').next())
        .ok_or("the .npy header has no shape")?;
    let shape = shape_text
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            part.parse::<usize>()
                .map_err(|_| format!("bad shape {shape_text}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let count: usize = shape.iter().product();
    let data = &bytes[start + header_len..];
    if data.len() != count * 4 {
        return Err(format!(
            "expected {count} values, found {} bytes",
            data.len()
        ));
    }
    let values = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    Ok((shape, values))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn npy(header: &str, values: &[f32]) -> Vec<u8> {
        let mut bytes = b"\x93NUMPY\x01\x00".to_vec();
        bytes.extend((header.len() as u16).to_le_bytes());
        bytes.extend(header.as_bytes());
        values.iter().for_each(|v| bytes.extend(v.to_le_bytes()));
        bytes
    }

    #[test]
    fn reads_shape_and_values() {
        let bytes = npy(
            "{'descr': '<f4', 'fortran_order': False, 'shape': (2, 1, 2), }\n",
            &[1.0, 2.0, 3.0, 4.5],
        );
        assert_eq!(
            f32_array_from_npy(&bytes).unwrap(),
            (vec![2, 1, 2], vec![1.0, 2.0, 3.0, 4.5])
        );
    }

    #[test]
    fn refuses_another_type() {
        let bytes = npy(
            "{'descr': '<f8', 'fortran_order': False, 'shape': (1,), }\n",
            &[1.0, 2.0],
        );
        assert!(f32_array_from_npy(&bytes).is_err());
    }
}
