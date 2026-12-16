// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! State across an update (`docs/UPDATE.md`), before any service or the
//! seed reads it. The pending slot's first IPL keeps a copy of each
//! folder of the product's set ([`Kept`]: `/data/state` and any others,
//! each its own service's); a slot that confirms drops them; a slot that
//! comes back after the pending one did not confirm puts them all back
//! together. A copy has its folder's owners and modes; a folder that
//! did not exist has an empty file for its copy, and is removed when
//! the copies are put back. A power loss at
//! any point leaves each folder or its copy whole, and the next IPL
//! finishes what was begun: a put back once begun is finished for every
//! folder ([`RESTORING`]).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The state's copy, under the data file system.
pub const COPY: &str = "update/state-copy";

/// A put back under way, under the data file system: there from before
/// the first folder is put back until the last is.
pub const RESTORING: &str = "update/restoring";

/// A folder kept across a trial, and its copy, each under the data
/// file system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The folder: `state`.
    pub folder: &'static str,
    /// Its copy: `update/state-copy`.
    pub copy: &'static str,
}

/// The state folder and its copy, where every release has kept them: a
/// slot of an earlier release that falls back finds it there.
pub const STATE: Kept = Kept {
    folder: "state",
    copy: COPY,
};

/// What was done to the folders.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Done {
    /// Nothing: no update is under way.
    Nothing,
    /// A copy left from an update that ended was dropped.
    Dropped,
    /// The pending slot again: the copies made at its first IPL are kept.
    Kept,
    /// The pending slot's first IPL: the folders were copied.
    Copied,
    /// The copies were put back: the pending slot did not confirm.
    Restored,
}

/// What this IPL is, as the state step needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ipl {
    /// Nothing is pending, or a slot is installed and not activated.
    Normal,
    /// The pending slot's trial.
    Trial,
    /// The slot that came back after the pending one did not confirm.
    FellBack,
}

/// One folder's paths: itself, its copy, the copy being made, and
/// itself set aside while its copy takes its place.
struct Paths {
    live: PathBuf,
    copy: PathBuf,
    part: PathBuf,
    trial: PathBuf,
}

fn paths(data: &Path, k: &Kept) -> Paths {
    let live = data.join(k.folder);
    let copy = data.join(k.copy);
    Paths {
        part: copy.with_extension("part"),
        trial: live.with_extension("trial"),
        live,
        copy,
    }
}

/// Give `to` the owner and mode of `from`.
#[cfg(unix)]
fn same_owner(from: &fs::Metadata, to: &Path) -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    std::os::unix::fs::lchown(to, Some(from.uid()), Some(from.gid()))?;
    if !from.file_type().is_symlink() {
        fs::set_permissions(to, fs::Permissions::from_mode(from.mode() & 0o7777))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn same_owner(_: &fs::Metadata, _: &Path) -> io::Result<()> {
    Ok(())
}

/// Copy the tree `from` to `to`, each file synchronized, each entry
/// with its owner and mode.
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let target = to.join(e.file_name());
        let meta = fs::symlink_metadata(e.path())?;
        if meta.is_dir() {
            copy_tree(&e.path(), &target)?;
        } else if meta.file_type().is_symlink() {
            #[cfg(unix)]
            std::os::unix::fs::symlink(fs::read_link(e.path())?, &target)?;
        } else {
            fs::copy(e.path(), &target)?;
            fs::File::open(&target)?.sync_all()?;
        }
        same_owner(&meta, &target)?;
    }
    same_owner(&fs::metadata(from)?, to)?;
    fs::File::open(to)?.sync_all()
}

fn sync_dir(dir: &Path) {
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
}

