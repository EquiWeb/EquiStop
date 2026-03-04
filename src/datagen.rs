//! Simple baseline datagen: Convert a plain text file (e.g. Project Gutenberg)
//! into JSONL classifier samples, with synthetic slop creation (random word shuffle).
use std::fs::{File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use serde_json::json;
use rand::seq::SliceRandom;
use rand::thread_rng;

/// Chunk input text file into segments, output JSONL with clean and slop
pub fn generate_jsonl(input_path: &str, output_path: &str, chunk_size: usize) -> std::io::Result<()> {
    let infile = File::open(input_path)?;
    let reader = BufReader::new(infile);
    let mut writer = BufWriter::new(File::create(output_path)?);

    let mut buffer = Vec::new();
    for line in reader.lines() {
        let line = line?.trim().to_string();
        if !line.is_empty() {
            buffer.push(line);
        }
        let total_tokens: usize = buffer.iter().map(|l| l.split_whitespace().count()).sum();
        if total_tokens >= chunk_size {
            let clean_text = buffer.join(" ");
            let slop_text = synthetic_slop(&clean_text);
            let record = json!({"clean": clean_text, "slop": slop_text});
            writeln!(writer, "{}", record)?;
            buffer.clear();
        }
    }
    // Handle last chunk
    if !buffer.is_empty() {
        let clean_text = buffer.join(" ");
        let slop_text = synthetic_slop(&clean_text);
        let record = json!({"clean": clean_text, "slop": slop_text});
        writeln!(writer, "{}", record)?;
    }
    Ok(())
}

/// Synthetic slop: randomly permute words (simple baseline)
pub fn synthetic_slop(text: &str) -> String {
    let mut words: Vec<_> = text.split_whitespace().collect();
    words.shuffle(&mut thread_rng());
    words.join(" ")
}

// If you want a runnable CLI:
// fn main() {
//     generate_jsonl("input.txt", "output.jsonl", 80).unwrap();
// }
