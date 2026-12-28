use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::time::Instant;

use anyhow::{bail, Context, Result};
use ct2rs::{Config, Device, Translator};

fn usage(program: &str) -> ! {
    eprintln!("Usage: {program} <converted-model-directory> <input.txt>");
    eprintln!("Reads one sentence per line and prints one translation per line.");
    process::exit(2);
}

fn main() -> Result<()> {
    let mut args = env::args();
    let program = args.next().unwrap_or_else(|| "kalsit-translation-ct2rs-poc".into());
    let model_dir = args.next().map(PathBuf::from).unwrap_or_else(|| usage(&program));
    let input_file = args.next().map(PathBuf::from).unwrap_or_else(|| usage(&program));

    if args.next().is_some() {
        usage(&program);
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

    let inference_started = Instant::now();
    let translated = translator
        .translate_batch(&sources, &Default::default(), None)
        .context("translation failed")?;
    let inference = inference_started.elapsed();
    if translated.len() != sources.len() {
        bail!(
            "engine returned {} translations for {} input sentences",
            translated.len(),
            sources.len()
        );
    }

    for (text, _score) in &translated {
        println!("{text}");
    }

    let count = translated.len();
    let average_ms = inference.as_secs_f64() * 1_000.0 / count as f64;
    let throughput = count as f64 / inference.as_secs_f64().max(f64::MIN_POSITIVE);
    eprintln!(
        "stats: sentences={count} model_load_ms={:.3} batch_inference_ms={:.3} avg_ms_per_sentence={average_ms:.3} sentences_per_second={throughput:.2}",
        model_load.as_secs_f64() * 1_000.0,
        inference.as_secs_f64() * 1_000.0,
    );

    Ok(())
}
