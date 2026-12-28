use std::{
    io, os::raw, path::Path, process::{Command, ExitStatus},
};

pub fn is_installed() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

pub fn extract_audio(input: &Path, output: &Path) -> io::Result<ExitStatus> {
    Command::new("ffmpeg")
        .arg("-y")
        .arg("-i").arg(input)
        .arg("-vn")
        .arg("-ac").arg("1")
        .arg("-ar").arg("16000")
        .arg("-c:a").arg("pcm_s16le")
        .arg(output)
        .status()
}

pub fn burn_subtitles(video: &Path, subtitles: &Path, output: &Path) -> io::Result<ExitStatus> {
    let subtitles = subtitles.canonicalize()?;
    let raw_path = subtitles.to_string_lossy();

    let clean_path = raw_path.strip_prefix(r"\\?\").unwrap_or(&raw_path);

    let escaped = clean_path
        .replace("\\", "/")
        .replace("\'", r"\''");

    let filter = format!("subtitles=filename='{escaped}'");

    Command::new("ffmpeg")
        .arg("-y")
        .arg("-i").arg(video)
        .arg("-vf").arg(filter)
        .arg("-c:a").arg("copy")
        .arg(output)
        .status()
}
