// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! A removable volume of the machine, for its service panels: found by
//! its kernel name (`sdb1`), never one of the machine's own disks;
//! mounted read-only to read an update image from, or to write a dump
//! to; its files listed; a file copied from it or to it; released when
//! the panel is done with it.
//!
//! The panels never mount: they ask a [`Mounter`] they are handed. A
//! service confined so that it cannot mount (Landlock takes `mount(2)`
//! from it) hands them one that asks a helper that can; a service that
//! may mount hands them [`Direct`], which is also what such a helper
//! runs. Either way the rules are [`Direct`]'s: a kernel name only, no
//! disk of the machine's own, each file system tried in turn, read-only
//! to read, and never device files, set-user-ID or execution.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// What mounts and releases a volume for the panels.
pub trait Mounter {
    /// Mount the device of kernel name `device`, to write when `write`:
    /// where it is mounted.
    ///
    /// # Errors
    /// It is no removable volume of the machine, or it holds none that
    /// mounts; the text is a panel's line.
    fn mount(&mut self, device: &str, write: bool) -> Result<PathBuf, String>;
    /// Release the volume mounted at `at`: written out and unmounted.
    fn release(&mut self, at: &Path);
}

/// A volume mounted for a panel: released when dropped.
pub struct Volume<'m> {
    at: PathBuf,
    write: bool,
    mounter: &'m mut dyn Mounter,
}

impl std::fmt::Debug for Volume<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Volume")
            .field("at", &self.at)
            .field("write", &self.write)
            .finish_non_exhaustive()
    }
}

/// The most bytes a file copied from or to a volume may have.
pub const MAX_FILE: u64 = 64 << 30;

impl<'m> Volume<'m> {
    /// Find and mount the volume `device` through `mounter`.
    ///
    /// # Errors
    /// The name is no kernel name, or the mounter refused or failed.
    pub fn open(mounter: &'m mut dyn Mounter, device: &str, write: bool) -> Result<Self, String> {
        if !valid_device(device) {
            return Err(format!("{device} is not a device's name: type it as sdb1."));
        }
        let at = mounter.mount(device, write)?;
        Ok(Self { at, write, mounter })
    }

    /// Where it is mounted.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.at
    }

    /// Its files (two levels at most) whose names end in `ext`, as
    /// paths within it, sorted.
    #[must_use]
    pub fn files(&self, ext: &str) -> Vec<String> {
        files(&self.at, ext)
    }

    /// The file `rel` on it; none when the path leaves it.
    #[must_use]
    pub fn file(&self, rel: &str) -> Option<PathBuf> {
        within(&self.at, rel)
    }

    /// Copy the file `rel` of the volume to `to`: the bytes copied.
    ///
    /// # Errors
    /// The path leaves the volume, or the file could not be copied.
    pub fn copy_from(&self, rel: &str, to: &Path) -> Result<u64, String> {
        let from = self
            .file(rel)
            .ok_or_else(|| format!("{rel} is not a file of the volume."))?;
        copy(&from, to)
    }

    /// Copy the file `from` onto the volume as `name`: the bytes
    /// copied, written out to it.
    ///
    /// # Errors
    /// It was mounted to read, the name is not a file's name, or the
    /// file could not be written.
    pub fn copy_to(&self, from: &Path, name: &str) -> Result<u64, String> {
        if !self.write {
            return Err("The volume was mounted to read only.".into());
        }
        if name.is_empty() || name.contains('/') || name == "." || name == ".." {
            return Err(format!("{name} is not a file's name."));
        }
        copy(from, &self.at.join(name))
    }
}

impl Drop for Volume<'_> {
    fn drop(&mut self) {
        self.mounter.release(&self.at);
    }
}

/// Copy `from` to `to`, at most [`MAX_FILE`] bytes, synchronized.
fn copy(from: &Path, to: &Path) -> Result<u64, String> {
    let name = |p: &Path| p.display().to_string();
    let mut src = fs::File::open(from).map_err(|e| format!("{}: {e}", name(from)))?;
    let len = src.metadata().map_err(|e| e.to_string())?.len();
    if len > MAX_FILE {
        return Err(format!("{} is larger than {MAX_FILE} bytes.", name(from)));
    }
    let mut dst = fs::File::create(to).map_err(|e| format!("{}: {e}", name(to)))?;
    let mut buf = vec![0u8; 1 << 20];
    let mut done = 0u64;
    loop {
        let n = src
            .read(&mut buf)
            .map_err(|e| format!("{}: {e}", name(from)))?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])
            .map_err(|e| format!("{}: {e}", name(to)))?;
        done += n as u64;
    }
    dst.sync_all().map_err(|e| format!("{}: {e}", name(to)))?;
    Ok(done)
}

