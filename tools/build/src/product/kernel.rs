// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! What QS/VS asks of its kernel: the fragment, the baked command line
//! and the symbols the final `.config` is checked for, group by group as
//! `kernel/config/qsvs.config` has them. A merge that drops one fails
//! the build.

/// The kernel configuration fragment in `kernel/config/`.
pub const FRAGMENT: &str = "qsvs.config";
/// The test image's fragment, after [`FRAGMENT`]: its tape double.
pub const TEST_FRAGMENT: &str = "qsvs-test.config";

/// The baked command line, before each UKI's own word. `loglevel=3`
/// keeps the kernel's errors (KVM's unhandled MSRs among them) off the
/// consoles Service Tools draws on; logd has them all from `/dev/kmsg`.
pub const CMDLINE: &str = "console=ttyS0,115200 console=tty0 panic=-1 quiet loglevel=3";
/// The test image's: its tape double makes no device until the test
/// hooks ask for one.
pub const TEST_CMDLINE: &str =
    "console=ttyS0,115200 console=tty0 panic=-1 quiet loglevel=3 scsi_debug.add_host=0";

/// Symbols QS/VS needs `=y`, past the pipeline's baseline.
pub const REQUIRED_Y: &[&str] = &[
    // Hypervisor.
    "VIRTUALIZATION",
    "KVM",
    "KVM_INTEL",
    "KVM_AMD",
    "EVENTFD",
    "IRQ_BYPASS_MANAGER",
    "VHOST_NET",
    "TUN",
    // Networking core.
    "NET",
    "INET",
    "IPV6",
    "UNIX",
    "PACKET",
    // Virtual Ethernet.
    "BRIDGE",
    "BRIDGE_VLAN_FILTERING",
    "VLAN_8021Q",
    "BONDING",
    // A partition port's ingress filter (Phase 6).
    "NET_SCHED",
    "NET_SCH_INGRESS",
    "NET_CLS_ACT",
    "NET_CLS_FLOWER",
    "NET_ACT_GACT",
    // Resource control.
    "CGROUPS",
    "CPUSETS",
    "CGROUP_SCHED",
    "FAIR_GROUP_SCHED",
    "CFS_BANDWIDTH",
    "MEMCG",
    "CGROUP_PIDS",
    "HUGETLBFS",
    "HUGETLB_PAGE",
    "SECCOMP",
    "SECCOMP_FILTER",
    // Partitions' processors and memory (Phase 4): a processor is a
    // core, two partitions never share one at a time, and a VMM maps
    // no more huge pages than its partition was given.
    "SCHED_SMT",
    "SCHED_CORE",
    "CGROUP_HUGETLB",
    // Storage.
    "XFS_FS",
    "BLK_DEV_UBLK",
    "IO_URING",
    "BLK_DEV_NVME",
    "SATA_AHCI",
    "SCSI",
    "BLK_DEV_SD",
    "MEGARAID_SAS",
    "SCSI_MPT3SAS",
    "SCSI_SMARTPQI",
    "SCSI_HPSA",
    "SCSI_AACRAID",
    "SCSI_MPI3MR",
    "CHR_DEV_ST",
    "CHR_DEV_SG",
    "SCSI_FC_ATTRS",
    "SCSI_QLA_FC",
    // Imports into the media library (Phase 5) from a removable volume,
    // beside the installer's drive, ISO 9660 and USB storage.
    "JOLIET",
    "EXFAT_FS",
    // The ESP and the firmware boot entries.
    "VFAT_FS",
    "NLS_CODEPAGE_437",
    "NLS_ISO8859_1",
    "EFIVAR_FS",
    // Physical NICs.
    "E1000",
    "E1000E",
    "IGB",
    "IGC",
    "IXGBE",
    "I40E",
    "ICE",
    "TIGON3",
    "BNXT",
    "MLX5_CORE",
    "MLX5_CORE_EN",
    // Pass-through, the IOMMU on at every IPL.
    "VFIO",
    "VFIO_CONTAINER",
    "VFIO_IOMMU_TYPE1",
    "VFIO_PCI",
    "KVM_VFIO",
    "INTEL_IOMMU",
    "INTEL_IOMMU_DEFAULT_ON",
    "AMD_IOMMU",
    "IRQ_REMAP",
    "X86_X2APIC",
    "IOMMU_DEFAULT_DMA_LAZY",
    // Under QEMU.
    "VIRTIO_PCI",
    "VIRTIO_BLK",
    "SCSI_VIRTIO",
    "VIRTIO_NET",
    "VIRTIO_CONSOLE",
    "HW_RANDOM",
    "HW_RANDOM_VIRTIO",
    // The Service Tools console.
    "VT",
    "VT_CONSOLE",
    "FB",
    "FRAMEBUFFER_CONSOLE",
    "DRM_SIMPLEDRM",
    "DRM_FBDEV_EMULATION",
    "SERIAL_8250",
    "SERIAL_8250_CONSOLE",
    "INPUT_EVDEV",
    "KEYBOARD_ATKBD",
    "HID",
    "USB_HID",
    // The base system: the RTC, the power button, DMI, signalfd.
    "RTC_CLASS",
    "RTC_DRV_CMOS",
    "RTC_INTF_SYSFS",
    "RTC_INTF_DEV",
    "ACPI_BUTTON",
    "DMI",
    "DMIID",
    "SIGNALFD",
    // The installer's media: ISO 9660 on a CD-ROM or a USB stick.
    "ISO9660_FS",
    "BLK_DEV_SR",
    "USB_STORAGE",
    "USB_UAS",
    // Hardening (Phase 11, docs/SECURITY.md).
    "SECURITY_DMESG_RESTRICT",
    "HARDENED_USERCOPY",
    "FORTIFY_SOURCE",
    "SLAB_FREELIST_RANDOM",
    "SLAB_FREELIST_HARDENED",
    "RANDOM_KMALLOC_CACHES",
    "LIST_HARDENED",
    "BUG_ON_DATA_CORRUPTION",
    "SCHED_STACK_END_CHECK",
    "INIT_ON_ALLOC_DEFAULT_ON",
    "RANDOMIZE_KSTACK_OFFSET_DEFAULT",
    "ZERO_CALL_USED_REGS",
    "PANIC_ON_OOPS",
    "PSTORE",
    "EFI_VARS_PSTORE",
    "SECURITY_YAMA",
    "SECURITY_LANDLOCK",
    "LEGACY_VSYSCALL_NONE",
    "STRICT_KERNEL_RWX",
    "STACKPROTECTOR_STRONG",
    "VMAP_STACK",
    "RANDOMIZE_BASE",
    "RANDOMIZE_MEMORY",
    "CPU_MITIGATIONS",
];

