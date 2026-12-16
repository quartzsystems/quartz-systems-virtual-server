// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! QS/VS's identity over QS/400's `vrm` crate: the release, the build
//! ID, the product text, the banner, the prefixes everything named
//! after the product starts with, and the [`Appliance`] description the
//! product-neutral base crates take.

#![forbid(unsafe_code)]

pub use appliance::{Appliance, Event, LoadSourceNames};
pub use vrm::Release;

/// The release `build.rs` captured: `VERSION` (`1.0.0` is `V1R0M0`), or
/// `QSVS_RELEASE`.
pub const RELEASE: Release = vrm::release_from_env!("QSVS_");

/// The build ID: `git describe`, or `QSVS_BUILD_ID`.
pub const BUILD_ID: &str = env!("QSVS_BUILD_ID");

/// Whether the image was signed with a development key: one the build
/// made because none was given (`docs/RELEASING.md`). Such an image
/// says so at its IPL, on the status screen and in `identify`.
pub const DEVELOPMENT_KEY: bool = matches!(env!("QSVS_KEY_KIND").as_bytes(), b"development");

/// The build as an operator and a console are shown it: the build ID,
/// and that a development key signed it when one did.
pub fn build_shown() -> String {
    if DEVELOPMENT_KEY {
        format!("{BUILD_ID} (development key)")
    } else {
        BUILD_ID.to_string()
    }
}

/// The product's short name.
pub const NAME: &str = "QS/VS";

/// The product's name in a test image's manifests: it says it is one,
/// so a release image never takes it, nor it a release image's.
pub const TEST_NAME: &str = "QS/VS (test image)";

/// The product text.
pub const PRODUCT: &str = "Quartz Systems/Virtual Server";

/// Prefix of a fix identifier, `QVnnnnn`.
pub const FIX_PREFIX: &str = "QV";

/// Prefix of a message identifier.
pub const MSG_PREFIX: &str = "QVS";

/// Prefix of every environment variable QS/VS reads.
pub const ENV_PREFIX: &str = "QSVS_";

/// Prefix of QS/VS's kernel command-line keys.
pub const KEY_PREFIX: &str = "qsvs.";

/// The lower-case identifier: PID 1 is `qsvsinit`.
pub const ID: &str = "qsvs";

/// Where `QSVSDATA` is mounted.
pub const DATA_DIR: &str = "/data";

/// The run directory.
pub const RUN_DIR: &str = "/run";

/// PID 1's control socket.
pub const CONTROL_SOCKET: &str = "/run/qsvsinit.sock";

/// The QSI host server's user and group (`docs/QSISERVER.md`): no
/// partition's (those are from 23001), and no other service's.
pub const QSI_USER: u32 = 22_990;

/// The QSI host server's port.
pub const QSI_PORT: u16 = 2300;

/// Let the QSI host server reach a service's socket: it is root's and
/// the server's group's, read and write, and nobody else's. Not being
/// root (a unit test) leaves it as it is.
///
/// # Errors
/// The socket cannot be given to the group.
#[cfg(unix)]
pub fn share_with_server(socket: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if !rustix::process::geteuid().is_root() {
        return Ok(());
    }
    std::os::unix::fs::chown(socket, Some(0), Some(QSI_USER))?;
    std::fs::set_permissions(socket, std::fs::Permissions::from_mode(0o660))
}

/// Where the service binaries are in the initramfs.
pub const BIN_DIR: &str = "/qsvs/bin";
/// Where storage pools are mounted, each under its name.
pub const POOLS_DIR: &str = "/pools";

/// The argument PID 1 gives the Service Tools console to have it ask
/// which load-source unit to keep, and nothing else.
pub const KEEP_UNIT: &str = "keep-unit";

/// What a default host name starts with.
pub const HOST_PREFIX: &str = "QSVS";

/// The FAT volume label of a seed volume.
pub const SEED_LABEL: &str = "QSVSSEED";

/// Slot B's UKI on the ESP of a load-source disk.
pub const SLOT_B_PATH: &str = "EFI/QSVS/B.EFI";

