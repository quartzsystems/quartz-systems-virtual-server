// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! QS/VS's own panels: the main menu, the system status, and the idle
//! screen a console shows while nobody is signed on.

use console::{Attr, Screen};
use panels::tools::{Log, LogPanel, PowerWords, TimePanel, UsersPanel, power};
use panels::ui;
use panels::{Flow, Help, Named, Panel, PanelFlow, kit};
use release::fact;
use supervise::control::HostStatus;

use crate::env::Env;
use crate::partitions::{self, Partitions};

/// The title of the console.
pub const TITLE: &str = "QS/VS Service Tools";

/// How a session ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The user signed off.
    SignOff,
}

type Step = PanelFlow<Env, Outcome>;

/// The main menu.
pub struct MainMenu;

impl Panel<Env, Outcome> for MainMenu {
    fn name(&self) -> &'static str {
        "tools-main"
    }

    fn render(&self, env: &mut Env) -> Screen {
        ui::menu(
            TITLE,
            &env.system(),
            &[
                (1, "Work with system status"),
                (2, "Work with disk units"),
                (3, "Work with network"),
                (4, "Management console pairing"),
                (5, "Work with service tools user IDs"),
                (6, "Date and time"),
                (7, "Display logs"),
                (8, "Service functions"),
                (9, "Power off or restart"),
                (10, "Work with I/O for partitions"),
            ],
            "Enter=Select   F1=Help   F3=Sign off   F12=Sign off",
        )
    }

    fn enter(&mut self, fields: &[String], env: &mut Env) -> Step {
        match kit::number(fields.first()) {
            Some(1) => Flow::Push(Box::new(SystemStatus)),
            Some(2) => Flow::Push(Box::new(crate::disks::panel())),
            Some(3) => Flow::Push(Box::new(crate::network::Network)),
            Some(4) => Flow::Push(Box::new(crate::consoles::Pairing)),
            Some(5) => Flow::Push(Box::new(UsersPanel)),
            Some(6) => Flow::Push(Box::new(TimePanel::new(env))),
            Some(7) => Flow::Push(Box::new(Choice {
                name: "tools-logs",
                title: "Display Logs",
                options: &[
                    (1, "Reference code history"),
                    (2, "System log"),
                    (3, "Problem log"),
                ],
                help: Help {
                    title: "Display Logs",
                    lines: &[
                        "1 shows the reference code history: every code the host",
                        "has posted, with its time, kept across IPLs.",
                        "",
                        "2 shows the system log: what PID 1 and the services say.",
                        "",
                        "3 shows the problem log: each problem the host opened,",
                        "open or closed. Option 8, 1 works with them.",
                    ],
                },
            })),
            Some(9) => Flow::Push(Box::new(Choice {
                name: "tools-power",
                title: "Power Off or Restart",
                options: &[(1, "Power off"), (2, "Restart"), (3, "Power-on settings")],
                help: Help {
                    title: "Power Off or Restart",
                    lines: &[
                        "1 shuts the host down in order and powers it off.",
                        "2 shuts it down in order and restarts it.",
                        "Either asks you to confirm first. Partitions that run on",
                        "the host end with it.",
                        "",
                        "3 sets whether partitions start with the host and how",
                        "they end when it powers off.",
                    ],
                },
            })),
            Some(8) => Flow::Push(Box::new(crate::service::ServiceMenu)),
            Some(10) => Flow::Push(Box::new(crate::physio::Io::default())),
            Some(_) => Flow::Error("Selection not valid.".into()),
            None => Flow::Error("Type the number of an option.".into()),
        }
    }

    fn function(&mut self, key: u8, _fields: &[String], _env: &mut Env) -> Step {
        match key {
            3 | 12 => Flow::Exit(Outcome::SignOff),
            _ => Flow::Stay,
        }
    }

    fn help(&self) -> Help {
        Help {
            title: TITLE,
            lines: &[
                "Type the number of an option and press Enter.",
                "",
                "1 shows the host's state. 2 shows the load-source disks and",
                "their protection, and adds or replaces one. 3 changes the",
                "management network. 4 pairs a management console. 5 works",
                "with the users of this console. 6 sets the display zone, the",
                "time servers and the clock. 7 shows the logs and the",
                "problem log. 8 works with problems, dumps and code update.",
                "9 powers the host off or restarts it. 10 releases the host's",
                "devices for partitions and takes them back.",
                "",
                "Partitions are made and run from the management console,",
                "QS/MC.",
                "",
                "F3 or F12 signs you off. So does ten minutes without a key.",
            ],
        }
    }
}

