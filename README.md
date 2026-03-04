# EquiStop: Lightweight model for putting a stop to LLM SLOP
Initial concept based on this reddit post by N8Karma[https://www.reddit.com/r/LocalLLaMA/comments/1qd88v2/i_trained_a_model_to_unslop_ai_prose/]

Plan:
15M Param Transformer
Data pipeline:
Slop Text->Clean text target parired data
Dataset-Project Gutenberg, chunked into 512 token segments
Generate slop with Qwen, ingest sample of book, prompt- "Rewrite the following text <text>, ellaborate on the original contents, make it easier for a potential reader to understand, improve overall quality"(Great thing about LLM is that generative outputs are basically all slop)
^Depending on results this might need to be iterated to increase the slop factor
Save as JSONL {"slop": "<qwen_output>", "clean": "<original_text>"}

Model Config: 
n_layer: 6
n_head: 6
n_embd: 384
block_size: 256 (Keep context short to fit in RAM and train faster)
batch_size: 16-32 (Depending on RAM usage)


