use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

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

    if !model_dir.join("model.bin").is_file() {
        bail!("{} does not contain model.bin; convert a Marian model first", model_dir.display());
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

    let translator = Translator::new(&model_dir, &config)
        .with_context(|| format!("failed to load model from {}", model_dir.display()))?;
    let translated = translator
        .translate_batch(&sources, &Default::default(), None)
        .context("translation failed")?;

    for (text, _score) in translated {
        println!("{text}");
    }

    Ok(())
}
