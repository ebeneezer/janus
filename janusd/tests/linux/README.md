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
The HTTPS name and renewal tests use `unshare`, `mount` and `ip` with
unprivileged user, network, mount and PID namespaces for isolated DNS.
Run as a regular user in `janusd/` with isolated directories and loopback ports.

```console
cargo test --release --locked --test linux -- --ignored --test-threads=3
```

Append module filters to select scenarios. Use `--nocapture` for timings.
Run `managed::interrupted::changes::` with Borg 1.4 and Borg 2 in turn.
The isolated pair uses SQLite and copies of project files. The tests change
sources between the scan and upload, verify the restored bytes and check
the report across restarts, the next clean backup and a recurring task.

For the cancellation tests in `managed::interrupted`, set `JANUS_TEST_BACKUP_PATHS` to a JSON array
of absolute paths to readable real files totalling at least 100 GB. Use a
read-only source. The test starts a backup through the isolated client, stops
it after transfer begins, removes its definition and checks the inventory.
With Borg 1.4 it also replays the recorded lock in the disposable repository
with a live owner and a terminated owner across restarts. Use
`JANUS_TEST_BINARY` to select an absolute release binary path.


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

For MariaDB and MySQL 8.4, set `JANUS_TEST_MARIA_SOCKET` and
`JANUS_TEST_MYSQL_SOCKET` to their respective local sockets in isolated
test instances with networking disabled. Set `CREDENTIALS_DIRECTORY` to a
private directory containing the `database` password. Give `janus_lab` ALL
on the `jtest%` database pattern on both test servers. Use the same test
password on both. Enable TLS on MySQL. Unit tests exercise all configured sockets.

With both sockets configured, run `cargo test --locked --test linux -- --ignored
innodb::switch_and_reconnect` to change adapters through a real client and
server. Check restart and rejection of a mismatched server. Discard both
disposable instances after the tests.

For each native release candidate, set `JANUS_TEST_BINARY` to its absolute
executable path and run the profile, size and adapter restart tests against
that file. The adapter tests require the sqlite3 CLI. The upgrade case migrates saved
definitions, checks immediate and future runs, and counts runner claims
across two restarts. The isolated destination is intentionally absent.
