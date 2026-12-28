use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use ct2rs::{ComputeType, Config, Device, Translator};

const DEFAULT_ITERATIONS: usize = 5;
const MAX_ITERATIONS: usize = 1_000;
const DEFAULT_BATCH_SIZE: usize = 8;
const MAX_BATCH_SIZE: usize = 128;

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
    translator: &Translator<ct2rs::tokenizers::auto::Tokenizer>,
    sources: &[&str],
    batch_size: usize,
) -> Result<Vec<String>> {
    let mut output = Vec::with_capacity(sources.len());
    for chunk in sources.chunks(batch_size) {
        let translated = translator
            .translate_batch(chunk, &Default::default(), None)
            .context("translation batch failed")?;
        if translated.len() != chunk.len() {
            bail!(
                "engine returned {} translations for a batch of {} input sentences",
                translated.len(),
                chunk.len()
            );
        }
        output.extend(translated.into_iter().map(|(text, _score)| text));
    }
    Ok(output)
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

    for required in ["model.bin", "source.spm", "target.spm"] {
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

    let load_started = Instant::now();
    let translator = Translator::new(&model_dir, &config)
        .with_context(|| format!("failed to load model from {}", model_dir.display()))?;
    let model_load = load_started.elapsed();

    let first_started = Instant::now();
    let first_batch = translate_all(&translator, &sources, batch_size)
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
    let warmup = translate_all(&translator, &sources, batch_size)
        .context("warm-up translation failed")?;
    if warmup.len() != sources.len() {
        bail!(
            "warm-up returned {} translations for {} input sentences",
            warmup.len(),
            sources.len()
        );
    }

    let mut samples = Vec::with_capacity(iterations);
    for iteration in 0..iterations {
        let started = Instant::now();
        let translated = translate_all(&translator, &sources, batch_size)
            .with_context(|| format!("measured iteration {} failed", iteration + 1))?;
        let elapsed = started.elapsed();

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
    let mut ordered = samples.clone();
    ordered.sort_unstable();

    eprintln!(
        "stats: compute_type={compute_type_name} batch_size={batch_size} sentences={count} iterations={iterations} model_load_ms={:.3} first_pass_ms={:.3} warmup_passes=1 p50_pass_ms={:.3} p95_pass_ms={:.3} avg_pass_ms={average_ms:.3} avg_ms_per_sentence={average_per_sentence_ms:.3} sentences_per_second={throughput:.2}",
        model_load.as_secs_f64() * 1_000.0,
        first_inference.as_secs_f64() * 1_000.0,
        percentile(&ordered, 50).as_secs_f64() * 1_000.0,
        percentile(&ordered, 95).as_secs_f64() * 1_000.0,
    );

    Ok(())
}
