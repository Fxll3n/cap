use std::path::{PathBuf, Path};

use crate::{ffmpeg, subtitles, whisper};

pub struct VideoJob {
    pub input: PathBuf,
    pub output: PathBuf,
    pub audio: PathBuf,
    pub subtitles: PathBuf,
    pub status: JobStatus
}

pub enum JobStatus {
    Pending,
    ExtractingAudio,
    Transcribing,
    BurningCaption,
    Completed,
    Failed,
}

pub fn process_job(mut job: VideoJob, model: &Path) -> Result<PathBuf, String> {
    let input = job.input.clone();

    // Extract Audio
    job.status = JobStatus::ExtractingAudio;
    let status = ffmpeg::extract_audio(&job.input, &job.audio)
        .map_err(|e| format!("Could not start audio extraction: {e}"))?;

    if !status.success() {
        job.status = JobStatus::Failed;
        return Err(format!("Audio extraction failed: {}", input.display()));
    }

    println!("Processing: {}", job.input.display());

    // Transcribe audio
    job.status = JobStatus::Transcribing;
    let status = whisper::transcribe_audio(&job.audio, &job.subtitles, model)
        .map_err(|e| format!("Could not start audio transcription: {e}"))?;

    if !status.success() {
        job.status = JobStatus::Failed;
        return Err(format!("Transcription failed: {}", job.input.display()));
    }

    let silences = ffmpeg::detect_silences(&job.audio)
        .map_err(|e| format!("Could not detect silence in {}: {e}", input.display()))?;
    subtitles::remove_silent_spans(&job.subtitles, &silences)
        .map_err(|e| format!("Could not adjust subtitles for {}: {e}", input.display()))?;

    // Burn subtitles
    job.status = JobStatus::BurningCaption;

    let status = ffmpeg::burn_subtitles(&job.input, &job.subtitles, &job.output)
        .map_err(|e| format!("Could not start burning subtitles: {e}"))?;

    if !status.success() {
        job.status = JobStatus::Failed;
        return Err(format!("Subtitle burning failed: {}", job.input.display()));
    }

    job.status = JobStatus::Completed;

    println!("Completed: {}", job.input.display());

    job.status = JobStatus::Completed;
    Ok(input)
}
