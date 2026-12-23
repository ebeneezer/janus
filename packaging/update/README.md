<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Signed updates on Linux x86-64

After building the web UI and Rust release, run `package.py` with the
source tree, executable, private release key and destination as arguments.
This produces one signed .janus package with the binary and web sources.
Only the executable is installed. No separate web archive is generated.

The initial installation needs the reviewed binary at `/opt/janusd/janusd`,
the root-owned public trust anchor `/etc/janusd/release.der`, and the updater
built with `python3 -IB packaging/update/bundle.py /opt/janusd/update.py`.
Install the update service and timer and enable the timer. The updater
runs independently of the unprivileged daemon. It reads client peers from
the same TOML and loads TLS material in memory. Keep the release signing
key on the signing machine only.

Use `/var/lib/janus-update/inbox/` for a new signed package on the client.
The client keeps one `latest.janus` in the parent directory. On servers
set `storage.release_dir` to `/var/lib/janus-update/relay`, writable by the
daemon. The server stores its single `latest.janus` there and serves it
over the authenticated channel. The independent update timer runs every
minute. Versions come from the executable. The updater checks signatures
and version, stages the binary, then restarts the service. A failed
startup restores the old binary and records the failed version to prevent
retry loops. Inspect the journal before removing a failure marker.

Upgrading from 0.1.31 requires the new updater, units and TOML migration
on both profiles before enabling the timer. Earlier installers expect
a different payload layout.
