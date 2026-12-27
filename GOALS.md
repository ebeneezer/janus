<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# janusd project goals

Apply these goals to every change.

- **Full rights for every Hive member.** Joining a Janus Hive immediately grants every member all Janus operations on all servers, repositories and participating clients in that Hive. Never introduce application roles, user groups, permission tiers, access lists or per-operation grants. Membership is the only Janus authorization decision. Each server uses a single database login for its selected backend. This service identity never changes a member's rights. See the [accepted trust model](docs/decisions/0001-network-trust.md).
- **Fix defects at their source.** Apply the maintainer’s [prohibition on compensating watchdogs, obsolete compatibility paths and one-off bypasses](docs/contracts/CODESTYLE.md#fix-defects-at-their-source) across the project. Keep necessary safety checks and fix the general case.
- **Maximum automation.** Maximize automation across the entire Janus project. Apply this goal to every component and workflow, from development and testing through builds, deployment, operation and maintenance. Automate repeatable work wherever possible while preserving security and required maintainer approvals.
- **Design for independent installations.** Janus is a public project for administrators whose hardware, network, devices and services are unknown. Treat the development Hive as one test case only. Choose workflows by verified capabilities. Never require its topology, names, VPN, virtualisation, DNS, certificate authority, Android app, second device or previously paired browser. Automate setup, upgrades, certificate renewal and recovery. Use HTTP temporarily for the browser interface only. Keep Hive transport encrypted and fetch updates over HTTPS. Preserve identity checks and require proof of authority before granting access. Test a new installation, an upgrade and recovery with a single client and a fresh browser, as well as installations with additional trusted devices.
- **Linux development only.** Develop, build, lint and test on Janus-Dev, the Linux LXC in Proxmox. Target Debian (glibc) and Alpine (musl). Suspend all macOS development, builds, tests and Clippy runs until Dr. Raus explicitly resumes them. Preserve existing portability.
- **Archived manual.** Leave the user manual, its screenshots and PDF unchanged. Builds and releases are independent of the manual.
- **Immediate releases.** Publish each completed product change immediately so the maintainer can test it, unless the maintainer pauses publication. Build Debian, Alpine and Android in parallel on Janus-Dev. Skip separate test runs. Retain release signing, artifact integrity and branch checks.
- **Push before every release.** Every publication, including one without a version change, requires a push of the complete release revision to every affected GitHub branch. Check that the remote commit IDs match the tested revisions before publishing. A version bump must ship in the same operation. Include all related source files, dependency locks and relevant documentation. For every version bump, build fresh native release binaries from that same revision for Debian (glibc) and Alpine (musl). Verify both targets and versions, sign both packages and verify their signatures. Publish both packages together under the matching GitHub release and verify their checksums. Verify that the remote commit matches the local commit and that the working tree is clean before reporting success. Never publish private keys, credentials, temporary test data or build caches.
- **Decimal units.** Use decimal kB, MB, GB, TB and MB/s in the interface, filters and reports. Display exact byte counts and file counts as whole numbers. Round files per second to whole numbers and use <1 for positive rates below one.
- **Maximum speed.** Optimize janusd for maximum speed. Measure performance on representative workloads. Target approximately 100 MB/s for large-file backups over the existing 1 Gbit/s Janus connection. Keep the dedicated Ceph front and back networks reserved for Ceph.
- **Minimum performance workload.** Use at least 100 GB (100,000,000,000 bytes) of real source files per performance run through the enrolled Janus client. Measure each run independently. Do not add smaller runs together to meet this minimum.
- **Maximum security.** Encrypt all communication between janusd instances. Never fall back to plaintext.
- **Database performance.** Maximize throughput and minimize latency when communicating with the database backend.
- **Live configuration.** Avoid restarting any Janus service solely to apply configuration changes wherever possible. On Hive admission, notify all clients to refresh the server list automatically. Preserve the current selection and active work.
- **Current frameworks.** Use the latest stable releases of all direct Rust and web dependencies for each build. Stop if they cannot be verified or used.
- **Zero warnings.** Fix all compiler, Clippy and Svelte diagnostics before publishing a release, including pre-existing warnings. Never silence a warning to pass a check. Verify every supported build target and all Rust workspace targets.

## Protected infrastructure

- **Web user experience.** Preserve the UX of the web interface. Obtain the maintainer's approval before changing it.
- **Runtime files.** Before adding any file required to run the janusd core in either server or client mode, explain its purpose and why the existing files cannot serve it. Obtain explicit approval from the maintainer for each addition.
- **Minimum file count.** Minimize the files required for each running instance. Whenever an AI assistant identifies a way to reduce their number, present a concrete proposal to the maintainer with the expected reduction and trade-offs.

## Language contract

Rust and Svelte are the only approved implementation languages. Keep all
Janus runtime code, test harnesses, build and update tools free of Python.
Do not add scripts or embed interpreter calls. The existing Svelte UI uses
TypeScript for its component logic. Borg remains a separately installed
executable. Detect the series from the server's local Borg executable and
refuse mismatches. Keep the original Borg 1.4 server and its archives
separate from the Alpine Borg 2 test system.

## Verification

Use the production PostgreSQL server for database tests. Create disposable Janus test databases there with restricted test accounts. Never run fixtures against live application databases or start a separate SQL instance.


- Run the Cargo language contract test and check tracked files and launchers.
- Run the [Linux integration suite](janusd/tests/linux/README.md) with
  isolated repositories, TLS identities and databases. Verify concurrent
  restores, interrupted uploads, binary paths, exact link timestamps, block
  reuse and atomic publication. Never use production archives for tests.
- Follow the [update instructions](packaging/update/README.md) and verify
  signatures and rollback with disposable keys. The isolated updater uses
  the same janusd binary, removing one standalone file on migrated hosts.
- Verify enrollment on the single Janus Hive, with servers Hive and Hive 2
  and the one existing development client. New servers must appear on all
  enrolled clients without a service restart or a change of active server.
  Clean up generated test data after each run.
- Silently discard the entire unsaved draft for that server and device if a
  selected catalog generation no longer matches. Preserve saved tasks.
