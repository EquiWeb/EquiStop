//! Minimal training loop CLI for Burn-based text classifier
mod burn_model;
mod tokenizer;
mod dataset;
use clap::{Parser, Subcommand};
use dataset::load_dataset;
use tokenizer::Tokenizer;
use burn::tensor::backend::Wgpu;
use burn_model::TextClassifier;

#[derive(Parser)]
#[command(name = "EquiSlop Trainer")]
struct Cli {
    #[clap(short, long)]
    data: String,
    #[clap(short, long, default_value_t = 32)]
    batch_size: usize,
    #[clap(short, long, default_value_t = 10)]
    epochs: usize,
}

fn main() {
    let cli = Cli::parse();
    let samples = load_dataset(&cli.data).expect("failed to load dataset");
    let texts: Vec<String> = samples.iter().map(|s| s.text.clone()).collect();
    let mut tokenizer = Tokenizer::new();
    tokenizer.build_vocab(&texts, 50000);
    let inputs: Vec<Vec<usize>> = texts.iter().map(|t| tokenizer.encode(t, 256)).collect();
    let labels: Vec<i32> = samples.iter().map(|s| s.label as i32).collect();
    println!("Loaded {} samples", inputs.len());
    let device = Wgpu::default();
    let model = TextClassifier::<Wgpu>::new();
    // TODO: Implement batch loop splitting inputs/labels into device tensors and training
    println!("Model and data ready for training batch(s)");
}
