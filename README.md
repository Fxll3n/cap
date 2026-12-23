# cap

`cap` creates captioned videos by transcribing audio with Whisper and burning the subtitles into each video.
Built with Rust by a beginner.

## Requirements

- FFmpeg (with libass for subtitle burning), available as `ffmpeg` on your `PATH`
- whisper.cpp CLI, available as `whisper-cli` on your `PATH`
- A Whisper.cpp-compatible model in `bin/models`
- Rust and Cargo to build from source

Run the CLI from the project directory, or from a directory containing `bin/models`.

## Usage

```sh
cap INPUT_DIRECTORY OUTPUT_DIRECTORY [--model MODEL_NAME] [--jobs COUNT]
```

Example:

```sh
cap ./videos ./captioned --model large-v3-turbo --jobs 2
```

`INPUT_DIRECTORY` is scanned for video files. `OUTPUT_DIRECTORY` is created if needed. Captioned videos and `.srt` subtitle files are written there; temporary audio is written to `OUTPUT_DIRECTORY/temp`.

Options:

- `--model NAME`: selects `bin/models/ggml-NAME.bin`. Defaults to `large-v3`.
- `--jobs COUNT`: maximum number of videos processed at once. Defaults to `2`.
- `--help`: prints all command options.

Supported model names (the matching files must be present):

- `tiny.en`
- `base.en`
- `small.en`
- `medium.en`
- `large-v3`
- `large-v3-turbo`

Model files use the `ggml-NAME.bin` naming format. Model binaries are not included in Git; obtain them separately and place them in `bin/models`. The Whisper MIT license is in [`bin/models/LICENSE`](bin/models/LICENSE).

## Build

```sh
cargo build --release
```

The binary is written to `target/release/` (`cap.exe` on Windows). GitHub Actions also builds Linux, macOS, and Windows binaries when commits are pushed to `main`. Download those binaries from the run's **Artifacts** section. CI artifacts contain the CLI binary only; install FFmpeg and whisper.cpp and provide a model separately.

## Acknowledgements

- [OpenAI Whisper](https://github.com/openai/whisper) for the speech recognition model.
- [whisper.cpp](https://github.com/ggml-org/whisper.cpp) for the local CLI and GGML model format.
- [FFmpeg](https://ffmpeg.org/) for audio extraction and subtitle rendering.
