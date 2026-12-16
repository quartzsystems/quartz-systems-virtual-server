// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! The channel's lines. The harness writes one command a line; the
//! channel answers with any number of lines and then [`END`] alone.
//! An answer's line is a word and its text; file contents travel as
//! hex, so nothing in them can look like a line of the protocol.

use stgd::{Status as Storage, Unit};
use supervise::control::{HostStatus, ServiceStatus};

/// The line that ends an answer.
pub const END: &str = ".";
/// The serial port the channel is on.
pub const PORT: &str = "/dev/ttyS1";
/// While this file is there, the partitions' lines are not relayed to
/// the host's serial port: a suite that reads a screen there puts it.
pub const QUIET: &str = "/run/qsvshook.quiet";

/// The commands.
pub mod command {
    /// `ping <text>`: answers `pong <text>`, so an answer is known to
    /// be to this ping and not to an earlier one.
    pub const PING: &str = "ping";
    /// `status`: the control socket's status, a `fact` or `service` a line.
    pub const STATUS: &str = "status";
    /// `kill <service>`: `SIGKILL` to the service's process;
    /// `kill init`: `SIGTERM` to PID 1.
    pub const KILL: &str = "kill";
    /// The name PID 1 goes by in `kill`.
    pub const INIT: &str = "init";
    /// `cat <path>`: the file, as `hex`.
    pub const CAT: &str = "cat";
    /// `put <path> <hex>`: write a file atomically.
    pub const PUT: &str = "put";
    /// `ls <directory>`: a `name` a line.
    pub const LS: &str = "ls";
    /// `kmsg <text>`: the kernel log's lines that contain the text.
    pub const KMSG: &str = "kmsg";
    /// `poweroff`: the control socket's power off.
    pub const POWER_OFF: &str = "poweroff";
    /// `restart`: the control socket's restart.
    pub const RESTART: &str = "restart";
    /// `netreload`: the network service's reload.
    pub const NET_RELOAD: &str = "netreload";
    /// `post <code> <text>`: a code of the table posted through PID 1,
    /// as a service posts one.
    pub const POST: &str = "post";
    /// `statfs <path>`: `size <bytes>` and `free <bytes>` of the file
    /// system it is on.
    pub const STATFS: &str = "statfs";
    /// `storage`: the storage service's status, a `fact` or `unit` a line.
    pub const STORAGE: &str = "storage";
    /// `load <megabytes>`: write and sync a file of that size under
    /// `/data`, again and again, until `load 0`.
    pub const LOAD: &str = "load";
    /// `sum <path>`: a file's length and the sum of its bytes, which
    /// is enough to tell a file the load wrote from one that is torn.
    pub const SUM: &str = "sum";
    /// `bench <path> <mib>`: write a new file of that many MiB at
    /// `path` a MiB at a time with direct I/O, read it back the same way
    /// and remove it; `ok <write MB/s> <read MB/s>`.
    pub const BENCH: &str = "bench";
    /// `partd <hex>`: one request to the partition manager's socket,
    /// encoded as its client encodes it; the answer comes back as
    /// `hex`. The harness decodes it.
    pub const PARTD: &str = "partd";
    /// `poold <hex>`: one request to the pool service's socket, as its
    /// client encodes it; the answer comes back as `hex`.
    pub const POOLD: &str = "poold";
    /// `vswitchd <hex>`: one request to the switch service's socket, as
    /// its client encodes it; the answer comes back as `hex`.
    pub const VSWITCHD: &str = "vswitchd";
    /// `upload <name> <device>`: upload the whole of a block device of
    /// the host (a further disk QEMU gives it, holding an image) to the
    /// pool service as the image `name`, through its streamed upload.
    /// `upload <name> <device> <bytes>` stops after that many bytes and
    /// drops the connection: an upload cut off.
    pub const UPLOAD: &str = "upload";
    /// `rm <path>`: remove a file: a state file a suite has the host
    /// make again.
    pub const RM: &str = "rm";
    /// `punch <path> <offset> <bytes>`: give a file's blocks back, as a
    /// guest's discard of a thin virtual disk does.
    pub const PUNCH: &str = "punch";
    /// `partition pid <id>`: the process of the partition's VMM.
    /// `partition kill <id> <TERM|KILL|USR1|STOP|CONT>`: signal it. `partition
    /// send <id> <text>`: type a line at the partition's console.
    /// `partition control <id> <line>`: a request on the VMM's control
    /// socket, with no file; its answer.
    pub const PARTITION: &str = "partition";
    /// `threads <pid>`: the threads of a process, a `line` each: its
    /// id, state, the processor it last ran on, its user and system
    /// ticks, the processors it is allowed, its name.
    pub const THREADS: &str = "threads";
    /// `tasks`: every process of the host, a `line` each: its id,
    /// whether it is a kernel thread, the processor it last ran on,
    /// the processors it is allowed, its control group, its name.
    pub const TASKS: &str = "tasks";
    /// `curr`: what each processor runs now, by the scheduler's own
    /// account: a `line` of the processor and the process each.
    pub const CURR: &str = "curr";
    /// `as <uid> kill <pid>`: whether that user may signal the
    /// process. `as <uid> read <path>`: whether it may read the file.
    pub const AS: &str = "as";
    /// `mount <device> <directory>`: mount an xfs file system read-only.
    pub const MOUNT: &str = "mount";
    /// `umount <directory>`: unmount it.
    pub const UNMOUNT: &str = "umount";
    /// `write <path> <text>`: write the text to a file as it is, not
    /// atomically: a kernel control (`scsi_debug`'s, a SCSI device's
    /// `delete`).
    pub const WRITE: &str = "write";
    /// `debugfs`: mount debugfs at `/sys/kernel/debug`, when it is not.
    pub const DEBUGFS: &str = "debugfs";
    /// `copy <from> <skip> <to> <seek> <bytes>`: copy bytes from one
    /// file or device to another, each from an offset. Into a file,
    /// what is zero is left a hole.
    pub const COPY: &str = "copy";
    /// `scsiprobe <device>`: make the requests no guest kernel sends
    /// of a host device, through the virtio-scsi device; a `line` for
    /// each thing seen.
    pub const SCSI_PROBE: &str = "scsiprobe";
    /// `console <id> <view|take|second> <ms> [hex]`: a viewer of the
    /// partition's console through the partition manager's socket
    /// (`partition::console`); the screen as it was last shown.
    pub const CONSOLE: &str = "console";
    /// `watch <id> <ms> <hex>`: one viewer kept until the console shows
    /// one of the texts (`partition::console`): which, when, each
    /// screen's title with its time, and the screen.
    pub const WATCH: &str = "watch";
    /// `dumpread <id> <name>`: a dump through the partition manager's
    /// streamed read: `ok <bytes> <sum>`.
    pub const DUMP_READ: &str = "dumpread";
    /// `pairing`: a pairing password from the QSI host server's local
    /// socket, as Service Tools option 4 starts one, for a harness that
    /// cannot read the console: `line password <text>`, `line until
    /// <seconds>`, `line attempts <n>`, `line fingerprint <hex>`, a
    /// `line address <address:port>` each, then `ok`. Written to the
    /// channel alone, never to a log.
    pub const PAIRING: &str = "pairing";
    /// `hostdump`: a host dump asked of PID 1, as Service Tools asks
    /// one: `ok <path>` of the file it will be once taken (a harness
    /// keeps it beside a failed suite).
    pub const HOST_DUMP: &str = "hostdump";
}

