use std::collections::HashSet;
use std::path::Path;

use ort::ep::coreml::{ComputeUnits, CoreML, ModelFormat};
use ort::ep::directml::{DirectML, PerformancePreference};
use ort::memory::{AllocationDevice, AllocatorType, MemoryInfo, MemoryType};
use ort::session::Session;
use ort::value::{DynValue, Tensor};

use super::onnx_runtime_error::OnnxRuntimeError;

/// The codebooks of the Parler-TTS audio codes: each frame has one code per codebook.
pub const PARLER_CODEBOOKS: usize = 9;
/// The size of the decoder vocabulary: 1024 audio codes, the end code (1024), the start code
/// (1025) and unused ids.
pub const PARLER_VOCABULARY: usize = 1088;
/// The sample rate of the Parler-TTS audio decoder, in hertz.
pub const PARLER_SAMPLE_RATE: u32 = 44_100;
/// The decoder layers.
const LAYERS: usize = 24;
/// The width of the decoder.
const HIDDEN: usize = 1024;
/// The pad id of the text tokenizer.
const TEXT_PAD: i64 = 0;

/// Where Parler-TTS runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParlerDevice {
    /// A graphics card, through DirectML.
    Gpu,
    /// The graphics chip of a Mac, through CoreML. Experimental and untested: voigic uses it
    /// only when `VOIGIC_PARLER_DEVICE` is `coreml`.
    CoreMl,
    /// The processor.
    Cpu,
}

/// The state of the batch that runs now: the text, the masks and the attention cache.
struct Batch {
    size: usize,
    enc: Tensor<f32>,
    enc_mask: Tensor<i64>,
    mask: Vec<Vec<i64>>,
    past: Vec<DynValue>,
}

/// The Parler-TTS model files, loaded into ONNX Runtime: the text encoder, the prompt
/// embedding, the two decoder graphs and the audio decoder.
pub struct ParlerModel {
    text_encoder: Session,
    prompt_embed: Session,
    start: Session,
    step: Session,
    step_inputs: HashSet<String>,
    dac: Session,
    device: ParlerDevice,
    cache_memory: MemoryInfo<'static>,
    cpu_memory: MemoryInfo<'static>,
    batch: Option<Batch>,
}

/// The names of the attention cache tensors, in the order of the graphs.
fn cache_names() -> Vec<String> {
    (0..LAYERS)
        .flat_map(|layer| ["k", "v", "ck", "cv"].map(|name| format!("{name}{layer}")))
        .collect()
}

/// Loads DirectML.dll from the folder of ONNX Runtime and keeps it loaded, so that ONNX Runtime
/// uses this copy and not an older one from System32.
#[cfg(windows)]
fn preload_directml(onnx_runtime: &Path) {
    // Beside ONNX Runtime, or where `voigic install onnxruntime-directml` puts it: the NuGet
    // packages hold onnxruntime.dll in runtimes/win-x64/native and DirectML.dll in bin/x64-win.
    let found = onnx_runtime.ancestors().skip(1).take(4).find_map(|folder| {
        [
            folder.join("DirectML.dll"),
            folder.join("bin/x64-win/DirectML.dll"),
        ]
        .into_iter()
        .find(|path| path.is_file())
    });
    if let Some(directml) = found {
        // SAFETY: DirectML.dll is a plain library with no start-up code that depends on us.
        if let Ok(library) = unsafe { libloading::Library::new(&directml) } {
            std::mem::forget(library);
        }
    }
}

#[cfg(not(windows))]
fn preload_directml(_onnx_runtime: &Path) {}

/// The environment variable that turns on CoreML on macOS.
pub const PARLER_DEVICE_VARIABLE: &str = "VOIGIC_PARLER_DEVICE";

/// Whether the person asked for CoreML, on a Mac. It stays off by default until a measurement
/// on a Mac shows that it is faster than the processor and sounds the same.
fn coreml_asked() -> bool {
    cfg!(target_os = "macos")
        && std::env::var(PARLER_DEVICE_VARIABLE)
            .is_ok_and(|value| value.eq_ignore_ascii_case("coreml"))
}

