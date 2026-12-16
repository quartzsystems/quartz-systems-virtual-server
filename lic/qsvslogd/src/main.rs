// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! QS/VS's log service: `base/logd` run as QS/VS. PID 1 starts it
//! first and stops it last.

#[cfg(target_os = "linux")]
fn main() {
    use refcode::post::remote;

    static APPLIANCE: release::Appliance = release::appliance(remote::post, remote::note);
    // The reference code history in 4 MiB files, 32 MiB at most: some
    // 150 000 codes, years of a host's.
    let limits = logd::files::Limits {
        history_file_bytes: 4 << 20,
        history_total_bytes: 32 << 20,
        ..logd::files::Limits::default()
    };
    // It returns only when it could not start.
    let Err(e) = logd::serve::run(&APPLIANCE, limits, || {
        release::reach::enter(&release::reach::logd())
    });
    eprintln!("the log service did not start: {e}");
    std::process::exit(1);
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("qsvslogd is a service of a QS/VS host and runs on Linux only");
}
