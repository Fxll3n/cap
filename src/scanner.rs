use std::fs;
use std::path::{Path, PathBuf};

use crate::video_job::{JobStatus, VideoJob};

const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "mov", "avi", "webm", "m4v",
];

pub fn is_video_file(path: &Path) -> bool {
    path.is_file()
        && path.extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| VIDEO_EXTENSIONS.iter().any(|video| ext.eq_ignore_ascii_case(video)))
}

pub fn scan_directory(input: PathBuf, output: PathBuf) -> std::io::Result<Vec<VideoJob>> {
    let mut jobs = Vec::new();

    let temp = output.join("temp");

    fs::create_dir_all(&output)?;
    fs::create_dir_all(&temp)?;

    for entry in fs::read_dir(&input)? {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        if VIDEO_EXTENSIONS.contains(&extension.as_str()) {
            let filename = path.file_stem().unwrap();

            let output_path = output.join(path.file_name().unwrap());

            let audio_path = temp.join(filename).with_extension("wav");
            let subtitles_path = output.join(filename).with_extension("srt");

            jobs.push(VideoJob {
                input: path,
                output: output_path,
                audio: audio_path,
                subtitles: subtitles_path,
                status: JobStatus::Pending,
            });
        }
    }

    Ok(jobs)
}
