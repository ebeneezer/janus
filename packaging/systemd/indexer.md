<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Background catalog reconciliation

Borg 1.4 and Borg 2.0.0b25 servers support indexing. In the server's `/etc/janusd.toml`,
keep the existing local repository paths. Janus detects Borg automatically. Append
this table at the end, once the database and credentials are ready.

```toml
[indexer]
enabled = true
interval_seconds = 900
```

The default is off. The interval defaults to 900 seconds and accepts 1 to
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

Install the matching Borg CLI. Janus runs the version probe and lists the
repository. For each new archive it checks the ID in the archive header
and decodes the raw MessagePack item blocks in Rust. The reader retains
byte paths, record ordinals and metadata spanning block boundaries. For
Janus tar imports, the archive comment identifies the source device and
the entry marker preserves the original nanosecond modification time.

For Borg 2.0.0b25, apply the [catalog upgrade](../../janusd/sql/indexer/borg2.sql) before enabling an existing catalog. The indexer selects active archives by ID, skips deleted entries and checks the inventory again before publishing. Borg 2 does not report compressed chunk sizes. These fields remain null. Allow the Borg service account to acquire its repository lock.

For Borg 1.4, keep repository mounts read-only for the indexer. The reader checks for an exclusive
writer and changes to the Borg transaction before publishing. Each CLI
read uses a private temporary directory with links to the repository
data, config and index files. Borg writes its lock there. Independent
backups may still race the final check. The next pass reconciles changes.
Avoid overlapping maintenance such as compaction.

The generation key is a SHA-256 fingerprint of the Borg 1.4 transaction (if applicable),
repository ID and ordered archive IDs. Existing catalogs publish a new
generation on the first upgraded pass. Archive IDs and previous rows
remain intact. The final inventory must match before publication.

Use the existing `borg-pass` service credential for encrypted repositories.
Reserve private temporary space for the raw metadata blocks of one archive.
PostgreSQL also uses binary COPY batches, staging tables, indexes and WAL.
MariaDB, MySQL and SQLite bind batches directly to the catalog. They retain archive
metadata across generations so a pinned restore can detect missing archives.
Publication rebuilds the current browse tree within one transaction. SQLite
serializes these writes with updates to task state. File contents stay in Borg.

See [database adapters](configuration.md#database-backend) and
[PostgreSQL setup and tests](../../janusd/sql/indexer/README.md).
