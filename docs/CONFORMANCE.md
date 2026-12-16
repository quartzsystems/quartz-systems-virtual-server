# A QS/VS host for an outside harness

What a harness outside this repository (QS/MC's, first) needs to start
a QS/VS host with one QS/400 partition and drive it over QSI: the
images to build, how to start them, how to pair, and what the build
machine must be able to nest. Everything named here is at the commit
the harness pins.

## The images

| What | How | Where |
|---|---|---|
| The host's test image | `cargo run -p build -- all --test-image` | `<target>/test-image/images/qsvs-*.img` (a load-source disk already installed, one disk, no protection) and its ISO. A test image carries the test hooks (`qsvshook`, below); a release image never does |
| QS/400's guest image | in a clone of QS/400 at the commit QS/VS pins (`docs/PHASE0.md`): `QS400_TARGET_DIR=<dir> cargo run -p build -- all` | `<dir>/images/qs400-V1R1M0-<hash>.img` (about 35 minutes beside another build). `docs/PHASE4.md` has the steps |
| The catalogue | nothing to build: `docs/catalogue.json` (form `docs/catalogue.schema.json`, `quartz.catalogue/1`), the catalogue of the tree's tables with the build named `source`; a unit test holds it to them (`QVS_CATALOGUE=update cargo test -p build` writes it) | a console builds it into its image as it is. A release carries the same file with its own build ID (`build catalogue FILE` writes it alone) |

`QSVS_TARGET_DIR` and `CARGO_TARGET_DIR` on ext4 (`docs/PHASE0.md`).

## Starting the host

QS/VS's harness does it with `base/qemu` (`qemu::Launch`), which any
harness can take as a git dependency (`docs/ARCHITECTURE.md`, the base
crates):

- **The machine.** q35 with OVMF and a copy of the variable store
  (`QSVS_OVMF_CODE`, `QSVS_OVMF_VARS`), `-enable-kvm -cpu host`, QEMU's
  `intel-iommu` (`QSVS_NO_IOMMU=1` leaves it out). For a partition: 5120
  MiB preallocated and 6 processors (one is the host's own; a QS/400
  partition is given 2048 MiB).
- **Its disks.** The test image's disk, copied, as the first; the QS/400
  image, sparsely copied, as the next (serial `QSVSUNIT0`, the host's
  `/dev/vdb`); a pool's blank disks after, if any.
- **Its network.** One NIC on QEMU's user network with the management
  MAC address the suites use (`52:54:00:12:34:56`), DHCP from QEMU, and a
  host port forwarded to the guest's TCP 2300 (`release::QSI_PORT`).
  A console reaches the host's QSI server at `127.0.0.1:<port>`.
- **Its serial port** is the boot's log and Service Tools' second
  session; the test hooks' channel is a second serial port
  (`qsvshook::proto::PORT`, `/dev/ttyS1` in the guest).
- **Ready** when the history has `C2010000` (the QSI server started:
  `refcode::QSI_STARTED`) and PID 1's status says every service ready.

The partition is made over QSI like any other: partition `Create` or
`CreateWith`, then a profile put whose LUN 0 is the QS/400 disk. On a
test image a profile may name a host path as its backing store
(`/dev/vdb`); a release image accepts only a storage pool's virtual disk
(`POOL/NAME`). `Activate` and the partitions family's events follow it
to Running (QS/400 reports its IPL complete about 20 s after it starts
in WSL with KVM).

## Pairing

A console pairs once, with a password shown at Service Tools: sign on
at the serial port or the display as the installed user (the suites'
installation makes `ADMIN` with the password `service tools 1`), option
4, Management
console pairing, then 2, Start pairing; the screen shows the password
and the host's certificate's fingerprint. QS/VS's harness reads both
from the screen (`suite::qsi::start_pairing`). The password is kept in
memory only, for 15 minutes or five attempts; then the console pairs
with QSI's `pair` family (`qsitrust`) and is pinned. The serial port
shows Service Tools as text, so a harness reads the password there.

Two consoles at most are pinned; a QSI session closes after 45 s with
nothing heard (`qsisess`), so a harness that waits long keeps it busy.

A harness that does not read the console asks the test hooks' channel
instead: `pairing` (`qsvshook::proto::command::PAIRING`) starts a
password at the QSI server's local socket, as option 4 does, and
answers it with what a console pins of the host:

```
> pairing
< line password ABCD-EFGH-JKMN-PQRS
< line until 1797000000
< line attempts 5
< line fingerprint 3f0c...e1
< line address 10.0.2.15:2300
< ok
< .
```

The password goes to the channel alone and to no log. A test image
only: a release image has no hooks. `qsi-pairing` pairs a second console
with it and holds the fingerprint to the one pairing gives.
`conformance::qemu::channel::Channel::pairing` is QS/VS's client of it.

## What the build machine must nest

The host is a KVM guest, and its partitions are KVM guests in it: the
machine the harness runs on must give its own guests virtualization.
Under WSL 2 that is the nested virtualization WSL gives (on by default
on recent Windows), and `/dev/kvm` must open for the harness's user.
A console running in a second QEMU beside the host adds no level; a
QS/400 partition is the third level from Windows (Windows, WSL, the
host, the partition), which works but runs slowly under load: give the
host the 5 GiB it asks and run one such host at a time
(`flock /tmp/qsvs-fu-qemu.lock`, which QS/VS's and QS/MC's suites share).
`QSVS_BOOT_TIMEOUT` raises the boot's limit on a loaded machine.

## For QS/MC's joint gate

What QS/MC's harness needs beside the above, each at the commit it pins.

### A test image signed with release-style keys, and its ISO

A test image with a release key of its own, not the build's development
key (an image signed with a development key says so on its status
screen):

```
cargo run -p build -- keys "$KEYS/ci"           # once; and k2 for rotation
export QSVS_SIGNING_KEY=$KEYS/ci/qsvs-release.ed25519
QSVS_TRUSTED_KEYS=$KEYS/k2/qsvs-release.pub \
  cargo run -p build -- all --test-image
```

`<target>/test-image/images/` then holds the installed disk, the
installation ISO (`qsvs-*.iso`, its manifest signed by the same key)
and `manifest.json`. This is what `qemu.yml`'s images job builds; its
`images` artifact (three days) has the disk, the ISO, the keys, the
update images below and the QS/400 guest media. `build release` alone
makes a release image with Cody's keys (`docs/RELEASING.md`); it is no
test image and has no hooks.

### QS/400's guest image and installation ISO

From a clone of QS/400 at the commit QS/VS pins (`docs/PHASE0.md`), with
QS/VS's response file so that the ISO installs unattended:

```
QS400_TARGET_DIR=<dir> \
QS400_INSTALL_RSP=<qsvs>/tools/conformance/qs400/pool-install.rsp \
  cargo run -p build -- all
```

`<dir>/images/disk.path` and `iso.path` name them. As
`QSVS_QS400_IMAGE` and `QSVS_QS400_ISO` they are what the partition,
service and QSI suites IPL and `pool-install` installs from.

### Disks for a mirrored pool, one pulled while the host runs

Blank raw files given to `qemu::Launch` as further drives after the
load-source disk (`Drive`, ids `hd1`, `hd2`, ...); a console makes a
mirrored pool of two over QSI's storage family. One is pulled while the
host runs with QEMU's monitor, `drive_del hd2`
(`qemu::Session::pull_drive`): the unit is posted as failed
(`A2007020`, whose problem names it) and the pool runs on its other unit; a
third blank drive given as a hot spare is taken and rebuilt to, as
`pool-pulled-mirrored` shows.

### Two network ports

The first NIC is the management interface on QEMU's user network
(above). A second, `qemu::UplinkNic` at PCI place `0x18`
(`qemu::launch::FIRST_UPLINK_PLACE`), is a switch's uplink: its far side
is QEMU's user network or the harness's own station over QEMU's
`dgram` backend (`qemu::wire`). The management interface is never an
uplink (`docs/NETWORK.md`); the network suites use this pair.

### Two devices in one isolation group

`qemu::Launch { iommu: true, passed: vec![Passed::Pair { place,
paths, serials }] }`: QEMU's `intel-iommu` with interrupt remapping and
two `NVMe` functions at one place, function 0 multifunction, which the
host's IOMMU puts in one group. Both are releasable at Service Tools
option 10 and by a console (`docs/PHYSICALIO.md`); a release or a take
back moves them together. `Passed::Nic` and `Passed::Nvme` are a
group each. `pio-*` (`tools/conformance/src/suite/physio`) rigs them.

### Update images: one that confirms, one that cannot

Built in a target of their own, signed by the same key as the test
image, as `qemu.yml` does:

```
QSVS_TARGET_DIR=<other> QSVS_RELEASE=V1R0M2 QSVS_FIXES=QV00001 \
  cargo run -p build -- all --test-image
QSVS_TARGET_DIR=<other> QSVS_RELEASE=V1R0M2 QSVS_FIXES=QV00001 \
  cargo run -p build -- update --test-image
```

`QSVS_RELEASE` names a release later than `VERSION`'s (V1R0M1), so
the suites see the release change; an older one is refused.

`<other>/test-image/images/qsvs-*-update-*.upd` installs and its trial
confirms. One that cannot confirm is the same image on a host started
with the hook `fail-trial` (an OEM string
`qsvs.hook=fail-trial`, `qsvshook::oem_string`): its trial's services
are taken as never ready, the trial is restarted by its deadline and
the host comes back on the old slot, rolled back (`svc-update-rollback`;
`short-trial` shortens the deadline from 15 minutes for a harness).
One signed by a key the host does not trust is refused before a byte
is written (`svc-update-refused`).

### A standalone QS/400 with its `*QSI` listener

QS/400's own guest image boots as a machine of its own, without a
QS/VS host: q35 and OVMF, its disk, a NIC on QEMU's user network with a
host port forwarded to its TCP 2300. Its server `*QSI` (`QSIDSRV`)
starts with TCP/IP as shipped (`STRTCPSVR SERVER(*QSI)` starts it by
hand; `TCP1A80` in the job log has its port and fingerprint), and a
console pairs with the password `STRQSIPAIR` shows, at most two
consoles. QS/400's `docs/QSID.md` section 12 and `docs/SERVERS.md`
(`*QSI`) are the reference; QS/VS takes no part in it.

## What QS/VS's own suites show of it

`qsi-*` (`tools/conformance/src/suite/qsi`): pairing and trust, every
family against the services, the events and their resumption, two
consoles, the streams, a hostile console, and `qsi-additions`, QS/400's
handoff 24 from a console (bits 19 to 26) with a restart after it.