/// Remove a copy: a folder, or the file of a folder that was not there.
fn remove(copy: &Path) -> io::Result<()> {
    match fs::symlink_metadata(copy) {
        Ok(m) if m.is_dir() => fs::remove_dir_all(copy),
        Ok(_) => fs::remove_file(copy),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Put one folder's copy back in its place; whether there was one. A
/// folder that was not there is removed.
fn put_back(data: &Path, p: &Paths) -> io::Result<bool> {
    let Ok(meta) = fs::symlink_metadata(&p.copy) else {
        return Ok(false);
    };
    if p.trial.exists() {
        fs::remove_dir_all(&p.trial)?;
    }
    if p.live.exists() {
        fs::rename(&p.live, &p.trial)?;
    }
    if meta.is_dir() {
        fs::rename(&p.copy, &p.live)?;
    } else {
        fs::remove_file(&p.copy)?;
    }
    sync_dir(data);
    let _ = fs::remove_dir_all(&p.trial);
    Ok(true)
}

/// The state step's first act for the folders of `set`, for an IPL that
/// is `ipl`, the data file system at `data`: what was done.
///
/// # Errors
/// A copy or a rename failed; each folder is as it was, or a put back
/// begun is finished at the next IPL.
pub fn before(data: &Path, set: &[Kept], ipl: Ipl) -> io::Result<Done> {
    let all: Vec<Paths> = set.iter().map(|k| paths(data, k)).collect();
    let marker = data.join(RESTORING);
    // A copy begun and not finished is no copy.
    for p in &all {
        remove(&p.part)?;
    }
    // A put back begun is finished, whatever this IPL is.
    if marker.exists() {
        for p in &all {
            put_back(data, p)?;
        }
        fs::remove_file(&marker)?;
        sync_dir(marker.parent().unwrap_or(data));
        return Ok(Done::Restored);
    }
    // A put back cut short between a folder's renames, by a release
    // without the marker: the copy is the folder. (In a trial, a folder
    // gone with its copy kept is the trial's doing.)
    let mut done = Done::Nothing;
    for p in &all {
        if ipl != Ipl::Trial && !p.live.exists() && p.copy.is_dir() {
            fs::rename(&p.copy, &p.live)?;
            sync_dir(data);
            done = Done::Restored;
        }
    }
    if done == Done::Restored {
        return Ok(done);
    }
    match ipl {
        Ipl::Trial => {
            // A folder copied at an earlier IPL of the trial keeps its
            // copy. Nothing runs before every copy is made, so copies
            // made at two IPLs are of the same folders.
            for p in &all {
                if fs::symlink_metadata(&p.copy).is_ok() {
                    done = done.max(Done::Kept);
                    continue;
                }
                let parent = p.copy.parent().unwrap_or(data).to_path_buf();
                fs::create_dir_all(&parent)?;
                if p.live.exists() {
                    copy_tree(&p.live, &p.part)?;
                } else {
                    fs::write(&p.part, b"")?;
                    fs::File::open(&p.part)?.sync_all()?;
                }
                fs::rename(&p.part, &p.copy)?;
                sync_dir(&parent);
                done = Done::Copied;
            }
            Ok(done)
        }
        Ipl::FellBack if all.iter().any(|p| fs::symlink_metadata(&p.copy).is_ok()) => {
            if let Some(parent) = marker.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&marker, b"")?;
            fs::File::open(&marker)?.sync_all()?;
            sync_dir(marker.parent().unwrap_or(data));
            for p in &all {
                put_back(data, p)?;
            }
            fs::remove_file(&marker)?;
            sync_dir(marker.parent().unwrap_or(data));
            Ok(Done::Restored)
        }
        Ipl::Normal => {
            for p in &all {
                if fs::symlink_metadata(&p.copy).is_ok() {
                    remove(&p.copy)?;
                    done = Done::Dropped;
                }
            }
            Ok(done)
        }
        Ipl::FellBack => Ok(Done::Nothing),
    }
}

/// The pending slot confirmed: the copies of `set` are dropped.
///
/// # Errors
/// One could not be removed; the next IPL drops it.
pub fn confirmed_set(data: &Path, set: &[Kept]) -> io::Result<()> {
    let mut first = Ok(());
    for k in set {
        if let Err(e) = remove(&data.join(k.copy))
            && first.is_ok()
        {
            first = Err(e);
        }
    }
    first
}

/// [`before`] for the state folder alone.
///
/// # Errors
/// As [`before`].
pub fn before_state(data: &Path, ipl: Ipl) -> io::Result<Done> {
    before(data, &[STATE], ipl)
}

/// [`confirmed_set`] for the state folder alone.
///
/// # Errors
/// As [`confirmed_set`].
pub fn confirmed(data: &Path) -> io::Result<()> {
    confirmed_set(data, &[STATE])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("state-copy-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("state/partitions/1")).unwrap();
        fs::write(d.join("state/host.toml"), "before").unwrap();
        fs::write(d.join("state/partitions/1/definition.toml"), "PROD").unwrap();
        d
    }

    fn read(d: &Path, f: &str) -> String {
        fs::read_to_string(d.join("state").join(f)).unwrap_or_default()
    }

    #[test]
    fn a_rolled_back_host_is_exactly_as_it_was() {
        let d = scratch("back");
        assert_eq!(before_state(&d, Ipl::Trial).unwrap(), Done::Copied);
        // The trial's release changes and adds state.
        fs::write(d.join("state/host.toml"), "after").unwrap();
        fs::write(d.join("state/new.toml"), "new").unwrap();
        // A second IPL of the trial keeps the first copy.
        assert_eq!(before_state(&d, Ipl::Trial).unwrap(), Done::Kept);
        assert_eq!(before_state(&d, Ipl::FellBack).unwrap(), Done::Restored);
        assert_eq!(read(&d, "host.toml"), "before");
        assert_eq!(read(&d, "partitions/1/definition.toml"), "PROD");
        assert!(!d.join("state/new.toml").exists());
        assert!(!d.join(COPY).exists() && !d.join("state.trial").exists());
        assert!(!d.join(RESTORING).exists());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_confirmed_slot_drops_the_copy() {
        let d = scratch("confirm");
        before_state(&d, Ipl::Trial).unwrap();
        fs::write(d.join("state/host.toml"), "after").unwrap();
        confirmed(&d).unwrap();
        assert!(!d.join(COPY).exists());
        assert_eq!(read(&d, "host.toml"), "after");
        assert_eq!(before_state(&d, Ipl::Normal).unwrap(), Done::Nothing);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_power_loss_anywhere_leaves_the_state_whole() {
        // Cut inside the copy: the part is no copy.
        let d = scratch("cut");
        fs::create_dir_all(d.join(COPY).with_extension("part")).unwrap();
        assert_eq!(before_state(&d, Ipl::FellBack).unwrap(), Done::Nothing);
        assert_eq!(read(&d, "host.toml"), "before");
        // Cut between a restore's renames: the state is gone, the copy whole.
        before_state(&d, Ipl::Trial).unwrap();
        fs::rename(d.join("state"), d.join("state.trial")).unwrap();
        assert_eq!(before_state(&d, Ipl::Normal).unwrap(), Done::Restored);
        assert_eq!(read(&d, "host.toml"), "before");
        // A copy left after an update that ended is dropped.
        before_state(&d, Ipl::Trial).unwrap();
        assert_eq!(before_state(&d, Ipl::Normal).unwrap(), Done::Dropped);
        fs::remove_dir_all(&d).unwrap();
    }

    /// A console's set: its state and three folders of its services.
    const SET: [Kept; 4] = [
        STATE,
        Kept {
            folder: "mgmt",
            copy: "update/carry/mgmt",
        },
        Kept {
            folder: "web",
            copy: "update/carry/web",
        },
        Kept {
            folder: "fetch",
            copy: "update/carry/fetch",
        },
    ];

    fn console(name: &str) -> PathBuf {
        let d = scratch(name);
        fs::create_dir_all(d.join("mgmt/refcodes")).unwrap();
        fs::write(d.join("mgmt/systems.toml"), "old").unwrap();
        fs::write(d.join("mgmt/refcodes/HOST1"), "codes").unwrap();
        fs::create_dir_all(d.join("web")).unwrap();
        fs::write(d.join("web/certificate.pem"), "cert").unwrap();
        d
    }

    #[test]
    fn a_set_of_folders_rolls_back_together() {
        let d = console("set");
        assert_eq!(before(&d, &SET, Ipl::Trial).unwrap(), Done::Copied);
        // The trial writes, makes and removes in each.
        fs::write(d.join("state/host.toml"), "after").unwrap();
        fs::write(d.join("mgmt/systems.toml"), "new").unwrap();
        fs::create_dir_all(d.join("fetch")).unwrap();
        fs::write(d.join("fetch/updates.toml"), "made").unwrap();
        fs::remove_file(d.join("web/certificate.pem")).unwrap();
        assert_eq!(before(&d, &SET, Ipl::Trial).unwrap(), Done::Kept);
        assert_eq!(before(&d, &SET, Ipl::FellBack).unwrap(), Done::Restored);
        assert_eq!(read(&d, "host.toml"), "before");
        let text = |f: &str| fs::read_to_string(d.join(f)).unwrap_or_default();
        assert_eq!(text("mgmt/systems.toml"), "old");
        assert_eq!(text("mgmt/refcodes/HOST1"), "codes");
        assert_eq!(text("web/certificate.pem"), "cert");
        // `fetch` was not there before the trial: it is not after.
        assert!(!d.join("fetch").exists());
        assert!(SET.iter().all(|k| !d.join(k.copy).exists()));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_put_back_cut_short_is_finished_for_every_folder() {
        let d = console("half");
        before(&d, &SET, Ipl::Trial).unwrap();
        fs::write(d.join("state/host.toml"), "after").unwrap();
        fs::write(d.join("mgmt/systems.toml"), "new").unwrap();
        // The fall back put the state back and was cut before mgmt.
        fs::write(d.join(RESTORING), b"").unwrap();
        put_back(&d, &paths(&d, &STATE)).unwrap();
        assert_eq!(read(&d, "host.toml"), "before");
        // The next IPL is an ordinary one: it finishes the put back.
        assert_eq!(before(&d, &SET, Ipl::Normal).unwrap(), Done::Restored);
        assert_eq!(
            fs::read_to_string(d.join("mgmt/systems.toml")).unwrap(),
            "old"
        );
        assert!(!d.join(RESTORING).exists());
        // A trial that confirms drops every copy.
        before(&d, &SET, Ipl::Trial).unwrap();
        confirmed_set(&d, &SET).unwrap();
        assert!(SET.iter().all(|k| !d.join(k.copy).exists()));
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_copy_keeps_each_entry_s_mode_and_owner() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let d = console("mode");
        fs::set_permissions(d.join("mgmt"), fs::Permissions::from_mode(0o750)).unwrap();
        fs::set_permissions(
            d.join("mgmt/systems.toml"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        std::os::unix::fs::symlink("systems.toml", d.join("mgmt/current")).unwrap();
        before(&d, &SET, Ipl::Trial).unwrap();
        let copy = d.join("update/carry/mgmt");
        let mode = |p: &Path| fs::symlink_metadata(p).unwrap().mode() & 0o7777;
        assert_eq!(mode(&copy), 0o750);
        assert_eq!(mode(&copy.join("systems.toml")), 0o600);
        assert_eq!(
            fs::read_link(copy.join("current")).unwrap(),
            Path::new("systems.toml")
        );
        let uid = |p: &Path| fs::symlink_metadata(p).unwrap().uid();
        assert_eq!(
            uid(&copy.join("systems.toml")),
            uid(&d.join("mgmt/systems.toml"))
        );
        fs::remove_dir_all(&d).unwrap();
    }
}
