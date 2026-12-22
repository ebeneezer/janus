<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Debian development service

Use an enrolled, isolated test host. The browser has no separate sign-in. Every peer able to reach the service can edit device settings and task definitions. Restrict access in your tailnet. Keep production
credentials and backup mounts off this machine.

This unit installs the standalone binary. On [managed releases](../update/README.md)
a systemd drop-in selects the binary and assets under `/opt/janusd/current`.
For a connected client configure `JANUSD_PEERS=name=ip:port` and load
`ca.pem`, `cert.pem` and `key.pem` using systemd credentials. See
[server-side device storage](../../docs/decisions/0003-client-state.md).
Remove the old `--config-db` option when upgrading and migrate existing
settings and definitions before switching.

The unit starts `janusd --client`. The default server profile serves no
web page. Build from the repository root as a regular developer with Rust
and Node.js (20.19+ or 22.12+). Node.js is only needed at build time.

```sh
(cd web && npm ci && npm run build)
(cd janusd && cargo test --release --locked && cargo build --release --locked)
```

After inspecting the build, run the following as the host administrator
from the repository root. Set the address on the first install only.

```sh
set -eu
getent passwd janusd >/dev/null || useradd --system --user-group --no-create-home --home-dir /var/lib/janusd --shell /usr/sbin/nologin janusd
if ! test -f /etc/default/janusd; then
    ip=$(tailscale ip -4)
    test -n "$ip"
    printf 'JANUSD_TAILSCALE_IPV4=%s\n' "$ip" > /etc/default/janusd
fi
install -d -m 0755 /var/www/janus/assets
install -m 0644 web/dist/index.html /var/www/janus/
install -m 0644 docs/assets/janus-app-icon-256.png /var/www/janus/assets/
install -m 0755 janusd/target/release/janusd /usr/local/bin/janusd.next
mv /usr/local/bin/janusd.next /usr/local/bin/janusd
install -m 0644 packaging/systemd/janusd.service /etc/systemd/system/
systemd-analyze verify /etc/systemd/system/janusd.service
systemctl daemon-reload
systemctl enable janusd
systemctl restart janusd
systemctl is-active janusd
curl -fsS "http://$(tailscale ip -4):8420/api/health"
```

The unit waits for the configured Tailscale IPv4 address and retries on
failure. Update the address after re-enrollment if it changes. The client reads the installed web assets at startup. Restart after updating either asset.

### Local path picker

Only the client profile serves the local directory picker. Its root
lists are host policy. Supply separate colon-delimited absolute paths
without trailing slashes in the service environment. Empty lists disable
browsing for that operation. Never include credential or service roots.

The development client uses these values in the existing environment file.

```ini
JANUSD_BACKUP_ROOTS=/usr/share/doc
JANUSD_RESTORE_ROOTS=/var/lib/janusd/restore
```

Create the restore directory under the service state directory, owned by
the service user with mode 0700. Restart the client to reload policy.
The picker lists metadata, skips links and special files, and omits names
that cannot be represented by the line-oriented UTF-8 path editor.
Only accessible directories can be browsed. A write check is advisory.
No files are opened for backup or created for restore. Typed paths and
saved selections must be validated by the future runner at execution.

### Tests

Check the installed profiles using temporary loopback ports and databases.

```sh
python3 janusd/tests/linux/profiles.py /usr/local/bin/janusd /var/www/janus
```
