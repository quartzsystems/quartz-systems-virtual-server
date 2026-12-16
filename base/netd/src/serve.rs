// Copyright (C), 2026 Quartz Systems. Some rights reserved. This work is
// licensed under the terms of the MIT license which can be found in the
// root directory of this project.

//! The network service: the interfaces' machine on its own thread of
//! messages, a thread watching the links, one serving the socket and
//! one keeping time.

use std::convert::Infallible;
use std::io;
use std::os::unix::net::UnixListener;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use appliance::{Appliance, Event};
use dhcp::Lease;
use netlink::route::LinkEvents;
use state::{Host, Network, Store};

use crate::control::{Net, NetStatus, Request, TrialStatus, dispatch};
use crate::manage::{Manager, Reporter, check_roles};
use crate::sys::clock::{SystemClock, write_rtc};
use crate::sys::kernel::Linux;
use crate::time::{Shared, keep};
use crate::trial::{Last, Trial, settle, window};

/// The resolver's file.
const RESOLV: &str = "/etc/resolv.conf";

/// What the machine's thread is told.
pub enum Msg {
    /// The links changed.
    Links,
    /// The DHCP client on the link of this index put this lease on it.
    Bound(u32, Lease),
    /// The DHCP client on the link of this index took its lease off.
    Unbound(u32),
    /// A reload was asked for; the answer goes back.
    Reload(Sender<Result<(), String>>),
    /// Status was asked for.
    Status(Sender<NetStatus>),
    /// Every interface's status was asked for.
    Interfaces(Sender<Vec<NetStatus>>),
    /// A change of the network, to be tried.
    Apply(String, Sender<Result<(), String>>),
    /// A change of the network, kept only when confirmed within this
    /// many seconds.
    ApplyConfirmed(String, u32, Sender<Result<(), String>>),
    /// How the last change stands.
    Trial(Sender<TrialStatus>),
    /// Keep the change on trial.
    Confirm(Sender<Result<(), String>>),
}

/// The state files, read again. A file that is absent is the defaults.
fn load(appliance: &Appliance) -> Result<(Network, Host), String> {
    let store = Store::at(appliance.state_dir());
    let network = store.load::<Network>().map_err(|e| e.to_string())?;
    let host = store.load::<Host>().map_err(|e| e.to_string())?;
    let network = network.unwrap_or_default();
    check_roles(&network, appliance.interface_roles)?;
    Ok((network, host.unwrap_or_default()))
}

/// The text of a `network.toml`, as a change of the appliance's.
fn parse(appliance: &Appliance, text: &str) -> Result<Network, String> {
    let network = state::store::parse::<Network>(text).map_err(|e| e.to_string())?;
    check_roles(&network, appliance.interface_roles)?;
    Ok(network)
}

fn host_name(appliance: &Appliance, host: &Host) -> String {
    let first = appliance::links::ethernet().first().map(|l| l.mac);
    host.name_or_default(appliance.host_prefix, first)
}

/// The socket's side of a request: ask the machine's thread and wait.
struct Asker(Sender<Msg>);

impl Asker {
    fn ask<T>(&self, msg: impl FnOnce(Sender<T>) -> Msg) -> Option<T> {
        let (tx, rx) = mpsc::channel();
        self.0.send(msg(tx)).ok()?;
        rx.recv_timeout(Duration::from_secs(10)).ok()
    }
}

impl Net for Asker {
    fn reload(&mut self) -> Result<(), String> {
        self.ask(Msg::Reload)
            .unwrap_or_else(|| Err("the service did not answer".into()))
    }

    fn status(&mut self) -> NetStatus {
        self.ask(Msg::Status).unwrap_or_default()
    }

    fn interfaces(&mut self) -> Vec<NetStatus> {
        self.ask(Msg::Interfaces).unwrap_or_default()
    }

    fn apply(&mut self, network: String) -> Result<(), String> {
        self.ask(|reply| Msg::Apply(network, reply))
            .unwrap_or_else(|| Err("the service did not answer".into()))
    }

