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

In [storage], set repository_root, existing_root, key_exports, cache and
release_dir to absolute paths. Map registered Borg names to IDs under
[repository_ids]. Retired IDs remain pinned for expiry checks. See
[backup and maintenance](backup.md). The [database] keys catalog, state
and indexer hold libpq connection parameters without passwords. The
corresponding secret names in the encrypted system credential are
postgres, state and indexer. Keep credentials out of responses and logs.
