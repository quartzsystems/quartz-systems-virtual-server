// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! The harness's console viewer and dump reader, through the partition
//! manager's socket as QS/MC's will be: in a test image only.
//!
//! `console <id> <mode> <ms> [hex]`: attach (`view`, or `take` to take
//! it over), send the `ConsoleIn` messages the hex encodes (an `ipc`
//! list) a little apart, watch `ms` milliseconds more, detach. With
//! `second`, a second viewer is tried while this one has it, then one
//! that takes it over. The answer: `fact` lines (`serial`, `frames`,
//! `updates`, `ended`, `second`, `takeover`), then the screen as it was
//! last shown, a `line` a row.
//!
//! `watch <id> <ms> <hex>`: one viewer, attached as soon as the
//! partition has a console and kept, until a frame or update shows one
//! of the texts the hex encodes (a line each) or `ms` passes: a screen
//! that lasts a moment is not missed between two looks. The answer:
//! `fact` lines (`attached_ms`, `frames`, `updates`, `ended`,
//! `matched`, `matched_ms`), a `title <ms> <text>` for each screen it
//! saw, then the matching screen (or the last), a `line` a row.
//!
//! `dumpread <id> <name>`: the dump through the socket's streamed read:
//! `ok <bytes> <sum of its bytes>`.

use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use partd::proto::{ConsoleIn, ConsoleOut};
use qsipart::console::{FromSystem, Grid};

use super::relay::client;

/// How far apart the messages go.
const APART: Duration = Duration::from_millis(60);

