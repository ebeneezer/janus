<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Signed Linux updates

The development deployment uses a separate systemd timer for Linux x86-64.
Either profile can introduce a signed package. Clients compare releases with
each server listed in `/etc/janusd/update-peers` (one address:port per line).
The server relays approved packages through the existing mutually authenticated
connection. A client with a newer package offers it to older servers.
Only connected, explicitly provisioned devices participate.

## Prerequisites

- Keep the Ed25519 release signing key on the build host, separate from
  enrollment and TLS keys. Provision the verified public key in DER form
  at `/etc/janusd/release.der`. Provide it as the server credential
  `release.der` too. Clients use their provisioned `ca.pem`, `cert.pem`
  and `key.pem` from the same protected directory.
- Maintain a root-owned `/opt/janusd/current` symlink to an initial release
  containing `janusd`, `web/` and a decimal `build` file. The build number
  is major × 2^40 + minor × 2^20 + patch. Point the service executable and
  client web root at these paths with a systemd drop-in. Preserve the
  current service profile and binding.
- Provision root-owned `/var/lib/janus-update` and its `inbox` directory.
  Only the server's separate `relay` subdirectory is writable by janusd.
  Set `JANUSD_RELEASE_DIR` to that relay directory on the server.
- Install the Python modules in `/usr/local/lib/janus-update` and the two
  unit files under `/etc/systemd/system`. The timer uses Python 3, OpenSSL
  and systemd. Reload systemd and enable `janusd-update.timer`.

## Publishing to a test Hive

Build a reviewed version with a higher Cargo version number. Run
`package.py ROOT BINARY SIGNING_KEY DESTINATION` outside the inbox.
Move the completed package to `inbox/current.janus` atomically. The bundle
includes the executable, compiled UI, icon and `web-sources.zip`.
The version, platform and payload are signed together. Replacing web
assets alone requires a new version number too.

Every minute the updater compares locally available and advertised builds.
It verifies the chosen package again, checks its file set and executable
version, then changes the symlink and restarts the service. A failed process
check triggers a switch back to the previous installation. Check
`journalctl -u janusd-update`, service health and the UI after deployment.

The process check does not test catalog availability. Old version directories
are retained. Monitor free space. Updater scripts, service units, keys and
database changes are managed separately from the application package.
