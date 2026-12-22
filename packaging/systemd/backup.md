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