/// A short menu that leads to the logs or to the power confirmations.
/// What ends with a host: its partitions (`base/panels`' power panel).
const POWER: PowerWords = PowerWords {
    restart: "The host will shut down in order and restart.",
    power_off: "The host will shut down in order and power off.",
    restarting: "The host is restarting.",
    powering_off: "The host is powering off.",
    ends: &[
        "Its services are stopped, its disks left clean. Every partition",
        "that runs on this host ends with it.",
    ],
    help: Help {
        title: "Confirm power off or restart",
        lines: &[
            "F10 starts an orderly shutdown: the host's services end one",
            "after another, its data is written and its file system",
            "unmounted, and then the machine powers off or restarts.",
            "",
            "Partitions that run on the host end with it. Stop them from the",
            "management console first.",
            "",
            "F12 goes back and nothing happens.",
        ],
    },
};

struct Choice {
    name: &'static str,
    title: &'static str,
    options: &'static [(u8, &'static str)],
    help: Help,
}

impl Panel<Env, Outcome> for Choice {
    fn name(&self) -> &'static str {
        self.name
    }

    fn render(&self, env: &mut Env) -> Screen {
        ui::menu(
            self.title,
            &env.system(),
            self.options,
            "Enter=Select   F1=Help   F3=Exit   F12=Cancel",
        )
    }

    fn enter(&mut self, fields: &[String], _env: &mut Env) -> Step {
        let logs = self.name == "tools-logs";
        match (kit::number(fields.first()), logs) {
            (Some(1), true) => Flow::Push(Box::new(LogPanel::new(Log::History))),
            (Some(2), true) => Flow::Push(Box::new(LogPanel::new(Log::System))),
            (Some(3), true) => Flow::Push(Box::new(crate::service::problems::Log::default())),
            (Some(1), false) => Flow::Push(Box::new(power::<Env, Outcome>(false, &POWER))),
            (Some(2), false) => Flow::Push(Box::new(power::<Env, Outcome>(true, &POWER))),
            (Some(3), false) => Flow::Push(Box::new(crate::poweron::PowerOnPanel)),
            _ => Flow::Error("Selection not valid.".into()),
        }
    }

    fn help(&self) -> Help {
        self.help
    }
}

/// `0 days 00:03:12` from the kernel's uptime.
fn uptime() -> String {
    let secs = std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|t| t.split('.').next().and_then(|s| s.parse::<u64>().ok()))
        .unwrap_or(0);
    format!(
        "{} days {:02}:{:02}:{:02}",
        secs / 86_400,
        secs % 86_400 / 3600,
        secs % 3600 / 60,
        secs % 60
    )
}

