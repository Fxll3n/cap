use clap::Parser;

use std::{
    io::stdin,
    path::{PathBuf, Path},
    collections::VecDeque,
    sync::{Arc, Mutex},
    thread
};

use crate::video_job::{JobStatus, VideoJob, process_job};

mod scanner;
mod video_job;
mod ffmpeg;
mod whisper;

#[derive(Parser)]
#[command(name = "cap", version, about = "Batch video captioning CLI")]
struct Args {
    input: PathBuf,
    output: PathBuf,
    #[arg(long, default_value_t = 2)]
    jobs: usize
}

fn main() -> std::io::Result<()> {
    if !ffmpeg::is_installed() {
        eprintln!("FFmpeg is not installed or could not be executed.");
        return Ok(());
    }

    if !whisper::is_installed() {
        eprintln!("Whisper-cli is not installed or could not be executed.");
        return Ok(());
    }

    let args = Args::parse();

    let jobs = scanner::scan_directory(args.input, args.output)?;

    println!("Found {} videos:", jobs.len());

    let chosen_model = Path::new("testing/models/ggml-large-v3-turbo.bin");

    let queue = Arc::new(Mutex::new(VecDeque::from(jobs)));
    let worker_count = args.jobs.max(1).min(
        queue.lock().expect("job queue lock failed").len()
    );

    let results = thread::scope(|scope| {
        let mut handles = Vec::new();

        for _ in 0..worker_count {
            let queue = Arc::clone(&queue);
            let model = chosen_model;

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
