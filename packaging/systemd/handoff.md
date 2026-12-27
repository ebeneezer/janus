<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Private installer handoff

Run the Linux client normally. Use the service UID on each host,
private anonymous pipes and encrypted, authenticated transport.
Keep stderr separate. Never persist invitations or grants, log them
or pass them in arguments.

## Issue one invitation

- **New Hive**. Run `janusd --create-hive NAME IP:PORT` on a fresh
  server. Set JANUSD_CONFIG to an absent absolute path in a private
  directory and CREDENTIALS_DIRECTORY to an empty directory (0700).
  Use service ownership. Read one stdout line and keep the server
  running. A restart or settings activation cancels unused invitations.
  Preserve settings and secure the identity in the platform credential
  store before normal startup. Use an encrypted identity credential on
  systemd. Never create from a unit or reuse a current
  or former server. Recover interrupted installations explicitly.
- **Existing Hive**. After database setup, run
  `janusd --issue-client NAME [PORT]` on an enrolled Linux client.
  NAME identifies the issuing server.

## Connect the first browser

Within ten minutes, pipe the invitation line to stdin of
`janusd --enroll-client --first [PORT]` on the new client. On an
enrolled client with no browser paired yet, use
`janusd --web-bootstrap --first [PORT]` without an invitation.
PORT is the client web port (default 8420). Both return a private
[installer page](enrollment.md) through a private stdout pipe only.
Clients through 0.1.67 kept no pairing history. On upgrade, use
`--first` only for an unpaired client.
Administrative use of `--web-code` does not count as a browser pairing.

For a new client with HTTPS already trusted, the installer can instead
pipe the invitation to `janusd --setup-client [PORT]`. A private terminal
shows a QR code and link. A private pipe returns only the link. Verify
the address and choose **Connect this browser** within ten minutes of
issue. The server must remain reachable.