/// The lines of the system status. `partitions` is every partition,
/// or `None` when the partition manager does not answer.
pub fn status_lines(
    status: &HostStatus,
    uptime: &str,
    partitions: Option<&[partd::Status]>,
) -> Vec<String> {
    let of = |key: &str| status.fact(key).unwrap_or("").to_string();
    let row = |label: &str, value: &str| format!("{} {value}", kit::dotted(label, 19));
    let state = if of(fact::READY) == "yes" {
        "Running; every service has been ready"
    } else {
        "IPL in progress"
    };
    let mut lines = vec![
        row("Host state", state),
        row(
            "Release",
            &format!(
                "{} build {} ({} image{})",
                of(fact::RELEASE),
                of(fact::BUILD),
                of(fact::IMAGE),
                if of(fact::KEY) == "development" {
                    ", development key"
                } else {
                    ""
                }
            ),
        ),
        row(
            "Slot",
            &kit::fit(
                &format!(
                    "{} ({}), Secure Boot {}",
                    of(fact::SLOT),
                    of(fact::RECORD),
                    match of(fact::SECURE_BOOT).as_str() {
                        "on" => "on",
                        "off" => "off",
                        _ => "not known",
                    }
                ),
                56,
            ),
        )
        .trim_end()
        .to_string(),
        row("Reference code", &kit::fit(&of(fact::REFERENCE), 56)),
        row("Management", &kit::fit(&of(fact::MANAGEMENT), 56)),
        row("Data", &of(fact::DATA)),
        row("KVM", &kit::fit(&of(fact::KVM), 56)),
        row("Uptime", uptime),
        row(
            "Partitions",
            &kit::fit(&partitions::summary(partitions), 56),
        )
        .trim_end()
        .to_string(),
        String::new(),
        "Services:".to_string(),
    ];
    // Two to a line, or three when two would run past the lines a
    // status screen shows: every service stays on the screen.
    let room = (ui::KEYS_ROW - ui::BODY_ROW - 3).saturating_sub(lines.len());
    let (across, width) = if status.services.len() <= 2 * room {
        (2, 36)
    } else {
        (3, 25)
    };
    for pair in status.services.chunks(across) {
        let cells: Vec<String> = pair
            .iter()
            .map(|s| {
                let failures = match s.failures {
                    0 => String::new(),
                    n => format!(" ({n} failed)"),
                };
                kit::fit(&format!("{:<8} {}{failures}", s.name, s.state), width)
            })
            .collect();
        lines.push(format!("  {}", cells.join(" ")).trim_end().to_string());
    }
    lines
}

/// `Work with system status`.
struct SystemStatus;

impl Panel<Env, Outcome> for SystemStatus {
    fn name(&self) -> &'static str {
        "tools-status"
    }

    fn render(&self, env: &mut Env) -> Screen {
        let status = env.status();
        let partitions = partitions::list();
        kit::page(
            "Work with System Status",
            &env.system(),
            &status_lines(&status, &uptime(), partitions.as_deref()),
            "F1=Help   F3=Exit   F11=Display partitions   F12=Cancel",
        )
    }

    fn enter(&mut self, _fields: &[String], _env: &mut Env) -> Step {
        Flow::Stay
    }

    fn function(&mut self, key: u8, _fields: &[String], _env: &mut Env) -> Step {
        match key {
            11 => Flow::Push(Box::new(Partitions::default())),
            3 => Flow::PopAll,
            12 => Flow::Pop,
            _ => Flow::Stay,
        }
    }

    fn help(&self) -> Help {
        Help {
            title: "Work with System Status",
            lines: &[
                "The host as it is now; the display follows it.",
                "",
                "Host state says whether every service has been ready since the",
                "IPL. Slot is the slot this IPL came from, with the A/B record:",
                "the default slot and any slot on trial. Reference code is the",
                "code posted last. Management is the management address, or why",
                "there is none. Data is what the host's own file system is",
                "mounted from. KVM says whether partitions can run here.",
                "Partitions counts the partitions defined and what they are",
                "doing; F11 lists them. They are managed from QS/MC.",
                "",
                "Services lists each service of the host with its state, and",
                "how often it has failed if it has.",
            ],
        }
    }

    fn live(&self) -> bool {
        true
    }
}