/// Symbols QS/VS must not have `=y`, past the baseline: every symbol
/// the fragment turns off, so one another symbol selects back on fails
/// the build.
pub const REQUIRED_N: &[&str] = &[
    // The release is the kernel's name; no tree state is appended.
    "LOCALVERSION_AUTO",
    // One compression, xz, for the whole image.
    "KERNEL_GZIP",
    "RD_GZIP",
    "RD_BZIP2",
    "RD_LZMA",
    "RD_XZ",
    "RD_LZO",
    "RD_LZ4",
    "RD_ZSTD",
    // The display is simpledrm's.
    "FB_EFI",
    // Disks keep their order from boot to boot.
    "SCSI_SCAN_ASYNC",
    // The image's bytes do not depend on where it was built.
    "IKCONFIG",
    // Nothing but the QSI server listens; no packet filter.
    "NETFILTER",
    "EXT4_FS",
    "WIRELESS",
    "WLAN",
    "CFG80211",
    "BT",
    "SOUND",
    "SND",
    "MEDIA_SUPPORT",
    // PID 1 sets the clock from the RTC; the kernel does not.
    "RTC_HCTOSYS",
    // Hardening: what a hypervisor host never uses (docs/SECURITY.md).
    // No modules exist and none is added.
    "MODULES",
    "SLAB_MERGE_DEFAULT",
    "KEXEC",
    "CRASH_DUMP",
    "HIBERNATION",
    "DEVMEM",
    "DEVPORT",
    "PROC_KCORE",
    "X86_IOPL_IOPERM",
    "IA32_EMULATION",
    "LEGACY_TIOCSTI",
    "LDISC_AUTOLOAD",
    "BINFMT_MISC",
    "KPROBES",
    "UPROBES",
    "UPROBE_EVENTS",
    "EFI_CUSTOM_SSDT_OVERLAYS",
    "MAGIC_SYSRQ",
    // x86_64_defconfig's block layer tracing selects debugfs.
    "DEBUG_FS",
    "BLK_DEV_IO_TRACE",
    "SECURITY_SELINUX",
    "USER_NS",
    "BPF_SYSCALL",
    "USERFAULTFD",
    "IPV6_SIT",
];

/// What the test image's fragment turns back on of [`REQUIRED_N`]: the
/// isolation and panic suites read debugfs. Never a release's.
pub const TEST_ON: &[&str] = &["DEBUG_FS"];

