use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use ct2rs::{Config, Device, Translator};

const DEFAULT_ITERATIONS: usize = 5;
const MAX_ITERATIONS: usize = 1_000;

fn usage(program: &str) -> ! {
    eprintln!("Usage: {program} <converted-model-directory> <input.txt> [iterations]");
    eprintln!("Reads one sentence per line and prints one translation per line.");
    eprintln!("Runs one initial batch, one warm-up batch, then 5 measured batches by default.");
    process::exit(2);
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

    if args.next().is_some() {
        usage(&program);
    }
    if iterations == 0 || iterations > MAX_ITERATIONS {
        bail!("iterations must be between 1 and {MAX_ITERATIONS}");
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
        ..Config::default()
    };

    let load_started = Instant::now();
    let translator = Translator::new(&model_dir, &config)
        .with_context(|| format!("failed to load model from {}", model_dir.display()))?;
    let model_load = load_started.elapsed();

    let first_started = Instant::now();
    let first_batch = translator
        .translate_batch(&sources, &Default::default(), None)
        .context("initial translation failed")?;
    let first_inference = first_started.elapsed();
    if first_batch.len() != sources.len() {
        bail!(
            "engine returned {} translations for {} input sentences",
            first_batch.len(),
            sources.len()
        );
    }

    for (text, _score) in &first_batch {
        println!("{text}");
    }

    // Exclude one warm-up batch from the repeated measurements.
    let warmup = translator
        .translate_batch(&sources, &Default::default(), None)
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
        let translated = translator
            .translate_batch(&sources, &Default::default(), None)
            .with_context(|| format!("measured translation iteration {} failed", iteration + 1))?;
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
        "stats: sentences={count} iterations={iterations} model_load_ms={:.3} first_batch_ms={:.3} warmup_batches=1 p50_batch_ms={:.3} p95_batch_ms={:.3} avg_batch_ms={average_ms:.3} avg_ms_per_sentence={average_per_sentence_ms:.3} sentences_per_second={throughput:.2}",
        model_load.as_secs_f64() * 1_000.0,
        first_inference.as_secs_f64() * 1_000.0,
        percentile(&ordered, 50).as_secs_f64() * 1_000.0,
        percentile(&ordered, 95).as_secs_f64() * 1_000.0,
    );

    Ok(())
}
