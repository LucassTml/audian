//! Curated models Audian can download, with the resource figures shown in the model manager.
//!
//! RAM figures are the helper process's working set while the model is loaded and in use,
//! including the memory-mapped model file (measured on an i9-12900KS for the recommended
//! models; others estimated from model size and KV-cache shape). Engines exit after use by
//! default, so this is only held during a dictation.
//! Speeds are for a typical 6–15 s dictation on that CPU with 8 threads.
//!
//! Download URLs name a fixed Hugging Face commit, never `main`: a repository can replace its
//! files at any time, and the pinned size and SHA-256 would then reject every new download.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelKind {
    Speech,
    Rewrite,
}

/// Which engine runs the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Whisper,
    Parakeet,
    Llama,
}

/// One file of a model that consists of several files (stored together in a folder).
#[derive(Clone, Debug)]
pub struct ModelPart {
    pub file: &'static str,
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

#[derive(Clone, Debug)]
pub struct ModelInfo {
    pub kind: ModelKind,
    pub engine: Engine,
    pub name: &'static str,
    /// File name, or folder name for multi-file models.
    pub file: &'static str,
    pub url: &'static str,
    /// Total size in bytes (all parts for multi-file models).
    pub size: u64,
    /// Empty for multi-file models: each part has its own checksum.
    pub sha256: &'static str,
    /// The files of a multi-file model; empty for single-file models.
    pub parts: &'static [ModelPart],
    /// Approximate RAM while loaded, in MB.
    pub ram_mb: u32,
    pub speed: &'static str,
    pub summary: &'static str,
    pub recommended: bool,
}

/// NVIDIA Parakeet TDT 0.6B v3, int8 ONNX export (CC-BY-4.0).
const PARAKEET_PARTS: &[ModelPart] = &[
    ModelPart {
        file: "encoder-model.int8.onnx",
        url: "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/58ad42ca7cd6be27495249391ac7ad53db30d16e/encoder-model.int8.onnx",
        size: 652_183_999,
        sha256: "6139d2fa7e1b086097b277c7149725edbab89cc7c7ae64b23c741be4055aff09",
    },
    ModelPart {
        file: "decoder_joint-model.int8.onnx",
        url: "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/58ad42ca7cd6be27495249391ac7ad53db30d16e/decoder_joint-model.int8.onnx",
        size: 18_202_004,
        sha256: "eea7483ee3d1a30375daedc8ed83e3960c91b098812127a0d99d1c8977667a70",
    },
    ModelPart {
        file: "nemo128.onnx",
        url: "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/58ad42ca7cd6be27495249391ac7ad53db30d16e/nemo128.onnx",
        size: 139_764,
        sha256: "a9fde1486ebfcc08f328d75ad4610c67835fea58c73ba57e3209a6f6cf019e9f",
    },
    ModelPart {
        file: "vocab.txt",
        url: "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/58ad42ca7cd6be27495249391ac7ad53db30d16e/vocab.txt",
        size: 93_939,
        sha256: "d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d",
    },
    ModelPart {
        file: "config.json",
        url: "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/58ad42ca7cd6be27495249391ac7ad53db30d16e/config.json",
        size: 97,
        sha256: "666903c76b9798caf2c210afd4f6cd60b08a8dbf9800ec8d7a3bc0d2148ac466",
    },
];

pub const MODELS: &[ModelInfo] = &[
    ModelInfo {
        kind: ModelKind::Speech,
        engine: Engine::Parakeet,
        name: "NVIDIA Parakeet TDT 0.6B v3",
        file: "parakeet-tdt-0.6b-v3-int8",
        url: "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx",
        size: 670_619_803,
        sha256: "",
        parts: PARAKEET_PARTS,
        ram_mb: 800,
        speed: "≈0.2–0.5 s per sentence",
        summary: "Faster and more accurate than Whisper, for 25 European languages incl. English and Portuguese.",
        recommended: true,
    },
    ModelInfo {
        kind: ModelKind::Speech,
        engine: Engine::Whisper,
        name: "Whisper Small (Q8)",
        file: "ggml-small-q8_0.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-small-q8_0.bin",
        size: 264_464_607,
        sha256: "49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f",
        parts: &[],
        ram_mb: 450,
        speed: "≈0.4–0.6 s per sentence",
        summary: "The alternative to Parakeet: 99 languages and custom vocabulary.",
        recommended: false,
    },
    ModelInfo {
        kind: ModelKind::Speech,
        engine: Engine::Whisper,
        name: "Whisper Large v3 Turbo (Q5)",
        file: "ggml-large-v3-turbo-q5_0.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-large-v3-turbo-q5_0.bin",
        size: 574_041_195,
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
        parts: &[],
        ram_mb: 780,
        speed: "≈2–4 s per sentence",
        summary: "Most accurate, especially for accents and non-English. Slower on CPU.",
        recommended: false,
    },
    ModelInfo {
        kind: ModelKind::Speech,
        engine: Engine::Whisper,
        name: "Whisper Small English (Q8)",
        file: "ggml-small.en-q8_0.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-small.en-q8_0.bin",
        size: 264_477_561,
        sha256: "67a179f608ea6114bd3fdb9060e762b588a3fb3bd00c4387971be4d177958067",
        parts: &[],
        ram_mb: 450,
        speed: "≈0.4 s per sentence",
        summary: "English only; slightly more accurate than Small for English speakers.",
        recommended: false,
    },
    ModelInfo {
        kind: ModelKind::Speech,
        engine: Engine::Whisper,
        name: "Whisper Base",
        file: "ggml-base.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.bin",
        size: 147_951_465,
        sha256: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
        parts: &[],
        ram_mb: 250,
        speed: "≈0.2 s per sentence",
        summary: "For older or low-power PCs. Noticeably more mistakes.",
        recommended: false,
    },
    ModelInfo {
        kind: ModelKind::Rewrite,
        engine: Engine::Llama,
        name: "Qwen 3.5 2B (Q4)",
        file: "Qwen3.5-2B-Q4_K_M.gguf",
        url: "https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/resolve/f6d5376be1edb4d416d56da11e5397a961aca8ae/Qwen3.5-2B-Q4_K_M.gguf",
        size: 1_280_835_840,
        sha256: "aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223",
        parts: &[],
        ram_mb: 1450,
        speed: "≈0.1 s on a graphics card, 0.5–1.5 s on the CPU",
        summary: "Recommended: multilingual, follows the rewriting rules and spoken corrections well.",
        recommended: true,
    },
    ModelInfo {
        kind: ModelKind::Rewrite,
        engine: Engine::Llama,
        name: "Qwen 3.5 0.8B (Q4)",
        file: "Qwen3.5-0.8B-Q4_K_M.gguf",
        url: "https://huggingface.co/unsloth/Qwen3.5-0.8B-GGUF/resolve/6ab461498e2023f6e3c1baea90a8f0fe38ab64d0/Qwen3.5-0.8B-Q4_K_M.gguf",
        size: 532_517_120,
        sha256: "bd258782e35f7f458f8aced1adc053e6e92e89bc735ba3be89d38a06121dc517",
        parts: &[],
        ram_mb: 700,
        speed: "≈0.3–0.6 s on the CPU",
        summary: "Lightest and about 1.5× faster on the CPU, but misses most spoken corrections and can drop words.",
        recommended: false,
    },
    ModelInfo {
        kind: ModelKind::Rewrite,
        engine: Engine::Llama,
        name: "Qwen 3.5 4B (Q4)",
        file: "Qwen3.5-4B-Q4_K_M.gguf",
        url: "https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf",
        size: 2_740_937_888,
        sha256: "00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4",
        parts: &[],
        ram_mb: 2900,
        speed: "≈1.5–2.5 s per rewrite",
        summary: "Higher quality for long, rambling dictation. Needs 16 GB RAM.",
        recommended: false,
    },
    ModelInfo {
        kind: ModelKind::Rewrite,
        engine: Engine::Llama,
        name: "Llama 3.2 3B Instruct (Q4)",
        file: "Llama-3.2-3B-Instruct-Q4_K_M.gguf",
        url: "https://huggingface.co/bartowski/Llama-3.2-3B-Instruct-GGUF/resolve/5ab33fa94d1d04e903623ae72c95d1696f09f9e8/Llama-3.2-3B-Instruct-Q4_K_M.gguf",
        size: 2_019_377_696,
        sha256: "6c1a2b41161032677be168d354123594c0e6e67d2b9227c84f296ad037c728ff",
        parts: &[],
        ram_mb: 2500,
        speed: "≈1–2 s per rewrite",
        summary: "Strong English writing; weaker than Qwen in Portuguese and other languages.",
        recommended: false,
    },
];

pub fn find(file: &str) -> Option<&'static ModelInfo> {
    MODELS.iter().find(|m| m.file.eq_ignore_ascii_case(file))
}