impl ParlerModel {
    /// Loads ONNX Runtime from its library file, then the model files. With the DirectML build
    /// of ONNX Runtime the decoder runs on the graphics card; otherwise it runs on the processor.
    ///
    /// # Parameters
    ///
    /// - `onnx_runtime`: the ONNX Runtime library file.
    /// - `folder`: the folder of the model files.
    ///
    /// # Returns
    ///
    /// The loaded model.
    ///
    /// # Errors
    ///
    /// Returns [`OnnxRuntimeError::Load`] when the library or a model file does not load.
    pub fn load(onnx_runtime: &Path, folder: &Path) -> Result<Self, OnnxRuntimeError> {
        let load_error = |what, path: &Path, message: String| OnnxRuntimeError::Load {
            what,
            path: path.to_path_buf(),
            message,
        };
        preload_directml(onnx_runtime);
        let environment = ort::init_from(onnx_runtime)
            .map_err(|e| load_error("ONNX Runtime", onnx_runtime, e.to_string()))?
            .build()
            .map_err(|e| load_error("ONNX Runtime", onnx_runtime, e.to_string()))?;
        let gpu = ort::ep::directml::api().is_some();
        let coreml = !gpu && coreml_asked();
        let open = |name: &str, on_gpu: bool| -> Result<Session, OnnxRuntimeError> {
            let path = folder.join(format!("{name}.onnx"));
            let mut builder = Session::builder(&environment)
                .map_err(|e| load_error("Parler-TTS", &path, e.to_string()))?;
            if on_gpu {
                let provider = DirectML::default()
                    .with_performance_preference(PerformancePreference::HighPerformance)
                    .build()
                    .error_on_failure();
                let fail = |message: String| load_error("Parler-TTS", &path, message);
                builder = builder
                    .with_memory_pattern(false)
                    .map_err(|e| fail(e.to_string()))?;
                builder = builder
                    .with_parallel_execution(false)
                    .map_err(|e| fail(e.to_string()))?;
                builder = builder
                    .with_execution_providers([provider])
                    .map_err(|e| fail(e.to_string()))?;
            } else if on_gpu && coreml {
                // Full 32-bit accumulation: float16 arithmetic broke the voice in the spike.
                let provider = CoreML::default()
                    .with_model_format(ModelFormat::MLProgram)
                    .with_compute_units(ComputeUnits::CPUAndGPU)
                    .with_low_precision_accumulation_on_gpu(false)
                    .build()
                    .error_on_failure();
                builder = builder
                    .with_execution_providers([provider])
                    .map_err(|e| load_error("Parler-TTS", &path, e.to_string()))?;
            }
            builder
                .commit_from_file(&path)
                .map_err(|e| load_error("Parler-TTS", &path, e.to_string()))
        };
        let accelerated = gpu || coreml;
        let step = open("decoder_step", accelerated)?;
        let step_inputs = step.inputs().iter().map(|i| i.name().to_string()).collect();
        let memory = |device| {
            MemoryInfo::new(device, 0, AllocatorType::Device, MemoryType::Default)
                .map_err(|e| load_error("ONNX Runtime", onnx_runtime, e.to_string()))
        };
        let model = Self {
            text_encoder: open("text_encoder", false)?,
            prompt_embed: open("prompt_embed", false)?,
            start: open("decoder_start", accelerated)?,
            step,
            step_inputs,
            dac: open("dac", accelerated)?,
            device: if gpu {
                ParlerDevice::Gpu
            } else if coreml {
                ParlerDevice::CoreMl
            } else {
                ParlerDevice::Cpu
            },
            cache_memory: memory(if gpu {
                AllocationDevice::DIRECTML
            } else {
                AllocationDevice::CPU
            })?,
            cpu_memory: memory(AllocationDevice::CPU)?,
            batch: None,
        };
        Ok(model)
    }

    /// Where the decoder runs.
    ///
    /// # Returns
    ///
    /// [`ParlerDevice::Gpu`], [`ParlerDevice::CoreMl`] or [`ParlerDevice::Cpu`].
    pub fn device(&self) -> ParlerDevice {
        self.device
    }

