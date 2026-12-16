# QS/VS V1R0M1 release notes

QS/VS (Quartz Systems/Virtual Server) V1R0M1, version 1.0.1: the first
fix release after V1R0M0. It installs over V1R0M0 as an update into the
slot that does not run (`docs/UPDATE.md`), and a host that falls back
from it runs V1R0M0 again with its state as it was.

What QS/VS is, what it needs and how it is installed are as V1R0M0's
release notes say; this document is what changed.

## What changed

- **QS/400 at its `main` of 2026-12-16** (`523c7f6e`): every QS/400
  crate QS/VS takes is at that commit, the QS/400 a partition is tested
  with among them. QSI's messages, session and trust are its.
- **The reference code history is bounded.** It is kept in files of
  4 MiB, 32 MiB at most (some 150 000 codes), the oldest dropped first;
  the problem service and Service Tools read across each cut. Before,
  it grew without bound.
- **The services' reach is narrowed by Landlock.** The log, problem,
  network and switch services and the QSI host server reach only the
  folders, devices and TCP ports their work needs; the kernel has
  Landlock on. `docs/SECURITY.md` ("Their reach") says what each may
  reach, and why the others have no such domain.
- **Service Tools' removable volume, power panel and update** behave as
  before; their code is now shared with QS/MC (`docs/BASE.md`).
- **A console's updates keep a set of folders.** The state copied at a
  trial's first IPL keeps its owners and modes, and a restore that was
  cut short is finished at the next start.
- **For a harness:** a test image's hooks give the pairing password and
  take a host dump (`docs/CONFORMANCE.md`); neither is in a release
  image.

## Corrected

What V1R0M0's release notes said that was not so. Those notes are kept
as they were released.

- **QSI's capabilities.** V1R0M0's notes said QSI is version 1 "with the
  capabilities `PHYSICAL_IO` and `PARTITION_V2`". The host's hello says
  every capability it answers, and in V1R0M0 as in V1R0M1 that is
  `HOST_V1`, `SERVICING`, `PHYSICAL_IO`, `PARTITION_V2`, `SWITCHES`,
  `POOLS`, `PARTITION_V3`, `ACTIVATIONS`, `POWER_ON`, `PANEL_FUNCTIONS`,
  `PROBLEM_NOTES` and `DUMP_SPACE` (`docs/QSISERVER.md`).
- **QS/400's installer in a partition.** V1R0M0's notes said, among the
  known limits, that QS/400's installer, IPLed from installation media
  (source D) onto a blank disk, draws on the serial port alone
  (`A6005008`). With the QS/400 V1R0M1 is tested with, it draws on the
  partition's console: its first screen is in a console viewer, and
  the suite `service-install-console` holds it there, with no other
  screen taken in its place. That limit is gone.

## Known limits

As V1R0M0's, but for QS/400's installer (above), and:

- **Devices.** A console cannot release or take back a PCI device over
  QSI yet: Service Tools option 10 does it. QSI's device release has no
  word for some of the reasons option 10 refuses (`docs/PHASE11.md`).

## After this release

As V1R0M0's: the rest of the real machine's qualification and the
fortnight's soak (`docs/QUALIFICATION.md`), the joint gate with QS/MC
(`docs/OPEN_QUESTIONS.md` item 40), and the names' review
(`docs/QUALIFICATION.md`, "The names").
