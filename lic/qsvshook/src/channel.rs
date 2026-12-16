// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! The channel: the harness's way to the control socket and the files
//! of a running host, over the second serial port. PID 1 supervises it
//! like any service.

use std::convert::Infallible;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::Duration;

use netd::control::Calls as _;
use rustix::fs::OFlags;
use rustix::process::{Pid, Signal, kill_process};
use rustix::termios::{OptionalActions, tcgetattr, tcsetattr};
use state::Store;
use supervise::control::{Calls as _, Client};

use stgd::Calls as _;

use crate::proto::{END, PORT, command, parse_status, status_lines, storage_lines, word};

/// The largest file `cat` sends.
const CAT_MAX: u64 = 1 << 20;

fn ok() -> Vec<String> {
    vec![word::OK.to_string()]
}

fn error(why: impl std::fmt::Display) -> Vec<String> {
    vec![format!("{} {why}", word::ERROR)]
}

fn done<E: std::fmt::Display>(result: Result<(), E>) -> Vec<String> {
    result.map_or_else(error, |()| ok())
}

fn control() -> Client {
    Client::new(release::CONTROL_SOCKET)
}

fn status() -> Vec<String> {
    control()
        .status()
        .map_or_else(error, |status| status_lines(&status))
}

fn kill(service: &str) -> Vec<String> {
    // PID 1 itself is asked to shut down, as an operator's `kill` asks.
    if service == command::INIT {
        return done(kill_process(Pid::INIT, Signal::TERM));
    }
    let status = match parse_status(&status()) {
        Ok(status) => status,
        Err(e) => return error(e),
    };
    let pid = status
        .service(service)
        .and_then(|s| i32::try_from(s.pid).ok())
        .and_then(Pid::from_raw);
    match pid {
        Some(pid) => done(kill_process(pid, Signal::KILL)),
        None => error(format!("{service} has no process")),
    }
}

fn cat(path: &str) -> Vec<String> {
    match fs::metadata(path) {
        Ok(meta) if meta.len() > CAT_MAX => error(format!("{path}: {} bytes", meta.len())),
        Ok(_) => fs::read(path).map_or_else(
            |e| error(format!("{path}: {e}")),
            |bytes| vec![format!("{} {}", word::HEX, hex::encode(bytes))],
        ),
        Err(e) => error(format!("{path}: {e}")),
    }
}

fn put(rest: &str) -> Vec<String> {
    let Some((path, contents)) = rest.split_once(' ') else {
        return error("put <path> <hex>");
    };
    match hex::decode(contents) {
        Ok(bytes) => done(state::atomic_write(Path::new(path), &bytes)),
        Err(e) => error(e),
    }
}

fn ls(dir: &str) -> Vec<String> {
    match fs::read_dir(dir) {
        Ok(entries) => {
            let mut names: Vec<String> = entries
                .flatten()
                .map(|e| format!("{} {}", word::NAME, e.file_name().to_string_lossy()))
                .collect();
            names.sort();
            names
        }
        Err(e) => error(format!("{dir}: {e}")),
    }
}

/// The kernel log's lines that contain `text`, read from its start.
fn kmsg(text: &str) -> Vec<String> {
    let flags = i32::try_from(OFlags::NONBLOCK.bits()).unwrap_or(0);
    let opened = OpenOptions::new()
        .read(true)
        .custom_flags(flags)
        .open("/dev/kmsg");
    let mut log = match opened {
        Ok(log) => log,
        Err(e) => return error(e),
    };
    let mut lines = Vec::new();
    let mut buf = vec![0u8; 8192];
    loop {
        match log.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let record = String::from_utf8_lossy(&buf[..n]);
                let said = record.split_once(';').map_or("", |(_, rest)| rest);
                let said = said.lines().next().unwrap_or("");
                if said.contains(text) {
                    lines.push(format!("{} {said}", word::LINE));
                }
            }
            // Records overwritten before they were read.
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => {}
            Err(_) => break,
        }
    }
    lines
}

fn storage() -> Vec<String> {
    stgd::Client::of(&release::appliance(|_| {}, |_, _| {}))
        .status()
        .map_or_else(error, |status| storage_lines(&status))
}

/// Megabytes the load writes each turn; 0 stops it.
static LOAD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Where the load writes.
const LOAD_DIR: &str = "/data/load";

