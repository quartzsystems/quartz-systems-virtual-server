// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! The reference code history (`refcodes.ndjson`, the log service's,
//! rotated by size under a bound: `logd::files`), read from a place:
//! the file, the byte after the last whole line taken in it, and how
//! many codes were before it. A code's place counts the lines that
//! read. A file rotated under the reader is read to its end before the
//! next; a file dropped before it was read is passed over.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use supervise::control::About;

use crate::book::Posting;
use crate::record::Posted;

/// Where the history was read to.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cursor {
    /// The byte after the last whole line taken.
    pub offset: u64,
    /// How many codes were before it.
    pub seq: u64,
    /// The file it is in, by its inode; 0 for the newest file (a place
    /// kept before the history was rotated).
    #[serde(default)]
    pub file: u64,
}

/// The most read at one time.
const MAX_READ: u64 = 4 * 1024 * 1024;

#[derive(Deserialize)]
struct HistoryLine {
    time: String,
    code: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    about: Vec<About>,
}

/// The posting a history line holds, the `seq`th; none when it does
/// not read.
#[must_use]
pub fn posting(line: &str, seq: u64) -> Option<Posting> {
    let l: HistoryLine = serde_json::from_str(line).ok()?;
    let secs = appliance::time::parse_rfc3339(&l.time)
        .and_then(|s| u64::try_from(s).ok())
        .unwrap_or(0);
    Some(Posting {
        posted: Posted {
            seq,
            code: l.code,
            words: Vec::new(),
            text: l.text,
            time_ms: secs.saturating_mul(1000),
        },
        about: l.about,
    })
}

/// What `bytes`, the history from `from`, holds in whole lines: each
/// posting, and the place after the last.
#[must_use]
pub fn postings(bytes: &[u8], from: Cursor) -> (Vec<Posting>, Cursor) {
    let mut out = Vec::new();
    let mut at = from;
    let mut rest = bytes;
    while let Some(end) = rest.iter().position(|b| *b == b'\n') {
        let line = String::from_utf8_lossy(&rest[..end]);
        if let Some(p) = posting(&line, at.seq + 1) {
            at.seq += 1;
            out.push(p);
        }
        at.offset += end as u64 + 1;
        rest = &rest[end + 1..];
    }
    (out, at)
}

/// A file's identity: its inode; 0 where there is none.
fn identity(meta: &std::fs::Metadata) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        meta.ino()
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        0
    }
}

/// Where in `files` (oldest first, each with its identity and length)
/// `from` is: the file and the place in it. A place in a file no longer
/// kept, or a history made again, starts at the oldest file's start.
fn start(files: &[(u64, u64)], from: Cursor) -> (usize, Cursor) {
    let oldest = Cursor {
        offset: 0,
        seq: from.seq,
        file: 0,
    };
    if from.file != 0 {
        return match files.iter().position(|(id, _)| *id == from.file) {
            // Cut shorter than the place: made again in place.
            Some(i) if files[i].1 < from.offset => (i, oldest),
            Some(i) => (i, from),
            None => (0, oldest),
        };
    }
    // A place kept before the history was rotated is the newest
    // file's, or, once that file was rotated, the newest that is long
    // enough to have it.
    files
        .iter()
        .rposition(|(_, len)| *len >= from.offset)
        .map_or((0, oldest), |i| (i, from))
}