/// What a QS/VS load source carries that is QS/VS's own. These are on
/// every installed disk: none may change.
pub static LOAD_SOURCE: LoadSourceNames = LoadSourceNames {
    record_type: 0x1f07_2256_9b60_4f79_a93e_f2af_75b7_2775,
    data_type: 0x5a62_035d_0a21_4e5c_8bd1_e390_8ef0_dfb9,
    data_fs_uuid: 0xfe6b_2094_8863_4006_8bcd_fadc_df20_6e94,
    esp_name: "QSVS ESP",
    record_name: "QSVS-AB",
    data_name: "QSVSDATA",
    vendor: "QSVS",
    slot_b_path: SLOT_B_PATH,
    esp_label: "QSVS ESP",
    // `QSVS`.
    esp_volume_id: 0x5153_5653,
    guid_seed: *b"QSVS",
    record_magic: *b"QSVSREC\0",
    label_magic: *b"QSVSSET\0",
    resume_magic: *b"QSVSRSM\0",
    resume_map_magic: *b"QSVSRMAP",
    intent_magic: *b"QSVSIMAP",
};

/// What a pool disk carries that is QS/VS's own. These are on every
/// disk of a storage pool: none may change.
pub static POOL_DISK: pool::PoolDiskNames = pool::PoolDiskNames {
    record_type: 0x6c1e_8a3d_57f2_4b9e_9a0c_3d4e_51b7_02f8,
    member_type: 0x2b9d_4f61_0e8c_4a73_b5d2_8f17_c6a9_e430,
    record_name: "QSVSPOOL-R",
    member_name: "QSVSPOOL",
    label_magic: *b"QSVSPOOL",
    resume_magic: *b"QSVSPRSM",
    resume_map_magic: *b"QSVSPRMP",
    intent_magic: *b"QSVSPIMP",
    ppl_magic: *b"QSVSPPPL",
    parity_state_magic: *b"QSVSPSTA",
};

/// The roles of QS/VS's network interfaces: the management interface
/// alone.
pub const INTERFACE_ROLES: &[&str] = &["management"];