/// Write files under `/data` for as long as [`LOAD`] says, each one
/// whole and synced before the next: `file-<n>` holds the byte `n`
/// over and over, so what a later read finds can be checked.
fn load_writer() {
    use std::sync::atomic::Ordering;
    let _ = fs::create_dir_all(LOAD_DIR);
    let mut n: u64 = 0;
    loop {
        let megabytes = LOAD.load(Ordering::Relaxed);
        if megabytes == 0 {
            return;
        }
        n += 1;
        let path = format!("{LOAD_DIR}/file-{n}");
        let chunk = vec![u8::try_from(n % 251).unwrap_or(0); 1 << 20];
        let written = File::create(&path).and_then(|mut f| {
            for _ in 0..megabytes {
                f.write_all(&chunk)?;
            }
            f.sync_all()
        });
        // The name of each file that is whole goes to a list, synced too.
        if written.is_ok() {
            let _ = OpenOptions::new()
                .create(true)
                .append(true)
                .open(format!("{LOAD_DIR}/done"))
                .and_then(|mut f| {
                    writeln!(f, "{n} {megabytes}")?;
                    f.sync_all()
                });
        }
        // Old files go, so the disk does not fill.
        if n > 4 {
            let _ = fs::remove_file(format!("{LOAD_DIR}/file-{}", n - 4));
        }
    }
}

fn load(megabytes: &str) -> Vec<String> {
    use std::sync::atomic::Ordering;
    let Ok(megabytes) = megabytes.trim().parse::<u64>() else {
        return error("load <megabytes>");
    };
    let before = LOAD.swap(megabytes, Ordering::Relaxed);
    if before == 0 && megabytes > 0 {
        std::thread::spawn(load_writer);
    }
    ok()
}

/// A file's length and the sum of its bytes.
fn sum(path: &str) -> Vec<String> {
    // A piece at a time: a dump is larger than the host's memory.
    let summed = (|| -> std::io::Result<(u64, u64)> {
        use std::io::Read;
        let mut file = fs::File::open(path)?;
        let mut piece = vec![0u8; 1 << 20];
        let (mut bytes, mut sum) = (0u64, 0u64);
        loop {
            let n = file.read(&mut piece)?;
            if n == 0 {
                return Ok((bytes, sum));
            }
            bytes += n as u64;
            sum += piece[..n].iter().map(|b| u64::from(*b)).sum::<u64>();
        }
    })();
    match summed {
        Ok((bytes, sum)) => vec![format!("{} {bytes} {sum}", word::OK)],
        Err(e) => error(format!("{path}: {e}")),
    }
}

/// Write and read back a file with direct I/O: its rates in MB/s.
fn bench(rest: &str) -> Vec<String> {
    let words: Vec<&str> = rest.split_whitespace().collect();
    let (Some(path), Some(mib)) = (
        words.first(),
        words.get(1).and_then(|m| m.parse::<u32>().ok()),
    ) else {
        return error("bench <path> <mib>");
    };
    let measured = (|| -> io::Result<(f64, f64)> {
        const PIECE: usize = 1 << 20;
        // Direct I/O wants the buffer on a page: a piece of a larger one.
        let mut buffer = vec![0u8; PIECE + 4096];
        let at = buffer.as_ptr().align_offset(4096);
        let piece = &mut buffer[at..at + PIECE];
        for (i, b) in piece.iter_mut().enumerate() {
            *b = u8::try_from(i % 251).unwrap_or(0);
        }
        let rate = |secs: f64| f64::from(mib) * 1.048_576 / secs.max(1e-9);
        {
            let started = std::time::Instant::now();
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .custom_flags(libc_direct())
                .open(path)?;
            for _ in 0..mib {
                file.write_all(piece)?;
            }
            file.sync_all()?;
            let wrote = rate(started.elapsed().as_secs_f64());
            drop(file);
            let started = std::time::Instant::now();
            let mut file = OpenOptions::new()
                .read(true)
                .custom_flags(libc_direct())
                .open(path)?;
            for _ in 0..mib {
                file.read_exact(piece)?;
            }
            let read = rate(started.elapsed().as_secs_f64());
            fs::remove_file(path)?;
            Ok((wrote, read))
        }
    })();
    match measured {
        Ok((wrote, read)) => vec![format!("{} {wrote:.1} {read:.1}", word::OK)],
        Err(e) => error(format!("{path}: {e}")),
    }
}

/// `O_DIRECT`, as the open flags take it.
fn libc_direct() -> i32 {
    i32::try_from(OFlags::DIRECT.bits()).unwrap_or(0)
}

