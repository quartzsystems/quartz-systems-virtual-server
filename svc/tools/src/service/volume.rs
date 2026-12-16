// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! A removable volume of the host, for a host no management console
//! manages: `base/panels`' volume, mounted by Service Tools itself,
//! which may mount (`docs/SECURITY.md`), under its own folder of `/run`;
//! the host's load-source disks are never one.

use panels::volume::Direct;

/// Where a volume is mounted.
const AT: &str = "/run/qsvstools/volume";

/// The host's own disks: its load-source disks, by kernel name.
fn own() -> Vec<String> {
    loadsource::disks::load_sources(&release::LOAD_SOURCE)
        .into_iter()
        .map(|s| s.disk)
        .collect()
}

/// The host's mounter.
pub fn mounter() -> Direct {
    Direct {
        at: AT.into(),
        own,
        machine: "host",
    }
}