/// The idle screen: the host's status, and how to sign on.
pub fn idle(status: &HostStatus) -> Screen {
    let mut s = Screen::new();
    let mut lines = release::screen::lines(&release::banner(), status);
    // The last line is the one below, in its own place.
    lines.pop();
    for (i, line) in lines.iter().take(20).enumerate() {
        let attr = if i == 0 { Attr::WHITE } else { Attr::GREEN };
        s.put(
            1 + i + usize::from(i > 0),
            ui::BODY_COL,
            &kit::fit(line, 78),
            attr,
        );
    }
    s.put(
        ui::KEYS_ROW,
        ui::BODY_COL,
        release::screen::SIGN_ON,
        Attr::WHITE,
    );
    kit::enterable(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use supervise::control::ServiceStatus;

    fn status() -> HostStatus {
        let f = |k: &str, v: &str| (k.to_string(), v.to_string());
        HostStatus {
            facts: vec![
                f(fact::RELEASE, "V1R0M0"),
                f(fact::BUILD, "abc1234"),
                f(fact::IMAGE, "release"),
                f(fact::SLOT, "A"),
                f(fact::RECORD, "default A, nothing pending"),
                f(fact::HOST, "vs-01"),
                f(fact::MANAGEMENT, "10.0.2.15/24 on eth0, gateway 10.0.2.2"),
                f(fact::DATE, "2026-11-12 14:05 UTC"),
                f(
                    fact::REFERENCE,
                    "C2001090 Base ready: 0.85 s after the kernel started",
                ),
                f(fact::DATA, "/dev/ublkb0"),
                f(fact::READY, "yes"),
                f(fact::KVM, "KVM usable: VMX, API version 12"),
                f(fact::SECURE_BOOT, "off"),
            ],
            services: ["stgd", "logd", "netd"]
                .iter()
                .map(|name| ServiceStatus {
                    name: (*name).to_string(),
                    state: "ready".into(),
                    pid: 5,
                    failures: u32::from(*name == "netd"),
                })
                .collect(),
        }
    }

    #[test]
    fn the_system_status_names_every_fact_and_service() {
        let lines = status_lines(&status(), "0 days 00:03:12", Some(&[]));
        assert_eq!(
            lines[0],
            "Host state . . . . : Running; every service has been ready"
        );
        assert_eq!(
            lines[1],
            "Release  . . . . . : V1R0M0 build abc1234 (release image)"
        );
        assert_eq!(
            lines[2],
            "Slot . . . . . . . : A (default A, nothing pending), Secure Boot off"
        );
        assert_eq!(lines[7], "Uptime . . . . . . : 0 days 00:03:12");
        assert_eq!(lines[8], "Partitions . . . . : none defined");
        assert!(lines[11].starts_with("  stgd     ready"));
        assert!(lines[11].contains("logd     ready"));
        assert_eq!(lines[12], "  netd     ready (1 failed)");
        let unanswered = status_lines(&status(), "", None);
        assert!(unanswered[8].contains("does not answer"));
        // It fits a text display.
        assert!(lines.len() <= 16);
    }

    #[test]
    fn every_service_stays_on_the_screen() {
        let mut many = status();
        many.services = (0..14)
            .map(|i| ServiceStatus {
                name: format!("svc{i}"),
                state: "ready".into(),
                pid: 5,
                failures: 0,
            })
            .collect();
        let lines = status_lines(&many, "", Some(&[]));
        assert!(lines.len() <= ui::KEYS_ROW - ui::BODY_ROW - 3);
        let text = lines.join("\n");
        assert!((0..14).all(|i| text.contains(&format!("svc{i} "))));
    }

    #[test]
    fn the_idle_screen_is_the_status_screen_and_takes_enter() {
        let s = idle(&status());
        let dump = s.dump();
        let rows: Vec<&str> = dump.lines().collect();
        assert!(rows[0].contains(&release::banner()));
        assert!(rows[2].starts_with(" Slot           A (default A, nothing pending)"));
        assert!(dump.contains("Service        netd       ready, 1 failure"));
        assert!(rows[22].contains("Press Enter to sign on to Service Tools."));
        assert_eq!(s.fields.len(), 1);
    }

    #[test]
    fn every_option_of_the_main_menu_is_there() {
        let mut env = crate::env::Env::new("display", crate::env::open_users());
        let s = MainMenu.render(&mut env).dump();
        assert!(s.contains(" 8. Service functions") && !s.contains("not yet available"));
    }
}
