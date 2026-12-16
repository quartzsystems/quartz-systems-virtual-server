// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! A product's fuzzer built with LLVM's coverage counters, and every
//! target run for a time, each from the corpus kept in the repository,
//! which `save` writes back. A target that finds something fails the
//! step; its input is under `<target>/fuzz/crashes/`. The fuzzer is a
//! binary of the product's that says `list` and `run NAME`: a member of
//! its workspace, or of a workspace of its own named by its manifest.

use std::env;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use buildkit::Ctx;
use buildkit::host::cmd::Cmd;
use tracing::{error, info};

/// The flags that make the code count its edges: `SanitizerCoverage`
/// with inline 8-bit counters, which the fuzzer reads.
const SANCOV: &str = "-C passes=sancov-module -C llvm-args=-sanitizer-coverage-level=3 \
                      -C llvm-args=-sanitizer-coverage-inline-8bit-counters";
/// The host triple the fuzzer is built for. Naming it keeps the flags
/// off build scripts and procedural macros.
const HOST: &str = "x86_64-unknown-linux-gnu";
/// The cargo profile: optimized, a panic unwinds, arithmetic is checked.
const PROFILE: &str = "fuzz";

/// The product's fuzzer.
#[derive(Clone, Copy, Debug)]
pub struct Fuzzer {
    /// Its manifest, relative to the repository, when it is a
    /// workspace of its own (`tools/fuzz/Cargo.toml`); `None` for a
    /// member of the repository's workspace.
    pub manifest: Option<&'static str>,
    /// Its cargo package.
    pub package: &'static str,
    /// Its binary.
    pub binary: &'static str,
    /// Its corpus, relative to the repository.
    pub corpus: &'static str,
}

/// Where the fuzzer is built and keeps what it finds.
fn dir(ctx: &Ctx) -> PathBuf {
    ctx.paths.target.join("fuzz")
}

/// Build the fuzzer with the counters. The binary.
fn build(ctx: &Ctx, f: &Fuzzer) -> Result<PathBuf> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let package = f.package;
    info!(
        "fuzz: cargo build --profile {PROFILE} -p {package} --target {HOST}, with coverage counters"
    );
    let mut cmd = Cmd::new(cargo, "fuzz");
    cmd.cwd(&ctx.paths.repo)
        .env("RUSTFLAGS", SANCOV)
        .args(["build", "--locked"]);
    if let Some(manifest) = f.manifest {
        cmd.arg("--manifest-path")
            .arg(ctx.paths.repo.join(manifest));
    }
    cmd.args(["--profile", PROFILE, "-p", package])
        .args(["--target", HOST])
        .arg("--target-dir")
        .arg(dir(ctx))
        .run(ctx)?;
    let binary = dir(ctx).join(HOST).join(PROFILE).join(f.binary);
    ensure!(binary.is_file(), "{} was not built", binary.display());
    Ok(binary)
}

/// The targets the fuzzer has.
fn targets(binary: &PathBuf) -> Result<Vec<String>> {
    let name = binary
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let out = Command::new(binary)
        .arg("list")
        .output()
        .with_context(|| format!("cannot run {}", binary.display()))?;
    ensure!(out.status.success(), "`{name} list` failed");
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split_ascii_whitespace().next())
        .map(str::to_string)
        .collect())
}

/// The corpus kept in the repository.
fn corpus(ctx: &Ctx, f: &Fuzzer) -> PathBuf {
    ctx.paths.repo.join(f.corpus)
}

/// Every target of `fuzzer`, or the one named, for `secs` seconds
/// each, `jobs` at a time; with `save`, what each kept is written back
/// to the corpus.
pub fn fuzz(
    ctx: &Ctx,
    fuzzer: &Fuzzer,
    only: Option<&str>,
    secs: u64,
    jobs: usize,
    save: bool,
) -> Result<()> {
    let binary = build(ctx, fuzzer)?;
    let mut names = targets(&binary)?;
    if let Some(only) = only {
        ensure!(
            names.iter().any(|n| n == only),
            "no fuzz target `{only}`; the targets are {}",
            names.join(", ")
        );
        names.retain(|n| n == only);
    }
    let crashes = dir(ctx).join("crashes");
    info!(
        "fuzz: {} target(s), {secs} s each, {} at a time",
        names.len(),
        jobs.max(1)
    );
    let mut findings = 0;
    for batch in names.chunks(jobs.max(1)) {
        let running: Vec<(&String, Child)> = batch
            .iter()
            .map(|name| {
                let mut command = Command::new(&binary);
                command
                    .args(["run", name, "--secs", &secs.to_string(), "--crashes"])
                    .arg(&crashes)
                    .arg("--corpus")
                    .arg(corpus(ctx, fuzzer));
                if save {
                    command.arg("--save");
                }
                command
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .map(|child| (name, child))
                    .with_context(|| format!("cannot start the fuzzer for {name}"))
            })
            .collect::<Result<_>>()?;
        for (name, child) in running {
            let out = child.wait_with_output()?;
            let said = String::from_utf8_lossy(&out.stdout);
            let line = said.lines().last().unwrap_or("said nothing");
            if out.status.success() {
                info!("{line}");
            } else {
                findings += 1;
                error!("{line}");
                let errors = String::from_utf8_lossy(&out.stderr);
                if !errors.trim().is_empty() {
                    error!("fuzz {name}: {}", errors.trim());
                }
            }
        }
    }
    if findings > 0 {
        bail!(
            "fuzz: {findings} target(s) found something; the inputs are under {}",
            crashes.display()
        );
    }
    info!("fuzz: PASS, {} target(s), no finding", names.len());
    Ok(())
}
