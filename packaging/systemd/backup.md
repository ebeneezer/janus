# Backups

Use a dedicated Borg 1.4 repository. Initialize it as the service user with
append-only mode and encryption. Back up the encrypted key separately.
Only the server receives the Borg passphrase through the borg-pass credential.

On the server, add the destination to the repositories table of the server TOML.
Grant write access only to that mount and a private, persistent Borg cache
directory. Leave the other repository mounts read-only. Set the following
environment variables in a systemd drop-in, replacing the placeholders.

```ini
[Service]
Environment=JANUSD_BACKUP_TARGETS=example=<64-hex-repository-id>
Environment=JANUSD_BACKUP_CACHE=/path/to/private/cache
```

Restart the server after changing its unit. Use comma-separated name=id
pairs for multiple destinations. Each enrolled client can create archives
in any enabled repository. The writer checks the Borg ID before committing.
On the client set JANUSD_BACKUP_ROOTS to a colon-separated list of absolute
source roots. Keep service file permissions consistent with that scope.

Choose Backup, select sources, optionally name and schedule the task, save
and press Play. The client scans the tree and streams regular files and
directories over the authenticated connection. Archives store numeric
ownership, mode and modification time. Links to the same regular file
are read independently. Symbolic links and special files fail the task.
ACLs and extended attributes are outside this format. Quiesce writers or
use a snapshot for consistent backups of mutable data.

Uploads to a repository are serialized. The server waits for both the
end marker and a clean HTTP end before publishing, then wakes the indexer.
If the connection drops during the final commit, check the archive list
before retrying. The button next to the indexer timer requests a new pass.

## Managed storage

Grant the server a dedicated empty Ceph directory via JANUSD_REPOSITORY_ROOT
and a private, separate key directory via JANUSD_KEY_EXPORTS. Set both to
absolute paths, owned by the service account with mode 0700. Enable the
corresponding write mounts and keep JANUSD_BACKUP_CACHE and borg-pass in place.
The plus control in Repositories accepts a name only. The server maintains
repositories and managed_ids in its TOML. Server backup settings apply to
new chunks and streams. Quotas apply at repository initialization.

All repositories offer deletion on hover or focus. Remove task references
first. Confirm the inline action to move a managed repository into .trash.
For existing bind mounts, set JANUSD_EXISTING_ROOT in prune.env and install
the janusd-trash service, path and timer. Give that service a single
writable bind of the parent directory with a private .janus-trash directory.
Use optional mounts in the HTTP and retention units so removal survives a
restart. The service matches each retired ID against the configured pin. The server checks signed-in host configuration, directory
identity, timestamp and the separate encrypted key export before removing
expired data at startup and hourly. The default is 30 days. Zero suspends
automatic removal. Key exports and catalog history remain. Names stay reserved.

## Archive pruning

Install janusd-prune.service and its hourly timer. Both server and maintenance
units need an EnvironmentFile with JANUSD_REPOSITORY_ROOT and
JANUSD_PRUNE_TARGETS, a comma-separated list of name=borg_id pairs for every
pre-existing repository. New managed IDs are included automatically.
Give the maintenance unit writable bind mounts to each repository and the
managed root, plus a dedicated JANUSD_BACKUP_CACHE. Run janusd --check-prune
in the unit namespace before enabling. The ordinary server may retain its
read-only mounts for existing backup sources.

Auto-Prune is disabled at zero. A positive day count applies to every
repository. Borg retains archives within the window plus one older archive
per repository. This is independent of Trash. Pruning does not run compact.

For mixed storage owners, use a one-shot systemd override only on the
retention unit. Set JANUSD_PRUNE_OWNERS to a comma-separated allowlist
of numeric uid:gid pairs for the existing data directories. Give this
unit the ability to change uid and gid and traverse the pinned bind mounts.
Keep its private network, read-only system and restricted mount namespace.
Create a mode 0700 cache directory named for each uid, owned by that uid,
under a root-owned, traversable JANUSD_BACKUP_CACHE. The maintenance
process checks every target and drops to the matching owner before running
Borg. It passes the credential using an inherited descriptor.