/// The test image's [`REQUIRED_N`]: the release's, less [`TEST_ON`].
pub fn test_required_n() -> &'static [&'static str] {
    static LIST: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| {
        REQUIRED_N
            .iter()
            .copied()
            .filter(|s| !TEST_ON.contains(s))
            .collect()
    });
    LIST.as_slice()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The symbols Phase 0 names (the handoff's Section 2), each of
    /// which the independent `.config` check must cover.
    const PHASE0: &[&str] = &[
        "KVM",
        "KVM_INTEL",
        "KVM_AMD",
        "VHOST_NET",
        "TUN",
        "EVENTFD",
        "IRQ_BYPASS_MANAGER",
        "BRIDGE",
        "BRIDGE_VLAN_FILTERING",
        "VLAN_8021Q",
        "BONDING",
        "CGROUPS",
        "CPUSETS",
        "CGROUP_SCHED",
        "FAIR_GROUP_SCHED",
        "CFS_BANDWIDTH",
        "MEMCG",
        "CGROUP_PIDS",
        "HUGETLBFS",
        "HUGETLB_PAGE",
        "SECCOMP",
        "SECCOMP_FILTER",
        "XFS_FS",
        "BLK_DEV_UBLK",
        "IO_URING",
        "BLK_DEV_NVME",
        "SATA_AHCI",
        "SCSI",
        "BLK_DEV_SD",
        "MEGARAID_SAS",
        "SCSI_MPT3SAS",
        "CHR_DEV_ST",
        "CHR_DEV_SG",
        "SCSI_FC_ATTRS",
        "SCSI_QLA_FC",
        "E1000E",
        "IGB",
        "IXGBE",
        "I40E",
        "ICE",
        "TIGON3",
        "BNXT",
        "MLX5_CORE",
        "MLX5_CORE_EN",
        "VFIO",
        "VFIO_PCI",
        "INTEL_IOMMU",
        "AMD_IOMMU",
        "IRQ_REMAP",
        "VIRTIO_PCI",
        "VIRTIO_BLK",
        "SCSI_VIRTIO",
        "VIRTIO_NET",
        "VIRTIO_CONSOLE",
        "HW_RANDOM_VIRTIO",
    ];

    /// What Phase 1 needs and its handoff names (docs/PHASE1.md has the
    /// reason for each). `INPUT_EVDEV`, `VLAN_8021Q`, `XFS_FS`, `VFAT_FS`
    /// and `EFIVAR_FS` were Phase 0's already.
    const PHASE1: &[&str] = &[
        "RTC_CLASS",
        "RTC_DRV_CMOS",
        "RTC_INTF_SYSFS",
        "RTC_INTF_DEV",
        "ACPI_BUTTON",
        "INPUT_EVDEV",
        "DMI",
        "DMIID",
        "SIGNALFD",
        "VLAN_8021Q",
        "XFS_FS",
        "VFAT_FS",
        "EFIVAR_FS",
        "UNIX",
    ];

    /// What Phase 2 needs (docs/PHASE2.md has the reason for each).
    /// The framebuffer, evdev, ublk and `io_uring` were Phase 0's already.
    const PHASE2: &[&str] = &[
        "ISO9660_FS",
        "BLK_DEV_SR",
        "USB_STORAGE",
        "USB_UAS",
        "BLK_DEV_UBLK",
        "IO_URING",
        "FB",
        "DRM_SIMPLEDRM",
        "DRM_FBDEV_EMULATION",
        "INPUT_EVDEV",
        "KEYBOARD_ATKBD",
        "USB_HID",
    ];

    /// What Phase 6 needs (docs/PHASE6.md has the reason for each).
    /// The bridge, VLANs, bonds, tun and vhost-net were Phase 0's.
    const PHASE6: &[&str] = &[
        "NET_SCHED",
        "NET_SCH_INGRESS",
        "NET_CLS_ACT",
        "NET_CLS_FLOWER",
        "NET_ACT_GACT",
    ];

    #[test]
    fn the_host_is_hardened_and_its_log_is_root_s() {
        for sym in [
            "SECURITY_DMESG_RESTRICT",
            "PANIC_ON_OOPS",
            "EFI_VARS_PSTORE",
            "INIT_ON_ALLOC_DEFAULT_ON",
        ] {
            assert!(REQUIRED_Y.contains(&sym), "{sym}");
        }
        for sym in [
            "MODULES",
            "DEVMEM",
            "KEXEC",
            "IA32_EMULATION",
            "USER_NS",
            "DEBUG_FS",
            "BLK_DEV_IO_TRACE",
        ] {
            assert!(REQUIRED_N.contains(&sym), "{sym}");
        }
        // The command line is the locked one (CLAUDE.md).
        assert_eq!(
            CMDLINE,
            "console=ttyS0,115200 console=tty0 panic=-1 quiet loglevel=3"
        );
    }

    #[test]
    fn the_fragment_has_512_processors() {
        let fragment = include_str!("../../../../kernel/config/qsvs.config");
        assert!(fragment.lines().any(|l| l == "CONFIG_NR_CPUS=512"));
    }

    #[test]
    fn every_phase_6_symbol_is_checked_and_netfilter_stays_off() {
        for sym in PHASE6 {
            assert!(REQUIRED_Y.contains(sym), "{sym} is not in REQUIRED_Y");
        }
        assert!(REQUIRED_N.contains(&"NETFILTER"));
    }

    #[test]
    fn every_phase_2_symbol_is_checked() {
        for sym in PHASE2 {
            assert!(REQUIRED_Y.contains(sym), "{sym} is not in REQUIRED_Y");
        }
    }

    #[test]
    fn every_phase_1_symbol_is_checked() {
        for sym in PHASE1 {
            assert!(REQUIRED_Y.contains(sym), "{sym} is not in REQUIRED_Y");
        }
        assert!(REQUIRED_N.contains(&"RTC_HCTOSYS"));
    }

    #[test]
    fn every_phase_0_symbol_is_checked() {
        for sym in PHASE0 {
            assert!(REQUIRED_Y.contains(sym), "{sym} is not in REQUIRED_Y");
        }
    }

    #[test]
    fn no_symbol_is_listed_twice_or_both_ways() {
        for (i, sym) in REQUIRED_Y.iter().enumerate() {
            assert!(!REQUIRED_Y[..i].contains(sym), "{sym} twice");
            assert!(!REQUIRED_N.contains(sym), "{sym} both ways");
        }
    }

    /// The fragment in the tree asks for every symbol the check wants,
    /// but for the ones other symbols select.
    #[test]
    fn the_fragment_sets_what_the_check_requires() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../kernel/config/qsvs.config"
        );
        let text = std::fs::read_to_string(path).unwrap();
        let selected = ["IRQ_BYPASS_MANAGER", "VFIO_IOMMU_TYPE1", "KVM_VFIO"];
        for sym in REQUIRED_Y {
            let set = text.lines().any(|l| l == format!("CONFIG_{sym}=y"));
            assert!(set || selected.contains(sym), "{sym} is not in {FRAGMENT}");
        }
        for sym in [
            "SCSI_SCAN_ASYNC",
            "IKCONFIG",
            "NETFILTER",
            "EXT4_FS",
            "RTC_HCTOSYS",
        ] {
            let unset = format!("# CONFIG_{sym} is not set");
            assert!(text.lines().any(|l| l == unset), "{sym}");
        }
    }

    /// The test image's exceptions are exactly what its fragment turns
    /// on of the release's list, and nothing else is let through.
    #[test]
    fn the_test_image_lets_through_only_what_its_fragment_turns_on() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../kernel/config/qsvs-test.config"
        );
        let text = std::fs::read_to_string(path).unwrap();
        let on: Vec<&str> = text
            .lines()
            .filter_map(|l| l.strip_prefix("CONFIG_")?.strip_suffix("=y"))
            .filter(|s| REQUIRED_N.contains(s))
            .collect();
        assert_eq!(on, TEST_ON);
        let checked = test_required_n();
        assert_eq!(checked.len(), REQUIRED_N.len() - TEST_ON.len());
        assert!(checked.contains(&"BLK_DEV_IO_TRACE") && !checked.contains(&"DEBUG_FS"));
    }

    /// Every symbol the fragments turn off is checked in the built
    /// `.config`: a default that selects one back on (as block layer
    /// tracing selects debugfs) fails the build instead of passing.
    #[test]
    fn every_symbol_turned_off_is_checked() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernel/config/");
        for fragment in [FRAGMENT, TEST_FRAGMENT] {
            let text = std::fs::read_to_string(format!("{dir}{fragment}")).unwrap();
            for line in text.lines() {
                let Some(sym) = line
                    .strip_prefix("# CONFIG_")
                    .and_then(|l| l.strip_suffix(" is not set"))
                else {
                    continue;
                };
                assert!(
                    REQUIRED_N.contains(&sym),
                    "{fragment} turns {sym} off and REQUIRED_N does not check it"
                );
            }
        }
    }
}
