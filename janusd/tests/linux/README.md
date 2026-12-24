<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Linux integration tests

Run as a regular user on Linux. Use the PostgreSQL server and client tools
(including initdb, pg_ctl, createdb and psql), OpenSSL, curl and Borg 1.4
on PATH. Use a local temporary filesystem with extended attributes,
symbolic links and nanosecond timestamps. No system PostgreSQL service,
existing Janus configuration, browser or Borg repository is needed.

Build the web assets in `web/` first. From `janusd/`, run

```console
cargo test --release --locked --test linux -- --ignored --test-threads=3
```

The external-tool tests are opt-in so the regular Cargo suite can run
without a database installation. To select scenarios, append one or more
module names such as `runner::` or `backup::`. Add `--nocapture` to see
the discovery delay and index read latency.

Each test uses an independent temporary directory and loopback ports.
PostgreSQL listens on a private Unix socket only. The admission test
creates a disposable invitation in the test network and checks that a
second use fails. The managed repository tests exercise pruning and
expiry only on local synthetic archives.

| Modules | Scope |
|---|---|
| detection | Local Borg discovery, ignored legacy version, live executable replacement and removal |
| push | Streamed metrics, fixed 60-second timeout and live recovery after a lost server |
| profiles, reload, host | Profile boundaries, picker, settings validation and live reload |
| admission, discovery, hive | Enrollment, notification, replication, schedules and versioned edits |
| runner, backup | Concurrent jobs during reload, restore, cancellation, upload and raw links |
| existing, managed | Repository registry, encryption, retention, trash and expiry |
| indexer, scale, shrink | Atomic publication, pins, restart, reuse, 15,000 files and removal |
