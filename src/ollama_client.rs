//! Minimal Rust client for generating slop from Qwen via Ollama API.
//! For each input chunk, POST to local Ollama for LLM rewriting.

use reqwest::blocking::Client;
use serde_json::Value;
use std::fs::{File};
use std::io::{BufRead, BufReader, BufWriter, Write};

/// For each line in input, send to Ollama and save paired output JSONL
pub fn generate_slop_from_ollama(input_path: &str, output_path: &str, model: &str) -> std::io::Result<()> {
    use std::time::Duration;
    let client = Client::builder().timeout(Duration::from_secs(300)).build().expect("client with timeout");
    let infile = File::open(input_path)?;
    let reader = BufReader::new(infile);
    let mut writer = BufWriter::new(File::create(output_path)?);

    for line in reader.lines() {
        let clean = line?;
        let prompt = format!("Rewrite the following text. Enhance, elaborate, summarise, and make it easier to understand.\n\n{}", clean);
        let req_body = serde_json::json!({
            "model": model,
            "messages": [{
                "role": "user",
                "content": prompt,
            }],
        });
        let resp = client.post("http://localhost:11434/v1/chat/completions")
            .json(&req_body).send().expect("ollama POST");
        let resp_json: Value = resp.json().expect("ollama JSON");
        let slop = resp_json["choices"][0]["message"]["content"].as_str().unwrap_or("");
        let record = serde_json::json!({"clean": clean, "slop": slop});
        writeln!(writer, "{}", record)?;
    }
    Ok(())
}
