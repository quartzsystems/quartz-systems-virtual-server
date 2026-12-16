# Phase 11: release engineering and hardening

The record of Phase 11. Phases 0 to 10 are `docs/PHASE0.md` to
`docs/PHASE10.md`; what they say still holds, except where this says
what changed.

Phase 11 adds no function. It moves the pin to QS/400's `main`, explains
the faults of a partition's kernel seen since Phase 3, confines the VMM
and narrows every service's rights, hardens the kernel and the file
systems, signs a release for update and for Secure Boot, builds a
release twice and compares, fuzzes every reader of guest bytes for four
hours, soaks a host, takes it to its limits, keeps baselines, and
writes what an operator and a qualifier read. The version stays 1.0.0
(`V1R0M0`); the tag is Cody's.

## Step 0

### The pin

QS/400 `423c65dea0b8c9fab3d2c3efaba6e9f27e679c99`, its `main` as the
phase began, with its handoff 21: the tape findings of Phase 10 (a blank
volume is one with no labels, the media and save messages as catalogue
entries, a slow request's fault point; `docs/QS400_GUEST.md` T1, T2,
T5). Every `rev =` moved to it in one commit of its own (`1d4236c`),
before anything else of the phase; nothing of QS/VS's had to change for
it. The kernel pin is QS/400's at that commit, unchanged
(`kernel/VERSION` 6.18.55), and `NR_CPUS` was already 512, so question
32 stays closed.

### Every earlier suite on the new pin

