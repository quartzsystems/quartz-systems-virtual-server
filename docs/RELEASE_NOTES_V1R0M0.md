# QS/VS V1R0M0 release notes

QS/VS (Quartz Systems/Virtual Server) V1R0M0, version 1.0.0: the first
release.

## What QS/VS is

A hypervisor appliance whose only job is to run QS/400 systems as
partitions. It is a Linux kernel and a userland written wholly in Rust:
no shell, no web interface, no SSH. It is managed by QS/MC (Quartz
Systems/Management Console) over QSI, the one service it listens on
(TCP 2300 of its management addresses, TLS 1.3 with both ends pinned),
and locally by its Service Tools console on the display and the serial
port.

It gives partitions dedicated or shared processors, memory in 2 MB huge
pages, virtual disks in storage pools (no protection, mirrored, RAID 5
or RAID 6), optical and tape devices over a media library, virtual
Ethernet over VLAN-aware switches, whole PCI devices with their IOMMU
groups, a physical tape drive command by command, a service channel to
each QS/400 system (its codes, its shut down, its console), dumps of a
partition and of the host, problems from the reference codes, and code
update into the slot that does not run, with rollback.

## What it needs

| | |
|---|---|
| Processor | x86_64 with hardware virtualization (Intel VT-x with EPT, or AMD-V with NPT), and AVX2, ADX, AES-NI and PCLMULQDQ: QSI's cryptography needs them, and a host without them posts `A2010010` and serves no console |
| Firmware | UEFI; virtualization on; for physical I/O, VT-d (or AMD-Vi) and interrupt remapping on. Secure Boot may be on or off: the release's UKIs are signed, and the certificate to enrol is on the media (`docs/INSTALL.md`) |
| Memory | the host keeps the larger of 2 GiB and 5% for itself; the rest is partitions' huge pages |
| Disks | one load-source disk, or two mirrored, each of at least the size `docs/INSTALL.md` gives; storage pools on other disks |
| Network | one port for management, not shared with partitions; further ports for switches' uplinks |
| Console | a display and keyboard, or a serial port at 115200 |

A partition's QS/400 needs its handoff 17 or later (V1R1M0) for the
service channel: its codes, its states, an orderly shut down, its
console in a viewer, its own dumps. An older QS/400 runs with no service
channel: it is Running once its kernel is entered and the host has
waited for a channel (`channel_wait_secs`, 30 s), it is shut down
immediately, and its console is the serial port alone
(`docs/SERVICE.md`).

QSI is version 1, with the capabilities `PHYSICAL_IO` and
`PARTITION_V2` (`docs/QSISERVER.md`).

## Installing and updating

Install from the ISO, attended at the display or the serial port, or
unattended from a seed file (`docs/INSTALL.md`). An update is one
signed image, brought by QS/MC over QSI or on a removable volume and
installed into the other slot from Service Tools option 8 or QSI; a
slot that does not confirm in 15 minutes rolls back
(`docs/UPDATE.md`). The host fetches nothing: it makes no outbound
connection but DHCP, DNS and NTP. A console reads the stream's signed
index to offer an update (`docs/RELEASING.md`).

## The kernel

Linux 6.18.55, the same pin as QS/400's at the commit this release is
built on, unchanged by release engineering; built for up to 512
processors. Its hardening (`docs/SECURITY.md`) is new in this release.

## Known limits

- **Hardware.** Every suite runs under QEMU, nested. On a real machine
  (a Dell PowerEdge) this release was installed, started under Secure
  Boot, updated and rolled back; the rest of the real machine's
  qualification is still to be done (`docs/QUALIFICATION.md`).
- **A partition's memory.** Under deep nested virtualization (a host in
  QEMU in a virtual machine of its own, three levels down), a partition
  has twice been seen to find words of its memory changed, as a write
  through a stale address translation would leave: once in a soak, and
  once right after its memory was dumped. It has not been seen on a
  real machine or on CI's runners, and its cause is not known. A
  system that stops this way is worth a report (below).
- **Resources.** A partition's processors and memory change only at its
  activation; a running shared partition's entitlement can change.
  Cores are given without regard to sockets: on a machine of two
  sockets a partition's cores and its memory may be on different NUMA
  nodes. Memory is in 2 MB pages only.
- **Devices.** No virtual functions, no media changer, no display
  adapter given to a partition. A tape drive has one holder at a time.
- **Network.** The management interface is never a switch's uplink:
  a host with one network port has internal switches only.
- **Management.** Two consoles paired at most. Time zones are fixed
  offsets from UTC.
- **QS/400.** Its installer, started from installation media (IPL
  source D) onto a blank disk, has no console mode yet and draws on
  the serial port alone (`A6005008`); the installed system has its
  console. A QS/400 older than V1R1M0 has no service channel
  (above).
- **Limits.** 64 partitions; a profile's 8 SCSI adapters of 64 units
  and 8 Ethernet adapters of 32 tagged VLANs; 16 switches of 256 VLANs
  (`docs/OPERATIONS.md`).

## Reporting a problem

Take a host dump (Service Tools option 8, or QSI's base family) and,
for a partition, its dump; send both, with the problem's identifier and
the reference codes from Service Tools option 7, to Quartz Systems. A
host dump holds the logs, the problems, the state files and the
service's view of every partition; it never holds the host's private
key, the users' password hashes or the consoles' pins
(`docs/DUMPS.md`).

## After this release

Not done for V1R0M0, and to come:

- The rest of the real machine's qualification (`docs/QUALIFICATION.md`),
  the fortnight's soak and the soak of partitions' faults among it.
- The joint gate with QS/MC: QS/MC pairs with a host and runs a
  partition's whole life through it (`docs/OPEN_QUESTIONS.md` item 40).
- The names reviewed for trademarks: QS/VS, QS/MC, QS/400, Quartz
  Systems, QSI (`docs/PHASE11.md`).
