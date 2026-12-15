/// The width of one style vector of Kokoro v1.0.
pub const STYLE_WIDTH: usize = 256;

/// The style vectors of one voice: one row of [`STYLE_WIDTH`] values for each phoneme count.
#[derive(Debug, Clone, PartialEq)]
pub struct VoiceTable {
    values: Vec<f32>,
}

impl VoiceTable {
    /// Makes a table from its rows, laid end to end.
    ///
    /// # Parameters
    ///
    /// - `values`: the rows, each [`STYLE_WIDTH`] values long.
    ///
    /// # Returns
    ///
    /// The table, or `None` when `values` is empty or not a whole number of rows.
    pub fn from_values(values: Vec<f32>) -> Option<Self> {
        (!values.is_empty() && values.len().is_multiple_of(STYLE_WIDTH)).then_some(Self { values })
    }

    /// The number of rows.
    ///
    /// # Returns
    ///
    /// The row count (510 for Kokoro v1.0).
    pub fn rows(&self) -> usize {
        self.values.len() / STYLE_WIDTH
    }

    /// All values, row after row.
    ///
    /// # Returns
    ///
    /// The values.
    pub fn values(&self) -> &[f32] {
        &self.values
    }

    /// The style vector for a number of tokens, as kokoro-onnx picks it: row `n - 1`, at most
    /// the last row.
    ///
    /// # Parameters
    ///
    /// - `token_count`: the number of tokens, without the two pads.
    ///
    /// # Returns
    ///
    /// The [`STYLE_WIDTH`] values of the row.
    pub fn style_for(&self, token_count: usize) -> &[f32] {
        let row = token_count.clamp(1, self.rows()) - 1;
        &self.values[row * STYLE_WIDTH..(row + 1) * STYLE_WIDTH]
    }
}