/// One request to the partition manager, as the harness encoded it.
fn partd_request(rest: &str) -> Vec<String> {
    let Ok(request) = hex::decode(rest.trim()) else {
        return error("partd <hex>");
    };
    crate::partition::relay::client()
        .exchange(&request)
        .map_or_else(error, |answer| {
            vec![format!("{} {}", word::HEX, hex::encode(answer))]
        })
}

/// One request to the pool service, as the harness encoded it.
fn poold_request(rest: &str) -> Vec<String> {
    let Ok(request) = hex::decode(rest.trim()) else {
        return error("poold <hex>");
    };
    poold::proto::Client::new(poold::proto::socket(release::RUN_DIR))
        .exchange(&request)
        .map_or_else(error, |answer| {
            vec![format!("{} {}", word::HEX, hex::encode(answer))]
        })
}

/// One request to the switch service, as the harness encoded it.
fn vswitchd_request(rest: &str) -> Vec<String> {
    let Ok(request) = hex::decode(rest.trim()) else {
        return error("vswitchd <hex>");
    };
    vswitchd::proto::Client::new(vswitchd::proto::socket(release::RUN_DIR))
        .exchange(&request)
        .map_or_else(error, |answer| {
            vec![format!("{} {}", word::HEX, hex::encode(answer))]
        })
}

/// Upload a block device of the host as an image, whole or cut off.
fn upload(rest: &str) -> Vec<String> {
    use std::io::Read;
    let words: Vec<&str> = rest.split_whitespace().collect();
    let (Some(name), Some(device)) = (words.first(), words.get(1)) else {
        return error("upload <name> <device> [<bytes>]");
    };
    let node = format!("/dev/{device}");
    let Ok(mut file) = std::fs::File::open(&node) else {
        return error(format!("{node}: cannot be opened"));
    };
    let size = loadsource::disks::disk_bytes(device);
    let client = poold::proto::Client::new(poold::proto::socket(release::RUN_DIR));
    if let Some(cut) = words.get(2).and_then(|b| b.parse::<u64>().ok()) {
        // Said to be the whole size, then cut off: the service must
        // keep nothing of it.
        let mut part = (&mut file).take(cut);
        let mut stream =
            match std::os::unix::net::UnixStream::connect(poold::proto::socket(release::RUN_DIR)) {
                Ok(s) => s,
                Err(e) => return error(e),
            };
        let request = poold::proto::Request::Upload {
            name: (*name).to_string(),
            bytes: size,
        };
        let sent = ipc::frame::write_frame(&mut stream, &ipc::encode(&request))
            .map_err(|e| e.to_string())
            .and_then(|()| {
                ipc::frame::read_frame_max(&mut stream, poold::proto::MAX_FRAME)
                    .map_err(|e| e.to_string())
            })
            .and_then(|_| std::io::copy(&mut part, &mut stream).map_err(|e| e.to_string()));
        return match sent {
            Ok(n) => vec![format!("{} cut after {n}", word::OK)],
            Err(e) => error(e),
        };
    }
    match client.upload_from(name, size, &mut file) {
        Ok(Ok(image)) => vec![format!(
            "{} {} {} {}",
            word::OK,
            image.name,
            image.label,
            image.bytes
        )],
        Ok(Err(refused)) => error(
            refused
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; "),
        ),
        Err(e) => error(e),
    }
}

/// Punch a hole in a file, its size kept.
fn punch(rest: &str) -> Vec<String> {
    use rustix::fs::{FallocateFlags, fallocate};
    let words: Vec<&str> = rest.split_whitespace().collect();
    let [path, offset, bytes] = words.as_slice() else {
        return error("punch <path> <offset> <bytes>");
    };
    let (Ok(offset), Ok(bytes)) = (offset.parse::<u64>(), bytes.parse::<u64>()) else {
        return error("punch <path> <offset> <bytes>");
    };
    let done = OpenOptions::new()
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())
        .and_then(|f| {
            fallocate(
                &f,
                FallocateFlags::PUNCH_HOLE | FallocateFlags::KEEP_SIZE,
                offset,
                bytes,
            )
            .map_err(|e| e.to_string())
        });
    match done {
        Ok(()) => vec![word::OK.to_string()],
        Err(e) => error(format!("{path}: {e}")),
    }
}

