mod datagen;
//! Main entrypoint for EquiSlop.

mod model;
mod dataset;
mod tokenizer;

use clap::{Parser, Subcommand};
use dataset::{load_dataset, Sample};
use tokenizer::Tokenizer;
use model::{Classifier, ModelConfig, ModelType, MAX_LEN};

#[derive(Parser)]
#[command(name = "EquiSlop")]
#[command(about = "Slop classifier MVP in Rust", version = "0.1")]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Train model from labeled data
    Train {
        #[arg(short, long)]
        data: String,
        #[arg(short, long, default_value_t = 10)]
        epochs: usize,
        #[arg(long, default_value_t = 32)]
        batch_size: usize,
        #[arg(long, default_value_t = 50000)]
        vocab_size: usize,
        #[arg(long, default_value_t = "lstm")]
        model_type: String,
    },
    /// Generate JSONL samples from plain text
    Datagen {
        #[arg(short, long)]
        input: String,
        #[arg(short, long)]
        output: String,
        #[arg(long, default_value_t = 80)]
        chunk_size: usize,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Train { data, epochs, batch_size, vocab_size, model_type } => {
            println!("Loading dataset from {}...", data);
            let samples = load_dataset(&data).expect("dataset load");
            println!("Loaded {} samples", samples.len());

            let texts: Vec<String> = samples.iter().map(|s| s.text.clone()).collect();
            let mut tokenizer = Tokenizer::new();
            tokenizer.build_vocab(&texts, vocab_size);
            println!("Vocab size: {}", tokenizer.vocab.len());

            // MVP: Print tokenized shape
            let inputs: Vec<Vec<usize>> = texts.iter().map(|t| tokenizer.encode(t, MAX_LEN)).collect();
            println!("Tokenized inputs: {} examples × {} max len", inputs.len(), MAX_LEN);
            println!("Ready to train: wiring up model next.");
        },
        Commands::Datagen { input, output, chunk_size } => {
            println!("Generating JSONL from {} -> {} (chunk_size {})", input, output, chunk_size);
            match datagen::generate_jsonl(&input, &output, chunk_size) {
                Ok(_) => println!("Done generating samples: {}", output),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
}