/// What the history at `path` (its newest file) holds after `from`:
/// what is left of the file `from` is in, then each newer file. A
/// file rotated under the reader is read to its end first.
///
/// # Errors
/// No file of it could be read.
pub fn read(path: &Path, from: Cursor) -> std::io::Result<(Vec<Posting>, Cursor)> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_suffix(".ndjson"))
        .unwrap_or(logd::files::HISTORY_NAME);
    let mut files: Vec<(std::fs::File, u64, u64)> = Vec::new();
    for p in logd::files::files_of(dir, name) {
        if let Ok(f) = std::fs::File::open(&p)
            && let Ok(meta) = f.metadata()
        {
            files.push((f, identity(&meta), meta.len()));
        }
    }
    if files.is_empty() {
        let missing: PathBuf = path.to_path_buf();
        return Err(std::fs::File::open(missing).err().unwrap_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "no history file")
        }));
    }
    let shape: Vec<(u64, u64)> = files.iter().map(|(_, id, len)| (*id, *len)).collect();
    let (mut i, mut at) = start(&shape, from);
    let mut out = Vec::new();
    let mut budget = MAX_READ;
    loop {
        let (f, id, len) = &mut files[i];
        let begin = at.offset;
        f.seek(SeekFrom::Start(begin))?;
        let mut bytes = Vec::new();
        f.take(budget).read_to_end(&mut bytes)?;
        let read = bytes.len() as u64;
        let (got, next) = postings(&bytes, Cursor { file: *id, ..at });
        out.extend(got);
        at = next;
        budget = budget.saturating_sub(read);
        // An older file is done once read to its end, a part line left
        // by a cut write passed over; the newest is followed.
        let to_end = begin + read >= *len;
        if i + 1 == files.len() || budget == 0 || !to_end {
            break;
        }
        i += 1;
        at.offset = 0;
        at.file = files[i].1;
    }
    Ok((out, at))
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str =
        r#"{"time":"2026-11-16T10:00:00Z","boot":"b","code":"C2001000","text":"Host IPL started"}"#;
    const B: &str = r#"{"time":"2026-11-16T10:00:05Z","boot":"b","code":"A2007020","text":"Pool unit failed: POOL1","about":[{"kind":"storage-pool","id":0,"name":"POOL1","location":"","serial":""}]}"#;

    #[test]
    fn whole_lines_are_taken_and_a_part_waits() {
        let text = format!("{A}\nnot json\n{B}\n{{\"time\":");
        let (got, at) = postings(text.as_bytes(), Cursor::default());
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].posted.seq, got[1].posted.seq), (1, 2));
        assert_eq!(got[1].about[0].name, "POOL1");
        assert_eq!(got[1].posted.time_ms - got[0].posted.time_ms, 5000);
        assert_eq!(at.seq, 2);
        assert_eq!(at.offset, text.rfind('\n').unwrap() as u64 + 1);
        // Read on from there: the part line once it is whole.
        let more = format!("{A}\n");
        let (got, at2) = postings(more.as_bytes(), at);
        assert_eq!(got[0].posted.seq, 3);
        assert_eq!(at2.offset, at.offset + more.len() as u64);
    }

    #[test]
    fn the_file_is_read_from_the_place() {
        let d = std::env::temp_dir().join(format!("problem-feed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let path = d.join("refcodes.ndjson");
        std::fs::write(&path, format!("{A}\n")).unwrap();
        let (got, at) = read(&path, Cursor::default()).unwrap();
        assert_eq!(got.len(), 1);
        std::fs::write(&path, format!("{A}\n{B}\n")).unwrap();
        let (got, at) = read(&path, at).unwrap();
        assert_eq!(
            (got.len(), got[0].posted.code.as_str(), at.seq),
            (1, "A2007020", 2)
        );
        // Made again shorter: from its start, the count going on.
        std::fs::write(&path, format!("{B}\n")).unwrap();
        let (got, _) = read(&path, at).unwrap();
        assert_eq!((got.len(), got[0].posted.seq), (1, 3));
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// A line of the history with `n` in its text.
    fn line(n: u64) -> String {
        format!(
            r#"{{"time":"2026-11-16T10:00:00Z","boot":"b","code":"C2001000","text":"code {n}"}}"#
        )
    }

    fn numbers(got: &[Posting]) -> Vec<u64> {
        got.iter()
            .map(|p| p.posted.text[5..].parse().unwrap())
            .collect()
    }

    #[test]
    fn a_reader_follows_the_history_across_its_rotation() {
        let d = std::env::temp_dir().join(format!("problem-feed-rot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        // The log service's own rotation, under a small bound.
        let limits = logd::files::Limits {
            history_file_bytes: 1_000,
            history_total_bytes: 4_000,
            ..logd::files::Limits::default()
        };
        let mut logs = logd::files::Logs::open(&d, "b", limits);
        let path = d.join(logd::files::HISTORY);
        let mut write = |from: u64, to: u64| {
            for n in from..to {
                logs.write(&logd::record::Record {
                    time: 0,
                    source: "init".into(),
                    severity: logd::record::Severity::Info,
                    message: format!("code {n}"),
                    code: Some("C2001000".into()),
                    about: Vec::new(),
                });
            }
            logs.settle();
        };
        write(0, 5);
        let (got, at) = read(&path, Cursor::default()).unwrap();
        assert_eq!(numbers(&got), [0, 1, 2, 3, 4]);
        // Enough to rotate the file under the reader twice: what it had
        // not read of the old files comes first, then the new.
        write(5, 25);
        let (got, at) = read(&path, at).unwrap();
        assert_eq!(numbers(&got), (5..25).collect::<Vec<_>>());
        assert_eq!(at.seq, 25);
        assert!(logd::files::history_files(&d).len() > 1);
        // Nothing new: nothing read again.
        let (got, at) = read(&path, at).unwrap();
        assert!(got.is_empty());
        // Past the bound: what was dropped before it was read is passed
        // over, and what is kept is read once, in order.
        write(25, 200);
        let (got, at) = read(&path, at).unwrap();
        let n = numbers(&got);
        assert_eq!(n.last(), Some(&199));
        assert!(n.windows(2).all(|w| w[1] == w[0] + 1), "{n:?}");
        assert_eq!(at.seq, 25 + n.len() as u64);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_place_kept_before_the_rotation_is_found_in_the_rotated_file() {
        let d = std::env::temp_dir().join(format!("problem-feed-old-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let path = d.join(logd::files::HISTORY);
        let old: String = (0..10).map(|n| line(n) + "\n").collect();
        std::fs::write(&path, &old).unwrap();
        // A V1R0M0 reader's place: no file, after line 5.
        let five: u64 = (0..6).map(|n| line(n).len() as u64 + 1).sum();
        let kept = Cursor {
            offset: five,
            seq: 6,
            file: 0,
        };
        // The service rotates it, then writes on.
        std::fs::rename(&path, d.join("refcodes.1.ndjson")).unwrap();
        std::fs::write(&path, line(10) + "\n").unwrap();
        let (got, at) = read(&path, kept).unwrap();
        assert_eq!(numbers(&got), [6, 7, 8, 9, 10]);
        assert_eq!(at.seq, 11);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
