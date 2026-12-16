// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! What each service may reach of the file system and of TCP, by
//! Landlock (`docs/SECURITY.md`): entered once its socket is bound,
//! while it is one thread. A service that mounts, or whose children
//! make a root of their own, has none: the pool service, the partition
//! manager, Service Tools; nor the storage service and the update
//! service, whose reach is every block device.
//!
//! A socket is reached by its path without a right of Landlock's; a
//! socket bound in `/run` is bound before the domain is entered.

use confine::landlock::{Access, Rules};

/// The log service: its log, written; `/dev/kmsg` is open before.
#[must_use]
pub fn logd() -> Rules {
    Rules {
        paths: vec![("/data/log".into(), Access::Write)],
        ..Rules::default()
    }
}

/// The problem service: its log, written; the history, read.
#[must_use]
pub fn probd() -> Rules {
    Rules {
        paths: vec![
            ("/data/problems".into(), Access::Write),
            ("/data/log".into(), Access::Read),
        ],
        ..Rules::default()
    }
}

/// The network service: its state, the name servers' file, the
/// network's kernel settings, the clock; the interfaces read. TCP 53
/// only, for an answer too long for UDP.
#[must_use]
pub fn netd() -> Rules {
    Rules {
        paths: vec![
            ("/data/state".into(), Access::Write),
            ("/etc".into(), Access::Write),
            ("/proc/sys/net".into(), Access::Write),
            ("/proc".into(), Access::Read),
            ("/sys".into(), Access::Read),
            ("/dev/rtc0".into(), Access::Device),
        ],
        connect: vec![53],
        ..Rules::default()
    }
}

/// The switch service: its state and its ports' record, the network's
/// kernel settings, the tap device; the interfaces read. No TCP.
#[must_use]
pub fn vswitchd() -> Rules {
    Rules {
        paths: vec![
            ("/data/state".into(), Access::Write),
            ("/run/vswitchd".into(), Access::Write),
            ("/proc/sys/net".into(), Access::Write),
            ("/proc".into(), Access::Read),
            ("/sys".into(), Access::Read),
            ("/dev/net/tun".into(), Access::Device),
        ],
        ..Rules::default()
    }
}

/// The QSI host server, as its own user: its own folder and the host's
/// dumps, written; the data file system read. TCP: bind 2300, connect
/// nowhere.
#[must_use]
pub fn qsid() -> Rules {
    Rules {
        paths: vec![
            ("/data/qsi".into(), Access::Write),
            ("/data/dumps/host".into(), Access::Write),
            ("/data".into(), Access::Read),
        ],
        bind: vec![crate::QSI_PORT],
        ..Rules::default()
    }
}

/// Enter `rules`: the calling process and all it starts after.
///
/// # Errors
/// The kernel has no Landlock of the ABI needed, or refused a rule.
pub fn enter(rules: &Rules) -> std::io::Result<()> {
    confine::landlock::restrict(rules)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No service may make or remove a file in `/run` itself, nor
    /// write the root, the programs or the whole data file system.
    #[test]
    fn no_service_writes_where_another_lives() {
        for rules in [logd(), probd(), netd(), vswitchd(), qsid()] {
            for (path, access) in &rules.paths {
                assert!(path.starts_with('/'), "{path}");
                if *access == Access::Write {
                    for forbidden in ["/", "/run", "/data", "/qsvs", "/pools"] {
                        assert_ne!(path, forbidden);
                    }
                }
            }
            assert!(!rules.any_connect);
        }
        assert_eq!(qsid().bind, [crate::QSI_PORT]);
        assert!(qsid().connect.is_empty());
    }
}
