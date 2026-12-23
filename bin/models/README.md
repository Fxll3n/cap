# Whisper models

I have included 6 model sizes for this CLI to use. To chose a model, call `cap INPUT OUTPUT --model {name}`. The CLI assumes that all model names are follwing the `ggml-{name}.bin` format. If you want to specifiy that a model is language specific (e.g. English) you simply add `.en` at the end of the name.

How to call the default models:
- `cap INPUT OUTPUT --model tiny.en`
- `cap INPUT OUTPUT --model small.en`
- `cap INPUT OUTPUT --model base.en`
- `cap INPUT OUTPUT --model medium.en`
- `cap INPUT OUTPUT --model large-v3`
- `cap INPUT OUTPUT --model large-v3-turbo`

You may place other Whisper.cpp-compatible model files in this directory. Remember they must follow the ggml naming convention.
