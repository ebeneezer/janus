<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Linux integration tests

Use the central production PostgreSQL server with disposable test databases.
The harness never starts a PostgreSQL instance. Install psql, OpenSSL, curl
and Borg 1.4 on the Linux build host. Run as a regular user. Set
JANUS_TEST_PGHOST to the IP in the central server certificate and
JANUS_TEST_PGSSLROOTCERT to the path of its trusted CA in PEM format.
The lab copies this CA into its temporary directory for psql and both
server identities. Supply short-lived credentials
through JANUS_TEST_OWNER, JANUS_TEST_STATE and JANUS_TEST_INDEXER.
These are test-only inputs, never the installed service credentials.

The DBA provisions janus_test_owner with CREATEDB and access to postgres,
janus_test_state and janus_test_indexer as limited test logins, and
janus_test_reader as a grant target. Restrict access by source address
and SCRAM to the generated janus_test_* databases. Block connections to
live databases. Grant the owner membership of the two test logins to inspect
test activity. Remove temporary grants, roles and credentials when done.
Each test owns its fresh databases. Cleanup only targets names it created.
Check for leftovers after an interrupted test.

Build the web assets in `web/` first. From `janusd/`, run

```console
cargo test --release --locked --test linux -- --ignored --test-threads=3
```

The external-tool tests are opt-in so the regular Cargo suite can run
without a database installation. To select scenarios, append one or more
module names such as `runner::` or `backup::`. Add `--nocapture` to see
the discovery delay and index read latency.

Each test uses an independent temporary directory and loopback ports.
The admission test
creates a disposable invitation in the test network and checks that a
second use fails. The managed repository tests exercise pruning and
expiry only on local synthetic archives.

| Modules | Scope |
|---|---|
| interval, estimate | Persistent independent maintenance deadlines and backup byte estimation |
| detection | Local Borg discovery, ignored legacy version, live executable replacement and removal |
| push | Streamed metrics, fixed 60-second timeout and live recovery after a lost server |
| profiles, reload, host | Profile boundaries, picker, settings validation and live reload |
| admission, discovery, hive | Enrollment, notification, replication, schedules and versioned edits |
| runner, backup | Concurrent jobs during reload, restore, cancellation, upload and raw links |
| existing, managed | Repository registry, encryption, retention, trash and expiry |
| indexer, scale, shrink | Atomic publication, pins, restart, reuse, 15,000 files and removal |
