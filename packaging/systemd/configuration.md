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
Keep existing paths, pins, `cache` and `release_dir` settings.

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
The `[database]` keys `catalog`, `state` and `indexer` hold libpq parameters
without passwords. Their encrypted credential names are `postgres`, `state`
and `indexer`. Keep credentials out of responses and logs.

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