#[derive(Default)]
struct Seen {
    grid: Grid,
    serial: Vec<u8>,
    frames: u32,
    updates: u32,
    ended: String,
    /// When each frame or update came.
    came: Vec<Instant>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn refused(errors: &[qvsmsg::Issued]) -> String {
    errors
        .iter()
        .map(|e| e.id.clone())
        .collect::<Vec<_>>()
        .join(",")
}

/// The `console` command.
pub fn console(rest: &str) -> Vec<String> {
    let words: Vec<&str> = rest.split_whitespace().collect();
    let (Some(id), Some(mode), Some(ms)) = (
        words.first().and_then(|w| w.parse::<u32>().ok()),
        words.get(1).copied(),
        words.get(2).and_then(|w| w.parse::<u64>().ok()),
    ) else {
        return vec!["error console <id> <view|take|second> <ms> [hex]".into()];
    };
    let inputs: Vec<ConsoleIn> = match words.get(3) {
        None => Vec::new(),
        Some(h) => match hex::decode(h).ok().and_then(|b| ipc::decode(&b).ok()) {
            Some(inputs) => inputs,
            None => return vec!["error the messages do not decode".into()],
        },
    };
    let attached = match client().console(id, mode == "take") {
        Ok(Ok(a)) => a,
        Ok(Err(e)) => return vec![format!("error refused {}", refused(&e))],
        Err(e) => return vec![format!("error {e}")],
    };
    let (serial, mut session) = attached;
    let mut lines = vec![format!("fact serial={serial}")];
    let seen = Arc::new(Mutex::new(Seen::default()));
    let Ok(watching) = session_clone(&mut session) else {
        return vec!["error the session".into()];
    };
    let reader = {
        let seen = seen.clone();
        thread::spawn(move || {
            let mut watching = watching;
            loop {
                match watching.next(Duration::from_secs(600)) {
                    Ok(ConsoleOut::Frame { frame }) => {
                        let mut s = lock(&seen);
                        let _ = s.grid.apply(&FromSystem::Frame(frame));
                        s.frames += 1;
                        s.came.push(Instant::now());
                    }
                    Ok(ConsoleOut::Update { update }) => {
                        let mut s = lock(&seen);
                        let _ = s.grid.apply(&FromSystem::Update(update));
                        s.updates += 1;
                        s.came.push(Instant::now());
                    }
                    Ok(ConsoleOut::Serial { bytes }) => lock(&seen).serial.extend(bytes),
                    Ok(ConsoleOut::Ended { why }) => {
                        lock(&seen).ended = why;
                        return;
                    }
                    Err(_) => return,
                }
            }
        })
    };
    let mut sent = Vec::new();
    for input in &inputs {
        sent.push(Instant::now());
        if session.send(input).is_err() {
            break;
        }
        thread::sleep(APART);
    }
    if mode == "second" {
        thread::sleep(Duration::from_millis(500));
        lines.extend(second(id));
    }
    let until = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < until && !reader.is_finished() {
        thread::sleep(Duration::from_millis(50));
    }
    session.close();
    let _ = reader.join();
    let s = lock(&seen);
    lines.push(format!("fact frames={}", s.frames));
    lines.push(format!("fact updates={}", s.updates));
    lines.push(format!("fact ended={}", s.ended));
    // How long after each input the screen next changed.
    let after: Vec<String> = sent
        .iter()
        .map(|t| {
            s.came.iter().find(|c| *c >= t).map_or_else(
                || "none".into(),
                |c| c.duration_since(*t).as_millis().to_string(),
            )
        })
        .collect();
    lines.push(format!("fact latency_ms={}", after.join(",")));
    if serial {
        for line in String::from_utf8_lossy(&s.serial).lines() {
            lines.push(format!("line {line}"));
        }
    } else {
        for r in 0..usize::from(s.grid.rows) {
            lines.push(format!("line {}", s.grid.row_text(r)));
        }
    }
    lines.push("ok".into());
    lines
}

/// While a viewer has `id`'s console: a second is tried, then one that
/// takes it over. What each got.
fn second(id: u32) -> Vec<String> {
    let mut lines = Vec::new();
    match client().console(id, false) {
        Ok(Err(e)) => lines.push(format!("fact second={}", refused(&e))),
        Ok(Ok((_, other))) => {
            lines.push("fact second=attached".into());
            other.close();
        }
        Err(e) => lines.push(format!("fact second=error {e}")),
    }
    match client().console(id, true) {
        Ok(Ok((_, mut other))) => {
            let first = other.next(Duration::from_secs(10));
            lines.push(format!(
                "fact takeover={}",
                if matches!(first, Ok(ConsoleOut::Frame { .. })) {
                    "frame"
                } else {
                    "attached"
                }
            ));
            other.close();
        }
        Ok(Err(e)) => lines.push(format!("fact takeover={}", refused(&e))),
        Err(e) => lines.push(format!("fact takeover=error {e}")),
    }
    lines
}

/// What `watch` saw.
#[derive(Default)]
struct Watched {
    grid: Grid,
    frames: u32,
    updates: u32,
    ended: String,
    /// Each screen's first row with text, with when it came.
    titles: Vec<(u128, String)>,
    /// The text that showed, when, and the screen then.
    matched: Option<(usize, u128, Vec<String>)>,
}

impl Watched {
    fn rows(&self) -> Vec<String> {
        (0..usize::from(self.grid.rows))
            .map(|r| self.grid.row_text(r))
            .collect()
    }

