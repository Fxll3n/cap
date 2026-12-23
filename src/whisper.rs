use std::{
    io,
    path::{Path, PathBuf},
    process::{Command, ExitStatus}
};

pub fn is_installed() -> bool {
    Command::new("whisper-cli")
        .arg("--version")
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

pub fn transcribe_audio(input: &Path, output: &Path, model: &Path) -> io::Result<ExitStatus> {
    Command::new("whisper-cli")
        .arg("-m").arg(model)
        .arg("-f").arg(input)
        .arg("-osrt")
        .arg("-of").arg(output.with_extension(""))
        .status()
}
