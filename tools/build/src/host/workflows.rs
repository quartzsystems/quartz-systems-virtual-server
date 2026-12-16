// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! Every CI job's suites against what the job has: a suite runs only in
//! a job that built or was given each thing it needs
//! (`conformance::suite::needs`). A job's suites are the ones its steps
//! name with `--suite`, and for `qemu.yml`'s shards every suite of
//! `.github/qemu-shards.txt`; what it has is what its steps build and
//! the variables it sets, and what a job it needs built.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use conformance::suite::needs::{Input, needs};

/// The workflows, under `.github/workflows`.
const WORKFLOWS: &[&str] = &["qemu.yml", "nightly.yml", "release.yml", "ci.yml"];
/// The shards' list.
const SHARDS: &str = ".github/qemu-shards.txt";

/// One job: its name, the jobs it needs, its text.
struct Job {
    name: String,
    needs: Vec<String>,
    text: String,
}

/// The jobs of a workflow, each with its lines.
fn jobs(yaml: &str) -> Vec<Job> {
    let mut out: Vec<Job> = Vec::new();
    let mut inside = false;
    for line in yaml.lines() {
        if line == "jobs:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if !line.starts_with(' ') && !line.is_empty() && !line.starts_with('#') {
            inside = false;
            continue;
        }
        let name = line
            .strip_prefix("  ")
            .filter(|l| !l.starts_with(' ') && !l.starts_with('#'))
            .and_then(|l| l.strip_suffix(':'));
        if let Some(name) = name {
            out.push(Job {
                name: name.to_string(),
                needs: Vec::new(),
                text: String::new(),
            });
        } else if let Some(job) = out.last_mut() {
            if let Some(n) = line.trim().strip_prefix("needs:") {
                job.needs = n
                    .trim_matches(|c: char| c.is_whitespace() || c == '[' || c == ']')
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
            job.text.push_str(line);
            job.text.push('\n');
        }
    }
    out
}

/// What a job's own steps give it. A comment is not a step.
fn has(text: &str) -> BTreeSet<Input> {
    let mut out = BTreeSet::new();
    let steps: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    for line in steps.lines() {
        let built = line.contains("-p build -- all") || line.contains("-p build -- release");
        if built && line.contains("--test-image") {
            out.extend([Input::TestDisk, Input::TestIso]);
        } else if built {
            out.extend([Input::ReleaseDisk, Input::ReleaseIso]);
        }
    }
    for (var, input) in [
        ("QSVS_QS400_IMAGE=", Input::Qs400Image),
        ("QSVS_QS400_ISO=", Input::Qs400Iso),
        ("QSVS_UPDATE_IMAGE=", Input::UpdateImage),
        ("QSVS_UPDATE_SCHEMA_IMAGE=", Input::SchemaImage),
        ("QSVS_UPDATE_KEY2=", Input::RotationKeys),
        ("QSVS_SB_CERT:", Input::SbCert),
        ("-p qsictl", Input::Qsictl),
    ] {
        if steps.contains(var) {
            out.insert(input);
        }
    }
    out
}

/// The suites a job names with `--suite`.
fn named(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .flat_map(|l| {
            l.match_indices("--suite ")
                .map(move |(i, m)| &l[i + m.len()..])
        })
        .filter_map(|rest| rest.split_whitespace().next())
        .map(|w| w.trim_matches('"').to_string())
        .filter(|w| !w.starts_with('$'))
        .collect()
}

/// Every suite of the shards' list.
fn sharded(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(':'))
        .flat_map(|(_, suites)| suites.split_whitespace().map(String::from))
        .collect()
}

/// What is wrong: a line for each job's suite that lacks something.
///
/// # Errors
/// A workflow or the shards' list could not be read.
pub fn check(repo: &Path) -> std::io::Result<Vec<String>> {
    let shards = sharded(&fs::read_to_string(repo.join(SHARDS))?);
    let mut problems = Vec::new();
    for file in WORKFLOWS {
        let path = repo.join(".github/workflows").join(file);
        let Ok(yaml) = fs::read_to_string(&path) else {
            continue;
        };
        let jobs = jobs(&yaml);
        let own: BTreeMap<&str, BTreeSet<Input>> = jobs
            .iter()
            .map(|j| (j.name.as_str(), has(&j.text)))
            .collect();
        for job in &jobs {
            let mut have = own[job.name.as_str()].clone();
            for n in &job.needs {
                if let Some(theirs) = own.get(n.as_str()) {
                    have.extend(theirs.iter().copied());
                }
            }
            let mut suites = named(&job.text);
            if job.text.contains("matrix.suites") || job.text.contains("$SUITES") {
                suites.extend(shards.iter().cloned());
            }
            for suite in suites {
                let lacking: Vec<Input> = needs(&suite)
                    .into_iter()
                    .filter(|i| !have.contains(i))
                    .collect();
                if !lacking.is_empty() {
                    problems.push(format!(
                        "{file} job {}: {suite} lacks {lacking:?}",
                        job.name
                    ));
                }
            }
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The repository's own workflows: no job runs a suite without what
    /// it needs.
    #[test]
    fn every_job_has_its_suites_images() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let problems = check(&repo).unwrap();
        assert!(problems.is_empty(), "{problems:#?}");
    }

    #[test]
    fn a_job_without_the_guest_image_is_found() {
        let yaml = "jobs:\n  one:\n    steps:\n      - run: cargo run -q -p build -- all --test-image\n      - run: cargo run -q -p build -- test --suite partition-ipl-a\n";
        let j = jobs(yaml);
        assert_eq!(j.len(), 1);
        assert_eq!(named(&j[0].text), ["partition-ipl-a"]);
        let have = has(&j[0].text);
        assert!(have.contains(&Input::TestDisk) && !have.contains(&Input::Qs400Image));
        assert!(needs("partition-ipl-a").contains(&Input::Qs400Image));
    }
}