/// The first words of an answer's lines.
pub mod word {
    /// A fact of the status: `fact <key>=<value>`.
    pub const FACT: &str = "fact";
    /// A service of the status: `service <name> <state> <pid> <failures>`.
    pub const SERVICE: &str = "service";
    /// A load-source unit: `unit <number>|<disk>|<serial>|<location>|<bytes>|<state>`.
    pub const UNIT: &str = "unit";
    /// File contents in hex.
    pub const HEX: &str = "hex";
    /// A directory entry.
    pub const NAME: &str = "name";
    /// A line of the kernel log.
    pub const LINE: &str = "line";
    /// The command was done.
    pub const OK: &str = "ok";
    /// The command failed, and why.
    pub const ERROR: &str = "error";
}

/// A status as the lines of an answer.
pub fn status_lines(status: &HostStatus) -> Vec<String> {
    let facts = status
        .facts
        .iter()
        .map(|(k, v)| format!("{} {k}={v}", word::FACT));
    let services = status.services.iter().map(|s| {
        format!(
            "{} {} {} {} {}",
            word::SERVICE,
            s.name,
            s.state,
            s.pid,
            s.failures
        )
    });
    facts.chain(services).collect()
}

/// The storage service's status as the lines of an answer.
pub fn storage_lines(status: &Storage) -> Vec<String> {
    let fact = |key: &str, value: &str| format!("{} {key}={value}", word::FACT);
    let mut lines = vec![
        fact("protection", &status.protection),
        fact("device", &status.device),
        fact("work", &status.work),
        fact("work_unit", &status.work_unit.to_string()),
        fact("percent", &status.percent.to_string()),
        fact("restart_needed", &status.restart_needed.to_string()),
        fact("failure", &status.failure),
        fact("choose", &status.choose.to_string()),
    ];
    lines.extend(status.units.iter().map(|u| {
        format!(
            "{} {}|{}|{}|{}|{}|{}|{}",
            word::UNIT,
            u.number,
            u.disk,
            u.serial,
            u.location,
            u.bytes,
            u.state,
            u.written
        )
    }));
    lines
}