/// QS/VS as the base crates see it. The caller says how an event is
/// posted and a fact noted: PID 1 does both itself, a service asks
/// PID 1.
pub const fn appliance(post: fn(&Event<'_>), note: fn(&str, &str)) -> Appliance {
    Appliance {
        id: ID,
        name: NAME,
        banner,
        data_dir: DATA_DIR,
        run_dir: RUN_DIR,
        host_prefix: HOST_PREFIX,
        seed_label: SEED_LABEL,
        interface_roles: INTERFACE_ROLES,
        load_source: &LOAD_SOURCE,
        post,
        note,
    }
}

#[cfg(target_os = "linux")]
pub mod reach;

/// The keys of the facts PID 1 keeps, as the control socket's status
/// names them.
pub mod fact {
    /// The product's name.
    pub const PRODUCT: &str = "product";
    /// The release, `V1R0M0`.
    pub const RELEASE: &str = "release";
    /// The build ID.
    pub const BUILD: &str = "build";
    /// `release` or `test`: whether the test hooks are in the image.
    pub const IMAGE: &str = "image";
    /// `release` or `development`: the kind of key that signed the image.
    pub const KEY: &str = "key";
    /// `on`, `off` or `unknown`: Secure Boot, as the firmware says.
    pub const SECURE_BOOT: &str = "secure_boot";
    /// The slot this IPL came from: `A`, `B`, `media` or `unknown`.
    pub const SLOT: &str = "slot";
    /// The A/B record, or why there is none.
    pub const RECORD: &str = "record";
    /// The host name.
    pub const HOST: &str = "host";
    /// The system serial number.
    pub const SERIAL: &str = "serial";
    /// The management address, or the reason there is none.
    pub const MANAGEMENT: &str = appliance::NOTE_MANAGEMENT;
    /// Seconds since the epoch.
    pub const TIME: &str = "time";
    /// The date and time as displayed.
    pub const DATE: &str = "date";
    /// The current reference code and its text.
    pub const REFERENCE: &str = "reference";
    /// `/data`: the device mounted there, or `memory`.
    pub const DATA: &str = "data";
    /// `yes` once every service has been ready.
    pub const READY: &str = "ready";
    /// What the KVM probe found.
    pub const KVM: &str = "kvm";
    /// Who has the serial port: noted by the Service Tools console.
    pub const SERIAL_CONSOLE: &str = "console.serial";
    /// [`SERIAL_CONSOLE`] while a session is on the serial port.
    pub const SERIAL_SESSION: &str = "session";
    /// [`SERIAL_CONSOLE`] when the port is PID 1's again.
    pub const SERIAL_IDLE: &str = "idle";
}

/// The status screen's text: PID 1 draws it, the conformance harness
/// reads it.
pub mod screen {
    /// The line before a status screen on the serial port.
    pub const BEGIN: &str = "---- status ----";
    /// The line after it.
    pub const END: &str = "---- end ----";
    /// The slot row's label.
    pub const SLOT: &str = "Slot";
    /// The host name row's label.
    pub const HOST: &str = "Host name";
    /// The management address row's label.
    pub const MANAGEMENT: &str = "Management";
    /// The date and time row's label.
    pub const DATE: &str = "Date and time";
    /// The reference code row's label.
    pub const REFERENCE: &str = "Reference";
    /// The label of a service's row.
    pub const SERVICE: &str = "Service";
    /// The last line: how the console is reached.
    pub const SIGN_ON: &str = "Press Enter to sign on to Service Tools.";

    /// One row: the label in its column, then the value.
    pub fn row(label: &str, value: &str) -> String {
        format!("{label:<14} {value}")
    }

    /// A service's row: its name in its column, then its state.
    pub fn service(name: &str, state: &str) -> String {
        row(SERVICE, &format!("{name:<10} {state}"))
    }

    use supervise::control::HostStatus;

    /// The rows of the screen: the label and the fact it shows.
    const ROWS: [(&str, &str); 5] = [
        (SLOT, super::fact::SLOT),
        (HOST, super::fact::HOST),
        (MANAGEMENT, super::fact::MANAGEMENT),
        (DATE, super::fact::DATE),
        (REFERENCE, super::fact::REFERENCE),
    ];

    /// The screen for `status`, under `banner`: the facts, a line a
    /// service, and how the console is reached.
    pub fn lines(banner: &str, status: &HostStatus) -> Vec<String> {
        let mut out = vec![banner.to_string()];
        for (label, key) in ROWS {
            let mut value = status.fact(key).unwrap_or("").to_string();
            if key == super::fact::SLOT
                && let Some(record) = status.fact(super::fact::RECORD)
            {
                value = format!("{value} ({record})");
            }
            out.push(row(label, &value));
        }
        for one in &status.services {
            let failures = match one.failures {
                0 => String::new(),
                1 => ", 1 failure".to_string(),
                n => format!(", {n} failures"),
            };
            out.push(service(&one.name, &format!("{}{failures}", one.state)));
        }
        out.push(SIGN_ON.to_string());
        out
    }
}

/// The banner for a release and a build ID: `QS/VS V1R0M0 a1b2c3d`.
pub fn banner_of(release: Release, build_id: &str) -> String {
    format!("{NAME} {release} {build_id}")
}

/// This build's banner.
pub fn banner() -> String {
    banner_of(RELEASE, BUILD_ID)
}

/// A fix identifier, `QV00001`.
pub fn fix_id(number: u32) -> String {
    format!("{FIX_PREFIX}{number:05}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use supervise::control::{HostStatus, ServiceStatus};

    #[test]
    fn the_banner_names_the_release_and_the_build() {
        let r = Release { v: 1, r: 0, m: 0 };
        assert_eq!(banner_of(r, "abc1234"), "QS/VS V1R0M0 abc1234");
        assert!(banner().starts_with("QS/VS V"));
        assert!(banner().ends_with(BUILD_ID));
    }

    #[test]
    fn the_appliance_description_is_qsvs() {
        let a = appliance(|_| {}, |_, _| {});
        assert_eq!(a.control_socket().to_str(), Some(CONTROL_SOCKET));
        assert_eq!(a.state_dir().to_str(), Some("/data/state"));
        assert_eq!(a.log_socket().to_str(), Some("/run/logd.sock"));
        assert_eq!((a.banner)(), banner());
        // A FAT label is eleven characters at most.
        assert!(a.seed_label.len() <= 11);
        assert_eq!(a.storage_file("sock").to_str(), Some("/run/qsvsstgd.sock"));
    }

    /// What is on every installed disk. A change here orphans them.
    #[test]
    fn the_load_source_s_names_are_what_installed_disks_carry() {
        let n = &LOAD_SOURCE;
        let guid = |bits: u128| {
            let h = format!("{bits:032x}");
            format!(
                "{}-{}-{}-{}-{}",
                &h[..8],
                &h[8..12],
                &h[12..16],
                &h[16..20],
                &h[20..]
            )
        };
        assert_eq!(guid(n.record_type), "1f072256-9b60-4f79-a93e-f2af75b72775");
        assert_eq!(guid(n.data_type), "5a62035d-0a21-4e5c-8bd1-e3908ef0dfb9");
        assert_eq!(guid(n.data_fs_uuid), "fe6b2094-8863-4006-8bcd-fadcdf206e94");
        assert_eq!(
            (n.esp_name, n.record_name, n.data_name),
            ("QSVS ESP", "QSVS-AB", "QSVSDATA")
        );
        assert_eq!((n.vendor, n.slot_b_path), ("QSVS", "EFI/QSVS/B.EFI"));
        assert_eq!((n.esp_label, n.esp_volume_id), ("QSVS ESP", 0x5153_5653));
        assert_eq!(&n.guid_seed, b"QSVS");
        assert_eq!(&n.record_magic, b"QSVSREC\0");
        assert_eq!(&n.label_magic, b"QSVSSET\0");
        assert_eq!(&n.resume_magic, b"QSVSRSM\0");
        assert_eq!(&n.resume_map_magic, b"QSVSRMAP");
        assert_eq!(&n.intent_magic, b"QSVSIMAP");
        assert!(n.slot_b_path.contains(n.vendor));
    }

    /// What is on every pool disk. A change here orphans them.
    #[test]
    fn a_pool_disk_s_names_are_what_its_disks_carry() {
        let n = &POOL_DISK;
        assert_eq!(n.record_type, 0x6c1e_8a3d_57f2_4b9e_9a0c_3d4e_51b7_02f8);
        assert_eq!(n.member_type, 0x2b9d_4f61_0e8c_4a73_b5d2_8f17_c6a9_e430);
        assert_eq!((n.record_name, n.member_name), ("QSVSPOOL-R", "QSVSPOOL"));
        assert_eq!(&n.label_magic, b"QSVSPOOL");
        assert_eq!(&n.resume_magic, b"QSVSPRSM");
        assert_eq!(&n.resume_map_magic, b"QSVSPRMP");
        assert_eq!(&n.intent_magic, b"QSVSPIMP");
        assert_eq!(&n.ppl_magic, b"QSVSPPPL");
        assert_eq!(&n.parity_state_magic, b"QSVSPSTA");
        assert_ne!(n.record_type, LOAD_SOURCE.record_type);
    }

    #[test]
    fn fixes_are_qv_and_five_digits() {
        assert_eq!(fix_id(1), "QV00001");
        assert_eq!(fix_id(12345), "QV12345");
    }

    #[test]
    fn the_screen_is_the_banner_five_facts_and_a_line_a_service() {
        let fact = |k: &str, v: &str| (k.to_string(), v.to_string());
        let status = HostStatus {
            facts: vec![
                fact(fact::SLOT, "A"),
                fact(fact::RECORD, "default A, nothing pending"),
                fact(fact::HOST, "QSVS123456"),
                fact(fact::MANAGEMENT, "10.0.2.15/24 on eth0, gateway 10.0.2.2"),
                fact(fact::DATE, "2026-11-12 10:22 UTC"),
                fact(fact::REFERENCE, "C2001090 Base ready"),
                fact(fact::TIME, "1794478923"),
            ],
            services: vec![
                ServiceStatus {
                    name: "logd".into(),
                    state: "ready".into(),
                    pid: 2,
                    failures: 0,
                },
                ServiceStatus {
                    name: "netd".into(),
                    state: "restarting".into(),
                    pid: 0,
                    failures: 2,
                },
            ],
        };
        assert_eq!(
            screen::lines("QS/VS V1R0M0 abc1234", &status),
            [
                "QS/VS V1R0M0 abc1234",
                "Slot           A (default A, nothing pending)",
                "Host name      QSVS123456",
                "Management     10.0.2.15/24 on eth0, gateway 10.0.2.2",
                "Date and time  2026-11-12 10:22 UTC",
                "Reference      C2001090 Base ready",
                "Service        logd       ready",
                "Service        netd       restarting, 2 failures",
                "Press Enter to sign on to Service Tools.",
            ]
        );
    }
}