In a clone at `1d4236c` with its own target, one suite at a time, 72
suites passed and 6 failed (`mirror-power-pull`, `partition-ipl-b`,
`partition-kill`, `partition-recorded`, `pool-power-pull`, `net-qs400`,
the last by its hour's timeout) before the run was stopped, on Cody's
word, so that the release could be cut; the other 69 were not run. Each
of the six had failed while another suite's QEMU or a build ran beside
it; none was run again alone.

## What exists

### Section 1: the faults of a partition's kernel

`soak-faults` (`tools/conformance/src/suite/soak`) starts partitions
over and over under load, three levels deep, for as long as it is given:
copies of the test image running the soak's load (`qsvshook soak`:
memory filled and checked, processes made and ended, a disk written
and read back, multicast on an internal switch) and copies of QS/400.
Every line of a partition's that names a fault, and every partition
held in Error, is a fault: the partition is dumped, its dump copied out
and read (`soak/core.rs`: the faulting RIP's bytes in the dump against
the kernel image's), and it is started again. The report is a line of
JSON a round, with the faults a thousand IPLs and an hour. The VMM's
test hooks give the controls: `smallpages` (ordinary pages),
`norng` and `noconsole` (a device removed), a profile without
adapters, one processor, `QSVS_NO_IOMMU`; and `holdrestart` holds a
guest that restarts so its memory can be dumped. The same load runs one
level less deep with `qsvmm` started straight in WSL.

<!-- results and the conclusion: below, "The faults explained" -->

### Section 2: the VMM confined

`vmm/qsvmm/src/confine` and `sys.rs` (`docs/SECURITY.md`, "The VMM
confined"): namespaces of its own, an empty read-only root with its
own log directory bound in it, its partition's user with no capability
and no new privileges, then a seccomp filter of every call, which each
kind of thread narrows as it starts. A test image's `confinelearn` hook
reports a refused call instead of ending the VMM; its `try` hook makes a
forbidden call on request. The partition manager posts `A2005190` for a
VMM ended by its filter, and its problem opens (`QVS5155`).

Each service of PID 1's table keeps only the capabilities its row
names, its bounding set dropped and no new privileges set before it is
started (`base/supervise/src/table/caps.rs`); the table and the reason
for each are in `docs/SECURITY.md`, "The services".

### Section 3: the host hardened

- The kernel's hardening, each option with its reason and its cost
  (`docs/SECURITY.md`, "Kernel"), required by the build
  (`tools/build/src/product/kernel.rs`). No modules, no `kexec`, no
  `/dev/mem`, no debug file system, no BPF system call, no user
  namespaces; `dmesg` restricted; an oops is a panic.
- The root is read-only once the services start; `/data` and the pools
  are mounted with no set-user-ID, no device and nothing executable.
- A host panic's last messages are kept by the firmware (`pstore`),
  moved to `/data/log/panics` at the next IPL, posted (`A2001005`,
  its problem `QVS5156`) and in the next host dump.
- QSI's limits, TLS, pairing and request log reviewed against
  `docs/QSISERVER.md` (`docs/SECURITY.md`, "The service interface").
- A partition's huge pages hold nothing of the one before
  (`memory-clean`).

### Section 4: signing

`docs/RELEASING.md`: a release signing key (ed25519) and a Secure Boot
db key; `build release` refuses a development key; an image signed with
one posts `A2001002` at every IPL and says so on the status screen and
in QSI's `identify`. The UKIs are signed with QS/400's `pesign`, the
certificate is at the media's root, and the installer's summary and
Service Tools' status screen say whether Secure Boot is on
(`docs/INSTALL.md`, "Secure Boot").

### Section 5: the release build and the stream

`build release` (`tools/build/src/image/release.rs`), `build keys`,
`build stream add|verify` and `base/stream`, the stream's signed index.
The host fetches nothing (`docs/ARCHITECTURE.md`, Outbound).

### Section 6: update across releases

`svc-update-migrate` (a release whose partition definitions are schema
version 2, updated to and rolled back from) and `svc-update-keys` (a
release trusting a second key, an image signed by it accepted, one
signed by a third refused with `QVS5301`), beside Phase 9's update
suites.

### Section 7: fuzzing

Every target four hours (`build fuzz --all`), the corpora kept in
`tools/fuzz/corpus` within a limit (`tools/fuzz/src/corpus.rs`: 64
files and 128 KiB a target), and four targets added: the seed file, a
pool's member label, the load source's set label, and a console's
pairing.

### Section 8: soaks and power

`soak-day` (a host worked by a script for a day: activations,
restarts, console views, uploads, dumps, entitlement changes,
pairings) and `power-writers` (the power pulled thirty times while
every writer the earlier pulls did not cover is busy).

### Section 9: limits and baselines

`limits` (each limit reached in one host, and one past it refused) and
`baselines` (named only: the numbers below).

### Section 10: what was carried

The watch of a found VMM's control group is an event now
(`part/partd/src/serve/watch.rs`). An adapter's unit numbers having no
gaps stays the rule (`docs/PROFILE.md`); NUMA placement and 1 GiB pages
are left for after V1 (`docs/RESOURCES.md`, the release notes).

### Section 11: documents and audits

`build doctor` checks that the catalogue, `docs/REFCODES.md` and the
problem table agree, that every panel has help, and that no other
vendor's product name is in the tree (`tools/build/src/host/catalogue.rs`,
`wording.rs`). The release carries `catalogue.json` with its schema
(`docs/catalogue.schema.json`). New: `docs/OPERATIONS.md`,
`docs/QUALIFICATION.md`, `docs/SECURITY.md`, `docs/RELEASING.md`,
`docs/RELEASE_NOTES_V1R0M0.md`.

### Section 12: CI

`.github/workflows/nightly.yml`: every suite through `qemu.yml`, the
release built twice with test keys and a refusal, the stream, the
update suites, every fuzz target and an hour's soak. Its runner is one
repository variable (`QSVS_NIGHTLY_RUNS_ON`).

## The release

V1R0M0 was cut on 2026-11-18 from `00848cc`, in a clean clone, with
the release keys Cody keeps (`docs/RELEASING.md`): the release signing
key `a277697cd9a6bade91fd3c7905998a76cfcb42721b149ac12def24822c6ca671`
and the Secure Boot db certificate of SHA-256
`74:22:4E:A1:CD:81:BF:45:91:2A:F1:C0:BF:2E:0F:73:19:B3:87:D5:D4:C0:05:67:1A:B7:3A:37:26:98:CE:34`.
`build release 1.0.0` built it twice from clean and found its 12 files
the same byte for byte (1505 s for both); `SHA256SUMS` checks, and the
stream's index verifies. Its ISO is `QSVS-V1R0M0-b7b2765f0e44.iso`, its
update image `QSVS-V1R0M0-update-824eb048f9b4.upd`. A tag `v1.0.0`
publishes it from `.github/workflows/release.yml` with the same keys as
the `release` environment's secrets.

Before it, with test keys at `82f1d19`: `build release` refused no
keys, no Secure Boot key and another version; built twice the same;
the stream refused an index signed by a key it did not trust and one
with a digit of a sum changed.

## Not done

The release was cut before the phase's long runs ended, on Cody's word.
What they would have shown is not shown:

- `BLOCKED(phase11)`: Section 1 has no conclusion. One depth-2 soak
  (`qsvmm` in WSL, ordinary pages, 69 IPLs) had one fault: three words
  of two processes' memory, each at offset 0xf80 of its page with bit
  20 set, as a write through a stale translation would leave; WSL had
  migrated 65 million pages by then. The control with huge pages and
  the depth-3 soak with its controls were stopped. QEMU at the same
  depth was not run: no host here has QEMU in it.
- `BLOCKED(phase11)`: the fuzz targets ran about 3.5 hours of 24 (four
  at a time), with no finding; the corpus was not saved.
- `BLOCKED(phase11)`: not run: `soak-day`, `baselines` (and the cost
  of the hardening), the Secure Boot suite on the release, and the
  acceptance run of every suite on HEAD from empty targets.
  `power-writers`, `limits`, `memory-clean`, `svc-update-migrate`,
  `svc-update-keys` and `vmm-confined` have passed since, and the
  golden screens have the Secure Boot row (below, 2026-11-19).
- `NEEDS-CODY`: the Dell's qualification (`docs/QUALIFICATION.md`),
  the fortnight's soak among it; the trademark review of the names; the
  first push of CI; the joint gate with QS/MC.

## 2026-11-19: the base follow-ups for QS/MC

After V1R0M0, not part of it: what QS/MC's `docs/OPEN_QUESTIONS.md`
asked of QS/VS's `base/` (its items 3, 4, 5, 11 and 12), at the same
QS/400 pin.

### What moved

- The processor check is `base/processor` (`9e35754`): `NEEDED`,
  `lacking`, `lacking_from`. PID 1, the QSI server and Service Tools
  keep their words; `qsi/local` re-exports it.
- The QEMU driver is `base/qemu` (`650a6b7`): launch, OVMF and the
  variable store, the serial port and its waits, the monitor, disks,
  NICs, removable volumes, power pulls. Every environment variable's
  name is its caller's; QS/VS's harness keeps the `QSVS_` ones in
  `tools/conformance/src/qemu`. An ISO is booted from a virtio-scsi
  CD-ROM, not q35's IDE one, which hung in OVMF on a share of starts;
  that is not known to be fixed for a real drive
  (`docs/QUALIFICATION.md`, section 3).
- The neutral part of the inventory is `base/inventory` (`267c0bd`):
  processors and their threads, memory, disks, interfaces, PCI
  devices' identities, DMI, the location codes. `lic/hostinv` keeps a
  hypervisor's fields: isolation groups, resets and interrupts, the
  IOMMU, huge pages, tape drives. The installer's disk choices and the
  console's link choices are made from its lists.
- `base/netd` manages a list of interfaces, each with a role the
  appliance names (`bd9a4ea`). `network.toml` is version 2 (an
  `[[interface]]` table each, with `carries_route`, `carries_dns` and
  `carries_time`); version 1 migrates to one interface with nothing
  else changed, and a seed's `[network]` is read in either form. QS/VS
  names one role, `management`. A reload or a change on trial remakes
  only the interfaces that changed. Nothing new listens.
- `base/netd` has a second way to apply a change, for a console
  reached over the network it changes (QS/MC's item 24):
  `apply_confirmed` keeps it only when `confirm` is called within its
  window, and takes it back when the window ends whatever carrier and
  address say. `apply`, which keeps a change once its interfaces have
  carrier and an address, is unchanged, and is what QS/VS's local
  console uses. A unit test drives a static change that works but is
  never confirmed to its window's end, where it is taken back and
  nothing is written, and one confirmed within it, which is written
  (`manage/tests.rs`).
- The neutrality check covers the new crates, and a `base/` crate may
  depend on no crate of this repository outside `base/` (it said
  `lic/` before). `build fixture` builds QSDEMO (`tools/fixture`), an
  appliance outside the workspace, from `processor`, `qemu`,
  `inventory`, `netd` and `state` as git dependencies at HEAD; at
  `992e100` it built with 7 base crates and none outside `base/`, and
  each of its parts held.

### debugfs

V1R0M0's kernel has debugfs: its `.config` has `CONFIG_DEBUG_FS=y`
though the fragment turns it off, because `x86_64_defconfig` turns on
`BLK_DEV_IO_TRACE`, which selects it, and the build's check did not
list it. Of the sixteen symbols that select `DEBUG_FS`, that was the
only one on. The fragment turns it off now (`20cf33d`), and the check
lists every symbol the fragment turns off, so one a default selects
back on fails the build. Against V1R0M0's `.config`, the symbols the
fragment turns off that were on: `DEBUG_FS` alone. In an older target
of the phase, `IPV6_SIT` too, which `9f11fd5` had already left out. A
test image's kernel keeps debugfs, by its own fragment
(`kernel.rs`, `TEST_ON`). The kernel built since has neither symbol.

### What running every suite found

Phase 11 cut V1R0M0 without running every suite on its HEAD. Running
them found these, each fixed here:

- The root is read-only, so the resolver's file could not be written:
  `/etc` is a tmpfs (`cb5b973`; `dhcp`, `installed-base`).
- The VMM's seccomp filter refused vhost-net's `VHOST_SET_OWNER` and
  `VHOST_SET_MEM_TABLE`, and a worker thread's kick: every partition
  with an adapter ended with `A2005190` (`fd2761e`; the network
  suites, `pool-full`).
- The golden screens lacked the Secure Boot row (`1e0727a`).
- Service Tools had lost `SYS_ADMIN`, so option 8 could not mount a
  removable volume, for an update image or a dump (`4154293`;
  `svc-tools`).
- A partition at its limits could not be activated, by three faults
  of `partd` and the pool service: a hold's files went on one byte,
  which carries 16 (`0f1f8a5`); a VMM given more than 61 files had
  its control group's file closed under it, so it started outside its
  group or not at all (`036568a`); and an adapter's virtual disks were
  kept one to a slot, so a profile with two pool disks on one adapter
  gave the VMM the wrong files (`4481b44`). `limits` passes.
- The suites: `power-writers` waited for "Base ready" twice
  (`602e5fb`); `qsi-events` took the last event from a link that had
  seen none (`c83338e`); the tape suites took QS/400's messages from
  before the pin, and its next-volume inquiries `CPA4088` and
  `CPA4089` were not answered from the reply list (`ed04605`,
  `e45d0c7`, `94d742e`).

All 154 suites of Phases 0 to 11 ran, each alone, on images of this
work. Every one has passed but `pio-tape-span` and `pio-tape-volumes`,
not on one build: those that failed were run again on the next.
`net-tagged`, `net-counters`, `service-console`, `memory-clean` and
`qsi-hostile` each failed once and passed when run again:
`net-tagged` and `service-console` by a partition's kernel panic
(Section 1), `memory-clean` by an activation slower than the hook
channel's 30 s, `net-counters` (a tap gone) and `qsi-hostile` (a TLS
connection ended) with no cause found. The acceptance run on
one build, from empty targets, is the next pin's.

### Not done here

- `BLOCKED(phase11)`: `pio-tape-span` (its next-volume reply, fixed
  in the suite, not yet run) and `pio-tape-volumes` (QS/400's console
  lost the session or a typed line in the middle of the suite).
- `BLOCKED(phase11)`: QS/MC's newer asks of QS/VS, after this work
  began: a frame capture of the user network's NIC in `base/qemu` and
  `cpu` honoured without KVM (its item 4), a write-intent map for a
  member absent at assembly (its item 13, QS/400's `protect` first),
  and `base/stgd` looking for the load-source disks once a start (its
  item 14).

## 2026-11-19: the pin at QS/400's handoff 22

### The pin

QS/400 `155aba213638b178cb730cff4a4113ef1d8fb525`, its `main` of
2026-11-19, with its handoff 22 (`2f9a3c3`): its web layer made
neutral, and `x509kit`, the certificates without the store. Every
`rev =` moved to it in one commit of its own (`982cc83`). Of the
crates QS/VS takes, `certs` changed (it takes `x509kit` now) and
`tls` under it; nothing else, and the kernel pin is the same
(`kernel/VERSION` 6.18.55). `x509kit` is pure Rust: `build deny`
passes.

What the pin broke here: `lic/release/NOTICES.txt` did not list
`x509kit` (`4629dbf`). And `build fixture` found this repository's
crates by the name of its folder, so it failed in a clone of another
name; it finds them by the repository's URL now (`2fe7583`). Nothing
had its cause in QS/400.

### From empty targets

In a clean clone at `2fe7583` on ext4 in WSL, every target empty, the
signing key of the reproducibility runs, QS/400's guest image and ISO
built at the same commit (`qs400-V1R1M0-434e2d0f2249.img`,
`QS400-V1R1M0-19dc6f9c6a83.iso` with `pool-install.rsp`, 35 minutes),
the update images of the next release built from the clone. Host:
rustc 1.98.0, clang 21.1.8, QEMU 10.2.1, cargo-deny 0.20.2, kernel
6.18.33.2-microsoft-standard-WSL2, 12 processors. QS/MC's suites ran
in the same WSL at the same time.

`build doctor`, `build deny`, `cargo fmt --check`, both clippy runs,
`cargo test --workspace`, `build notices --check` and `build fixture`
passed. Of the 154 suites of Phases 0 to 11, each run alone, 142
passed and 12 failed. Run again alone on images of `bb85ac5`, with
four network suites for `base/netd`'s change (`dhcp`, `static-vlan`,
`tools-network`, `net-management`), 15 of 16 passed:

| Suite | First run | Again |
|---|---|---|
| `installed-base` | the inventory read before the link had carrier | pass |
| `svc-update` | QS/400 held in storage management recovery | pass |
| `partition-attributes` | QS/400's storage service panicked after its IPL (`UserProfile has no field Magic`), its code the same at both pins | pass |
| `net-host-unreachable`, `net-vmm-kill`, `service-dumps`, `memory-clean` | a partition's kernel faulted (Section 1) | pass |
| `qsi-families` | QS/400 did not reach its IPL complete | pass |
| `qsi-power` | QS/400's storage service ended (`B1001060`) | pass |
| `qsi-qsictl` | `qsictl` was not built by the run | pass |
| `pio-tape-volumes` | QS/400's `CPF3770` on an ASCII-labelled volume, which the suite did not list (`bb85ac5`) | pass |
| `service-hostile` | the hostile system's kernel faulted | its PID 1 faulted (SIGSEGV) |

So every suite has passed at the pin but `service-hostile`, which
failed twice in the hostile system itself, by two faults unlike each
other: Section 1's, which these runs met far more often than the
morning's. `pio-tape-span` and `pio-tape-save` passed at the pin with
the suites' fixes of the morning.

### The release

`build release 1.0.0` in a clean clone at `bb85ac5`, with the test keys
(the release signing key of a test set, trusting its second key; its
Secure Boot db certificate of SHA-256
`D9:64:31:39:01:C7:A3:28:E7:1F:07:16:F6:A0:7E:48:DD:A3:1F:99:9C:C4:3D:B9:F6:A0:49:E3:08:7B:03:F3`),
built it twice from empty and found its 12 files the same byte for
byte (1498 s for both). `SHA256SUMS` checks. The kernel's `.config`
has neither `DEBUG_FS` nor `BLK_DEV_IO_TRACE`, and no other symbol the
fragment turns off.

| File | SHA-256 |
|---|---|
| `MANIFEST.json` | `f6b048e385fce9c0796c8161d2b964b929d4a49fdc1200e6d749208c53e03171` |
| `MANIFEST.sig` | `5252f8f0fbb0beba362dd7057a03764ca0f3657ec29649f1355e2ceafdc4b1de` |
| `NOTICES.txt` | `37334a6b79aac22a12dd700c7a04e4d2f5ae1958bab12c814a3732394604efaf` |
| `QSVS-V1R0M0-91ca538bb761.iso` | `819790f97d470bf0dc12fc103550e4f62194751dba203c20879dabaf524f4b65` |
| `QSVS-V1R0M0-update-527020370e51.upd` | `527020370e5191bd12c35fc2b8509fb9fb5ae24ea0f25b4737975d46972578ab` |
| `RELEASE_NOTES_V1R0M0.md` | `dc4f4195f4cf3152cb08016d4323a9444aab30b36629fc77554e4b932b305461` |
| `catalogue.json` | `19f70527ef6bdc8ac2fc1da781abe53eda0a8311b5771bd677bb48f9c73bb9bb` |
| `catalogue.schema.json` | `21584e8d75a2fdb60d264b08742726cc70e635b8a9d5e3e3fef817350c33c138` |
| `qsvs-db.cer` | `d964313901c7a328e71f0716f6a07e48dda31f999cc43db9f6a049e3087b03f3` |
| `stream/index.toml` | `0a3da8988c19247884654bc8dd09d19da9e7f76a6ef841078635f86e9175f28f` |

Why they are new against V1R0M0's: the code differs (the base
follow-ups of the morning, the kernel without debugfs, the fixes the
suites found, `base/netd`'s confirmed change, the pin and `x509kit` in
the notices), and these are signed with test keys, not the release
keys Cody keeps, so every signed file and the ISO differ from what
those would give. A release of this code is cut with them
(`docs/RELEASING.md`).