/// The partition hook's commands: what the harness does to a VMM
/// that no request to the partition manager does.
fn partition(rest: &str) -> Vec<String> {
    use crate::partition::relay;
    use partd::Calls as _;
    let mut words = rest.splitn(3, ' ');
    let (verb, id) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    let argument = words.next().unwrap_or("");
    let Ok(id) = id.parse::<u32>() else {
        return error("partition pid|kill|send|control <id> ...");
    };
    let pid = || -> Option<Pid> {
        let all = relay::client().list().ok()?;
        let pid = all.iter().find(|p| p.id == id)?.pid;
        Pid::from_raw(i32::try_from(pid).ok()?)
    };
    match verb {
        "pid" => pid().map_or_else(
            || error("the partition has no VMM"),
            |pid| vec![format!("{} {}", word::OK, pid.as_raw_nonzero())],
        ),
        "kill" => {
            let signal = match argument {
                "TERM" => Signal::TERM,
                "KILL" => Signal::KILL,
                // Has `qsvmm` say what state its processors are in.
                "USR1" => Signal::USR1,
                // The whole VMM stopped and let go on: a system that
                // does nothing, its service daemon too.
                "STOP" => Signal::STOP,
                "CONT" => Signal::CONT,
                other => {
                    return error(format!(
                        "partition kill <id> TERM|KILL|USR1|STOP|CONT, not {other}"
                    ));
                }
            };
            match pid() {
                Some(pid) => done(kill_process(pid, signal)),
                None => error("the partition has no VMM"),
            }
        }
        "send" => done(
            std::os::unix::net::UnixStream::connect(relay::console_socket(id))
                .and_then(|mut console| console.write_all(format!("{argument}\n").as_bytes())),
        ),
        "control" => {
            let path = relay::console_socket(id).with_file_name("control.sock");
            let answer = std::os::unix::net::UnixStream::connect(path).and_then(|mut s| {
                // The byte that carries no descriptor, then the line.
                s.write_all(&[0])?;
                s.write_all(format!("{argument}\n").as_bytes())?;
                s.set_read_timeout(Some(std::time::Duration::from_secs(30)))?;
                let mut out = String::new();
                let _ = std::io::Read::read_to_string(&mut s, &mut out);
                Ok(out)
            });
            match answer {
                Ok(text) => vec![format!("{} {}", word::OK, text.trim())],
                Err(e) => error(e),
            }
        }
        other => error(format!("partition pid|kill|send|control, not {other}")),
    }
}

/// Mount the xfs file system on a device read-only: a guest's, to see
/// from the host what the guest wrote.
/// Write `text` to the file at `path` as it is.
fn write_file(rest: &str) -> Vec<String> {
    let Some((path, text)) = rest.split_once(' ') else {
        return error("write <path> <text>");
    };
    done(fs::write(path, text))
}

/// debugfs at `/sys/kernel/debug`.
fn debugfs() -> Vec<String> {
    use rustix::mount::{MountFlags, mount};
    let at = "/sys/kernel/debug";
    if Path::new(at).join("iommu").exists() {
        return done(Ok::<(), std::io::Error>(()));
    }
    done(mount("debugfs", at, "debugfs", MountFlags::empty(), None))
}

fn mount_ro(rest: &str) -> Vec<String> {
    use rustix::mount::{MountFlags, mount};
    let Some((device, directory)) = rest.split_once(' ') else {
        return error("mount <device> <directory>");
    };
    if let Err(e) = fs::create_dir_all(directory) {
        return error(e);
    }
    let flags = MountFlags::RDONLY | MountFlags::NOSUID | MountFlags::NODEV | MountFlags::NOEXEC;
    // A guest's file system may have the identifier of the host's own:
    // both come from one build.
    done(mount(device, directory, "xfs", flags, Some(c"nouuid")))
}

