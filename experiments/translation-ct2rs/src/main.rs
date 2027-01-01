use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use ct2rs::{set_log_level, ComputeType, Config, Device, LogLevel, TranslationOptions, Translator};

use sentencepiece::SentencePieceProcessor;

const EOS_TOKEN: &str = "</s>";
const PAD_TOKEN: &str = "<pad>";
const UNK_TOKEN: &str = "<unk>";

/// Marian has separate source and target SentencePiece models.
/// ct2rs's generic decoder does not filter Marian control tokens.
struct MarianTokenizer {
    source: SentencePieceProcessor,
    target: SentencePieceProcessor,
}

impl MarianTokenizer {
    fn new(model_dir: &std::path::Path) -> Result<Self> {
        Ok(Self {
            source: SentencePieceProcessor::open(model_dir.join("source.spm"))?,
            target: SentencePieceProcessor::open(model_dir.join("target.spm"))?,
        })
    }
}

fn remove_marian_special_tokens(tokens: Vec<String>) -> Vec<String> {
    tokens
        .into_iter()
        .filter(|token| !matches!(token.as_str(), EOS_TOKEN | PAD_TOKEN | UNK_TOKEN))
        .collect()
}

impl ct2rs::Tokenizer for MarianTokenizer {
    fn encode(&self, input: &str) -> Result<Vec<String>> {
        let mut tokens = self
            .source
            .encode(input)?
            .iter()
            .map(|piece| piece.piece.to_string())
            .collect::<Vec<_>>();
        tokens.push(EOS_TOKEN.to_string());
        Ok(tokens)
    }

    fn decode(&self, tokens: Vec<String>) -> Result<String> {
        self.target
            .decode_pieces(&remove_marian_special_tokens(tokens))
            .context("failed to decode Marian target pieces")
    }
}

#[cfg(test)]
mod tokenizer_tests {
    use super::remove_marian_special_tokens;

    #[test]
    fn removes_marian_control_tokens_but_keeps_text_pieces() {
        let tokens = vec![
            "▁Hello".to_string(),
            "</s>".to_string(),
            "<pad>".to_string(),
            "<unk>".to_string(),
            "▁world".to_string(),
        ];
        assert_eq!(
            remove_marian_special_tokens(tokens),
            vec!["▁Hello".to_string(), "▁world".to_string()]
        );
    }
}


const DEFAULT_ITERATIONS: usize = 5;
const MAX_ITERATIONS: usize = 1_000;
const DEFAULT_BATCH_SIZE: usize = 8;
const MAX_BATCH_SIZE: usize = 128;

// Explicit deterministic Marian decoding settings for reproducible POC runs.
// These are experiment limits, not claims about the upstream HF generation_config.
const BEAM_SIZE: usize = 2;
const MAX_INPUT_TOKENS: usize = 1_024;
const MAX_OUTPUT_TOKENS: usize = 256;

fn usage(program: &str) -> ! {
    eprintln!(
        "Usage: {program} <converted-model-directory> <input.txt> [iterations] [batch-size] [compute-type]"
    );
    eprintln!("Reads one sentence per line and prints one translation per line.");
    eprintln!("Defaults: 5 measured iterations, batch size 8, compute type default.");
    eprintln!("Compute types: default, auto, int8, int8_float32, float32.");
    process::exit(2);
}

fn parse_compute_type(value: &str) -> Result<ComputeType> {
    match value {
        "default" => Ok(ComputeType::DEFAULT),
        "auto" => Ok(ComputeType::AUTO),
        "int8" => Ok(ComputeType::INT8),
        "int8_float32" => Ok(ComputeType::INT8_FLOAT32),
        "float32" => Ok(ComputeType::FLOAT32),
        _ => bail!(
            "unsupported compute type '{value}'; choose default, auto, int8, int8_float32, or float32"
        ),
    }
}

fn translate_all(
    translator: &Translator<MarianTokenizer>,
    sources: &[&str],
    batch_size: usize,
) -> Result<(Vec<String>, Vec<Duration>)> {
    let mut output = Vec::with_capacity(sources.len());
    let mut batch_times = Vec::with_capacity(sources.len().div_ceil(batch_size));
    let options = TranslationOptions {
        beam_size: BEAM_SIZE,
        max_input_length: MAX_INPUT_TOKENS,
        max_decoding_length: MAX_OUTPUT_TOKENS,
        min_decoding_length: 1,
        return_end_token: false,
        ..TranslationOptions::default()
    };
    for chunk in sources.chunks(batch_size) {
        let started = Instant::now();
        let translated = translator
            .translate_batch(chunk, &options, None)
            .context("translation batch failed")?;
        batch_times.push(started.elapsed());
        if translated.len() != chunk.len() {
            bail!(
                "engine returned {} translations for a batch of {} input sentences",
                translated.len(),
                chunk.len()
            );
        }
        output.extend(translated.into_iter().map(|(text, _score)| text));
    }
    Ok((output, batch_times))
}

fn percentile(samples: &[Duration], percentile: usize) -> Duration {
    let rank = (samples.len() * percentile + 99) / 100;
    samples[rank.saturating_sub(1)]
}

