use std::{fs, io, path::Path};

// Leave a small margin around detected speech to avoid cutting off quiet sounds.
const SILENCE_MARGIN_MS: u64 = 120;

fn invalid_srt() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid SRT timestamp or cue")
}

fn parse_timestamp(value: &str) -> io::Result<u64> {
    let (clock, millis) = value.split_once(',').ok_or_else(invalid_srt)?;
    let parts = clock.split(':').collect::<Vec<_>>();
    if parts.len() != 3 || millis.len() != 3 {
        return Err(invalid_srt());
    }
    let hours: u64 = parts[0].parse().map_err(|_| invalid_srt())?;
    let minutes: u64 = parts[1].parse().map_err(|_| invalid_srt())?;
    let seconds: u64 = parts[2].parse().map_err(|_| invalid_srt())?;
    let millis: u64 = millis.parse().map_err(|_| invalid_srt())?;
    if minutes >= 60 || seconds >= 60 {
        return Err(invalid_srt());
    }
    hours.checked_mul(3_600_000)
        .and_then(|value| value.checked_add(minutes * 60_000 + seconds * 1000 + millis))
        .ok_or_else(invalid_srt)
}

fn format_timestamp(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

pub fn remove_silent_spans(path: &Path, silences: &[(u64, u64)]) -> io::Result<()> {
    if silences.is_empty() {
        return Ok(());
    }

    let source = fs::read_to_string(path)?.replace("\r\n", "\n");
    let mut cues = Vec::new();
    for block in source.trim_start_matches('\u{feff}').trim().split("\n\n") {
        if block.trim().is_empty() {
            continue;
        }
        let mut lines = block.lines();
        let _index = lines.next().ok_or_else(invalid_srt)?;
        let timing = lines.next().ok_or_else(invalid_srt)?;
        let (start, end) = timing.split_once(" --> ").ok_or_else(invalid_srt)?;
        let start = parse_timestamp(start.trim())?;
        let end = parse_timestamp(end.trim())?;
        let text = lines.collect::<Vec<_>>().join("\n");
        if end <= start || text.trim().is_empty() {
            return Err(invalid_srt());
        }

        let mut spans = Vec::new();
        let mut cursor = start;
        for &(silent_start, silent_end) in silences {
            let cut_start = silent_start.saturating_add(SILENCE_MARGIN_MS);
            let cut_end = silent_end.saturating_sub(SILENCE_MARGIN_MS);
            if cut_end <= cursor || cut_start >= end || cut_end <= cut_start {
                continue;
            }
            if cut_start > cursor {
                spans.push((cursor, cut_start));
            }
            cursor = cursor.max(cut_end).min(end);
        }
        if cursor < end {
            spans.push((cursor, end));
        }
        if spans.len() == 1 {
            cues.push((spans[0].0, spans[0].1, text));
        } else if !spans.is_empty() {
            // SRT has no word timestamps. Distribute words across the remaining
            // speech spans in proportion to their duration.
            let words = text.split_whitespace().collect::<Vec<_>>();
            let total: u64 = spans.iter().map(|(a, b)| b - a).sum();
            let mut elapsed = 0_u64;
            let mut first = 0;
            for (a, b) in spans {
                elapsed += b - a;
                let last = ((words.len() as u128 * elapsed as u128 + total as u128 / 2)
                    / total as u128) as usize;
                if last > first {
                    cues.push((a, b, words[first..last].join(" ")));
                }
                first = last;
            }
        }
    }

    let mut output = String::new();
    for (index, (start, end, text)) in cues.iter().enumerate() {
        output.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            index + 1,
            format_timestamp(*start),
            format_timestamp(*end),
            text
        ));
    }
    fs::write(path, output)
}