### Not done

- `service-hostile` had not passed at this pin, and the suites were
  not run on one build from empty: both are answered at the pin of
  handoff 23 (below).
- `BLOCKED(phase11)`: QS/MC's newer asks of QS/VS, its items 4, 13
  and 14 (above).

## 2026-11-20: the pin at QS/400's handoff 23

QS/400 `cb58b010a8b96ac48a66e06079e1ff4e4af371c7`, its `main` of
2026-11-20 with its handoff 23 (`cb58b01`), seven commits past
`155aba2`: `termlook` (a terminal's look, its screen and script) and
`srcdata` (the reference codes as data) made neutral, and its fixture
given a terminal page. The pin was at `3fba6cf` (`a3ab02d`) for the
morning, before the handoff's documents landed. QS/VS takes neither.
No crate QS/VS takes changed in its source; under `buildkit` only its own fixture and a
test did. The kernel pin is the same. Every `rev =` moved in one
commit each time; `Cargo.lock` changed in the revs only.

### From empty targets

In a clean clone at `3feacb0` (the pin) on ext4 in WSL, every target
empty, the signing key of the reproducibility runs, QS/400's guest
image and ISO built at `cb58b01` (`qs400-V1R1M0-57ac22978d4d.img`,
`QS400-V1R1M0-6097ac178e7b.iso` with `pool-install.rsp`, 36 minutes),
the update images of the next release built from the clone. Host:
rustc 1.98.0, clang 21.1.8, QEMU 10.2.1, cargo-deny 0.20.2, kernel
6.18.33.2-microsoft-standard-WSL2, 12 processors.

`build doctor`, `build deny`, `cargo fmt --check`, both clippy runs,
`cargo test --workspace`, `build notices --check` and `build fixture`
passed. Of the 154 suites, each run alone, 147 passed and 7 failed;
run again alone on the same build, 6 of the 7 passed:

| Suite | First run | Again |
|---|---|---|
| `partition-attributes` | QS/400's `IPL Options` never came | pass |
| `partition-recorded` | the partition's processor triple faulted (`A2005170`) | pass |
| `service-states` | a partition's kernel faulted (Section 1) | pass |
| `service-dumps` | QS/400's storage service ended (`B1001060`) | pass |
| `qsi-hostile` | TLS ended early while WSL refused new sessions under load | pass |
| `memory-clean` | `partd`'s channel answered `EAGAIN` under the same load | pass |
| `qsi-two-consoles` | the second console closed (`QSI0107`) | the same |

`qsi-two-consoles` waited on the first console for the partition to
run and never read the second, which the host closes when it hears
nothing for 45 s (`qsisess`'s `timeout_ms`, the same at both pins): a
QS/400 IPL longer than that failed it. It reads both now (`ee1b077`)
and passed three times of three on the same build. `service-hostile`,
which failed twice at the last pin, passed.

So every suite has passed at the pin, `qsi-two-consoles` with the
suite's fix.

### The release

`build release 1.0.0` in a clean clone at `3feacb0`, with the test
keys (the release signing key of a test set, trusting its second
key; its Secure Boot db certificate of SHA-256
`D9:64:31:39:01:C7:A3:28:E7:1F:07:16:F6:A0:7E:48:DD:A3:1F:99:9C:C4:3D:B9:F6:A0:49:E3:08:7B:03:F3`),
built it twice from empty and found its 12 files the same byte for
byte (1040 s for both). `SHA256SUMS` checks. The kernel's `.config`
has neither `DEBUG_FS` nor `BLK_DEV_IO_TRACE`, and no other symbol the
fragment turns off.

| File | SHA-256 |
|---|---|
| `MANIFEST.json` | `d09edc72d3e4d7f156cd56adde1274dbcb75ce141122fac46e603151cd5960c7` |
| `MANIFEST.sig` | `1818cdfb8fb2698931a411998ac55291fa3ac59b5a087f75a364ce3946ac618d` |
| `NOTICES.txt` | `37334a6b79aac22a12dd700c7a04e4d2f5ae1958bab12c814a3732394604efaf` |
| `QSVS-V1R0M0-26b2658a513e.iso` | `c9d5a0ef7dd7cb83c5a6c24360e6bbb16438634a3377487c57c0d2d2e4d1edb0` |
| `QSVS-V1R0M0-update-71dffc944984.upd` | `71dffc94498444694265c7ef96bdb64cf4c5fcecdcd0b5ea0a8a4380cfb533e4` |
| `RELEASE_NOTES_V1R0M0.md` | `dc4f4195f4cf3152cb08016d4323a9444aab30b36629fc77554e4b932b305461` |
| `catalogue.json` | `0ba154343884a7f10bb4c20008d33a64687a76acdb223bcd3212b75abf6dd794` |
| `catalogue.schema.json` | `21584e8d75a2fdb60d264b08742726cc70e635b8a9d5e3e3fef817350c33c138` |
| `qsvs-db.cer` | `d964313901c7a328e71f0716f6a07e48dda31f999cc43db9f6a049e3087b03f3` |
| `stream/index.toml` | `a5a1ee1b5860efb6959d144d0b71a9a3a70b348da3bda5b2af03448e489033b3` |

Against handoff 22's: the notices, the release notes, the schema and
the certificate are the same. The rest differ by the commit: the
build ID is in the catalogue, the manifest and the images, and the
code differs by the pin and the network change kept only when
confirmed (`ff181be`). `ee1b077` changes a suite only, nothing a
release holds.

### Not done

Nothing new at this pin: QS/MC's items 4, 13 and 14 stay open
(above).

## 2026-11-20: the catalogue alone, for QS/MC

QS/MC's Phase 4 explains a host's reference codes and messages from the
catalogue a release carries, at the commit it pins. `build catalogue
FILE` writes the same file without a release (`tools/build/src/main.rs`,
over `host::catalogue::json`): `QSVS_BUILD_ID=3feacb0` gave exactly the
`catalogue.json` of the release built at `3feacb0` (201 codes, 274
messages). `cargo fmt --check` and the build's clippy pass.

## 2026-11-20: the pin at QS/400's handoff 24

QS/400 `cf8f01453846fdf78129ca79589e18798aa03fae`, its `main` of
2026-11-20 with all of its handoff 24 (49 commits past `cb58b01`). Of
the crates QS/VS takes, these changed:

- `qsi`: bits 19 to 27, each a new operation or event (switches and
  storage pools managed, partition version 3, activation times, a
  host's power-on settings, the panel's functions, problem notes and
  severity, dump space, the fix level). No known body changed.
- `qsisess`: the new bits in its tests and loopback.
- `protect`: a member absent at a clean open keeps a map
  (`7e65f618e`, QS/MC's item 13).
- `console`: the QSI console's tee and viewer, QS/400's own; QS/VS
  takes `console` without them.
- `tls`, `x509kit`: a configuration helper; PKCS#12's iteration
  counts bounded.
- `buildkit`: its own fixture fetches a pinned download.

The kernel pin is the same. Every `rev =` moved in one commit;
`Cargo.lock` changed in the revs only. The pin broke one crate:
`qsiserver`'s matches over QSI's requests and events are exhaustive,
and the new operations were not covered. Until the host says those
bits each answers `QSI0003`'s not agreed, which the session already
gives before a request reaches the server.

### From empty targets

In a clean clone at `75551df` (the pin) on ext4 in WSL, every target
empty, the signing key of the reproducibility runs, QS/400's guest
image and ISO built at `cf8f014` (`qs400-V1R1M0-be872029fd82.img`,
`QS400-V1R1M0-9e151e96f38a.iso` with `pool-install.rsp`, 40 minutes),
the update images of the next release built from the clone. Host:
rustc 1.98.0, clang 21.1.8, QEMU 10.2.1, cargo-deny 0.20.2, kernel
6.18.33.2-microsoft-standard-WSL2, 12 processors, shared with QS/MC's
session's builds and suites (one QEMU at a time between them).

`build doctor`, `build deny`, `cargo fmt --check`, both clippy runs,
`cargo test --workspace`, `build notices --check` and `build fixture`
passed. Of the 154 suites, each run alone, 148 passed and 6 failed;
run again alone on the same build, all 6 passed:

| Suite | First run | Again |
|---|---|---|
| `tools-sign-on` | the fifth wrong password was answered as the first four (`svcusers` is the same at both pins) | pass |
| `service-states` | the states were Starting only | pass |
| `service-manager-restart` | QS/400's storage service ended (`B1001060`) | pass |
| `service-hostile` | a partition did not IPL (`A2005040`) | pass |
| `pio-tape-span` | `QSECOFR` could not sign on | pass |
| `memory-clean` | the partition to fill memory was not activated (`QVS2003`) | pass |

Each failed while builds ran beside it. `service-states`,
`service-hostile` and `memory-clean` failed once at an earlier pin, and
QS/400's storage service ended the same way in `service-dumps`; each
passed again then. So every suite has passed at the pin.

### The release

`build release 1.0.0` in a clean clone at `02f8e93` (handoff 24's
work, below), with the test keys (the release signing key of a test
set, trusting its second key; its Secure Boot db certificate of
SHA-256
`D9:64:31:39:01:C7:A3:28:E7:1F:07:16:F6:A0:7E:48:DD:A3:1F:99:9C:C4:3D:B9:F6:A0:49:E3:08:7B:03:F3`),
built it twice from empty and found its 12 files the same byte for
byte (1491 s for both). `SHA256SUMS` checks. The kernel's `.config`
has neither `DEBUG_FS` nor `BLK_DEV_IO_TRACE`, and no other symbol the
fragment turns off. The stream's index gives the release its date
(`2026-01-01`, the build's fixed epoch) and its notes
(`RELEASE_NOTES_V1R0M0.md`), handoff 24's A11.

| File | SHA-256 |
|---|---|
| `MANIFEST.json` | `c994b5adb849db8106cdda37f02b3cef9e18483c98a73089a4de1fe8ecdc82fb` |
| `MANIFEST.sig` | `39d6dcb06fafed5a6d12dfa6f50af935d159bef9ef030d2eb81155f3a204792d` |
| `NOTICES.txt` | `37334a6b79aac22a12dd700c7a04e4d2f5ae1958bab12c814a3732394604efaf` |
| `QSVS-V1R0M0-e592cce94778.iso` | `c3159e8313cc4928c8df1d6125c9285084bf068242281bc05c9c81dea0810999` |
| `QSVS-V1R0M0-update-3762082bfffc.upd` | `3762082bfffc76c61a93ab93309a8514f45fcfc91e30b9a313d20d643ac979d9` |
| `RELEASE_NOTES_V1R0M0.md` | `dc4f4195f4cf3152cb08016d4323a9444aab30b36629fc77554e4b932b305461` |
| `catalogue.json` | `58988201a1fad8fb0307126d656f76ef6de85ad8f699404393ef983e6d3ad527` |
| `catalogue.schema.json` | `21584e8d75a2fdb60d264b08742726cc70e635b8a9d5e3e3fef817350c33c138` |
| `qsvs-db.cer` | `d964313901c7a328e71f0716f6a07e48dda31f999cc43db9f6a049e3087b03f3` |
| `stream/index.toml` | `58f82fdb87663b3529cd9b0f5d625ac0eeda16f6cadc2efd10a436587af0e09d` |

Against handoff 23's: the notices, the release notes, the schema and
the certificate are the same. The rest differ by the commit and the
work: the build ID is in the catalogue, the manifest and the images;
the catalogue has handoff 24's new messages; the index has the date
and notes.

## 2026-11-21: handoff 24's work

What QS/400's handoff 24 asked of QS/VS, item by item with its commit,
is `docs/BASE.md`'s closing table: the host's side of QSI's bits 19 to
26 (A1 to A11), the neutral servicing code moved into `base/` (P1 to
P10) and proved from `QSDEMO`, QS/MC's items 13, 14 and 28, the
outside harness's document and the catalogue as data. `qsi-additions`
is the suite of Part 1.

## 2026-11-21: every suite on GitHub's runners, and the release again

At `029c776` every suite passes on GitHub's hosted runners: the `qemu`
workflow (run 44926036871: the images, then the 23 shards of
`.github/qemu-shards.txt`) and the `ci` workflow (run 44926036849:
rustfmt, clippy, the unit tests and the header check, deny and
notices, the fuzz targets for 60 s each). A hosted runner is an AMD
machine of 4 processors, nested and without performance counters,
slower than the machines the suites were made on. What it took, after
`02f8e93`:

| Commit | What |
|---|---|
| `5a35354`, `d07aebc` | `qsi-additions` counted among the QSI suites and put in a shard |
| `a066606` | CI signs every image and update image with a key it makes, not each target's development key; the shards build `qsictl`; the suites' waits are 2.5 times as long there (`QSVS_BOOT_TIMEOUT=150`) |
| `847316c`, `df5473d` | `qsi-hostile` links again once the flood's handshakes are let go, keeping its first session spoken to meanwhile |
| `d2c6ae1` | CI takes Ubuntu 26.04's OVMF (`ovmf-generic` 2025.11-3ubuntu7.3, by its SHA-256): with 24.04's, an installed disk had no boot entry after an orderly power off and the firmware's shell started. `mirror-split` reads its last code from the history; `vmm-confined` asks again of a control socket not yet listening |
| `df5473d` | `qsi-two-consoles` compares the events both consoles were subscribed for |
| `a7d4820` | The baked command line ends `quiet loglevel=3`: KVM's `Unhandled WRMSR(0xc0010007)`, logged as an error when a partition writes a performance counter the processor lacks, was drawn over Service Tools' display. Kernel errors go to the system log alone; critical messages and panics still reach the consoles |
| `029c776` | `partition-attributes` presses Enter again at an IPL menu that stays |

`partition-core-sched` needs a processor with two threads a core; a
hosted runner has none, and it runs in the nightly only, on the machine
`QSVS_NIGHTLY_RUNS_ON` names.

### The release

`a7d4820` changed the UKIs, so the release of `02f8e93` above is not
this one. `build release 1.0.0` in a clean clone at `029c776`, with the
same test keys (the db certificate's SHA-256 as above), built it twice
from empty and found its 12 files the same byte for byte (1636 s for
both). `SHA256SUMS` checks; the kernel's `.config` has neither
`DEBUG_FS` nor `BLK_DEV_IO_TRACE`, and no other symbol the fragment
turns off.

| File | SHA-256 |
|---|---|
| `MANIFEST.json` | `cf05b077d0702ae11ebc46c43e9d1aada3994a50e9ade5e0ec8d91268dc35d5e` |
| `MANIFEST.sig` | `56ba60ecb41022f922bc7a88fd038af67cf1d9544d0391e8dfce405509647c2e` |
| `NOTICES.txt` | `37334a6b79aac22a12dd700c7a04e4d2f5ae1958bab12c814a3732394604efaf` |
| `QSVS-V1R0M0-c1e9113a4902.iso` | `1ba14a3a4e2f434fff253d10a50d670f4c088c723ae91f6b468465429a571a04` |
| `QSVS-V1R0M0-update-95c354bf257e.upd` | `95c354bf257e28ffd2adbbecb4ccf9e3ea2f0c48bf98196e46f0a0dfb80182f5` |
| `RELEASE_NOTES_V1R0M0.md` | `dc4f4195f4cf3152cb08016d4323a9444aab30b36629fc77554e4b932b305461` |
| `catalogue.json` | `9bac981943ccb944a54ee06bc558b4608d7f415e4bdde3fdb74d2b00327950c2` |
| `catalogue.schema.json` | `21584e8d75a2fdb60d264b08742726cc70e635b8a9d5e3e3fef817350c33c138` |
| `qsvs-db.cer` | `d964313901c7a328e71f0716f6a07e48dda31f999cc43db9f6a049e3087b03f3` |
| `stream/index.toml` | `82875e9a11bb78767fd63810daadde6015c9c693d08fad333e6cc029672f7be5` |

Against `02f8e93`'s: the notices, the release notes, the schema and
the certificate are the same; the rest carry the build ID or the UKIs.

## 2026-11-21: asked of QS/400, the pointer and longer user IDs

At the display, Cody asked for two things QS/VS cannot do over its
pin without restating QS/400's code: clicking a field to put the cursor
there, as a 5250 emulator does, and service tools user IDs of up to
32 characters. This is what QS/400's next handoff is asked for, and
what QS/VS does once it is pinned.

### 1. `svcusers`: the longest user ID is the caller's

At `cf8f014`, `NAME_LEN` is 10 and is checked in one place,
`UserDb::create` ("user ID must be 1 to 10 letters or digits").
`encode` and `decode` give each name a 16-bit length, and `sign_on`,
`get` and the rest take a name of any length: no format changes.

Asked:

- The limit is given by the caller, for example
  `UserDb::with_name_len(n)` or a `name_len` passed to `create`.
  `NAME_LEN` stays 10 as QS/400's own, and `svctools` and SST keep it.
- The refusal names the limit it was given.
- `normalize_name` and the rule of letters and digits stay as they
  are, unless Cody wants more characters (see the questions below).
- Tests: a 32-character ID made and signed on to with a limit of 32;
  11 characters refused with a limit of 10; a store of long IDs encoded
  and decoded.

Not done instead: building a `ServiceUser` in `base/users` and adding
it with `UserDb::push`, which checks nothing. That would restate
`create`'s checks and its hashing outside QS/400.

QS/VS afterwards: `base/users` passes 32 (`ID_MAX`, the rule text in
`RULES`, the message of `check_id`). The sign-on panel and the user
forms already take their width from `ID_MAX`. Then the goldens
`tools-sign-on`, `tools-user-add`, `tools-user-password`,
`install-user` and `tools-users` are written again, along with
`docs/SERVICETOOLS.md`, `docs/INSTALL.md` and the `[install]` table's
user in `docs/SEED.md`. QS/MC gets the same through `base/users`.

### 2. `console`: a pointer

At `cf8f014`, `console` reads keys only: `EV_KEY` events from
`keyboard::evdev` (or `Command::Key` from a caller's own reader, which
QS/VS's `base/panels/src/keyboards.rs` is, because USB keyboards come
late), and bytes from a serial terminal through `ansi::KeyDecoder`. A
mouse already reports `EV_KEY` (`BTN_LEFT`), so its device is opened,
but its moves (`EV_REL`, `EV_ABS`) are dropped, and `translate` has no
key for its buttons. The editor keeps the cursor in input fields
(`editor::locate`). `scale::Layout` knows where the grid sits in
pixels (`x0`, `y0`, `scale`, `GLYPH_W`, `GLYPH_H`), so the cell under a
pixel can be worked out only inside `console`.

Asked:

- **A click.** `Key::Pointer { row, col }`, the grid cell, 0-based.
  `editor::apply` handles it as follows:
  - inside an input field, the cursor goes to that cell (`Edited`);
  - outside every field, nothing happens (`Ignored`);
  - while the keyboard is locked, the click is ignored, as other keys
    are.

  A deep field (capacity past its cells) keeps its rule for the last
  cell. With the `session` feature, a terminal's cursor goes to the cell
  wherever it is, as 5250 allows.
- **The display's pointer.** Pointer events from the event devices:
  relative moves, absolute positions with the axis ranges from
  `EVIOCGABS`, and the left button. A management controller's virtual
  mouse and QEMU's `usb-tablet` are absolute; a USB mouse is relative.
  The console keeps a pointer position, clamped to the mode. It draws
  the cell under a relative pointer so it can be seen (reverse video,
  as the cursor is drawn), and makes a left press into `Key::Pointer`
  through the framebuffer's `Layout`. A press outside the grid does
  nothing.
  - `spawn_readers` forwards pointer events as well as keys.
  - One public decoder of an `input_event` (key or pointer) is offered
    as a `Command`, and so is the axis ranges' query, so a caller's own
    reader forwards exactly what `console`'s does without restating it.
- **The serial terminal's pointer.**
  - `AnsiDisplay` turns xterm mouse reporting on in its SGR form
    (`ESC[?1000h ESC[?1006h`) with its first draw, and off when it is
    dropped.
  - `KeyDecoder` reads a press (`ESC[<0;x;yM`) as
    `Key::Pointer { row: y-1, col: x-1 }`. A release, a move, another
    button and malformed numbers are nothing.
  - A terminal that does not report sends nothing, and an unknown
    sequence is dropped as now. PuTTY, Windows Terminal and xterm
    report in this form.
- **Bounds.** No coordinate, from a device or a terminal, panics or
  indexes past the grid: a large or negative value is clamped or
  dropped.
- **Tests.**
  - The editor: in a field, outside one, locked, the last cell of a
    deep field.
  - `KeyDecoder`: a press, a release, the wheel, numbers too large,
    a sequence cut short.
  - `Layout`: the cell under a pixel at the grid's edges and outside
    it, at scales 1 and 2.
  - `AnsiDisplay`: the sequences that turn reporting on and off.

Asked if Cody wants them (the questions below):

- **Hot spots.** A click on a function key's label on the keys line
  (`F3=Exit`, `Enter=Continue`) sends that key, as emulators do: the
  editor finds `F<n>=` and `Enter=` in the keys line's text.
- **The wheel.** On a serial terminal (buttons 64 and 65) and on the
  display (`REL_WHEEL`), the wheel is `PageUp` and `PageDown`, which
  QS/VS's panels already take as F7 and F8.

QS/VS afterwards: `base/panels/src/keyboards.rs` forwards pointer
events through `console`'s decoder; the serial reader in
`base/panels/src/screens.rs` passes `Key::Pointer` on as it is. No
panel changes: the console moves the cursor, Enter reads the fields
as now, and a hot spot arrives as `Input::Function`. Then
`docs/SERVICETOOLS.md`'s table of keys, and a serial suite that sends
an SGR click and reads where the cursor went.

### Answered

Cody, 2026-11-21: letters and digits only; hot spots and the wheel,
yes. QS/400's handoff 25 did both items with both options; the pin at
it follows.

## 2026-11-21: the pin at QS/400's handoff 25

### The pin

`960861dc`, QS/400's `main` of 2026-11-21 (`docs/PHASE0.md`), after
`cf8f0145`. Between them QS/400 changed `console` and `svcusers` for
this, and its own services otherwise (directory, NFS, HTTP, its 5250
web layer), none of which QS/VS takes. `kernel/`, the toolchain and
`deny.toml` are unchanged. Nothing broke: no code here changed for the
pin itself.

What QS/VS does with it:

| What | Where |
|---|---|
| User IDs of 1 to 32 letters and digits | `base/users`: `ID_MAX` 32, the rule and the message say so, and the users' database is given the same limit (`UserDb::with_name_len`). The sign-on panel and the user forms take their width from `ID_MAX`; an installer seed's `user_id` is checked by the same rule. QS/MC gets the same through `base/users` |
| The pointer on | `base/panels/src/screens.rs`: `Console::set_pointer(true)` once the displays are added, the serial terminal's among them |
| The display's pointer | `base/panels/src/keyboards.rs` reads every key-capable device (a mouse's and a tablet's buttons make it one) and forwards each event through `console::keyboard::decode` with the device's `abs_ranges`; its own decoder of key events is gone |
| The wheel pages | The console makes the wheel Page Up and Page Down, which its editor drops; QS/VS's relay makes the display's wheel the roll keys as it does Page Up and Page Down (F7 and F8 on a list that pages). A serial terminal's wheel arrives as Page Up and Page Down and goes the same way |
| Documents | `docs/SERVICETOOLS.md` (the keys, the user ID), `docs/INSTALL.md`, `docs/SEED.md`; the goldens `install-user` and `tools-user-add`, and the attended installation's rule line |

`cargo test --workspace`, clippy on the host and on the musl target,
`build deny`, `build notices --check` and `build doctor` pass.

`tools-sign-on` now clicks at the serial port (SGR reports): into Date
and Time's Time field, where what is typed then lands, and on the
`F12=Cancel` label, which goes back to the main menu. On a test image
signed with a release key (`QSVS_SIGNING_KEY`; with the development
key the status screen says so and `tools-status` differs from its
golden), `install-serial` (27 s), `tools-sign-on` (50 s) and
`install-display` (29 s) pass: the goldens changed by hand
(`install-time`, `tools-time`, `install-user`, `tools-user-add`) match.

### Not done

- `BLOCKED(phase11)`: of the suites, only `install-serial`,
  `install-display` and `tools-sign-on` have run at this pin (below);
  the rest wait for the next whole run.
- `BLOCKED(phase11)`: no suite clicks on the framebuffer display: QEMU's
  monitor can move a pointer, and no step does yet.
- `NEEDS-CODY`: the pointer on a real machine's USB mouse and on a
  management controller's virtual mouse.

## 2026-11-21: what Cody found on a real host

Seen on a host installed from the release ISO of `cdd74de`, with six
1 TB disks and a mirrored load source of two 240 GB disks.

| What | Fixed |
|---|---|
| Work with Disk Units: the state of a unit at work was cut (`Resuming, resynchro`), and the ninth option overwrote `Selection` | `bdc1196`: a unit at work shows the work alone (`Resynchronizing 42%`, 99% at most) in the 19 columns left to it; the lines over the menu give up their blanks, the one over the other disks first, so the menu ends above the selection for the product's options |
| The disk lists cut a location code to 20 characters (`P0000-B02-D00-F0-T0.`) | `bdc1196`: location 23, serial 18, size 8 and 22 for what a disk is, which is a list's 75 columns; the pool service's words fit them (`Foreign: GPT disk`, `POOL1 unit 2`, with the state only when it is not Active) |
| Typing the pool's name to confirm its making held the console for minutes, and over 120 s the console said the service did not answer while the pool was still being made: the likely end of the first attempt | `221a816`: the pool service checks the request and holds the name and the disks under its lock, and makes the pool without it (one at a time), so every other request is answered meanwhile. Service Tools sends the request from a thread of its own, waiting up to an hour (`MAKE_WAIT`), and shows `Create Storage Pool` with the time so far until it ends; then the list again with the outcome. A confirmed change goes back to the list it came from instead of starting the stack over, so F3 and F12 there do what they say |

### Not done

- `BLOCKED(phase11)`: the QSI host server's pool client waits 120 s,
  so QS/MC making a pool of large disks still sees a timeout while the
  pool is made. Whether a QSI request may wait minutes, or the making
  should be a request that answers at once and an event when it ends,
  is QS/MC's to say with the QSI family.
- `BLOCKED(phase11)`: the suites not named below are still to run at
  `7fddf26`.

At `7fddf26` (Enter named first on every keys line where it acts:
38 keys lines, 43 goldens), on a test image signed with a release key,
these pass: `install-serial`, `install-display`, `tools-sign-on`,
`tools-network`, `mirror-degraded`, `mirror-replace`, `mirror-start`,
`pool-create`, `pool-foreign`, `pool-tools`, `net-switch-create`,
`net-management`, `net-live`, `pio-tools`, `qsi-pairing` and
`svc-tools` (with `QSVS_UPDATE_IMAGE` a V1R0M1 image signed by the
same key).

## 2026-11-23: the pin at QS/400's V1R2M0

### The pin

`de8e467f`, QS/400's `main` of 2026-11-23 (`docs/PHASE0.md`), after
`960861dc`. Between them QS/400 released V1R2M0 and changed its own
products (Navigator, Access for Web, HTTP administration, PTFs, the
IFS), none of which QS/VS takes; of the crates QS/VS takes only `qsi`
and `qsisess` changed: base's `Resources` (operation `0x0009`, bit 28,
`caps::RESOURCES`), a standalone system's processors, main storage,
system ASP and jobs for QS/MC's Servers pages. `kernel/`, the toolchain
and `deny.toml` are unchanged.

What QS/VS does with it: nothing new. A host gives its processors and
memory by the host family; its hello does not say bit 28, and a
`Resources` that reaches it anyway is refused as not agreed, as the fix
level is (`qsi/server/src/families/base.rs`). `cargo clippy --workspace
--all-targets -D warnings`, `cargo test --workspace` and
`build doctor` pass at the pin.

## 2026-12-14: V1R0M0 released from CI

### Every suite at `fdbb009`

On GitHub's runners, `ci` (run 45359413415) and every shard of `qemu`
(run 45359411614) pass at `fdbb009`. In WSL, from empty targets in a
fresh clone with the QS/400 guest media built at the pin, `build
doctor`, rustfmt, clippy and the unit tests pass, 152 suites of 154 and
every fuzz target for 60 s with no finding. The two:

- `svc-problem-pool` (passed again alone): a unit that failed between
  the pool service's look at its set's events and its taking a hot
  spare was posted after the spare took its place, under the spare's
  location and serial; the spare's own failure then counted into the
  same problem. `feeb95c`: the events are looked at again just before
  a spare is taken, and a failure between that look and the swap is
  posted as the unit it was.
- `memory-clean` failed twice and passed twice. Once the partition
  `FILLED`, a test image filled with the marker, oopsed right after its
  dump was written: page table entries of its kernel held the marker's
  bytes (`PTE 53444e452d4e4f49`, `2d464f2d45554449`), and it panicked.
  The other time it did not end at a shut down and the host ended it.
  This is Section 1's fault, three levels deep in WSL: nothing in
  `qsvmm`'s pause or dump writes a guest's memory. CI's runners, two
  levels deep under no hypervisor of WSL's, have not shown it.

### The nightly

Every nightly from 2026-11-28 to 2026-12-14 failed. Its update job did
every night: it ran the update suites without the QS/400 guest image,
which `svc-update` needs; they are `qemu`'s update and update-keys
shards too, which have it, so `62d1184` drops the job. Besides, on some
nights one shard failed, never the same suite twice running: a QS/400
guest that did not finish its IPL in time (`C6001011`, `C6001012`,
`C6001050`, `D1001090`) in `partition-recorded`, `partition-ipl-a`,
`partition-attributes`, `partition-identity`, `service-silent`,
`service-dump-restart`, `service-host-power-off`, `pio-tape-span`;
`install-display` and `pio-tape-volumes` once each; and
`partition-core-sched` on 2026-12-05 and 06, where both partitions
were seen running on one core's two threads at once (26 and 38 times
of about 2400 looks) on a hosted runner. No log shows a guest's kernel
fault.

### The release

On Cody's word V1R0M0 is released with the qualification on the Dell
done so far (installed, Secure Boot, an update and a rollback, no
issue; `docs/QUALIFICATION.md`), Section 1's fault named in its release
notes' limits, and the joint gate with QS/MC and the trademark review
to come. It is built and signed by `release.yml` from the tag, with the
`release` environment's keys (`docs/RELEASING.md`).

### Not done

- `BLOCKED(phase11)`: Section 1's fault has no cause; `memory-clean`
  three levels deep in WSL shows it at times. The Dell's `soak-faults`
  says whether it is ours.
- `BLOCKED(phase11)`: the QS/400 guest's IPL that stalls on a hosted
  runner now and then, and `partition-core-sched`'s two runs at once
  there, are not explained.
- `NEEDS-CODY`: the `release` environment and its three secrets, then
  the tag; the joint gate with QS/MC; the trademark review.

## 2026-12-16: device release, QS/MC's base items, the nightly, V1R0M1

The handoff "Device release, what QS/MC asked of `base/`, the nightly,
V1R0M1", the second of three: QS/400's is done, QS/MC's joint gate
pins this one.

### The pin

`523c7f6e`, QS/400's `main` of 2026-12-16 (`docs/PHASE0.md`), after
`9a8053ab`. What it brought that QS/VS takes: `qsi`'s device release
(bit 29; the host family's `Releasable`, `Release` and `TakeBack`;
`ReleaseBar`; `QSI1701` to `QSI1708`), which `qsiserver`'s match over
the host family had to name (refused as not agreed, below); `spake2`
0.5.0-pre.0 with `curve25519-dalek` 5.1.0 alone, so `deny.toml` ignores
no advisory any more; and the console port for a QS/400 installer whose
disk has no LIC record (`46e126ea`). The kernel pin and the toolchain
are unchanged. Clippy (host and musl), the unit tests, `build doctor`,
`build deny` and `build notices --check` pass at the pin (`50f5459`).

### Section 1: device release over QSI

Not done: `BLOCKED(phase11): option 10 refuses a release or a take back for reasons QS/400's ReleaseBar has no value for`.
The handoff says to stop and report rather than fold one into
another. What option 10 refuses (`part/pio/src/device.rs`
`releasable`, `part/partd/src/manager/physio.rs`) against
`ReleaseBar` (Management 1, LoadSource 2, Uplink 3, PoolDisk 4, Held 5,
Required 6, NoIommu 7):

| Option 10 refuses | Message | `ReleaseBar` |
|---|---|---|
| the host's IOMMU does not translate | `QVS2410` | `NoIommu` (7) |
| interrupt remapping is off | `QVS2411` | none |
| the management interface's adapter, a load-source controller, an uplink's adapter, a pool disk's controller | `QVS2406` | 1 to 4 |
| the console's display adapter (`Use::Display`) | `QVS2406` | none |
| a PCI bridge, the host's plumbing (`Use::Bridge`) | `QVS2406` | none |
| it or a device of its group cannot be reset alone | `QVS2408` | none |
| it or a device of its group signals no message interrupt | `QVS2409` | none |
| a device of its group the host uses | `QVS2407` | one of 1 to 4, or none for a display or bridge |
| take back while any profile names it, required or not | `QVS2415` | `Required` (6) covers only a profile that requires it |

Asked of QS/400: values for interrupt remapping off, a display adapter,
a bridge, no reset alone and no message interrupts, and a take back
refused for a profile that names a device without requiring it (or
`Required` widened to say "named"). Until then the hello does not say
bit 29 and the three operations are refused as not agreed
(`docs/QSISERVER.md`); `qsictl` and `qsi-device-release` wait with them.

### Section 2: what QS/MC asked of `base/`

Each item is in `base/`, used by QS/VS as before, inside the neutrality
check, and shown by `build fixture` from a git dependency
(`docs/BASE.md`, "What QS/MC asked of `base/` for the joint gate"):

| Item | What | Commit |
|---|---|---|
| 35 | the power panel's lines and the units panel's machine noun are the product's | `9f5f6a3` |
| 36 | `buildaid::fuzz::Fuzzer::manifest` | `8142dad` |
| 41 | `update::state_copy` over a set of folders, owners and modes kept, a cut restore finished | `1a3e911` |
| 42 | `panels::volume`, a removable volume behind `Mounter` | `a15eb4b` |
| 50 | `confine::landlock` and `Policy`; five of QS/VS's services held to their reach, the kernel's `SECURITY_LANDLOCK` on (`docs/SECURITY.md`, "Their reach") | `bd50e9d`, `f41ead8` |
| Log | the reference code history bounded by size (4 MiB files, 32 MiB), oldest dropped; the problem service's reader follows each cut | `937879a` |
| Fixture | QSDEMO shows each | `d83fbb2` |

`build fixture` at `d83fbb2`: QSDEMO built from git dependencies with
16 base crates, none outside `base/`, every part held (Landlock ABI 7
in WSL's kernel).

### Section 3: the outside harness

`docs/CONFORMANCE.md`, "For QS/MC's joint gate": the test image with
release-style keys and its ISO, QS/400's guest image and ISO at the
pin, disks for a mirrored pool and one pulled while the host runs, the
two network ports, the pairing password by the hook (`pairing`, new;
`qsi-pairing` pairs a second console with it), two devices in one
isolation group, an update image that confirms and one that cannot
(`fail-trial`), and a standalone QS/400 with its `*QSI` listener
(`5764a28`, `c675e2a`).

### Section 4: documents

`docs/RELEASE_NOTES_V1R0M1.md` with "Corrected"; `docs/OPEN_QUESTIONS.md`
items 6 (what CI does today) and 40 (the gate is run from QS/MC, open
until QS/MC's record names its run); the names' review tracked once,
in `docs/QUALIFICATION.md` ("The names"); `docs/BASE.md`.

QS/400's installer in a partition: at the pin it draws on the console
port. `service-install-console` IPLed QS/400's ISO (built at the pin,
with a response file) from source D onto a blank virtual disk and read
`Install Licensed Internal Code - Status` in a console viewer as QS/400's
golden `install/lic-status`, the partition Starting with `C6004020`.
The suite no longer takes the installed system's sign-on in its place
(`2f2f60b`), and V1R0M1's notes say, under "Corrected", that the limit
is gone.

### Section 5: the nightly

The last nightly before this work (run 49671406488, 2026-12-15, at
`a424c24`) failed in four shards: `pools` and `mirror`, whose runners'
`apt-get update` was refused by a package source of the runner image's
own (`packages.microsoft.com`, 403): `b5e65d4` leaves every source
but Ubuntu's out and retries; `partd` (`partition-identity`) and
`network-qs400` (`net-qs400`), the QS/400 IPL that stalls on a hosted
runner, unexplained. Its fuzz, soak and release jobs passed. Since
then:

- `build doctor` holds every CI job's suites to what the job builds or
  is given (`tools/build/src/host/workflows.rs` over
  `conformance::suite::needs`); every job passes it, and a unit test
  runs it on the workflows (`faf1837`).
- A suite whose guest goes after one of its waits ran out keeps the
  evidence, taken over the hooks' channel before QEMU is killed: the
  host's dump, each partition's serial log and codes with their times,
  the host's last 300 codes with their times, the host's load; every
  failed suite also keeps the runner's processor, count, load and
  memory. `<target>/conformance/evidence/<suite>/`, uploaded with the
  shard's logs (`1f4a834`).
- A QS/400 IPL or power down that passes says how long each milestone
  took after the activation (`C6001011`, `C6001012`, `C6001050`,
  `C6001090`, `D1001090`), as `milestones:` lines of the suite's log.
- `partition-core-sched`, failing, keeps each look that saw both
  partitions on the core's two threads (at most 20): each thread, its
  partition, its `/proc/<tid>/stat` and `sched` (its `core_cookie`
  among it) and the scheduler's `sched/debug` (`core-sched.txt`).
- No time limit was raised.

Run in WSL at this work's images (the test image of `7213125`, then
of `cda5c7a`, KVM, QS/400's guest image and ISO built at the pin), each
passed: `ipl`, `status`, `dhcp`, `static-vlan`, `time`, `supervision`,
`shutdown`, `sockets`, `svc-problems`, `svc-hostdump`,
`net-switch-create`, `net-uplink`, `qsi-pairing`, `qsi-end-to-end`,
`qsi-log`, `service-install-console`, `service-panel`,
`service-terminal`, and the nightly's two failures with
`partition-core-sched`: `partition-identity` (117 s), `net-qs400`
(`milestones: TESTLPAR (partition 1): C6001011 +30 s, C6001012 +34 s,
C6001050 +39 s, C6001090 +39 s`) and `partition-core-sched` (3292
looks, the two partitions at once 0 times). The services held by
Landlock are among them: the log and problem services, the network and
switch services, the QSI host server pairing, serving a console and
reading the host's dumps. `service-panel` and `service-terminal` now
take the host's release from the build, not `V1R0M0` (`d45b02a`).

The nightly dispatched at `da22ac2` (run 49867170846; its first
dispatch, 49866864215, was cancelled for the apt sources that
`b5e65d4` had broken, kept again by `da22ac2`): the fuzz, soak and
release jobs and 23 of the 25 shards passed. Two failed:

- `service-console`: `service-install-console` saw the installed
  system's sign-on. QS/400 had drawn its installer's status screen on
  the console port, but the suite asked for the last screen by turns
  and missed it. It now keeps one viewer from the activation and
  checks every frame and update (the hook's `watch`, `c0664fa`); the
  shard dispatched alone at `c0664fa` (run 49921249525) passed all
  seven suites, the installer's screen 14653 ms into the watch.
- `physio-tape`: `pio-tape-span`, the QS/400 guest's storage stalled
  on a hosted runner (`request Hello running 29589 ms`), the stall
  below, its evidence kept.

### Section 6: the release candidate

`VERSION` is `1.0.1` (`cda5c7a`): V1R0M1, with
`docs/RELEASE_NOTES_V1R0M1.md`. CI's update images of the next release
are V1R0M2 (`qemu.yml`, `docs/CONFORMANCE.md`). The notices and the
committed catalogue name V1R0M1 (`4c28ff6`, `84f778b`).

Both ways, with V1R0M0's own harness at the tag `v1.0.0` on its test
image, and V1R0M1's test update image of `cda5c7a`, both signed by one
test key: `svc-update` (V1R0M0 in slot A with a partition running,
V1R0M1 installed into slot B with the partition's VMM undisturbed,
activated, confirmed with `C2012060`, the partition and the pairing as
before), `svc-update-back` (V1R0M0 refused without leave with
`QSI1104`, then installed with it and confirmed in slot A) and
`svc-update-rollback` (V1R0M1's trial unconfirmed, the host back on
V1R0M0 with its 7 state files as they were, `C2012075`, `A2001035`,
`A2012070`, a problem and a host dump). All passed.

`build release 1.0.1` at `4c28ff6`, with a test key set from
`build keys` (release key and Secure Boot db key): built twice from
clean, the 12 files the same byte for byte. Its hashes; a release
signed with Cody's keys has others for every signed file:

```
850186163190eceb3797d901536d9299f676f350de09df9b7f80b5c668ef3a0f  MANIFEST.json
af8596536f98632b205492879286e6aacf375c903e6d5a86390df7657562716b  MANIFEST.sig
3c38d1eedb96b1e3a061b9d339693aa7d21ea3d7a93590e1a08fe09b032e410c  NOTICES.txt
b91a5d33296886fce7848225a3294413d15476087dc05ab302b22177b30544a7  QSVS-V1R0M1-1125c37a3956.iso
2291a9d2f2ef86afb37f959b033662c94d72c4f5c19f5de67ae381e7062300dc  QSVS-V1R0M1-update-2291a9d2f2ef.upd
64c6821a1c262fd94381a212e87b1e1b9757997e40a236d61cf9899462202f42  RELEASE_NOTES_V1R0M1.md
6cb5ed3d96f6eac01876b6fbb175f56072cd06833666cd65e867df97b8829dc4  catalogue.json
21584e8d75a2fdb60d264b08742726cc70e635b8a9d5e3e3fef817350c33c138  catalogue.schema.json
3b6b0b922a661e05e3d054afdc9c5798a982756913f2fca9c85d98b9aba3715b  qsvs-db.cer
604a0525a7d1268e0098e969876ee8bd0d9f5035b12356162826bef1eb52abcc  stream/index.toml
```

At `21d9d4d`: clippy (host and musl), `cargo fmt --check`, every unit
test, `build doctor` (the neutrality of `base/`, the headers, the CI
jobs' suites and their images), `build deny` and `build notices
--check` pass. The tag is `v1.0.1`.

### What each item became

| Item | Became | Commit |
|---|---|---|
| Step 0, the pin | `523c7f6e`; every suite run above passes, the full run is the nightly's | `50f5459` |
| 1, device release over QSI | not done: `BLOCKED(phase11)`, above; the hello leaves bit 29 out | `50f5459`, `7213125` |
| 2, item 35 | power panel's words the product's | `9f5f6a3` |
| 2, item 36 | the fuzzer's manifest path | `8142dad` |
| 2, item 41 | the state copy over a set of folders | `1a3e911` |
| 2, item 42 | the removable volume in `base/panels` | `a15eb4b` |
| 2, item 50 | Landlock in `base/confine`; five services held; `docs/SECURITY.md` | `bd50e9d`, `f41ead8` |
| 2, the history | bounded by size, read across each cut | `937879a` |
| 2, the fixture and `docs/BASE.md` | QSDEMO shows each | `d83fbb2`, `fb8412f` |
| 3, the outside harness | `docs/CONFORMANCE.md`; the pairing hook | `c675e2a`, `5764a28` |
| 4, the documents | V1R0M1's notes with "Corrected"; items 6 and 40; the names in `docs/QUALIFICATION.md` | `1ded630`, `cda5c7a` |
| 4, QS/400's installer in a partition | shown at the pin; the limit gone | `2f2f60b` |
| 5, the nightly's failures | the apt sources; the IPL stall unexplained, with evidence kept | `b5e65d4`, `1f4a834` |
| 5, jobs and their images | `build doctor` | `faf1837` |
| 5, evidence and milestones | kept on failure; milestones on success | `1f4a834` |
| 5, a dispatched nightly | run 49867170846, 23 of 25; `service-console` again in 49921249525 | `da22ac2`, `c0664fa` |
| 6, V1R0M1 | built twice, the same; updates both ways and back | `cda5c7a`, `377795b`, `d45b02a`, `4c28ff6`, `84f778b` |
| 6, the tag | `v1.0.1`, at the commit that records this | |

### Not done

- `BLOCKED(phase11)`: device release over QSI, until QS/400's
  `ReleaseBar` has a value for each reason option 10 refuses (Section 1
  above); then the hello's bit 29, the mapping, `qsictl` and
  `qsi-device-release`.
- `BLOCKED(phase11)`: the QS/400 guest's IPL that stalls on a hosted
  runner is not explained; a failing suite now keeps its evidence.
- `NEEDS-CODY`: the release of the tag `v1.0.1` by `release.yml` with
  the `release` environment's keys, its run number here.