/// Copy bytes between files and devices: a megabyte at a time, and
/// into a file a megabyte of zeros is left a hole.
fn copy(rest: &str) -> Vec<String> {
    use std::os::unix::fs::FileExt;
    let words: Vec<&str> = rest.split(' ').collect();
    let [from, skip, to, seek, bytes] = words.as_slice() else {
        return error("copy <from> <skip> <to> <seek> <bytes>");
    };
    let (Ok(skip), Ok(seek), Ok(bytes)) = (
        skip.parse::<u64>(),
        seek.parse::<u64>(),
        bytes.parse::<u64>(),
    ) else {
        return error("copy <from> <skip> <to> <seek> <bytes>");
    };
    let run = || -> io::Result<u64> {
        let source = File::open(from)?;
        let target = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(to)?;
        let holes = target.metadata()?.file_type().is_file();
        if holes && target.metadata()?.len() < seek + bytes {
            target.set_len(seek + bytes)?;
        }
        let mut chunk = vec![0u8; 1 << 20];
        let (mut at, mut written) = (0u64, 0u64);
        while at < bytes {
            let n = usize::try_from((bytes - at).min(1 << 20)).unwrap_or(1 << 20);
            source.read_exact_at(&mut chunk[..n], skip + at)?;
            if holes {
                // Into a file, a page of zeros is left a hole: what was
                // never written takes no room, as in a thin disk. The
                // pages between holes go in one write.
                let data = &chunk[..n];
                let mut run: Option<usize> = None;
                let mut off = 0usize;
                while off <= n {
                    let page = &data[off..(off + 4096).min(n)];
                    let zero = off == n || page.iter().all(|b| *b == 0);
                    match (run, zero) {
                        (None, false) => run = Some(off),
                        (Some(from), true) => {
                            target.write_all_at(&data[from..off], seek + at + from as u64)?;
                            written += (off - from) as u64;
                            run = None;
                        }
                        _ => {}
                    }
                    off += 4096.min(n - off).max(1);
                }
            } else {
                target.write_all_at(&chunk[..n], seek + at)?;
                written += n as u64;
            }
            at += n as u64;
        }
        target.sync_all()?;
        Ok(written)
    };
    match run() {
        Ok(written) => vec![format!("{} {written}", word::OK)],
        Err(e) => error(e),
    }
}

fn scsi_probe(rest: &str) -> Vec<String> {
    use crate::partition::probe;
    let words: Vec<&str> = rest.split_whitespace().collect();
    let done = match words.as_slice() {
        ["optical", first, second] => probe::optical(Path::new(first), Path::new(second)),
        ["tape", volume] => probe::tape(Path::new(volume)),
        [device] => probe::probe(Path::new(device)),
        _ => Err("scsiprobe <device> | optical <image> <image> | tape <volume>".into()),
    };
    match done {
        Ok(lines) => lines
            .into_iter()
            .map(|line| format!("{} {line}", word::LINE))
            .chain(ok())
            .collect(),
        Err(e) => error(e),
    }
}

/// A field of a `/proc/<pid>/status`.
fn status_field<'t>(status: &'t str, name: &str) -> &'t str {
    status
        .lines()
        .find_map(|l| l.strip_prefix(name)?.strip_prefix(':'))
        .map_or("", str::trim)
}

/// The state and the processor last run on, from a task's `stat`: the
/// first and the thirty-seventh field after the name, and its user and
/// system ticks, the twelfth and thirteenth.
fn stat_fields(stat: &str) -> (String, String, u64) {
    let rest: Vec<&str> = stat
        .rsplit(')')
        .next()
        .unwrap_or("")
        .split_ascii_whitespace()
        .collect();
    let field = |i: usize| rest.get(i).copied().unwrap_or("?").to_string();
    let ticks = |i: usize| rest.get(i).and_then(|t| t.parse::<u64>().ok()).unwrap_or(0);
    (field(0), field(36), ticks(11) + ticks(12))
}

/// The threads of a process: `line <tid> <state> <processor> <ticks>
/// <allowed> <name>` for each.
fn threads(rest: &str) -> Vec<String> {
    let dir = format!("/proc/{}/task", rest.trim());
    let Ok(entries) = fs::read_dir(&dir) else {
        return error(format!("{dir}: no such process"));
    };
    let mut lines = Vec::new();
    for entry in entries.flatten() {
        let tid = entry.file_name().to_string_lossy().into_owned();
        let status = fs::read_to_string(entry.path().join("status")).unwrap_or_default();
        let stat = fs::read_to_string(entry.path().join("stat")).unwrap_or_default();
        let (state, processor, ticks) = stat_fields(&stat);
        lines.push(format!(
            "{} {tid} {state} {processor} {ticks} {} {}",
            word::LINE,
            status_field(&status, "Cpus_allowed_list"),
            status_field(&status, "Name"),
        ));
    }
    lines.extend(ok());
    lines
}

