<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Linux installation

One binary, one settings file per machine. This directory contains two
service templates. Install only the matching one as `janusd.service`.
Use `client.service` on the Tailscale development client and
`janusd.service` on the Borg host. They define process lifecycle, OS
access and mounts. Do not put Janus settings into units or drop-ins.

Build `web` with `npm ci && npm run build` before building
`janusd` with `cargo build --release --locked`. The client embeds the
page and icon. The installed binary is `/opt/janusd/janusd`.
[Signed updates](../update/README.md) replace it atomically.

## Dependency verification

Install Cargo and curl on the build host. The web build checks the
direct npm pins against installed packages, the lockfile and the live
stable npm tag. The release build checks both lockfiles against the live
registries, excludes withdrawn Rust releases and previews, and verifies
the dependency list embedded by the web build. A mismatch or an
unreachable registry stops the build. Update and review the manifests
and lockfiles explicitly before rebuilding. Builds never rewrite pins.

From `janusd/`, run `cargo run --locked -p janus-frameworks` for a fresh
check even when Cargo has no changes to compile. Changing the value of
`JANUS_RECHECK` also forces a new check on the next release build.
With dependencies cached, use `cargo test --locked --offline` for local
debug tests or add `-p janus-frameworks` for the verifier's offline fixtures.
These development checks do not certify a release.

## Find settings and faults

- Inspect the active configuration path with `readlink -f /etc/janusd.toml`.
  It points to the host's only TOML in `/etc/janusd.d`. Give the directory
  to root:janusd with mode 0770 and the file to janusd with mode 0600.
  Only this directory under /etc needs write access for atomic saves.
- Check `systemctl status janusd` and `journalctl -u janusd -f`.
  Check the updater with `journalctl -u janusd-update`.
- Check the binary version with `janusd --help`. Compare the version in the
  client header and the server status in Repositories.
- Never paste TOML or loaded credentials into issues or logs.

## Client

The only local state is bootstrap data. An empty server table is valid.
Use `bind` for the HTTP socket (loopback by default). For the development
service set `tailscale = true` and bind to the machine's Tailscale IPv4
and port. The startup check rejects any mismatch. Configure `backup_roots`
and `restore_roots` as colon-separated absolute paths. OS mounts and
permissions still apply.

In **Servers**, an existing member opens the gear beside the server
that should issue the invitation and chooses **Create invitation key**.
Copy the key before closing the editor and share it privately. On the new
client, paste it into **Servers** and choose **Join Hive** within ten
minutes. The client stores its own
identity and verified server addresses in the same TOML. It retrieves
personal settings and tasks directly from the servers. No SQL, standalone
peer list, web root or client database is required. After admission, each
server notifies subscribed Hive clients. They fetch the directory, verify
new servers via mutual TLS and add them to the running client and open
server lists. Existing selections and editors stay in place. Older servers
use periodic discovery. Manual bootstrap edits still apply at startup.

## Server

See [settings](configuration.md), [indexer](indexer.md), [backups](backup.md)
and [restores](restore.md). The server uses the encrypted system credential
`identity.cred` for existing TLS secrets, enrolled certificate pins and
database passwords. It contains a map of credential names to secret strings.
Supply `ca.pem`, `cert.pem`, `key.pem`, existing peer certificates by name,
and the passwords named `postgres`, `state` and `indexer` as appropriate.
Encrypt with systemd-creds using credential name `identity`. Keep the Borg
passphrase in its independent encrypted `borg-pass` credential. Preserve
repository recovery keys separately. None of these are configuration sources.
