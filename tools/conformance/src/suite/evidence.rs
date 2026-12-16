// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! What a failed suite leaves behind for whoever reads its run: when a
//! guest goes after one of its waits ran out, the host's dump, each
//! partition's serial log and codes, and the host's last codes with
//! their times, taken over the hooks' channel before it is killed; and
//! for every failed suite the harness machine's processor and load.
//! `<work>/evidence/<suite>/`, kept only when the suite fails (CI
//! keeps it as an artifact).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use partd::Calls as _;
use qsvshook::proto::{command, word};

use crate::qemu::session::Session;

/// The last codes of the host's history kept.
const LAST_CODES: usize = 300;
/// The most of a partition's serial log kept: its end.
const SERIAL_TAIL: usize = 512 * 1024;
/// How long a host dump may take.
const DUMP_WAIT: Duration = Duration::from_secs(90);

/// The suite `name`'s evidence directory under `work`.
pub fn dir(work: &Path, name: &str) -> PathBuf {
    work.join("evidence").join(name)
}

/// The harness machine: its processor, how many, its load.
pub fn runner() -> String {
    let cpu = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let model = cpu
        .lines()
        .find_map(|l| l.strip_prefix("model name"))
        .map_or("unknown", |m| m.trim_start_matches([' ', '\t', ':']));
    let count = cpu.lines().filter(|l| l.starts_with("processor")).count();
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mem: Vec<&str> = meminfo
        .lines()
        .filter(|l| l.starts_with("MemTotal") || l.starts_with("MemAvailable"))
        .collect();
    format!(
        "processor: {model}\nprocessors: {count}\nload: {}\n{}\n",
        load.trim(),
        mem.join("\n")
    )
}

/// One file of evidence written, or why not into `notes`.
fn put(dir: &Path, name: &str, bytes: &[u8], notes: &mut String) {
    if let Err(e) = std::fs::write(dir.join(name), bytes) {
        let _ = writeln!(notes, "{name}: {e}");
    }
}

/// The history's lines as `time code text`, the last [`LAST_CODES`].
fn codes(ndjson: &str) -> String {
    let lines: Vec<String> = ndjson
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .map(|v| {
            format!(
                "{} {} {}",
                v["time"].as_str().unwrap_or("?"),
                v["code"].as_str().unwrap_or("?"),
                v["text"].as_str().unwrap_or("")
            )
        })
        .collect();
    let from = lines.len().saturating_sub(LAST_CODES);
    lines[from..].join("\n") + "\n"
}

/// Take the evidence of the guest in `session`, whose wait `missed`
/// ran out, into `dir`. Whatever cannot be had is said in `notes.txt`.
pub fn take(session: &mut Session, dir: &Path, missed: &str) {
    let _ = std::fs::create_dir_all(dir);
    let mut notes = format!("the wait that ran out: {missed}\n");
    let at = Instant::now();
    let Ok(channel) = session.channel(Instant::now() + Duration::from_secs(10)) else {
        notes.push_str("the hooks' channel did not answer: nothing taken from the host\n");
        put(dir, "notes.txt", notes.as_bytes(), &mut String::new());
        return;
    };
    if let Ok(load) = channel.text("/proc/loadavg") {
        let _ = writeln!(notes, "the host's load: {}", load.trim());
    }
    // The host's last codes, from each file of its history, oldest first.
    let mut history = String::new();
    for name in ["refcodes.1.ndjson", "refcodes.ndjson"] {
        if let Ok(text) = channel.text(&format!("/data/log/{name}")) {
            history.push_str(&text);
        }
    }
    put(
        dir,
        "host-codes.txt",
        codes(&history).as_bytes(),
        &mut notes,
    );
    // Each partition's serial log, its end.
    for id in channel.ls("/data/log/partitions").unwrap_or_default() {
        match channel.cat(&format!("/data/log/partitions/{id}/serial.log")) {
            Ok(bytes) => {
                let from = bytes.len().saturating_sub(SERIAL_TAIL);
                put(
                    dir,
                    &format!("partition-{id}-serial.log"),
                    &bytes[from..],
                    &mut notes,
                );
            }
            Err(e) => {
                let _ = writeln!(notes, "partition {id}'s serial log: {e}");
            }
        }
    }
    take_dump(channel, dir, &mut notes);
    // Each partition's codes with their times, as the partition manager
    // keeps them.
    if let Ok(mut partd) = crate::suite::partition::manager::partd(session) {
        for p in partd.list().unwrap_or_default() {
            let Ok(Ok(posted)) = partd.history(p.id) else {
                continue;
            };
            let mut text = String::new();
            for c in &posted {
                let _ = writeln!(text, "{} {} {} ({:?})", c.time, c.code, c.text, c.source);
            }
            put(
                dir,
                &format!("partition-{}-codes.txt", p.id),
                text.as_bytes(),
                &mut notes,
            );
        }
    }
    let _ = writeln!(notes, "taken in {:.1} s", at.elapsed().as_secs_f64());
    put(dir, "notes.txt", notes.as_bytes(), &mut String::new());
}

/// A host dump, asked of PID 1 and copied out once whole.
fn take_dump(channel: &mut crate::qemu::channel::Channel, dir: &Path, notes: &mut String) {
    let path = match channel.ask(command::HOST_DUMP) {
        Ok(lines) => lines
            .iter()
            .find_map(|l| l.strip_prefix(word::OK))
            .map(|p| p.trim().to_string()),
        Err(e) => {
            let _ = writeln!(notes, "the host dump: {e}");
            return;
        }
    };
    let Some(path) = path else {
        let _ = writeln!(notes, "the host dump was refused");
        return;
    };
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path.as_str()));
    let until = Instant::now() + DUMP_WAIT;
    let mut last = None;
    while Instant::now() < until {
        let there = channel
            .ls(folder)
            .unwrap_or_default()
            .iter()
            .any(|n| n == name);
        let sum = if there { channel.sum(&path).ok() } else { None };
        if sum.is_some() && sum == last {
            match channel.cat(&path) {
                Ok(bytes) => put(dir, "host-dump.zip", &bytes, notes),
                Err(e) => {
                    let _ = writeln!(notes, "the host dump {path}: {e}");
                }
            }
            return;
        }
        last = sum;
        std::thread::sleep(Duration::from_secs(1));
    }
    let _ = writeln!(notes, "the host dump {path} was not whole in time");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_codes_are_the_last_with_their_times() {
        let mut ndjson = String::new();
        for n in 0..400 {
            let _ = writeln!(
                ndjson,
                "{{\"time\":\"2026-12-16T00:00:{n:02}Z\",\"code\":\"C6001011\",\"text\":\"n{n}\"}}"
            );
        }
        ndjson.push_str("not json\n");
        let text = codes(&ndjson);
        assert_eq!(text.lines().count(), LAST_CODES);
        assert!(text.lines().last().unwrap().ends_with("C6001011 n399"));
        assert!(runner().contains("processor"));
    }
}
