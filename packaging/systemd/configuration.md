<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Server configuration and logging

The server watches `/etc/janusd.toml`.
Put `loglevel` at the root of the document, above all bracketed tables.
The default is 3. Each level includes the lower levels.

| loglevel | Additional events | Journal priority |
| --- | --- | --- |
| 1 | Errors, including a rejected configuration | err |
| 2 | Warnings, including deferred indexing | warning |
| 3 | Startup, configuration changes and published snapshots | info |
| 4 | Diagnostics, including unchanged repositories and timing | debug |

Under systemd, use `StandardOutput=journal`, `StandardError=journal` and
`SyslogIdentifier=janusd`. Follow events with `journalctl -u janusd -f`.
The server status includes the effective log level and indexer interval.

The server checks the modification timestamp and size once per second.
After a 200 ms settling period it reads and validates a stable file.
Write a complete replacement next to the file and rename it into place,
preserving service read access. A missing file, invalid TOML, an unavailable
bind address or failed identity setup leaves the current service in place.
Save again after fixing the problem. A command-line bind address takes precedence.

A log level or interval change keeps the current import running. Disabling
the indexer or changing its source list stops the worker. A retry uses the
last complete publication and any staged archives. New connections use
the new listener and identities while requests in progress drain.
New systemd credentials or mount access require a unit update and service
restart. Client bootstrap edits take effect on restart.

See [indexer setup](indexer.md).

## Editing a host in Servers

The gear opens host settings in the left pane. An enrolled client sends a
typed settings update over the existing authenticated connection. The
server preserves repository paths and checks the file revision, installed
device certificates and active settings. Reload before editing a stale copy.
A changed bind address or server name can require updating peer bootstrap
addresses or certificates. Existing tasks and drafts use the previous server
name. Use a single-use invitation to add a client.

For editing under ProtectSystem=strict, use a dedicated directory such as
`/etc/janusd.d` (owner root, group janusd, mode 0770). Place server.toml
there, initially readable by the service. Point /etc/janusd.toml to it with
a symlink. Allow only that directory for
settings with `ReadWritePaths=/etc/janusd.d`. Keep service credentials in
their separate root-only directory. Reload systemd and restart the service
after changing its sandbox. Web edits atomically replace the real file
with mode 0600. Manual edits by rename must target the real path.

## Storage and database settings

Use absolute paths in `[storage]`. To enable managed repositories on Borg
1.4 or 2.0.0b25, merge these examples into the server's existing TOML.
Keep existing paths, pins and `cache` settings. Saving the server settings
removes the retired `release_dir` key. The updater runs independently of the server.

```toml
[storage]
repository_root = "/data/borg/managed"
key_exports = "/etc/janusd.d/repository-keys"
```

Prepare both directories before enabling managed storage. Use a dedicated, initially
empty repository root separate from `existing_root` and all registered
repositories. Keep key exports outside repository storage. Both paths must
resolve without symlinks. Give the service account ownership and mode 0700
on each directory. Provide a nonempty `borg-pass` service credential.
Keep all secrets out of the TOML.

Match the systemd mount rules to the actual paths. The template exposes
`/data/janus-repositories` for managed storage. To use the example above,
allow `/data/borg/managed` in `RequiresMountsFor`, `BindPaths` and
`ReadWritePaths`. Preserve access to existing mounts. The example key
directory is under the template's writable `/etc/janusd.d`.

Map existing names to full Borg IDs under `[repository_ids]`. Retired IDs
remain pinned for expiry checks. See [backup and maintenance](backup.md).

## Local Borg executable

Each server runs `borg --version` using its own service PATH. Janus
rechecks the executable when it is replaced, installed or removed.
The client reports the detected series. There is no version switch.
A legacy `borg_version` value is ignored and removed on the next save
in the host settings. No manual TOML edit or service restart is needed.