/// The storage service's status in the lines of an answer.
pub fn parse_storage(lines: &[String]) -> Result<Storage, String> {
    let mut status = Storage::default();
    for line in lines {
        let bad = || format!("not a line of the storage status: {line}");
        match line.split_once(' ') {
            Some((word::FACT, rest)) => {
                let (key, value) = rest.split_once('=').ok_or_else(bad)?;
                match key {
                    "protection" => status.protection = value.into(),
                    "device" => status.device = value.into(),
                    "work" => status.work = value.into(),
                    "work_unit" => status.work_unit = value.parse().map_err(|_| bad())?,
                    "percent" => status.percent = value.parse().map_err(|_| bad())?,
                    "restart_needed" => status.restart_needed = value == "true",
                    "failure" => status.failure = value.into(),
                    "choose" => status.choose = value == "true",
                    _ => return Err(bad()),
                }
            }
            Some((word::UNIT, rest)) => {
                let fields: Vec<&str> = rest.split('|').collect();
                let [number, disk, serial, location, bytes, state, written] = fields.as_slice()
                else {
                    return Err(bad());
                };
                status.units.push(Unit {
                    number: number.parse().map_err(|_| bad())?,
                    disk: (*disk).to_string(),
                    serial: (*serial).to_string(),
                    location: (*location).to_string(),
                    bytes: bytes.parse().map_err(|_| bad())?,
                    state: (*state).to_string(),
                    written: written.parse().map_err(|_| bad())?,
                });
            }
            Some((word::ERROR, why)) => return Err(why.to_string()),
            _ => return Err(bad()),
        }
    }
    Ok(status)
}

/// The status in the lines of an answer.
pub fn parse_status(lines: &[String]) -> Result<HostStatus, String> {
    let mut status = HostStatus::default();
    for line in lines {
        let bad = || format!("not a line of a status: {line}");
        match line.split_once(' ') {
            Some((word::FACT, rest)) => {
                let (key, value) = rest.split_once('=').ok_or_else(bad)?;
                status.facts.push((key.to_string(), value.to_string()));
            }
            Some((word::SERVICE, rest)) => {
                let fields: Vec<&str> = rest.split(' ').collect();
                let [name, state, pid, failures] = fields.as_slice() else {
                    return Err(bad());
                };
                status.services.push(ServiceStatus {
                    name: (*name).to_string(),
                    state: (*state).to_string(),
                    pid: pid.parse().map_err(|_| bad())?,
                    failures: failures.parse().map_err(|_| bad())?,
                });
            }
            Some((word::ERROR, why)) => return Err(why.to_string()),
            _ => return Err(bad()),
        }
    }
    Ok(status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_crosses_the_channel_whole() {
        let status = HostStatus {
            facts: vec![
                ("slot".into(), "A".into()),
                (
                    "management".into(),
                    "10.0.2.15/24 on eth0, gateway 10.0.2.2".into(),
                ),
                (
                    "reference".into(),
                    "C2001090 Base ready: 2.31 s = fast".into(),
                ),
            ],
            services: vec![ServiceStatus {
                name: "netd".into(),
                state: "restarting".into(),
                pid: 0,
                failures: 3,
            }],
        };
        let lines = status_lines(&status);
        assert_eq!(lines[0], "fact slot=A");
        assert_eq!(lines[3], "service netd restarting 0 3");
        assert_eq!(parse_status(&lines), Ok(status));
        assert_eq!(
            parse_status(&["error no control socket".into()]),
            Err("no control socket".into())
        );
        assert!(parse_status(&["service netd".into()]).is_err());
    }

    #[test]
    fn the_storage_status_crosses_the_channel_whole() {
        let status = Storage {
            protection: "mirrored".into(),
            device: "/dev/ublkb0".into(),
            units: vec![Unit {
                number: 2,
                disk: String::new(),
                serial: "QSVSHD1".into(),
                location: "P0000-B00-D06-F0-U0".into(),
                bytes: 0,
                state: "Missing".into(),
                written: 1_794_478_923,
            }],
            work: "rebuilding".into(),
            work_unit: 2,
            percent: 40,
            restart_needed: true,
            failure: "unit 2: no".into(),
            choose: false,
        };
        let lines = storage_lines(&status);
        assert_eq!(
            lines[8],
            "unit 2||QSVSHD1|P0000-B00-D06-F0-U0|0|Missing|1794478923"
        );
        assert_eq!(parse_storage(&lines), Ok(status));
        assert!(parse_storage(&["unit 2".into()]).is_err());
    }
}