pub fn recommended() -> impl Iterator<Item = &'static ModelInfo> {
    MODELS.iter().filter(|m| m.recommended)
}

/// True if the model (every part, for multi-file models) is present with the expected size.
pub fn is_installed(model: &ModelInfo) -> bool {
    let path = crate::paths::models_dir().join(model.file);
    let size = |p: &std::path::Path| std::fs::metadata(p).map(|m| m.len()).ok();
    if model.parts.is_empty() {
        size(&path) == Some(model.size)
    } else {
        model.parts.iter().all(|part| size(&path.join(part.file)) == Some(part.size))
    }
}

pub fn format_size(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1e9)
    } else {
        format!("{:.0} MB", bytes as f64 / 1e6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The commit in a `https://huggingface.co/<owner>/<repo>/resolve/<commit>/<file>` URL.
    fn revision(url: &str) -> &str {
        url.split_once("/resolve/").and_then(|(_, rest)| rest.split_once('/')).map_or("", |(rev, _)| rev)
    }

    #[test]
    fn downloads_are_pinned_to_a_commit() {
        for model in MODELS {
            let single = model.parts.is_empty().then_some(model.url);
            for url in single.into_iter().chain(model.parts.iter().map(|p| p.url)) {
                let rev = revision(url);
                assert!(rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()), "not pinned: {url}");
            }
        }
    }

    #[test]
    fn multi_file_sizes_add_up() {
        for model in MODELS.iter().filter(|m| !m.parts.is_empty()) {
            assert_eq!(model.size, model.parts.iter().map(|p| p.size).sum::<u64>(), "{}", model.name);
        }
    }
}
