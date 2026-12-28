use clap::{Parser, Subcommand};

use std::{
    collections::VecDeque, path::PathBuf, sync::{Arc, Mutex}, thread, io::{Error, ErrorKind}
};

use crate::video_job::process_job;

mod scanner;
mod video_job;
mod ffmpeg;
mod whisper;
mod subtitles;
mod burn;

const MODEL_DIRECTORY: &str = "bin/models";

#[derive(Parser)]
#[command(
    name = "cap",
    version,
    about = "Batch video captioning CLI",
    subcommand_negates_reqs = true
)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
    #[arg(required = true)]
    input: Option<PathBuf>,
    #[arg(required = true)]
    output: Option<PathBuf>,
    #[arg(long, default_value = "ggml-base.en.bin", value_name = "NAME")]
    model: String,
    #[arg(long, default_value_t = 2, global = true)]
    jobs: usize
}

#[derive(Subcommand)]
enum Command {
    /// Burn SRT files into a video or a folder of videos
    Burn {
        /// Video file or folder of videos
        video: PathBuf,
        /// SRT file or folder of matching SRT files
        subtitles: PathBuf,
        /// Output file, or output folder for multiple videos
        output: PathBuf,
    },
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();

    if !ffmpeg::is_installed() {
        eprintln!("FFmpeg is not installed or could not be executed.");
        return Ok(());
    }

    if let Some(Command::Burn { video, subtitles, output }) = args.command {
        return burn::run(&video, &subtitles, &output, args.jobs);
    }

    if !whisper::is_installed() {
        eprintln!("Whisper-cli is not installed or could not be executed.");
        return Ok(());
    }

    if args.model.is_empty()
        || !args
            .model
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
    {
        eprintln!("Invalid model name: {}", args.model);
        eprintln!("Use a model name such as `large-v3-turbo` or `tiny.en`.");
        return Ok(());
    }
    let exe_dir = std::env::current_exe()?
        .parent()
        .ok_or_else(|| Error::new(ErrorKind::NotFound, "Failed to get directory."))?
        .to_path_buf();

    let chosen_model = exe_dir.join(PathBuf::from(MODEL_DIRECTORY)
        .join(args.model));
    if !chosen_model.is_file() {
        eprintln!("Whisper model not found: {}", chosen_model.display());
        return Ok(());
    }

    let jobs = scanner::scan_directory(
        args.input.expect("input is required for batch processing"),
        args.output.expect("output is required for batch processing"),
    )?;

    println!("Found {} videos:", jobs.len());

    let queue = Arc::new(Mutex::new(VecDeque::from(jobs)));
    let worker_count = args.jobs.max(1).min(
        queue.lock().expect("job queue lock failed").len()
    );

    let results = thread::scope(|scope| {
        let mut handles = Vec::new();

        for _ in 0..worker_count {
            let queue = Arc::clone(&queue);
            let model = &chosen_model;

            handles.push(scope.spawn(move || {
                let mut outcomes = Vec::new();

                loop {
                    // Lock only long enough to take one job.
                    let next_job = {
                        queue.lock().expect("job queue lock failed").pop_front()
                    };

                    let Some(job) = next_job else {
                        break;
                    };

                    outcomes.push(process_job(job, model));
                }

                outcomes
            }));
        }

        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("worker panicked"))
            .collect::<Vec<_>>()
    });

    for result in results {
        match result {
            Ok(input) => println!("Completed: {}", input.display()),
            Err(message) => eprintln!("{message}"),
        }
    }

    Ok(())
}
