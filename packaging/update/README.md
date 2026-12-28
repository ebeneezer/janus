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

```sh
#!/sbin/openrc-run
# SPDX-License-Identifier: GPL-3.0-or-later
supervisor=supervise-daemon
command=/opt/janusd/janusd
# command_args="--client"
command_user=janusd:janusd
directory=/var/lib/janusd
umask=0077
respawn_delay=5
respawn_max=5
respawn_period=60
output_logger="logger -t janusd"
error_logger="logger -t janusd -p daemon.err"
export HOME=/var/lib/janusd
export CREDENTIALS_DIRECTORY=/etc/janusd
export PATH=/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:/usr/libexec/rc/bin:/usr/libexec/rc/sbin

depend() {
    need net syslog
    after localmount
}

# Janus signed installer
extra_started_commands="update_start activate_release"
update_start() {
    RC_SVCNAME=janusd-update supervise-daemon janusd-update --start \
        --chdir / --umask 0077 --respawn-delay 5 --respawn-max 5 --respawn-period 60 \
        --stdout-logger "logger -t janusd-update" --stderr-logger "logger -t janusd-update -p daemon.err" \
        /opt/janusd/janusd -- --install-updates
}
start_post() {
    update_start
}
stop_pre() {
    RC_SVCNAME=janusd-update supervise-daemon janusd-update --stop || ewarn "Installer already stopped"
}
activate_release() {
    supervise_stop && supervise_start
}
```

Install the public key in /etc/janusd/release.der and the native application
under /opt/janusd with root ownership. Install CA certificates and OpenSSL.
Create `/var/lib/janus-update` as root with mode 0700. Keep the same
OpenRC service file for both processes. Preserve site-specific mount checks.
On upgrades wait for the previous updater to finish installing 0.1.84.
Add the hooks above to the existing service and run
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