/// Whether `device` is a kernel name of a disk or a partition and
/// nothing else: letters and digits.
#[must_use]
pub fn valid_device(device: &str) -> bool {
    !device.is_empty()
        && device.len() <= 32
        && device
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// The files under `root` (two levels at most) whose names end in
/// `ext`, as paths within it, sorted.
#[must_use]
pub fn files(root: &Path, ext: &str) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, depth: usize, ext: &str, out: &mut Vec<String>) {
        let Ok(read) = fs::read_dir(dir) else { return };
        for e in read.flatten() {
            let path = e.path();
            if path.is_dir() && depth > 0 {
                walk(root, &path, depth - 1, ext, out);
            } else if path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case(ext))
                && let Ok(rel) = path.strip_prefix(root)
            {
                out.push(rel.display().to_string());
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, 1, ext, &mut out);
    out.sort();
    out
}

/// The file `rel` within the volume at `root`; none when the path
/// leaves it.
#[must_use]
pub fn within(root: &Path, rel: &str) -> Option<PathBuf> {
    let rel = rel.trim_start_matches('/');
    (!rel.is_empty() && !rel.split('/').any(|p| p == ".." || p.is_empty())).then(|| root.join(rel))
}

/// The file systems a volume is tried as, in turn.
pub const KINDS: [&str; 5] = ["vfat", "exfat", "ext4", "xfs", "iso9660"];

/// The mount itself, by whoever may mount: a service that may, or the
/// helper a confined one asks.
pub struct Direct {
    /// Where a volume is mounted: the product's own folder of `/run`.
    pub at: PathBuf,
    /// The machine's own disks, by kernel name (its load-source disks),
    /// which are never a removable volume.
    pub own: fn() -> Vec<String>,
    /// What the machine is called on a panel: `host`, `console`.
    pub machine: &'static str,
}

impl Direct {
    /// The disk `device` is on: itself, or the disk of the partition it
    /// is, by the kernel's block devices under `sys_block`.
    #[must_use]
    pub fn disk_of(sys_block: &Path, device: &str) -> String {
        fs::canonicalize(sys_block.join(device))
            .ok()
            .and_then(|real| {
                let parent = real.parent()?.file_name()?.to_str()?.to_string();
                (parent != "block").then_some(parent)
            })
            .unwrap_or_else(|| device.to_string())
    }

    /// Whether `device` may be mounted: a kernel name that the machine
    /// has, on none of its own disks.
    ///
    /// # Errors
    /// The line that says why not.
    pub fn check(&self, device: &str) -> Result<PathBuf, String> {
        if !valid_device(device) {
            return Err(format!("{device} is not a device's name: type it as sdb1."));
        }
        let node = Path::new("/dev").join(device);
        // Nothing is tried on a name no device has: the kernel's
        // complaint would land on the panel.
        if !node.exists() {
            return Err(format!(
                "{device} is not a device of this {}.",
                self.machine
            ));
        }
        let disk = Self::disk_of(Path::new("/sys/class/block"), device);
        if (self.own)().contains(&disk) {
            return Err(format!(
                "{device} is a load-source disk of this {}.",
                self.machine
            ));
        }
        Ok(node)
    }
}

#[cfg(target_os = "linux")]
impl Mounter for Direct {
    fn mount(&mut self, device: &str, write: bool) -> Result<PathBuf, String> {
        use rustix::mount::{MountFlags, UnmountFlags, mount, unmount};
        let node = self.check(device)?;
        fs::create_dir_all(&self.at).map_err(|e| format!("{}: {e}", self.at.display()))?;
        let _ = unmount(&self.at, UnmountFlags::empty());
        let mut flags = MountFlags::NODEV | MountFlags::NOSUID | MountFlags::NOEXEC;
        if !write {
            flags |= MountFlags::RDONLY;
        }
        let mounted = KINDS
            .iter()
            .filter(|k| !write || **k != "iso9660")
            .any(|k| mount(&node, &self.at, *k, flags, None).is_ok());
        if mounted {
            Ok(self.at.clone())
        } else {
            Err(format!(
                "{device} holds no volume that can be {}.",
                if write { "written" } else { "read" }
            ))
        }
    }

