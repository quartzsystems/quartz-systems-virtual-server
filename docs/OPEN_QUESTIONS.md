# Open questions

What needs a decision, and what was decided. Numbers are kept so older
references still point somewhere. Phase 0's questions 1 to 5 were
answered with the Phase 1 handoff. Questions 7 to 15 were settled on
2026-11-12, when Cody had Claude's recommendation taken for each; the
entry says what that was and what changed. The Phase 2 handoff decided
9 and 13 again, and Phase 2 raised 16 to 22. The Phase 3 handoff
answered those: 16, 18 and 21 are closed below, 20 was decided and
built and waits for Cody to confirm the rule, 17 and 22 are decided in
Phase 8, and 19 stays open. Phase 3 raised 23 to 28, and 29 was
answered with them; the Phase 4 handoff answered 23 to 28, which are
closed below, and left 6, 17, 19 and 22 as they were. Phase 4 raised
30 to 33. Step 0 of Phase 5 closed 19 with QS/400's handoff 15; the
Phase 5 handoff confirmed 30 and 33 as built, left 31 as it is, put 32
with the kernel pin's next change, and left 6, 17 and 22 unchanged.
Phase 5 raised 34 to 36. On 2026-11-14, at the end of Phase 5, Cody
had Claude's recommendation taken for every question still open: 17,
22, 31 and 34 are closed below; 32, 35 and 36 are decided and wait on
a change in QS/400; 6 waits on the first push. The Phase 6 handoff
answered 35 and 36 (below, with what was decided before them) and
left 34, 6, 17, 22, 31 and 32 as they were; Phase 6 raised 37. The
Phase 7 handoff answered 37 for V1 and left the rest of it, and 6, 32,
35 and 36, as they were; Phase 7 raised 38 and 39. Step 0 of Phase 8
closed 38 with QS/400's handoff 18, and the Phase 8 handoff closed 39
as recommended and left 6, 36 and 37 as they were. Phase 8 raised 40
to 43. Step 0 of Phase 9 closed 41 and 42; Phase 9 left 6, 36, 37, 40
and 43 as they were (43 is now answered by the host itself at its
IPL), and raised 44. Phase 10 left them as they were. Phase 11 closed 7
(Secure Boot, below) and added the nightly run to 6. The V1R0M1 handoff
(2026-12-16) had 6 say what CI does today and 40 where the gate is run.

## Open

### 6. The QEMU job in CI (NEEDS-CODY)

What CI does today, on GitHub-hosted runners (`ubuntu-24.04`), each
workflow on a push to `main` and a pull request unless said:

- `ci.yml`: rustfmt, clippy on the host and on musl, the unit tests,
  `build deny`, and every fuzz target for 60 s.
- `qemu.yml`: one job builds the release image, the test image with
  release-style keys, the V1R0M1 update images and QS/400's guest
  image and installation ISO at the pin (cached by the pin and the
  response file), and runs the ISO to its first screen; then one job a
  shard of `.github/qemu-shards.txt` runs its suites against those
  images, the shards side by side. Every suite is in one shard, which
  the images job checks. Every shard passed at `fdbb009`
  (2026-12-14). A hosted runner nests the partitions three levels
  deep; its waits that scale with the boot's are 2.5 times as long
  (`QSVS_BOOT_TIMEOUT=150`).
- `nightly.yml`, at 03:17 UTC and by hand: `qemu.yml` whole, `build
  release` twice from empty and compared, the fuzz targets longer, and
  an hour's soak; its runner is the `QSVS_NIGHTLY_RUNS_ON` variable, one
  line to move it to a self-hosted runner (the workflow's header says
  how). `build doctor` holds each job's suites to the images it builds.
- `release.yml`, on a tag: the release built twice and signed with the
  `release` environment's keys (`docs/RELEASING.md`).