/// Every process of the host: `line <pid> <kthread> <processor>
/// <allowed> <cgroup> <name>` for each.
fn tasks() -> Vec<String> {
    let mut lines = Vec::new();
    for entry in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let pid = entry.file_name().to_string_lossy().into_owned();
        if !pid.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Ok(status) = fs::read_to_string(entry.path().join("status")) else {
            continue;
        };
        let stat = fs::read_to_string(entry.path().join("stat")).unwrap_or_default();
        let cgroup = fs::read_to_string(entry.path().join("cgroup")).unwrap_or_default();
        let (_, processor, _) = stat_fields(&stat);
        lines.push(format!(
            "{} {pid} {} {processor} {} {} {}",
            word::LINE,
            u8::from(status_field(&status, "Kthread") == "1"),
            status_field(&status, "Cpus_allowed_list"),
            cgroup.trim().rsplit("::").next().unwrap_or("?"),
            status_field(&status, "Name"),
        ));
    }
    lines.extend(ok());
    lines
}

/// What each processor is running now, by the scheduler's own account
/// in debugfs: `line <cpu> <pid>` for each.
fn curr() -> Vec<String> {
    use rustix::mount::{MountFlags, mount};
    const DEBUG: &str = "/sys/kernel/debug";
    let file = Path::new(DEBUG).join("sched/debug");
    if !file.exists() {
        let _ = mount("debugfs", DEBUG, "debugfs", MountFlags::empty(), None);
    }
    let Ok(text) = fs::read_to_string(&file) else {
        return error(format!("{}: not there", file.display()));
    };
    let mut lines = Vec::new();
    let mut cpu = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("cpu#") {
            cpu = rest
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .map(str::to_string);
        } else if let Some((key, value)) = line.split_once(':')
            && key.trim() == ".curr->pid"
            && let Some(cpu) = cpu.take()
        {
            lines.push(format!("{} {cpu} {}", word::LINE, value.trim()));
        }
    }
    lines.extend(ok());
    lines
}

/// `as <uid> kill <pid>` and `as <uid> read <path>`: whether the user
/// may signal the process, or read the file. A process of that user
/// tries it: this binary, started as the user, with `try`.
fn as_user(rest: &str) -> Vec<String> {
    use std::os::unix::process::CommandExt;
    let mut words = rest.splitn(3, ' ');
    let (uid, verb, what) = (
        words.next().unwrap_or(""),
        words.next().unwrap_or(""),
        words.next().unwrap_or(""),
    );
    let Ok(uid) = uid.parse::<u32>() else {
        return error("as <uid> kill|read <what>");
    };
    let tried = std::process::Command::new("/proc/self/exe")
        .args([crate::TRY, verb, what])
        .uid(uid)
        .gid(uid)
        .output();
    match tried {
        Ok(output) => {
            let said = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if output.status.success() {
                ok()
            } else {
                error(said)
            }
        }
        Err(e) => error(e),
    }
}

/// `qsvshook try kill <pid>` and `qsvshook try read <path>`: try it as
/// whoever this process is, say why not, and exit 0 when it could.
pub fn try_it(verb: &str, what: &str) -> i32 {
    let result: Result<(), String> = match verb {
        "kill" => what
            .parse::<i32>()
            .ok()
            .and_then(Pid::from_raw)
            .ok_or_else(|| "no process".to_string())
            .and_then(|pid| rustix::process::test_kill_process(pid).map_err(|e| e.to_string())),
        "read" => File::open(what)
            .and_then(|mut file| file.read(&mut [0u8; 1]))
            .map(|_| ())
            .map_err(|e| e.to_string()),
        other => Err(format!("try kill|read, not {other}")),
    };
    match result {
        Ok(()) => 0,
        Err(why) => {
            println!("{why}");
            1
        }
    }
}

/// A pairing password started at the QSI host server, with what a
/// console pins of the host.
fn pairing() -> Vec<String> {
    use qsilocal::Calls as _;
    let socket = std::path::Path::new(release::RUN_DIR).join(qsilocal::SOCKET_FILE);
    let mut client = qsilocal::Client::new(socket);
    let password = match client.start_pairing() {
        Ok(Ok(p)) => p,
        Ok(Err(why)) => return error(why),
        Err(e) => return error(format!("the QSI server: {e}")),
    };
    let interface = match client.interface() {
        Ok(i) => i,
        Err(e) => return error(format!("the QSI server: {e}")),
    };
    let mut lines = vec![
        format!("{} password {}", word::LINE, password.text),
        format!("{} until {}", word::LINE, password.until),
        format!("{} attempts {}", word::LINE, password.attempts),
        format!("{} fingerprint {}", word::LINE, interface.fingerprint),
    ];
    lines.extend(
        interface
            .addresses
            .iter()
            .map(|a| format!("{} address {a}", word::LINE)),
    );
    lines.push(word::OK.to_string());
    lines
}