    fn release(&mut self, at: &Path) {
        rustix::fs::sync();
        let _ = rustix::mount::unmount(at, rustix::mount::UnmountFlags::empty());
    }
}

#[cfg(not(target_os = "linux"))]
impl Mounter for Direct {
    fn mount(&mut self, device: &str, _write: bool) -> Result<PathBuf, String> {
        Err(format!("{device} cannot be mounted here."))
    }

    fn release(&mut self, _at: &Path) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_is_a_kernel_name_and_a_path_stays_within() {
        assert!(valid_device("sdb1") && valid_device("nvme1n1p1"));
        for bad in ["", "../sda", "sdb 1", "SDB1", "/dev/sdb"] {
            assert!(!valid_device(bad), "{bad}");
        }
        let root = Path::new("/run/v");
        assert_eq!(
            within(root, "a/b.upd"),
            Some(PathBuf::from("/run/v/a/b.upd"))
        );
        assert_eq!(within(root, "../etc/x"), None);
        assert_eq!(within(root, ""), None);
    }

    /// A mounter over a folder: what it was asked, and the folder as
    /// the volume.
    struct Folder {
        root: PathBuf,
        asked: Vec<(String, bool)>,
        released: usize,
    }

    impl Mounter for Folder {
        fn mount(&mut self, device: &str, write: bool) -> Result<PathBuf, String> {
            self.asked.push((device.into(), write));
            if device == "sda1" {
                return Err("sda1 is a load-source disk of this console.".into());
            }
            Ok(self.root.clone())
        }

        fn release(&mut self, _at: &Path) {
            self.released += 1;
        }
    }

    #[test]
    fn a_volume_is_asked_of_its_mounter_listed_copied_and_released() {
        let d = std::env::temp_dir().join(format!("panels-volume-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("vol/updates")).unwrap();
        fs::write(d.join("vol/QSVS-V1R0M1.UPD"), "image").unwrap();
        fs::write(d.join("vol/updates/b.upd"), "x").unwrap();
        fs::write(d.join("vol/notes.txt"), "x").unwrap();
        fs::write(d.join("dump.zip"), "dump").unwrap();
        let mut m = Folder {
            root: d.join("vol"),
            asked: Vec::new(),
            released: 0,
        };
        // A name that is no kernel name is not even asked.
        assert!(Volume::open(&mut m, "../sda", false).is_err());
        assert!(
            Volume::open(&mut m, "sda1", false)
                .unwrap_err()
                .contains("load-source")
        );
        {
            let v = Volume::open(&mut m, "sdb1", false).unwrap();
            assert_eq!(v.files("upd"), ["QSVS-V1R0M1.UPD", "updates/b.upd"]);
            assert_eq!(v.copy_from("QSVS-V1R0M1.UPD", &d.join("got.upd")), Ok(5));
            assert!(v.copy_from("../dump.zip", &d.join("x")).is_err());
            // Mounted to read: nothing is written to it.
            assert!(v.copy_to(&d.join("dump.zip"), "dump.zip").is_err());
        }
        {
            let v = Volume::open(&mut m, "sdb1", true).unwrap();
            assert_eq!(v.copy_to(&d.join("dump.zip"), "DUMP.ZIP"), Ok(4));
            assert!(v.copy_to(&d.join("dump.zip"), "../x").is_err());
        }
        assert_eq!(fs::read_to_string(d.join("vol/DUMP.ZIP")).unwrap(), "dump");
        assert_eq!(fs::read_to_string(d.join("got.upd")).unwrap(), "image");
        assert_eq!(
            m.asked,
            [
                ("sda1".to_string(), false),
                ("sdb1".into(), false),
                ("sdb1".into(), true)
            ]
        );
        assert_eq!(m.released, 2);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn direct_refuses_a_name_no_device_has_and_the_machines_own_disks() {
        let direct = Direct {
            at: PathBuf::from("/run/none"),
            own: || vec!["vda".into()],
            machine: "console",
        };
        assert!(
            direct
                .check("SDB")
                .unwrap_err()
                .contains("not a device's name")
        );
        assert!(
            direct
                .check("nosuchdisk9")
                .unwrap_err()
                .contains("not a device of this console")
        );
    }
}
