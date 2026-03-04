//! Simple tokenizer for EquiSlop. For MVP, whitespace tokenization and vocab mapping.

use std::collections::HashMap;

#[derive(Debug)]
pub struct Tokenizer {
    pub vocab: HashMap<String, usize>,
}

impl Tokenizer {
    pub fn new() -> Self {
        Self { vocab: HashMap::new() }
    }

    /// Build vocab from dataset samples
    pub fn build_vocab(&mut self, samples: &[String], max_vocab: usize) {
        let mut freq = HashMap::<String, usize>::new();
        for sample in samples {
            for token in sample.split_whitespace() {
                let key = token.to_lowercase();
                *freq.entry(key).or_insert(0) += 1;
            }
        }
        // Take top N most frequent tokens
        let mut freq_vec: Vec<_> = freq.into_iter().collect();
        freq_vec.sort_unstable_by(|a, b| b.1.cmp(&a.1));
        for (i, (token, _count)) in freq_vec.into_iter().take(max_vocab).enumerate() {
            self.vocab.insert(token, i + 1); // 0 is reserved for [PAD]
        }
    }

    /// Tokenize text to input IDs
    pub fn encode(&self, text: &str, max_len: usize) -> Vec<usize> {
        let mut ids = Vec::with_capacity(max_len);
        for token in text.split_whitespace() {
            let id = self.vocab.get(&token.to_lowercase()).cloned().unwrap_or(0);
            ids.push(id);
            if ids.len() >= max_len { break; }
        }
        while ids.len() < max_len {
            ids.push(0);
        }
        ids
    }
}