    fn apply_confirmed(&mut self, network: String, seconds: u32) -> Result<(), String> {
        self.ask(|reply| Msg::ApplyConfirmed(network, seconds, reply))
            .unwrap_or_else(|| Err("the service did not answer".into()))
    }

    fn trial(&mut self) -> TrialStatus {
        self.ask(Msg::Trial).unwrap_or_default()
    }

    fn confirm(&mut self) -> Result<(), String> {
        self.ask(Msg::Confirm)
            .unwrap_or_else(|| Err("the service did not answer".into()))
    }

    fn set_clock(&mut self, secs: i64) -> Result<(), String> {
        // The clock is nobody's state but the kernel's: set here.
        crate::sys::clock::set(secs).map_err(|e| format!("the clock was not set: {e}"))
    }
}

fn serve_socket(listener: &UnixListener, tx: &Sender<Msg>) {
    let mut asker = Asker(tx.clone());
    for stream in listener.incoming().flatten() {
        let _ = supervise::control::answer(stream, |request| {
            Ok(dispatch(&mut asker, ipc::decode::<Request>(request)?))
        });
    }
}

fn watch_links(tx: &Sender<Msg>) {
    loop {
        match LinkEvents::open() {
            Ok(mut events) => {
                while events.wait().is_ok() {
                    if tx.send(Msg::Links).is_err() {
                        return;
                    }
                }
            }
            Err(e) => eprintln!("link events: {e}"),
        }
        // The machine looks every second anyway.
        std::thread::sleep(Duration::from_secs(5));
    }
}

/// Put the change `text` on the interfaces, on trial: kept only when
/// confirmed within `confirm` when there is one. Refused while another
/// is on trial.
fn try_change(
    appliance: &Appliance,
    text: &str,
    confirm: Option<Duration>,
    trial: &mut Option<Trial>,
    manager: &mut Manager<Linux>,
    name: &str,
    now: Instant,
) -> Result<(), String> {
    if trial.is_some() {
        return Err("a change is being tried already".into());
    }
    let new = parse(appliance, text)?;
    let old = manager.config().clone();
    manager.reload(new.clone(), name.to_string(), now);
    *trial = Some(match confirm {
        Some(window) => Trial::begin_confirmed(old, new, now, window),
        None => Trial::begin(old, new, now),
    });
    Ok(())
}