    /// Starts a batch: encodes the descriptions and the texts, and runs the first decoder step
    /// with the start code in every codebook.
    ///
    /// # Parameters
    ///
    /// - `descriptions`: the token ids of each sentence's voice description.
    /// - `prompts`: the token ids of each sentence's text, in the same order.
    ///
    /// # Returns
    ///
    /// The scores of the next codes: `descriptions.len() * PARLER_CODEBOOKS` rows of
    /// [`PARLER_VOCABULARY`] values, sentence after sentence.
    ///
    /// # Errors
    ///
    /// Returns [`OnnxRuntimeError::Run`] when a graph fails.
    pub fn begin(
        &mut self,
        descriptions: &[Vec<i64>],
        prompts: &[Vec<i64>],
    ) -> Result<Vec<f32>, OnnxRuntimeError> {
        let run_error = |e: ort::Error| OnnxRuntimeError::Run(e.to_string());
        let size = descriptions.len();
        // The descriptions are padded at the end, the texts at the start, so that every text ends
        // just before the first audio code.
        let (desc_ids, desc_mask, desc_len) = padded(descriptions, false);
        let enc = {
            let outputs = self
                .text_encoder
                .run(ort::inputs![
                    "ids" => Tensor::from_array(([size, desc_len], desc_ids)).map_err(run_error)?,
                    "mask" => Tensor::from_array(([size, desc_len], desc_mask.clone())).map_err(run_error)?,
                ])
                .map_err(run_error)?;
            let (_, hidden) = outputs["hidden"]
                .try_extract_tensor::<f32>()
                .map_err(run_error)?;
            Tensor::from_array(([size, desc_len, HIDDEN], hidden.to_vec())).map_err(run_error)?
        };
        let enc_mask = Tensor::from_array(([size, desc_len], desc_mask)).map_err(run_error)?;
        let (text_ids, text_mask, text_len) = padded(prompts, true);
        let prompt = {
            let outputs = self
                .prompt_embed
                .run(ort::inputs![
                    "ids" => Tensor::from_array(([size, text_len], text_ids)).map_err(run_error)?,
                ])
                .map_err(run_error)?;
            let (_, embeds) = outputs["embeds"]
                .try_extract_tensor::<f32>()
                .map_err(run_error)?;
            Tensor::from_array(([size, text_len, HIDDEN], embeds.to_vec())).map_err(run_error)?
        };
        let mask: Vec<Vec<i64>> = text_mask
            .chunks(text_len)
            .map(|row| row.iter().copied().chain([1]).collect())
            .collect();
        let rows = size * PARLER_CODEBOOKS;
        let codes = Tensor::from_array(([rows, 1], vec![1025_i64; rows])).map_err(run_error)?;
        let mut binding = self.start.create_binding().map_err(run_error)?;
        binding.bind_input("codes", &codes).map_err(run_error)?;
        binding.bind_input("prompt", &prompt).map_err(run_error)?;
        binding.bind_input("enc", &enc).map_err(run_error)?;
        binding
            .bind_input("enc_mask", &enc_mask)
            .map_err(run_error)?;
        binding
            .bind_input("mask", &mask_tensor(&mask).map_err(run_error)?)
            .map_err(run_error)?;
        let (logits, past) = run_bound(
            &mut self.start,
            binding,
            &self.cache_memory,
            &self.cpu_memory,
        )?;
        self.batch = Some(Batch {
            size,
            enc,
            enc_mask,
            mask,
            past,
        });
        Ok(logits)
    }

    /// Runs one decoder step of the batch that [`ParlerModel::begin`] started.
    ///
    /// # Parameters
    ///
    /// - `codes`: the last code of every row: `batch * PARLER_CODEBOOKS` values.
    ///
    /// # Returns
    ///
    /// The scores of the next codes, as [`ParlerModel::begin`] gives them.
    ///
    /// # Errors
    ///
    /// Returns [`OnnxRuntimeError::Run`] when no batch runs or the graph fails.
    pub fn next(&mut self, codes: &[i64]) -> Result<Vec<f32>, OnnxRuntimeError> {
        let run_error = |e: ort::Error| OnnxRuntimeError::Run(e.to_string());
        let batch = self
            .batch
            .as_mut()
            .ok_or_else(|| OnnxRuntimeError::Run("no Parler-TTS batch runs".into()))?;
        for row in &mut batch.mask {
            row.push(1);
        }
        let rows = batch.size * PARLER_CODEBOOKS;
        let codes = Tensor::from_array(([rows, 1], codes.to_vec())).map_err(run_error)?;
        let mut binding = self.step.create_binding().map_err(run_error)?;
        binding.bind_input("codes", &codes).map_err(run_error)?;
        if self.step_inputs.contains("enc") {
            binding.bind_input("enc", &batch.enc).map_err(run_error)?;
        }
        binding
            .bind_input("enc_mask", &batch.enc_mask)
            .map_err(run_error)?;
        binding
            .bind_input("mask", &mask_tensor(&batch.mask).map_err(run_error)?)
            .map_err(run_error)?;
        for (name, value) in cache_names().iter().zip(&batch.past) {
            if self.step_inputs.contains(name) {
                binding.bind_input(name, value).map_err(run_error)?;
            }
        }
        let (logits, past) = run_bound(
            &mut self.step,
            binding,
            &self.cache_memory,
            &self.cpu_memory,
        )?;
        batch.past = past;
        Ok(logits)
    }

