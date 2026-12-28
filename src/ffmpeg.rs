use std::{
    io, path::Path, process::{Command, ExitStatus},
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

pub fn detect_silences(audio: &Path) -> io::Result<Vec<(u64, u64)>> {
    let result = Command::new("ffmpeg")
        .args(["-hide_banner", "-nostats", "-i"])
        .arg(audio)
        .args(["-af", "silencedetect=noise=-35dB:d=0.7", "-f", "null", "-"])
        .output()?;
    let log = String::from_utf8_lossy(&result.stderr);
    if !result.status.success() {
        return Err(io::Error::other(format!("Silence detection failed: {log}")));
    }

    let mut silences = Vec::new();
    let mut start = None;
    for line in log.lines() {
        let timestamp = |marker: &str| {
            line.split_once(marker)
                .and_then(|(_, rest)| rest.split_whitespace().next())
                .and_then(|value| value.parse::<f64>().ok())
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|seconds| (seconds * 1000.0).round() as u64)
        };
        if let Some(time) = timestamp("silence_start: ") {
            start = Some(time);
        }
        if let Some(time) = timestamp("silence_end: ") {
            if let Some(begin) = start.take() {
                silences.push((begin, time));
            }
        }
    }
    if let Some(begin) = start {
        silences.push((begin, u64::MAX));
    }
    Ok(silences)
}

pub fn burn_subtitles(video: &Path, subtitles: &Path, output: &Path) -> io::Result<ExitStatus> {
    burn_subtitles_with_overwrite(video, subtitles, output, true)
}

pub fn burn_subtitles_new(video: &Path, subtitles: &Path, output: &Path) -> io::Result<ExitStatus> {
    burn_subtitles_with_overwrite(video, subtitles, output, false)
}

fn burn_subtitles_with_overwrite(
    video: &Path,
    subtitles: &Path,
    output: &Path,
    overwrite: bool,
) -> io::Result<ExitStatus> {
    let subtitles = subtitles.canonicalize()?;
    let raw_path = subtitles.to_string_lossy();

    let clean_path = raw_path.strip_prefix(r"\\?\").unwrap_or(&raw_path);

    let escaped = clean_path
        .replace("\\", "/")
        .replace(':', r"\:")
        .replace("\'", r"\''");

    let filter = format!("subtitles=filename='{escaped}'");

    Command::new("ffmpeg")
        .arg(if overwrite { "-y" } else { "-n" })
        .arg("-i").arg(video)
        .arg("-vf").arg(filter)
        .arg("-c:a").arg("copy")
        .arg(output)
        .status()
}
