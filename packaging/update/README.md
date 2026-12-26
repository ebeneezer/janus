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

## Release manual

From `janusd/` on Janus-Dev, run `cargo test --locked --test manual -- --include-ignored` before signing. This checks the version and compares a clean two-pass pdfLaTeX build with the tracked PDF byte for byte. Review the illustrations, UI labels, enrollment sequence and target list against the running clients. Compare the manual trees on the Linux and Android release commits and link the tagged PDF in the release notes. Both signers check the document version. Android also checks its build number.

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
Keep `/var/lib/janus-update` and its inbox root-controlled. Install the
update service and timer and enable the timer. Its isolated, privileged
process runs `janusd --update` once a minute. It reads client peers and
TLS credentials from the existing TOML. The daemon remains unprivileged.

On existing hosts, switch to the new unit only after installing a release
that supports `--update`. Confirm the timer works before retiring the
previous standalone updater. Upgrades from 0.1.31 also need the TOML
migration, as earlier installers used a different payload layout.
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
```

Install the public key in /etc/janusd/release.der and the native application
under /opt/janusd with root ownership. Install CA certificates and OpenSSL.
Create /var/lib/janus-update and its inbox as root, mode 0700. For servers
also create the relay directory. An empty relay directory identifies
the server even with the HTTP relay disabled. Use root's existing crontab
and enable crond. Do not add a separate updater executable.

```cron
*/5 * * * * /opt/janusd/janusd --update 2>&1 | /usr/bin/logger -t janusd-update
```

## Delivery and recovery

On versions through 0.1.40, GitHub redirects may prevent downloads. If the installed version stays behind, place the matching signed package in the update inbox and run the updater once. Check the running version after activation. From 0.1.41, a failed online check returns an error unless a newer verified package was installed from another source.

Place a signed package in `/var/lib/janus-update/inbox/` on a client.
The client keeps one `latest.janus` in the parent directory. On servers
set `storage.release_dir` to `/var/lib/janus-update/relay` and grant
the daemon write access there. The server relays one signed package
over mutual TLS. Disabled relays reject the release poll.

The updater checks the signature, target, size, version and executable,
then atomically replaces the binary. Only activation and rollback restart
the daemon. On startup failure the updater restores the old binary and
records the failed version to prevent retry loops. Inspect the journal
before clearing a failure marker. After interruption the next updater run
checks the temporary `.before` hard link and restores the prior binary
if necessary. If the new binary cannot start at all, recover manually
using the retained hard link or a reviewed release.
