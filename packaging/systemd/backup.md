<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Backups

Every registered Borg 1.4 repository accepts backups from every enrolled
client. The server resolves a name using the current repositories table in
its TOML. There is no separate destination list or per-repository switch.
The writer verifies the Borg ID before committing. Only the server receives
the passphrase through the borg-pass credential.

Rust validates the framed upload and streams a PAX tar to the selected
Borg CLI. The janus-v1: archive comment carries the source device name.
Borg 1.4 rounds PAX timestamps. Janus also preserves nanoseconds in the
JANUS.ns. user field and restores them through the catalog. Numeric uid and
gid remain authoritative. Native Borg output shows the import host and
the marker. The Borg 2 CLI adapter is experimental. The Janus indexer and
web backup workflow still require Borg 1.4.

On Linux the service needs writable mounts for the repository directories
and a persistent Borg cache. Preserve access for existing Borg writers.
Use the cache directory set by [storage] in the server TOML.
Keep an independent copy of the encrypted key for each repository.

On the client set backup_roots in the client TOML to a colon-separated list of absolute
source roots. Keep service file permissions consistent with that scope.

Choose Backup, select sources and optionally name the task. **Start now**
saves and activates it in a single transaction. **Schedule backup** queues
it for the chosen first run. A plain save, edit or copy never starts a job.
The client streams regular files, directories and symbolic links over the
authenticated connection. Numeric ownership, mode and modification time
are archived. Hard-linked files are read independently. On Linux each
symlink is stored as a Borg link with the original target bytes. Never
open, resolve or test the target. This includes dangling links, cycles
and absolute links. Other special files are unsupported.
ACLs and extended attributes are outside this format. Quiesce writers or
use a snapshot for consistent backups of mutable data.

Uploads to a repository are serialized. The server waits for both the
end marker and a clean HTTP end before publishing, then wakes the indexer.
If the connection drops during the final commit, check the archive list
before retrying. The button next to the indexer timer requests a new pass.

## Managed storage

Grant the server a dedicated empty Ceph directory via storage.repository_root
and a private, separate key directory via storage.key_exports. Set both to
absolute paths, owned by the service account with mode 0700. Enable the
corresponding write mounts and keep borg-pass in place.
The plus control in Repositories accepts a name only. The server maintains
repositories and repository_ids in its TOML. Server backup settings apply to
new chunks and streams. Quotas apply at repository initialization.

All repositories offer deletion on hover or focus. Remove task references
first. Confirm the inline action to move a managed repository into .trash.
For existing repositories set storage.existing_root and provide a writable
parent with a private .janus-trash directory. The running server moves
retired directories after reload and checks expiry on startup and hourly.
Only pinned repository IDs may be moved. Managed repositories use their
own .trash and key receipts. The default expiry is 30 days. Zero suspends
automatic removal. Key exports and catalog history remain.

## Archive pruning

The server checks archive retention hourly. The repository_ids table maps
each repository name to its Borg ID. New repositories are pinned at creation.
Run janusd --check-prune under the service account to check filesystem
access and Borg IDs without removing archives.

Auto-Prune is disabled at zero. A positive day count applies to every
repository. Borg retains archives within the window and at least the last archive
per repository. This is independent of Trash. Pruning does not run compact.
