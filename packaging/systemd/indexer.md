<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Background catalog reconciliation

Only a Borg 1.4 **server** can opt in. In the server's `/etc/janusd.toml`,
keep `borg_version = "1"` and the existing local repository paths. Append
this table at the end, once the database and credentials are ready.

```toml
[indexer]
enabled = true
interval_seconds = 60
```

The default is off. The interval defaults to 60 seconds and accepts 1 to
86400 seconds. The server [reloads TOML automatically](configuration.md). The first pass starts
immediately. One background worker checks repositories in sequence. Passes
never overlap. Long passes delay the next check. A changed manifest gets one
immediate follow-up. Timeouts and failures retry on a later pass.

Repositories shows seconds until the next check, or Off. The countdown uses
the server's monotonic deadline. The client resynchronizes after each reset.
A long check may leave the countdown at zero until the next pass starts.
Change the interval from the gear beside the server in Servers.
A green pulse on the repository icon indicates work. Hover over the icon for details. A warning explains the last failed
catalog update, its timestamp and the automatic retry. Use the refresh
control to recheck immediately.
The existing server status response includes each repository's latest check,
retry state and last change, including decoded entries and publication time.

## Host setup

Install Python 3, msgpack and Borg 1.4 in the system Python environment.
The Rust executable embeds the reader and starts it with Python isolation.
Keep repository mounts read-only. The reader uses lock-free access and
checks for an exclusive writer before and after reading. It reopens Borg
and compares inventories before publication. Independent backups may race
the final check. The next pass reconciles further changes. Avoid overlapping
maintenance such as compaction. No file content is imported.

Use the existing `borg-pass` service credential for encrypted repositories.
Set aside private temporary space for one archive's newly decoded metadata
in binary COPY format. Size it for a full new archive on initial import.
PostgreSQL needs space for staging, permanent rows, indexes and WAL.
The service user needs no access to a database owner credential.

[PostgreSQL setup and tests](../../janusd/sql/indexer/README.md)
