<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Signed Linux x86-64 updates

Publish both assets on the same public GitHub release, tagged vMAJOR.MINOR.PATCH.
Keep the version in the tag identical to the binary version. A scheduled check
reads the latest release redirect over HTTPS. Only a newer native package is
downloaded. The ABI, release number and archive are signed. The client also
checks the extracted binary's target and version. The original v1 prefix
identifies GNU builds. The musl prefix is distinct.

| System | Asset | Service |
| --- | --- | --- |
| Debian | janusd-linux-x86_64-gnu.janus | systemd |
| Alpine | janusd-linux-x86_64-musl.janus | OpenRC |

## First installation

Get both files from the same [release](https://github.com/ebeneezer/janus/releases).
Use a private directory. Verify with OpenSSL 3 and a trusted copy of the release public key.
The base64 DER below should match an independently trusted copy of this guide.

```sh
printf '%s' 'MCowBQYDK2VwAyEAJSF/2iv7HuEA4kS0opEezRkVAtmCfZSP/F0jqRb75YM=' | openssl base64 -d -A > release.der
openssl pkeyutl -verify -pubin -inkey release.der -keyform DER -rawin \
  -in janus-install-linux-x86_64 -sigfile janus-install-linux-x86_64.sig
```

Proceed only after successful verification. On a trusted network, as root, run
`chmod 700 janus-install-linux-x86_64` then `./janus-install-linux-x86_64`.
The static Rust installer selects the native signed package for the same release,
checks its signature, version and platform, installs missing dependencies through
APT or APK, then enables Janus and its update service. Discard the installer afterwards.

- **Client** — select one or more trusted interfaces. The default takes a snapshot
  of all eligible interfaces. HTTP port 8420 must be reachable only by trusted
  devices. The first visitor can enroll the client. Use the URL printed beside
  each interface. A reverse name must resolve back to the selected address.
  Otherwise the installer prints the IPv4 or bracketed IPv6 address.
  Loopback URLs work only locally. Select existing backup and restore directories.
  Empty selections grant no roots. Ensure the janusd account can access them.
- **Server** — choose a stable local IP, name and optional database endpoint.
  Use Borg 1.4.x or 2.0.0b25. Protect HTTPS port 8421 before startup.
  The first invitation is exposed until a peer joins. Verify the displayed
  fingerprint before scanning the QR code. Configure the backend in server
  settings after joining. Local SQLite is allowed by default.

Use `--help` for flags. `--check` previews the plan. Add `--package FILE` to verify
a local signed package or install it without fetching the package from GitHub.
Supply any required database password through the prompt or standard input.

### Reinitialization

For ordinary updates leave the installation alone. Reinitialization creates a new
identity and takes old repositories offline. Finish all jobs first. Only typing
`REINITIALIZE` at the terminal confirms a reset. Enter cancels and `--yes` works
only on fresh systems. The installer moves the previous configuration, keys,
binary, units and local state into the printed root-only directories under their
original parents. Keep all these directories together with any external storage
and database backups. Preserve the systemd host key for encrypted credentials.
External data stays in place. On startup failure Janus attempts to restore the
old installation. If interrupted, stop the services and restore each saved entry
to its original parent before enabling the previous services.

Build the installer from the release checkout after building the web UI.
Use `cargo build --locked --release --target x86_64-unknown-linux-musl --example janus-install`
in `janusd`. Sign the distributed binary with the same Ed25519 key and
`openssl pkeyutl -sign -rawin`.

## Signing host

Build the web UI and both Rust targets from the same checkout. Install
musl-tools and the rustup target x86_64-unknown-linux-musl for a Debian
cross-build. Set CC_x86_64_unknown_linux_musl and
CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER to musl-gcc. Run the signing
example once per target, setting BINARY and OUTPUT to the matching paths.

```sh
cargo run --manifest-path janusd/Cargo.toml --locked --release --example janus-package -- \
  "$PWD" "$BINARY" "$PRIVATE_KEY" "$OUTPUT"
```

Use a protected Ed25519 PKCS#8 PEM key on the signing host only.
The build-only Rust tool produces one v1 `.janus` package with the binary,
embedded UI and corresponding web sources. Only the executable is installed.

## Debian deployment

Install the reviewed binary at `/opt/janusd/janusd` and public Ed25519 DER
trust anchor at `/etc/janusd/release.der`. Both and their parent directories
must be root-owned and protected against writes by the service account.
Create `/var/lib/janus-update` as root with mode 0700. Install the
[installer unit](janusd-update.service) in the system unit directory.
On upgrades let the old updater install 0.1.84 first and wait for it to
finish. Disable and stop only `janusd-update.timer`, remove its unit file
and reload the system manager. Enable and start `janusd-update.service`
at boot and now. Check its journal for `signed update installer ready`.
The installer is passive. Only local Unix sockets are available to it.

## Scheduling

Each installed Linux daemon checks GitHub over HTTPS 30 seconds after
startup and every 300 seconds after a check completes. The Linux client
and Android app expose **Client settings → Software updates → Check every**.
The local `update_interval_seconds` value accepts 30 through 86400 whole
seconds. Changes apply immediately. Android also checks on startup and
when returning to the foreground. It keeps manual checks and installation.
Servers use 300 seconds independently of any connected clients.

The Linux daemon sends candidate bytes over a local abstract Unix socket.
The installer accepts only the janusd account, verifies the signed target,
version and package and requests an idle window before replacing the
executable. The daemon verifies the installer's root identity. Active
transfers and repository maintenance defer automatic activation until a
later check. The installer never selects an update source or runs a timer.
Check the main service log for `GitHub release checked and local installer ready`.

## Alpine deployment

Make the unprivileged janusd account the owner of /var/lib/janusd. Use a
root-owned executable OpenRC service at /etc/init.d/janusd. On a client
enable the client argument and omit server credentials. For a server supply
identity and borg-pass in its protected credentials directory. Require all
repository mounts before starting.

See the [OpenRC service template](janusd.openrc).

Install the public key in /etc/janusd/release.der and the native application
under /opt/janusd with root ownership. Install CA certificates and OpenSSL.
Create `/var/lib/janus-update` as root with mode 0700. Keep the same
OpenRC service file for both processes. Preserve site-specific mount checks.
On upgrades wait for the previous updater to finish installing 0.1.84.
Add the hooks from the template to the existing service and run
`rc-service janusd update_start` once if it is already running. Check
the installer log and remove only the old Janus update line from root's
crontab. Keep unrelated scheduled tasks intact. Subsequent boots start
both processes. During activation only the unprivileged process restarts.

## Delivery and recovery

Each client and server fetches its own native package directly over HTTPS.
Allow outbound requests to `github.com` and `release-assets.githubusercontent.com`.
The daemon needs system CA certificates. The installer needs the public key. It uses no Git
executable, Hive identity or peer connection. If GitHub is unreachable the
check fails, the running version stays active and the scheduler retries.

After upgrading, the updater ignores old inbox and cached packages.
The server accepts the retired `storage.release_dir` setting and removes it
when settings are next saved. Update old systemd units before retiring the
relay directory if the unit still lists it in `ReadWritePaths`. Keep the
verification key at `/etc/janusd/release.der` for the updater.

The updater checks the signature, target, size, version and executable,
then atomically replaces the binary. Only activation and rollback restart
the daemon. On startup failure the updater restores the old binary and
records the failed version to prevent retry loops. Inspect the journal
before clearing a failure marker. After interruption the next updater run
checks the temporary `.before` hard link and restores the prior binary
if necessary. If the new binary cannot start at all, recover manually
using the retained hard link or a reviewed release.
