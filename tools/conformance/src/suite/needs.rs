// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! What each suite needs besides the harness: the images and files a
//! job that runs it must have built or been given. `build doctor` holds
//! every CI job's suites to what that job has (`tools/build`'s
//! `host::workflows`).

use super::base::SuiteFn;
use super::{install, names, network, qsi, servicing};

/// One thing a suite needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Input {
    /// The release image's disk (`build all`, or `build release`).
    ReleaseDisk,
    /// The release image's installation ISO.
    ReleaseIso,
    /// The test image's disk (`build all --test-image`), with its UKIs
    /// and its own update image.
    TestDisk,
    /// The test image's installation ISO.
    TestIso,
    /// QS/400's guest image (`QSVS_QS400_IMAGE`).
    Qs400Image,
    /// QS/400's installation ISO (`QSVS_QS400_ISO`).
    Qs400Iso,
    /// Another release's update image (`QSVS_UPDATE_IMAGE`).
    UpdateImage,
    /// One whose definitions are of schema 2 (`QSVS_UPDATE_SCHEMA_IMAGE`).
    SchemaImage,
    /// The rotation's keys (`QSVS_UPDATE_KEY2`, `QSVS_UPDATE_KEY3`).
    RotationKeys,
    /// The Secure Boot db certificate (`QSVS_SB_CERT`).
    SbCert,
    /// `qsictl`, built.
    Qsictl,
}

/// The suites of a group.
fn of(group: &'static [(&'static str, SuiteFn)]) -> impl Iterator<Item = &'static str> {
    group.iter().map(|s| s.0)
}

/// Suites that need the release disk beside the test image's: a
/// partition's system is a copy of it, or it is the host.
const RELEASE_DISK: &[&str] = &[
    "ipl",
    "partition-boot",
    "partition-scsi",
    "partition-privilege",
    "partition-own-disks",
    "pool-full",
    "pool-vdisk-rules",
    "service-hostile",
    "service-none",
    "service-manager-restart",
    "service-auto-wait",
    "pio-hostile",
    "limits",
    "baselines",
    "secure-boot",
];

/// Suites that install a host from the test image's ISO.
const TEST_ISO: &[&str] = &[
    "partition-tools",
    "pool-tools",
    "net-switch-create",
    "net-management",
    "net-live",
    "service-tools",
    "pio-tools",
    "pio-qsi",
    "host-panic",
    "soak-day",
];

/// Suites that IPL QS/400.
const QS400_IMAGE: &[&str] = &[
    "partition-ipl-a",
    "partition-ipl-b",
    "partition-attributes",
    "partition-kill",
    "partition-power-pull",
    "partition-end",
    "partition-recorded",
    "partition-identity",
    "service-codes",
    "service-states",
    "service-delayed",
    "service-system",
    "service-panel",
    "service-console",
    "service-terminal",
    "service-dump-restart",
    "service-dumps",
    "service-manager-restart",
    "service-silent",
    "service-host-power-off",
    "service-auto-wait",
    "service-tools",
    "qsi-end-to-end",
    "qsi-families",
    "qsi-events",
    "qsi-two-consoles",
    "qsi-streams",
    "qsi-power",
    "qsi-hostile",
    "qsi-qsictl",
    "svc-update",
    "svc-update-refused",
    "pio-tape-save",
    "pio-tape-span",
    "pio-tape-volumes",
    "baselines",
    "soak-day",
];

/// Suites that install QS/400 from its ISO.
const QS400_ISO: &[&str] = &[
    "pool-install",
    "net-qs400",
    "service-install-console",
    "qsi-end-to-end",
];

/// Suites that install another release.
const UPDATE_IMAGE: &[&str] = &[
    "svc-update",
    "svc-update-rollback",
    "svc-update-refused",
    "svc-update-power",
    "svc-update-mirror",
    "svc-update-back",
    "svc-update-keys",
    "svc-tools",
    "svc-qsictl",
];

/// What the suite `name` needs.
#[must_use]
pub fn needs(name: &str) -> Vec<Input> {
    let is = |list: &[&str]| list.contains(&name);
    let mut out = Vec::new();
    if name != "ipl" {
        out.push(Input::TestDisk);
    }
    if is(RELEASE_DISK) || of(network::SUITES).any(|s| s == name) {
        out.push(Input::ReleaseDisk);
    }
    if is(&["installed-base", "soak-day"]) {
        out.push(Input::ReleaseIso);
    }
    if is(TEST_ISO)
        || of(install::SUITES).any(|s| s == name)
        || of(qsi::SUITES).any(|s| s == name)
        || of(servicing::SUITES).any(|s| s == name)
    {
        out.push(Input::TestIso);
    }
    if is(QS400_IMAGE) {
        out.push(Input::Qs400Image);
    }
    if is(QS400_ISO) {
        out.push(Input::Qs400Iso);
    }
    if is(UPDATE_IMAGE) {
        out.push(Input::UpdateImage);
    }
    if name == "svc-update-migrate" {
        out.push(Input::SchemaImage);
    }
    if name == "svc-update-keys" {
        out.push(Input::RotationKeys);
    }
    if name == "secure-boot" {
        out.push(Input::SbCert);
    }
    if is(&["qsi-qsictl", "svc-qsictl", "pio-qsi"]) {
        out.push(Input::Qsictl);
    }
    out
}

/// Every suite `test --suite` takes: the disk suites, then the ones
/// run only when named.
#[must_use]
pub fn every() -> Vec<&'static str> {
    let mut all = names();
    all.extend(of(super::soak::SUITES));
    all.extend(of(super::limits::NAMED));
    all.extend(of(super::security::RELEASE_SUITES));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every suite the lists name is one.
    #[test]
    fn the_lists_name_suites() {
        let every = every();
        for list in [RELEASE_DISK, TEST_ISO, QS400_IMAGE, QS400_ISO, UPDATE_IMAGE] {
            for name in list {
                assert!(every.contains(name), "{name} is no suite");
            }
        }
    }

    #[test]
    fn a_suite_s_needs() {
        assert_eq!(needs("ipl"), [Input::ReleaseDisk]);
        assert!(needs("svc-update-keys").contains(&Input::RotationKeys));
        assert!(needs("net-qs400").contains(&Input::ReleaseDisk));
        assert_eq!(needs("dhcp"), [Input::TestDisk]);
    }
}
