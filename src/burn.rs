use std::{
    collections::{HashMap, VecDeque},
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
};

use crate::{ffmpeg, scanner};

struct BurnJob {
    video: PathBuf,
    subtitles: PathBuf,
    output: PathBuf,
}

fn plan(video: &Path, subtitles: &Path, output: &Path) -> io::Result<Vec<BurnJob>> {
    let video_folder = video.is_dir();
    let mut videos = if video_folder {
        let mut files = Vec::new();
        for entry in fs::read_dir(video)? {
            let path = entry?.path();
            if scanner::is_video_file(&path) {
                files.push(path);
            }
        }
        files.sort();
        files
    } else if video.is_file() {
        vec![video.to_path_buf()]
    } else {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!(
            "Video file or folder not found: {}", video.display()
        )));
    };

    if videos.is_empty() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "No video files found"));
    }

    let subtitle_files = if subtitles.is_dir() {
        let mut files = HashMap::<OsString, PathBuf>::new();
        for entry in fs::read_dir(subtitles)? {
            let path = entry?.path();
            if path.is_file()
                && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("srt"))
            {
                if let Some(stem) = path.file_stem() {
                    if files.insert(stem.to_owned(), path.clone()).is_some() {
                        return Err(io::Error::new(io::ErrorKind::InvalidData, format!(
                            "Multiple SRT files have the same name as {}", path.display()
                        )));
                    }
                }
            }
        }
        Some(files)
    } else if subtitles.is_file() {
        None
    } else {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!(
            "SRT file or folder not found: {}", subtitles.display()
        )));
    };

    let output_folder = video_folder || output.is_dir();
    if output_folder && output.exists() && !output.is_dir() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Output must be a folder"));
    }

    let mut jobs = Vec::new();
    for path in videos.drain(..) {
        let srt = if let Some(files) = &subtitle_files {
            let stem = path.file_stem().ok_or_else(|| io::Error::new(
                io::ErrorKind::InvalidInput, "Video has no file name"
            ))?;
            files.get(stem).cloned().ok_or_else(|| io::Error::new(
                io::ErrorKind::NotFound, format!("No matching SRT for {}", path.display())
            ))?
        } else {
            subtitles.to_path_buf()
        };
        let destination = if output_folder {
            output.join(path.file_name().ok_or_else(|| io::Error::new(
                io::ErrorKind::InvalidInput, "Video has no file name"
            ))?)
        } else {
            output.to_path_buf()
        };
        if destination.exists() {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!(
                "Output already exists: {}", destination.display()
            )));
        }
        jobs.push(BurnJob { video: path, subtitles: srt, output: destination });
    }
    if output_folder {
        fs::create_dir_all(output)?;
    }
    Ok(jobs)
}

pub fn run(video: &Path, subtitles: &Path, output: &Path, workers: usize) -> io::Result<()> {
    let jobs = plan(video, subtitles, output)?;
    let worker_count = workers.max(1).min(jobs.len());
    let queue = Arc::new(Mutex::new(VecDeque::from(jobs)));
    let results = thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..worker_count {
            let queue = Arc::clone(&queue);
            handles.push(scope.spawn(move || {
                let mut results = Vec::new();
                loop {
                    let job = queue.lock().expect("job queue lock failed").pop_front();
                    let Some(job) = job else { break };
                    let result = ffmpeg::burn_subtitles_new(&job.video, &job.subtitles, &job.output)
                        .and_then(|status| {
                            if status.success() {
                                Ok(())
                            } else {
                                Err(io::Error::other("FFmpeg failed"))
                            }
                        });
                    results.push((job.video, result));
                }
                results
            }));
        }
        handles.into_iter()
            .flat_map(|handle| handle.join().expect("worker panicked"))
            .collect::<Vec<_>>()
    });

    let mut failed = false;
    for (video, result) in results {
        match result {
            Ok(()) => println!("Completed: {}", video.display()),
            Err(error) => {
                failed = true;
                eprintln!("Could not burn {}: {error}", video.display());
            }
        }
    }
    if failed {
        Err(io::Error::other("One or more videos failed"))
    } else {
        Ok(())
    }
}
