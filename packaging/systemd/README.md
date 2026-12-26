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

Install Cargo and curl on the build host. Every Janus build checks the
locked direct dependencies of the Rust workspace and web interface
against the live registries. This includes debug, test and release builds
and repeated builds with no source changes. Withdrawn Rust releases and
previews do not qualify. The web build also checks installed npm packages.
Cargo verifies the dependency versions embedded in the generated UI.
An outdated pin or an unreachable registry stops the build. Update and
review the manifests and lockfiles before rebuilding. Builds never rewrite
pins.

From `janusd/`, run `cargo run --locked -p janus-frameworks` for an
independent check. Only the verifier’s own fixtures can be tested offline
with cached dependencies via `cargo test --locked --offline -p janus-frameworks`.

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
New clients use loopback at port 8420. For first access or recovery, run
`/opt/janusd/janusd --web-code` on the client as root or the service account.
Paste the code within two minutes. Once enrolled, choose **Request access**
and check the matching reference under **Client settings** on a connected
Hive member. Approve only requests you recognize. Use a local browser, SSH
forwarding or the selected Tailscale address. A name resolving to that
address redirects to the IP. The requesting computer needs no DNS name.
Keep the HTTP listener off the public Internet.
Existing Hive members keep their binding, including implicit loopback.
The command-line option `--bind` disables the picker. For the development
service set `tailscale = true` and bind to the machine's Tailscale IPv4
and port. The startup check rejects any mismatch. Configure `backup_roots`
and `restore_roots` as colon-separated absolute paths. OS mounts and
permissions still apply.

In **Servers**, an existing member opens the gear beside the server
that should issue the invitation and chooses **Create invitation QR code**.
On Android, tap **Scan QR code and join**. The camera reads the entire invitation and Janus joins automatically.
For another desktop, choose **Copy for desktop** and transfer the key privately.
Paste it under **Servers**. Choose **Join Hive** within ten minutes.
The client stores its own
identity and verified server addresses in the same TOML. It retrieves
personal settings and tasks directly from the servers. No SQL, standalone
peer list, web root or client database is required. After admission, each
server notifies subscribed Hive clients. They fetch the directory, verify
new servers via mutual TLS and add them to the running client and open
server lists. Existing selections and editors stay in place. Older servers
without an event endpoint appear unavailable. Manual bootstrap edits still apply at startup.

## Server

See [settings](configuration.md), [indexer](indexer.md), [backups](backup.md)
and [restores](restore.md). The server uses the encrypted system credential
`identity.cred` for existing TLS secrets, enrolled certificate pins and
a single database password. It contains a map of credential names to secret strings.
Supply `ca.pem`, `cert.pem`, `key.pem`, existing peer certificates by name,
and the database password under `database`.
Encrypt with systemd-creds using credential name `identity`. Keep the Borg
passphrase in its independent encrypted `borg-pass` credential. Preserve
repository recovery keys separately. None of these are configuration sources.