/// The answer to one command line.
fn answer(line: &str) -> Vec<String> {
    let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
    match name {
        command::PING => vec![format!("pong {rest}").trim_end().to_string()],
        command::STATUS => status(),
        command::KILL => kill(rest),
        command::CAT => cat(rest),
        command::PUT => put(rest),
        command::LS => ls(rest),
        command::KMSG => kmsg(rest),
        command::STORAGE => storage(),
        command::LOAD => load(rest),
        command::SUM => sum(rest),
        command::BENCH => bench(rest),
        command::PARTD => partd_request(rest),
        command::POOLD => poold_request(rest),
        command::VSWITCHD => vswitchd_request(rest),
        command::UPLOAD => upload(rest),
        command::PUNCH => punch(rest),
        command::RM => match std::fs::remove_file(rest.trim()) {
            Ok(()) => vec![word::OK.to_string()],
            Err(e) => error(format!("{rest}: {e}")),
        },
        command::THREADS => threads(rest),
        command::TASKS => tasks(),
        command::CURR => curr(),
        command::AS => as_user(rest),
        command::PARTITION => partition(rest),
        command::MOUNT => mount_ro(rest),
        command::WRITE => write_file(rest),
        command::DEBUGFS => debugfs(),
        command::UNMOUNT => done(rustix::mount::unmount(
            rest,
            rustix::mount::UnmountFlags::empty(),
        )),
        command::SCSI_PROBE => scsi_probe(rest),
        command::CONSOLE => crate::partition::console::console(rest),
        command::WATCH => crate::partition::console::watch(rest),
        command::DUMP_READ => crate::partition::console::dump_read(rest),
        command::PAIRING => pairing(),
        command::HOST_DUMP => match control().take_dump("the harness".into()) {
            Ok(Ok(name)) => vec![format!(
                "{} {}/dumps/host/{name}",
                word::OK,
                release::DATA_DIR
            )],
            Ok(Err(why)) => error(why),
            Err(e) => error(e),
        },
        command::COPY => copy(rest),
        command::POWER_OFF => done(control().power_off()),
        command::RESTART => done(control().restart()),
        command::STATFS => match rustix::fs::statvfs(rest.trim()) {
            Ok(s) => {
                let block = s.f_frsize;
                vec![
                    format!("size {}", s.f_blocks.saturating_mul(block)),
                    format!("free {}", s.f_bavail.saturating_mul(block)),
                    word::OK.to_string(),
                ]
            }
            Err(e) => error(e),
        },
        command::POST => {
            let (code, text) = rest.split_once(' ').unwrap_or((rest, ""));
            done(control().post(code.trim().to_string(), text.to_string()))
        }
        command::NET_RELOAD => {
            let socket = release::appliance(|_| {}, |_, _| {}).net_socket();
            match netd::control::Client::new(socket).reload() {
                Ok(result) => done(result),
                Err(e) => error(e),
            }
        }
        other => error(format!("no command `{other}`")),
    }
}

/// The serial port as bytes: no echo, no line editing, no translation.
fn raw(port: &File) {
    if let Ok(mut settings) = tcgetattr(port) {
        settings.make_raw();
        let _ = tcsetattr(port, OptionalActions::Now, &settings);
    }
}

/// Run the channel. Says it is ready once the port is open.
pub fn run() -> io::Result<Infallible> {
    let port = OpenOptions::new().read(true).write(true).open(PORT)?;
    raw(&port);
    if crate::on(crate::CHURN) {
        std::thread::spawn(|| {
            let appliance = release::appliance(|_| {}, |_, _| {});
            crate::churn::run(&Store::at(appliance.state_dir()))
        });
    }
    if crate::on(crate::WRITERS) {
        crate::writers::start();
    }
    supervise::ready::signal()?;
    let mut reader = BufReader::new(port.try_clone()?);
    let mut port = port;
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }
        let command = line.trim();
        if command.is_empty() {
            continue;
        }
        let mut out = answer(command).join("\n");
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(END);
        out.push('\n');
        port.write_all(out.as_bytes())?;
        port.flush()?;
    }
}
