//! Dataset loader for EquiSlop. Loads JSONL files with {"slop": ..., "clean": ...} entries.
//! For classifier, we treat all "slop" samples as class 1, "clean" as class 0.

use serde::Deserialize;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct Sample {
    pub text: String,
    pub label: u8, // 1 for slop, 0 for clean
}

/// Loads slop and clean samples from JSONL file, returns Vec<Sample>
pub fn load_dataset<P: AsRef<Path>>(path: P) -> std::io::Result<Vec<Sample>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut samples = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let entry: serde_json::Value = serde_json::from_str(&line)?;
        if let Some(slop) = entry.get("slop") {
            if let Some(text) = slop.as_str() {
                samples.push(Sample { text: text.to_string(), label: 1 });
            }
        }
        if let Some(clean) = entry.get("clean") {
            if let Some(text) = clean.as_str() {
                samples.push(Sample { text: text.to_string(), label: 0 });
            }
        }
    }
    Ok(samples)
}
