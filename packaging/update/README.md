<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Signed updates on Linux x86-64 (GNU, systemd)

## Signing host

Build the web UI and Rust release first. From the repository root run

```sh
cargo run --manifest-path janusd/Cargo.toml --locked --release --example janus-package -- \
  "$PWD" "$PWD/janusd/target/release/janusd" "$PRIVATE_KEY" "$OUTPUT"
```

Use a protected Ed25519 PKCS#8 PEM key on the signing host only.
The build-only Rust tool produces one v1 `.janus` package with the binary,
embedded UI and corresponding web sources. Only the executable is installed.

## Deployment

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
Do not deploy this unit or GNU payload on Alpine.

## Delivery and recovery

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