fn main() -> Result<()> {
    let mut args = env::args();
    let program = args.next().unwrap_or_else(|| "kalsit-translation-ct2rs-poc".into());
    let model_dir = args.next().map(PathBuf::from).unwrap_or_else(|| usage(&program));
    let input_file = args.next().map(PathBuf::from).unwrap_or_else(|| usage(&program));
    let iterations = match args.next() {
        Some(value) => value.parse::<usize>().context("iterations must be a positive integer")?,
        None => DEFAULT_ITERATIONS,
    };
    let batch_size = match args.next() {
        Some(value) => value.parse::<usize>().context("batch size must be a positive integer")?,
        None => DEFAULT_BATCH_SIZE,
    };
    let compute_type_name = args.next().unwrap_or_else(|| "default".to_string());
    let compute_type = parse_compute_type(&compute_type_name)?;

    if args.next().is_some() {
        usage(&program);
    }
    if iterations == 0 || iterations > MAX_ITERATIONS {
        bail!("iterations must be between 1 and {MAX_ITERATIONS}");
    }
    if batch_size == 0 || batch_size > MAX_BATCH_SIZE {
        bail!("batch size must be between 1 and {MAX_BATCH_SIZE}");
    }

    for required in ["model.bin", "config.json", "source.spm", "target.spm"] {
        let path = model_dir.join(required);
        if !path.is_file() {
            bail!(
                "{} is missing required model file {}; convert the Marian model and copy both SentencePiece files",
                model_dir.display(),
                required
            );
        }
    }

    let input = fs::read_to_string(&input_file)
        .with_context(|| format!("failed to read {}", input_file.display()))?;
    let sources: Vec<&str> = input.lines().filter(|line| !line.trim().is_empty()).collect();
    if sources.is_empty() {
        bail!("input file contains no non-empty lines");
    }

    // CPU only. Backend selection is controlled by the isolated Cargo features.
    let config = Config {
        device: Device::CPU,
        compute_type,
        ..Config::default()
    };

    // CTranslate2 logs the effective compute type when the model is loaded.
    set_log_level(LogLevel::Info);

    let load_started = Instant::now();
    let tokenizer = MarianTokenizer::new(&model_dir)
        .with_context(|| format!("failed to load Marian tokenizers from {}", model_dir.display()))?;
    let translator = Translator::with_tokenizer(&model_dir, tokenizer, &config)
        .with_context(|| format!("failed to load model from {}", model_dir.display()))?;
    let model_load = load_started.elapsed();

    let first_started = Instant::now();
    let (first_batch, _) = translate_all(&translator, &sources, batch_size)
        .context("initial translation failed")?;
    let first_inference = first_started.elapsed();
    if first_batch.len() != sources.len() {
        bail!(
            "engine returned {} translations for {} input sentences",
            first_batch.len(),
            sources.len()
        );
    }

    for text in &first_batch {
        println!("{text}");
    }

    // Exclude one full-corpus warm-up pass from repeated measurements.
    let (warmup, _) = translate_all(&translator, &sources, batch_size)
        .context("warm-up translation failed")?;
    if warmup.len() != sources.len() {
        bail!(
            "warm-up returned {} translations for {} input sentences",
            warmup.len(),
            sources.len()
        );
    }

    let mut samples = Vec::with_capacity(iterations);
    let mut batch_samples = Vec::with_capacity(iterations * sources.len().div_ceil(batch_size));
    for iteration in 0..iterations {
        let started = Instant::now();
        let (translated, batch_times) = translate_all(&translator, &sources, batch_size)
            .with_context(|| format!("measured iteration {} failed", iteration + 1))?;
        let elapsed = started.elapsed();
        batch_samples.extend(batch_times);

        if translated.len() != sources.len() {
            bail!(
                "iteration {} returned {} translations for {} input sentences",
                iteration + 1,
                translated.len(),
                sources.len()
            );
        }
        samples.push(elapsed);
    }

    let total: Duration = samples.iter().copied().sum();
    let average = total / iterations as u32;
    let count = sources.len();
    let average_ms = average.as_secs_f64() * 1_000.0;
    let average_per_sentence_ms = average_ms / count as f64;
    let throughput = count as f64 / average.as_secs_f64().max(f64::MIN_POSITIVE);
    let mut ordered_passes = samples.clone();
    ordered_passes.sort_unstable();
    batch_samples.sort_unstable();
    let batch_total: Duration = batch_samples.iter().copied().sum();
    let average_batch_ms = batch_total.as_secs_f64() * 1_000.0 / batch_samples.len() as f64;

    eprintln!(
        "stats: compute_type={compute_type_name} beam_size={BEAM_SIZE} max_input_tokens={MAX_INPUT_TOKENS} max_output_tokens={MAX_OUTPUT_TOKENS} batch_size={batch_size} sentences={count} iterations={iterations} model_load_ms={:.3} first_pass_ms={:.3} warmup_passes=1 p50_batch_ms={:.3} p95_batch_ms={:.3} avg_batch_ms={average_batch_ms:.3} p50_pass_ms={:.3} p95_pass_ms={:.3} avg_pass_ms={average_ms:.3} avg_ms_per_sentence={average_per_sentence_ms:.3} sentences_per_second={throughput:.2}",
        model_load.as_secs_f64() * 1_000.0,
        first_inference.as_secs_f64() * 1_000.0,
        percentile(&batch_samples, 50).as_secs_f64() * 1_000.0,
        percentile(&batch_samples, 95).as_secs_f64() * 1_000.0,
        percentile(&ordered_passes, 50).as_secs_f64() * 1_000.0,
        percentile(&ordered_passes, 95).as_secs_f64() * 1_000.0,
    );

    Ok(())
}
