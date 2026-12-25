<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Linux integration tests

Use the central PostgreSQL host with disposable databases only. Set
`JANUS_TEST_PGHOST` to its IP. The DBA supplies two short-lived test logins.

- `janus_test_owner` (`JANUS_TEST_OWNER`) needs CREATEDB, access to
  `postgres` and membership in `janus_test_server` with SET and INHERIT.
  Only the harness uses this account. It sets the server role for fixtures.
- `janus_test_server` (`JANUS_TEST_SERVER`) requires CREATEDB and access to
  `postgres`. It owns the generated databases. Each server uses its `database`
  credential for reading, indexing and state. Catalog and state share a
  database by default. The host test switches state to a second database.

Require SCRAM and restrict connections to the test host and generated
`janus_test_*` databases, plus `postgres`. Block live
databases. Each test drops only databases it created. Check for leftovers
after interruption and remove temporary grants, logins and credentials.

Install psql, OpenSSL, curl and Borg 1.4. Build the web assets in `web/`.
Run as a regular user in `janusd/` with isolated directories and loopback ports.

```console
cargo test --release --locked --test linux -- --ignored --test-threads=3
```

Append module filters to select scenarios. Use `--nocapture` for timings.

| Modules | Scope |
|---|---|
| interval, estimate | Maintenance deadlines and byte estimates |
| detection, push | Borg replacement, metrics, timeouts and recovery |
| profiles, reload, host | Boundaries, picker, validation and live reload |
| bootstrap | Server creates its database and preserves data across restarts |
| admission, discovery, hive | Invite replay, replication, schedules and edits |
| runner, backup | Concurrent jobs, reload, restore, cancellation and raw links |
| existing, managed | Registry, encryption, retention, trash and expiry |
| indexer, scale, shrink | Atomic publication, restart, pins, reuse and removal |

## Additional adapters

Run `cargo test --locked --bin janusd` for isolated SQLite schema, state,
index and restore tests. Add `cargo test --locked --test linux -- --ignored
adapters::dialog_and_restart` for the client/server configuration path.
The tests only use temporary files and disposable identities.

For the same database tests with MariaDB, point `JANUS_TEST_MARIA_SOCKET`
at an approved disposable local test socket and `CREDENTIALS_DIRECTORY`
at the private test credential directory with a `database` password.
The local login `janus_lab` needs ALL on the `jtest%` database pattern
in that isolated instance only. Each test uses unique database names.
Discard the disposable instance after the test.