What stays open: a QS/400 guest's IPL that stalls now and then on a
hosted runner (`docs/PHASE11.md`), which a failing suite now keeps the
evidence of. Should it not be explained there, the `partd`, `qs400`
and `network-qs400` shards move to a self-hosted runner on the Dell
machine (Cody's) and the rest stay hosted.

### 37. Management on a VLAN of a switch (answered for V1; NEEDS-CODY after)

Answered by the Phase 7 handoff: **not in V1**, as recommended below.
Whether it is wanted after V1 stays open for Cody.

The management interface is never a switch's uplink, and a switch's
uplink is never taken for management (`docs/NETWORK.md`), so a host
with one network port has internal switches only. The question is
whether management may later ride a VLAN of a switch: the host would
then have an address on a bridge VLAN of its own, beside partitions,
on a port it shares with them, which is the one thing Phase 6 rules out
(the host has no address on any partition network). Recommended: not
in V1; a host that needs outside networks for partitions has a second
port. If it is wanted later, as a VLAN sub-interface of the uplink's
bond that the bridge never sees, with its own trial as `netd` has
today, and never a VLAN a partition is on.

### 40. The joint gate with QS/MC (open)

Phase 8's server is proven from the harness, a console made of QS/400's
own crates (`qsictl`'s link), and from `qsictl`. Whether the host does
what QS/MC needs is proven only when QS/MC pairs with a host and runs a
partition's whole life through it. The gate is run from QS/MC, by its
own harness, against a QS/VS test image at the commit QS/MC pins:
`docs/CONFORMANCE.md` ("For QS/MC's joint gate") is what that harness
is given. It stays open until QS/MC's record names its run.

### 43. The Dell's processor and graviola (NEEDS-CODY)

QSI's TLS is graviola's cryptography, which needs AVX2, ADX, AES and
PCLMULQDQ (QS/400's `docs/QSI.md` section 12). The harness runs QEMU
with the host's processor and has them. The Dell's processor must have
them too, or the server cannot make a handshake: Cody to read its
`/proc/cpuinfo` flags (`avx2 adx aes pclmulqdq`) at its next IPL.
Since Step 0 of Phase 9 the host says the answer itself: a processor
without them posts `A2010010` at the IPL, the server stays down without
touching the cryptography, and Service Tools option 4 says why.

## Decided, waiting on QS/400

### 36. Tape from QS/400 (answered by the Phase 6 handoff)

The virtual tape drive answers what Linux's `st` driver sends, and its
behaviour is shown at the device (`pool-tape`). A save of a library by
QS/400 to it and a restore to another partition were not run: QS/400's
tape code has never met a drive, real or virtual (its `docs/INSTALL.md`
says so), and its handling of the early warning (a block written again
after `ENOSPC`, then `EOV1` labels) needs `st`'s own behaviour past the
warning, which this drive gives as SSC has it. Decided: QS/400's
`INZTAP`, `SAVLIB` and `RSTLIB` against this drive are the first thing
of Phase 10, beside the pass-through to a real one; what QS/400's tape
code needs to change for it is QS/400's, found then. The Phase 6
handoff took it as recommended.

Run in Phase 10's Section 1 (`docs/QS400_GUEST.md`, "Saving and
restoring on tape"): `INZTAP`, `SAVLIB`, `DSPTAP` and `RSTLIB` work
against the drive, from one partition to another and across two
volumes past the early warning, and a protected or unlabelled volume
is refused as it should be. The drive needed no change. **Waiting on
QS/400** for its findings there: a slow request ends the storage
service and the system (T5), a blank volume is a device error (T2), and
the messages sent are not the catalogue's (T1). None blocks a suite.

## Closed

1. **The host reference code range.** Confirmed: families `C2`, `A2`,
   `B2`, `D2`, posted as `REF <code> <text>` (`docs/REFCODES.md`).
2. **How a slot is chosen.** Confirmed: by firmware boot entry, as
   QS/400 does. The A/B record holds the default slot, the pending slot
   and whether it was confirmed (`docs/ARCHITECTURE.md`, the slot rule).
3. **The A/B record's payload.** Defined as version 2
   (`lic/hostdisk/src/record.rs`).
4. **Kernel symbols beyond the Phase 0 list.** Accepted as listed.
   Phase 1's additions are in `docs/PHASE1.md`.
5. **The ISO's file name.** Accepted as `buildkit` names it.
7. **Secure Boot.** Deferred to release engineering, and answered
   there: a release's UKIs are signed with a Secure Boot db key of
   QS/VS's own, its certificate on the media for an operator to enrol
   (`docs/INSTALL.md`); the host runs with Secure Boot on or off and
   says which. A development build's UKIs are not signed
   (`docs/RELEASING.md`).
8. **The location code format.** Accepted as `docs/LOCATION.md` has it:
   `S<slot designation>` where the firmware's SMBIOS slot records cover
   the device, `P<segment>-B<bus>-D<device>-F<function>` otherwise, a
   unit suffix for a disk or an interface, `NOPCI-<kernel name>` for a
   device with no PCI function, and an NVMe disk under native multipath
   placed by its subsystem's first controller. One thing changed with
   the decision: slots that share a designation are not used, so their
   devices take the address form and no two devices can have one code.
   Still to be looked at on real hardware (NEEDS-CODY, in
   `docs/PHASE1.md`): QEMU has no slot records, so the slot form is
   unit-tested only.
9. **Time zones.** Fixed offsets (`UTC`, `UTC+hh:mm`) only, in V1. The
   Phase 2 handoff decided it: the zone affects display on a console
   few people look at, and no zone database is added. Service Tools and
   the installer take an offset (`+01:00`); there is no change for
   summer time. Named zones would be a new value of the same
   `time_zone` key, in a later version.
10. **When a seed applies.** A seed is read as long as the host has no
    `host.toml`, on every host alike. The serial number a host derives
    when DMI gives none moved from `host.toml` to a file of its own,
    `identity.toml`, so keeping it no longer marks the host as
    configured: a seed volume attached after the first IPL is read on
    the next one, under QEMU as on a real server. The handoff named
    `host.toml` for the serial; this departs from it, so that a test
    sees what hardware does. The `static-vlan` suite now seeds on the
    second IPL.
11. **What `attempts` is for.** A pending slot gets one trial IPL. The
    update phase writes `attempts = 1`; PID 1 decrements it on the trial
    and shows it. A slot that failed its trial is not tried again by
    itself: the failure is most likely to repeat, and a host that
    restarts into a trial nobody asked for is worse than one that waits
    for the update to be applied again. The byte stays in the record for
    a later rule. No change.
12. **When the A/B record has no valid copy.** PID 1 posts `A2001030`
    and writes a new record whose default is the slot it booted from.
    The partition has QS/VS's own GPT type and holds nothing else, the
    code is in the history, and a host that says the same thing at every
    IPL until a console exists to repair it helps nobody. No change.
13. **Two names in QS/400's `netlink`.** Closed with the pin of Phase 2:
    QS/400's handoff 14 made the crate neutral, and `Route::new` takes
    the route's protocol from its caller. `netd` passes `RTPROT_STATIC`
    or `RTPROT_DHCP` there and sets nothing by hand; it still does not
    use the `nft` module, whose table name is the caller's too now.
14. **The test image is a second kernel build.** Kept. That no file of
    a test build can be among the release artifacts is worth more than
    the three gigabytes and the one kernel build it costs on a clean
    machine. A shared kernel tree would need a `Product` field in
    `buildkit` for the output directory; to be asked for only if the
    build time becomes a burden.
15. **Ctrl-Alt-Del.** Ignored. PID 1 still takes the key from the kernel
    (`CAD_OFF`), so it cannot reset the machine under a mounted `/data`,
    and says `Ctrl-Alt-Del ignored` on the console and in the log. It
    was an orderly restart before; on a host that runs partitions, three
    keys pressed at the wrong keyboard should not end them all. The
    shutdown triggers are the handoff's three: the control socket,
    `SIGTERM` to PID 1 and the power button.

16. **What brings menu options 4 and 8.** The phases have numbers now
    (`CLAUDE.md` has the table, 0 to 11). Option 4, management console
    pairing, comes with Phase 8, the QSI host server; option 8, service
    functions, with Phase 9, service and code update. The menu and its
    message lines say `Phase 8` and `Phase 9`, and so does
    `docs/SERVICETOOLS.md`.
18. **Whose the load source is.** Every appliance's: QS/MC gets the
    same mirrored load source. The layout moved from `lic/hostdisk` to
    `base/loadsource` and the storage service's engine from
    `lic/qsvsstgd` to `base/stgd`. What is an appliance's own (the GPT
    types and names of the record and data partitions, the ESP's vendor
    directory, label and volume id, the magics of the A/B record, of
    the set's label and of the resume map, the seed of a built image's
    GUIDs) is `appliance::LoadSourceNames`, part of the `Appliance`
    description; QS/VS's values are `release::LOAD_SOURCE`, the bytes
    they were, and a test holds them there. `lic/qsvsstgd` is the
    binary that runs the engine as QS/VS, with QS/VS's inventory for
    the disks' serial numbers and location codes; `lic/hostdisk` is
    gone. The storage service's reference codes go through
    `appliance::Event` like the other base services'. Each appliance
    keeps its own member label, under its own magic: there is no
    shared on-disk label written by `protect`.
20. **A pair where each disk ran alone.** Confirmed as built on
    2026-11-13: no winner is picked (`base/loadsource/src/set.rs`,
    `apart`). The storage service posts `A2003040` and assembles
    nothing, PID 1 mounts no `/data` and starts no other service, and
    the console asks which unit to keep, without limit and without a
    sign-on: being at the console is the authority, as for the
    installer. A disk that ran alone while the other was merely away
    is still taken as the newer one without a question. The A/B
    record still follows the higher sequence of the two disks. The
    label is version 2, with the time written; no release from before
    it has shipped.
21. **PID 1 does not supervise during its own IPL steps.** Left as it
    is: the steps between the storage service being ready and the
    services being started (`/data` mounted, the clock, the seed, the
    state, the identity) run without the loop, for about a second at
    an IPL. A storage service that ended exactly then is started again
    when they are done.
29. **Seven bytes at the reset vector.** Kept, on 2026-11-13. An
    unmodified QS/400 restarts by a jump to the reset vector
    (`docs/QS400_GUEST.md`), and `qsvmm` keeps seven bytes there that
    pulse the reset line it already has (`docs/VMM.md`). "No guest
    firmware" stands as it was meant: nothing of the VMM's runs before
    the guest's kernel, and the IPL is the VMM's. A QS/400 that
    restarts by the ACPI reset register in a partition would make them
    unused, not wrong; ACPI that is not hardware-reduced was not taken.
23. **The side of a partition's next IPL.** Closed with the pin of
    Phase 4 (`e035bea`): QS/400 records the side for one IPL and the
    default side in its LIC record when it has no firmware
    (`licpart::IplSource`), and the IPL loader takes it, once an
    activation (`vmm/ipl/src/lic.rs`). A profile's `recorded` source
    is what the partition itself asked for; side A or B in an
    activation overrides it and leaves the record alone. The suite
    `partition-recorded` shows it from the guest's side.
24. **What QS/VS restates of QS/400.** Nothing any more: the console
    mode is `licpart::ConsoleMode`, and the sides' paths are
    `diskimg::SLOT_A_UKI` and `SLOT_B_UKI`.
25. **A partition's identity.** QS/VS writes SMBIOS tables for each
    partition: the manufacturer `Quartz Systems`, the product `QS/VS
    partition`, and a system serial number made once, when the
    partition is created, from the host's serial number and the
    partition's ID, in the format `QSRLNBR` holds; it is in the
    definition and never changes (`docs/PROFILE.md`, `docs/VMM.md`).
    QS/400 at `e035bea` reads it as it is (`docs/QS400_GUEST.md`).
26. **Which disks the host takes.** The disk it IPLed from and the
    members that disk's label names, and no other
    (`base/loadsource/src/own.rs`). The disk of the IPL is the one the
    firmware's `BootCurrent` entry names, by the PCI functions of its
    device path or the GUID of its ESP; with no firmware to ask it is
    the first disk in name order that has the three partitions. The
    harness's wrapper around guest images is gone, and the suite
    `partition-own-disks` shows a guest's disk with QS/VS's own
    partitions and identifiers left as it was.
27. **Whose the keylock is.** The host's. The definition holds it, it
    is written to the LIC record at every activation, and what the
    guest sets for itself lasts until the next one
    (`partition-attributes`).
28. **One user for every partition.** Each partition's `qsvmm` runs as
    its own user and group, 23000 plus the partition's ID; its serial
    log and its console socket are in directories of that user alone
    (`partition-isolation`).
19. **Resynchronization after a power loss is the whole partition.**
    Closed with the pin of Phase 5 (`0fc8afa`): QS/400's handoff 15
    gives `protect`'s mirrored set a write-intent bitmap, and the
    mirrored load source keeps it in the tails of the set label's two
    copies, which the label never reaches: the set's map in the first,
    the map of a member out of service in the second
    (`base/loadsource/src/intent.rs`). Nothing an installed host has on
    disk moved; a host installed before reads zeros there, takes every
    region as dirty once, and keeps the map from then. After a power
    loss only the regions the map has set are copied, from the first
    unit in step to the other, and a stale unit comes back by what was
    written while it was away. The suite `mirror-power-pull` shows the
    copy bounded after each of its twenty cuts.

30. **What a profile's IPL type is.** Confirmed as built (Phase 5
    handoff): `attended` or `unattended`, with the keylock in manual
    making an IPL attended whatever the profile says
    (`docs/PROFILE.md`).
33. **What a processing unit is worth where a core has two threads.**
    Confirmed as built (Phase 5 handoff): a capped partition's quota is
    its units times two in thread time, exact under full load.
    `docs/RESOURCES.md` says what a load that keeps one thread busy
    gets.
17. **The host identity's key.** Decided on 2026-11-14: it stays
    Ed25519. QSI's TLS stack (Phase 8) is to take Ed25519 certificates:
    TLS 1.3 has the scheme, a pure-Rust provider has it, and QS/MC, the
    only peer, is Quartz's own. A host installed now keeps the identity
    it made. Were the stack chosen in Phase 8 not to take it after all,
    the fallback is as before: a P-256 identity, made again at the next
    IPL of every host.
22. **Who owns the service tools users.** Decided on 2026-11-14: PID 1,
    as it owns the host's settings. The console and, in Phase 8, the
    QSI host server ask it to add, change and remove a user and to
    check a sign-on; nothing else opens the users' store, and the rule
    that the local console edits no state file then holds for the users
    too. Built with the QSI host server in Phase 8, which is the first
    second client; until then `svc/tools` keeps them as now.
31. **A VMM ended by a signal the partition manager did not send.** Left
    as it is (Phase 5 handoff): Not activated, as for its own request.
    Nothing in a release image sends that signal.
34. **A held partition's state for QS/MC.** Confirmed on 2026-11-14:
    Running, with `A2005160` as its current reference code until it goes
    on by itself, as built (`docs/STORAGE.md`). QSI carries the state
    and the code; QS/MC shows the code beside the state.
32. **The kernel is built for 64 threads.** Closed with the pin at the
    end of Phase 6 (`a9d5c8a`): `NR_CPUS=512`, enough for a two-socket
    host of 128 cores a socket with SMT, in QS/400's kernel fragment and
    in `kernel/config/qsvs.config`, each in a commit of its own. A
    partition's guest sees more than 64 processors when its QS/400 is
    built at that commit or later.
35. **A copy of a virtual disk.** Decided on 2026-11-14, as
    recommended: a pool made since the end of Phase 6 is made with
    `xfsfmt`'s reflink option and the reverse mapping it takes
    (QS/400 `a9d5c8a`), about 1.8% of the pool reserved at mount. The
    copy itself, by `FICLONE`, is a request of the pool service's when
    QS/MC needs template partitions; a pool made before copies by
    bytes (`docs/STORAGE.md`).
38. **How long a system is given to open its service channel.** Closed
    in Step 0 of Phase 8 with QS/400's handoff 18, which has a system
    say in its LIC record whether it has a channel (TLV `0x010C`,
    `licpart::ServiceChannel`). The IPL loader reads it and `qsvmm`
    reports it (`CHANNEL`, `docs/VMM.md`): a system that says it has one
    is Starting until it reports its IPL complete, with no guess; one
    that says it has none is Running once its kernel is entered. A
    record without the TLV (a system older than handoff 18, a blank
    disk, an IPL from media) is waited for `channel_wait_secs` as
    before, though QS/400's `docs/QSID.md` reads a missing TLV as no
    channel: a handoff 17 system has one and does not say so.
39. **A held partition and the host's restart.** Closed by the Phase 8
    handoff, as recommended: kept so for V1. A partition held with its
    memory stays held until an operator dumps it, shuts it down or
    restarts it; the host's own shut down ends it immediately, and its
    memory is gone at the next IPL. QS/MC may later offer "dump and
    restart on a terminal code" as a partition's setting, which is
    function 22 asked by the host itself.
42. **An event log that begins at a number.** Closed in Step 0 of
    Phase 9 with QS/400's handoff 19: a server started again takes its
    log up with `qsisess::EventLog::resume`, the events it kept with
    their own numbers and the next after them. The placeholders are
    gone; a console resumes as before the restart, or reads everything
    again when the log no longer reaches back to its number
    (`docs/QSISERVER.md`).
41. **What the services say while the server is down.** Closed in Step
    0 of Phase 9, as recommended: the server keeps what its log last
    said of each partition, pool and switch and of the host's history,
    and on taking up a source pushes what changed while it was away
    (`docs/QSISERVER.md`). A console that resumes after a restart of
    the server misses nothing.
44. **A partition's creation time across a capture.** Closed by the
    Phase 10 handoff, kept as recommended: a partition put back on a
    host installed again is a new partition there, made then, and its
    `created` is that time. A console that keeps its own record of when
    a partition was first made keeps it beside the capture.
