//! Source text downloader: grabs classic human text from Project Gutenberg.
//! For MVP: fetches classic work directly (Pride and Prejudice).

use std::fs::File;
use std::io::{BufWriter, Write};
use reqwest::blocking::get;

/// Download, chunk, and save samples for classifier pairing
pub fn fetch_and_chunk_gutenberg(num_samples: usize, chunk_size: usize, output_path: &str) -> std::io::Result<()> {
    let url = "https://www.gutenberg.org/files/1342/1342-0.txt"; // Pride and Prejudice
    let resp = get(url).expect("HTTP download");
    let text = resp.text().expect("decode response");
    let lines: Vec<_> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let mut buffer = Vec::new();
    let mut writer = BufWriter::new(File::create(output_path)?);
    let mut samples = 0;
    for line in lines {
        buffer.push(line.trim().to_string());
        let total_tokens: usize = buffer.iter().map(|l| l.split_whitespace().count()).sum();
        if total_tokens >= chunk_size {
            let chunk = buffer.join(" ");
            writeln!(writer, "{}", chunk)?;
            buffer.clear();
            samples += 1;
            if samples >= num_samples { break; }
        }
    }
    Ok(())
}