The supported command families are 1.4.x and 2.0.0b (experimental).
An unavailable or unsupported executable disables Borg operations.
Indexing and managed creation support Borg 1.4 and 2.0.0b25.
Detection never converts a repository or moves data between servers.

### Hive availability

Each client keeps one authenticated event stream per server. Servers push
the initial Borg series, changes and a heartbeat after 20 seconds of silence.
A missing or unsupported Borg executable disables the server immediately.
After a disconnect the client retains the last report for up to **60 seconds
from the last valid message**. This deadline is fixed. The client reconnects
automatically and accepts a new report only for the expected server.
The web UI receives the full current snapshot on connection and changes
afterwards. The selected server streams its metrics while the panel is open.
Ping reports the connection setup time for that stream.

Upgrade servers before clients. An older server without the event endpoint
appears unavailable. There is no fallback to periodic status requests.

## Database backend

Dedicate a database backend to Janus. Select one adapter for catalog reads,
indexing and task state. For a database service, reserve one login and unique
database names per server. Clients have no SQL credentials.

### PostgreSQL adapter

Create a login with LOGIN and
CREATEDB, for example `CREATE ROLE janus_alpha LOGIN CREATEDB`. Set the
password interactively with `\password janus_alpha` in psql and supply it
in the server identity as `database`. Keep superuser, replication, role
management and row security bypass disabled. CREATEDB applies to the entire
PostgreSQL instance. Permit this login to connect only from its Janus host
to `postgres` for setup and to the two configured databases. Use a protected
network or Unix socket. The current SQL adapter does not provide TLS.

```toml
[database]
backend = "postgresql"
host = "192.0.2.30"
port = 5432
user = "janus_alpha"
catalog = "alpha_index"
state = "alpha_state"
```

At startup janusd checks the account and database owners. It creates missing
databases and initializes each empty database in a transaction. Successful
work in one database survives a failure in the other. Correct the cause and
retry. The server never drops a database or imports data from a former target.

The gear in **Servers** opens **Database backend**. Before switching address,
add the new host and port to `trusted_endpoints` in the same server-side
`[database]` section, for example `trusted_endpoints = ["192.0.2.31:5432"]`.
Use `[address]:port` for IPv6. Confirm changes after tasks finish.

### Converting a multi-login installation

Back up both databases. Stop writes and have the database administrator
transfer the two databases and each Janus schema, table, view, sequence and
function to the selected server login. Check any shared or non-Janus owners
individually. Never reassign all objects of a cluster administrator. Update
the identity and TOML together before starting the new binary. Verify catalog
access, task history and indexing. Retire the former Janus roles only after
checking their remaining dependencies. There is no multi-login fallback.

### MariaDB and MySQL 8.4 adapters

Set `backend = "mariadb"` or `backend = "mysql"`. Set `port = 3306`, `host`, `user`, `catalog` and
`state`. Grant the server login ALL on its two distinct databases only.
Use lowercase ASCII letters and digits in names. If you use underscores,
escape them in GRANT patterns. Janus creates the databases and InnoDB tables.
Use an absolute Unix socket filename or a hostname with a certificate trusted
by the local operating system. TCP requires certificate and hostname verification
and the password in the existing `database` credential.
MySQL 8.4 also needs TLS enabled on the server for local socket connections.
Janus checks the selected engine before creating databases.

### SQLite adapter

Set `backend = "sqlite"` and `catalog = "/etc/janusd.d/store/alpha.sqlite3"`.
Leave host, login and state fields empty. Use a dedicated local directory
owned by janusd with mode 0700. Keep it separate from repository and cache paths.
Janus creates one file with mode 0600. Allow space for the temporary rollback
journal. Leave it intact after an interrupted write. Use a database service for
busy installations, where indexing may otherwise delay task updates.

To switch through the dialog, first include the exact `sqlite:/absolute/path.sqlite3`
or `host:port` in `trusted_endpoints` on the server. Switching adapters does
not transfer data. Reindex existing repositories on the new target and keep
the original backend until you have verified the new catalog and tasks.