fn manage(
    appliance: &Appliance,
    mut manager: Manager<Linux>,
    rx: &Receiver<Msg>,
    shared: &Mutex<Shared>,
) -> ! {
    // The links are looked at once at the start, then on every event.
    manager.refresh(Instant::now());
    let mut name = host_name(
        appliance,
        &load(appliance).map_or_else(|_| Host::default(), |(_, host)| host),
    );
    let mut trial: Option<Trial> = None;
    let mut last = Last::None;
    loop {
        let msg = rx.recv_timeout(Duration::from_secs(1));
        let now = Instant::now();
        match msg {
            Ok(Msg::Links) | Err(RecvTimeoutError::Timeout) => manager.refresh(now),
            Ok(Msg::Bound(index, lease)) => manager.bound(index, &lease),
            Ok(Msg::Unbound(index)) => manager.unbound(index, now),
            Ok(Msg::Status(reply)) => {
                let _ = reply.send(manager.status());
            }
            Ok(Msg::Interfaces(reply)) => {
                let _ = reply.send(manager.statuses());
            }
            Ok(Msg::Apply(text, reply)) => {
                let answer =
                    try_change(appliance, &text, None, &mut trial, &mut manager, &name, now);
                if answer.is_ok() {
                    last = Last::Trying;
                }
                let _ = reply.send(answer);
            }
            Ok(Msg::ApplyConfirmed(text, seconds, reply)) => {
                let answer = window(seconds).and_then(|w| {
                    try_change(
                        appliance,
                        &text,
                        Some(w),
                        &mut trial,
                        &mut manager,
                        &name,
                        now,
                    )
                });
                if answer.is_ok() {
                    last = Last::Trying;
                }
                let _ = reply.send(answer);
            }
            Ok(Msg::Trial(reply)) => {
                let _ = reply.send(TrialStatus {
                    state: last.word().to_string(),
                    seconds_left: trial.as_ref().map_or(0, |t| t.seconds_left(now)),
                    line: manager.line(),
                    reason: match &last {
                        Last::Restored(why) => why.clone(),
                        _ => String::new(),
                    },
                });
            }
            Ok(Msg::Confirm(reply)) => {
                let answer = match &mut trial {
                    Some(t) => {
                        t.confirmed = true;
                        Ok(())
                    }
                    None => Err("no change is being tried".to_string()),
                };
                let _ = reply.send(answer);
            }
            // The files hold the configuration of before the trial.
            Ok(Msg::Reload(reply)) if trial.is_some() => {
                let _ = reply.send(Err("a change is being tried".into()));
            }
            Ok(Msg::Reload(reply)) => {
                let loaded = load(appliance);
                let _ = reply.send(loaded.as_ref().map(|_| ()).map_err(Clone::clone));
                if let Ok((network, host)) = loaded {
                    name = host_name(appliance, &host);
                    shared
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .servers = host.ntp_servers;
                    manager.reload(network, name.clone(), now);
                }
            }
            // Every sender is gone only when the process is ending.
            Err(RecvTimeoutError::Disconnected) => std::thread::sleep(Duration::from_secs(1)),
        }
        // A change on trial is kept once each interface it changes
        // works, or once it is confirmed, and taken back when its time
        // is up.
        if let Some(t) = trial.take() {
            match settle(
                t,
                &mut manager,
                &Store::at(appliance.state_dir()),
                &name,
                now,
            ) {
                Ok(t) => trial = Some(t),
                Err(came_to) => last = came_to,
            }
        }
        shared.lock().unwrap_or_else(PoisonError::into_inner).online = manager.online();
    }
}

/// Run the network service of `appliance`. Says it is ready once its
/// socket is bound; an address may come later, or never. `reserved`
/// says the hardware addresses of the links the appliance keeps for
/// other use: none of them is taken for management. `reach` is the
/// product's confinement of it, entered once its socket is bound, while
/// it is one thread (`confine::landlock`).
pub fn run(
    appliance: &'static Appliance,
    reserved: fn() -> Vec<[u8; 6]>,
    reach: fn() -> io::Result<()>,
) -> io::Result<Infallible> {
    let (network, host) = load(appliance).unwrap_or_else(|e| {
        eprintln!("the configuration is not used, the defaults are: {e}");
        (Network::default(), Host::default())
    });
    let (tx, rx) = mpsc::channel();

    let socket = appliance.net_socket();
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket)?;
    reach()?;
    let for_socket = tx.clone();
    std::thread::spawn(move || serve_socket(&listener, &for_socket));
    let for_links = tx.clone();
    std::thread::spawn(move || watch_links(&for_links));

    let shared = Arc::new(Mutex::new(Shared {
        servers: host.ntp_servers.clone(),
        online: false,
    }));
    let for_time = Arc::clone(&shared);
    std::thread::spawn(move || {
        keep(&for_time, &SystemClock, |server| {
            if let Err(e) = write_rtc() {
                eprintln!("time: the RTC was not written: {e}");
            }
            (appliance.post)(&Event::TimeSynchronized { server });
        })
    });

    let report = Reporter {
        post: Box::new(|event| (appliance.post)(event)),
        note: Box::new(|role, line| (appliance.note)(appliance.interface_note(role), line)),
    };
    let kernel = Linux::open(tx, RESOLV, reserved).map_err(io::Error::other)?;
    let name = host_name(appliance, &host);
    let manager = Manager::new(kernel, report, network, name, Instant::now());
    supervise::ready::signal()?;
    manage(appliance, manager, &rx, &shared)
}