    /// Ends the batch and frees its attention cache.
    pub fn finish(&mut self) {
        self.batch = None;
    }

    /// Turns the audio codes of one sentence into sound.
    ///
    /// # Parameters
    ///
    /// - `codes`: the codes, codebook after codebook: `PARLER_CODEBOOKS * frames` values.
    /// - `frames`: the frames.
    ///
    /// # Returns
    ///
    /// The audio: mono `f32` samples at [`PARLER_SAMPLE_RATE`].
    ///
    /// # Errors
    ///
    /// Returns [`OnnxRuntimeError::Run`] when the graph fails.
    pub fn decode(&mut self, codes: &[i64], frames: usize) -> Result<Vec<f32>, OnnxRuntimeError> {
        let run_error = |e: ort::Error| OnnxRuntimeError::Run(e.to_string());
        let input = Tensor::from_array(([1, 1, PARLER_CODEBOOKS, frames], codes.to_vec()))
            .map_err(run_error)?;
        let outputs = self
            .dac
            .run(ort::inputs!["codes" => input])
            .map_err(run_error)?;
        let (_, audio) = outputs["audio"]
            .try_extract_tensor::<f32>()
            .map_err(run_error)?;
        Ok(audio.to_vec())
    }
}

/// Pads token lists to one length, at the start or at the end.
///
/// # Returns
///
/// The ids, the mask (1 for a token, 0 for a pad), both row after row, and the length.
fn padded(lists: &[Vec<i64>], at_start: bool) -> (Vec<i64>, Vec<i64>, usize) {
    let length = lists.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let mut ids = Vec::with_capacity(lists.len() * length);
    let mut mask = Vec::with_capacity(lists.len() * length);
    for list in lists {
        let pad = length - list.len();
        let (pads, tokens) = (std::iter::repeat_n(TEXT_PAD, pad), list.iter().copied());
        if at_start {
            ids.extend(pads.chain(tokens));
            mask.extend(std::iter::repeat_n(0, pad).chain(std::iter::repeat_n(1, list.len())));
        } else {
            ids.extend(tokens.chain(pads));
            mask.extend(std::iter::repeat_n(1, list.len()).chain(std::iter::repeat_n(0, pad)));
        }
    }
    (ids, mask, length)
}

/// The attention mask of a batch as a tensor.
fn mask_tensor(mask: &[Vec<i64>]) -> Result<Tensor<i64>, ort::Error> {
    let width = mask.first().map_or(0, Vec::len);
    Tensor::from_array(([mask.len(), width], mask.concat()))
}

/// Runs a decoder graph with its inputs bound, keeps the attention cache where the model runs and
/// reads the scores into memory.
fn run_bound(
    session: &mut Session,
    mut binding: ort::session::IoBinding,
    cache_memory: &MemoryInfo,
    cpu_memory: &MemoryInfo,
) -> Result<(Vec<f32>, Vec<DynValue>), OnnxRuntimeError> {
    let run_error = |e: ort::Error| OnnxRuntimeError::Run(e.to_string());
    let names = cache_names();
    binding
        .bind_output_to_device("logits", cpu_memory)
        .map_err(run_error)?;
    for name in &names {
        binding
            .bind_output_to_device(format!("o_{name}"), cache_memory)
            .map_err(run_error)?;
    }
    let mut outputs = session.run_binding(&binding).map_err(run_error)?;
    let (_, logits) = outputs["logits"]
        .try_extract_tensor::<f32>()
        .map_err(run_error)?;
    let logits = logits.to_vec();
    let past = names
        .iter()
        .map(|name| {
            outputs
                .remove(format!("o_{name}"))
                .ok_or_else(|| OnnxRuntimeError::Run(format!("the decoder gave no o_{name}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((logits, past))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_texts_at_the_start_and_descriptions_at_the_end() {
        let lists = vec![vec![5, 6, 1], vec![7, 1]];
        assert_eq!(
            padded(&lists, true),
            (vec![5, 6, 1, 0, 7, 1], vec![1, 1, 1, 0, 1, 1], 3)
        );
        assert_eq!(
            padded(&lists, false),
            (vec![5, 6, 1, 7, 1, 0], vec![1, 1, 1, 1, 1, 0], 3)
        );
    }
}