    /// After a frame or update: its title, and whether it is wanted.
    fn look(&mut self, ms: u128, wanted: &[String]) {
        let rows = self.rows();
        let title = rows
            .iter()
            .map(|r| r.trim())
            .find(|r| !r.is_empty())
            .unwrap_or("")
            .to_string();
        if self.titles.last().is_none_or(|(_, t)| *t != title) && self.titles.len() < 200 {
            self.titles.push((ms, title));
        }
        if self.matched.is_none() {
            let text = rows.join("\n");
            if let Some(i) = wanted.iter().position(|w| text.contains(w.as_str())) {
                self.matched = Some((i, ms, rows));
            }
        }
    }
}

/// The `watch` command.
pub fn watch(rest: &str) -> Vec<String> {
    let words: Vec<&str> = rest.split_whitespace().collect();
    let (Some(id), Some(ms), Some(wanted)) = (
        words.first().and_then(|w| w.parse::<u32>().ok()),
        words.get(1).and_then(|w| w.parse::<u64>().ok()),
        words
            .get(2)
            .and_then(|h| hex::decode(h).ok())
            .and_then(|b| String::from_utf8(b).ok()),
    ) else {
        return vec!["error watch <id> <ms> <hex of lines>".into()];
    };
    let wanted: Vec<String> = wanted.lines().map(str::to_string).collect();
    let start = Instant::now();
    let until = start + Duration::from_millis(ms);
    // The VMM's console comes a moment after the activation.
    let (_, session) = loop {
        match client().console(id, false) {
            Ok(Ok(a)) => break a,
            Ok(Err(e)) if Instant::now() >= until => {
                return vec![format!("error refused {}", refused(&e))];
            }
            Err(e) if Instant::now() >= until => return vec![format!("error {e}")],
            _ => thread::sleep(Duration::from_millis(100)),
        }
    };
    let attached = start.elapsed().as_millis();
    let seen = Arc::new(Mutex::new(Watched::default()));
    let Ok(mut watching) = session.try_clone() else {
        return vec!["error the session".into()];
    };
    let reader = {
        let seen = seen.clone();
        thread::spawn(move || {
            loop {
                let out = watching.next(Duration::from_secs(600));
                let ms = start.elapsed().as_millis();
                let mut s = lock(&seen);
                match out {
                    Ok(ConsoleOut::Frame { frame }) => {
                        let _ = s.grid.apply(&FromSystem::Frame(frame));
                        s.frames += 1;
                    }
                    Ok(ConsoleOut::Update { update }) => {
                        let _ = s.grid.apply(&FromSystem::Update(update));
                        s.updates += 1;
                    }
                    Ok(ConsoleOut::Serial { .. }) => continue,
                    Ok(ConsoleOut::Ended { why }) => {
                        s.ended = why;
                        return;
                    }
                    Err(_) => return,
                }
                s.look(ms, &wanted);
            }
        })
    };
    while Instant::now() < until && !reader.is_finished() && lock(&seen).matched.is_none() {
        thread::sleep(Duration::from_millis(20));
    }
    session.close();
    let _ = reader.join();
    let s = lock(&seen);
    let mut lines = vec![
        format!("fact attached_ms={attached}"),
        format!("fact frames={}", s.frames),
        format!("fact updates={}", s.updates),
        format!("fact ended={}", s.ended),
    ];
    let rows = if let Some((i, at, rows)) = &s.matched {
        lines.push(format!("fact matched={i}"));
        lines.push(format!("fact matched_ms={at}"));
        rows.clone()
    } else {
        lines.push("fact matched=none".into());
        s.rows()
    };
    lines.extend(s.titles.iter().map(|(at, t)| format!("title {at} {t}")));
    lines.extend(rows.iter().map(|r| format!("line {r}")));
    lines.push("ok".into());
    lines
}

/// A second handle on the session's connection, for the reader.
fn session_clone(
    session: &mut partd::proto::ConsoleSession,
) -> io::Result<partd::proto::ConsoleSession> {
    session.try_clone()
}

struct Summed {
    bytes: u64,
    sum: u64,
}

impl Write for Summed {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.bytes += buf.len() as u64;
        self.sum += buf.iter().map(|b| u64::from(*b)).sum::<u64>();
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The `dumpread` command.
pub fn dump_read(rest: &str) -> Vec<String> {
    let words: Vec<&str> = rest.split_whitespace().collect();
    let (Some(id), Some(name)) = (
        words.first().and_then(|w| w.parse::<u32>().ok()),
        words.get(1),
    ) else {
        return vec!["error dumpread <id> <name>".into()];
    };
    let mut summed = Summed { bytes: 0, sum: 0 };
    match client().read_dump_into(id, name, &mut summed) {
        Ok(Ok(size)) if size == summed.bytes => vec![format!("ok {} {}", summed.bytes, summed.sum)],
        Ok(Ok(size)) => vec![format!("error {size} bytes said, {} read", summed.bytes)],
        Ok(Err(e)) => vec![format!("error refused {}", refused(&e))],
        Err(e) => vec![format!("error {e}")],
    }
}
