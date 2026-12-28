# cap

`cap` creates captioned videos by transcribing audio with Whisper and burning the subtitles into each video.
Built with Rust by a beginner.

## Requirements

- FFmpeg (with libass for subtitle burning), available as `ffmpeg` on your `PATH`
- whisper.cpp CLI, available as `whisper-cli` on your `PATH`
- A Whisper.cpp-compatible model in `bin/models`
- Rust and Cargo to build from source

For batch processing, place models in `bin/models` next to the `cap` executable.

## Usage

```sh
cap INPUT_DIRECTORY OUTPUT_DIRECTORY [--model MODEL_NAME] [--jobs COUNT]
```

Example:

```sh
cap ./videos ./captioned --model ggml-large-v3-turbo.bin --jobs 2
```

`INPUT_DIRECTORY` is scanned for video files. `OUTPUT_DIRECTORY` is created if needed. Captioned videos and `.srt` subtitle files are written there; temporary audio is written to `OUTPUT_DIRECTORY/temp`.

Options:

- `--model NAME`: selects a model filename in `bin/models`. Defaults to `ggml-base.en.bin`.
- `--jobs COUNT`: maximum number of videos processed at once. Defaults to `2`.
- `--help`: prints all command options.

To burn an existing subtitle file into one video, use

```sh
cap burn ./video.mp4 ./captions.srt ./captioned.mp4
```

This command requires FFmpeg and uses the supplied SRT as written. The output file must not already exist.

To burn a folder of videos, pass a folder as the first and third arguments.

```sh
cap burn ./videos ./subtitles ./captioned --jobs 2
```

When the subtitle argument is a folder, each video is matched to an SRT with the same base name, such as `clip.mp4` and `clip.srt`. A single SRT file can also be used for every video in the folder. The output folder is created if needed and keeps the video filenames. Subfolders are not scanned. Missing matches or existing output files stop the batch before it starts.

For one video, the output can also be an existing folder.

Batch processing adjusts generated subtitle cues around pauses of at least 0.7 seconds using FFmpeg's silence detector. When a cue crosses a pause, words are distributed across the remaining spans by duration. Timing is approximate.

Supported model filenames (the matching files must be present):

- `ggml-tiny.en.bin`
- `ggml-base.en.bin`
- `ggml-small.en.bin`
- `ggml-medium.en.bin`
- `ggml-large-v3.bin`
- `ggml-large-v3-turbo.bin`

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
