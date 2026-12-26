<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Private installer handoff

These operations are for a trusted installer. Use the service UID on
each machine. Only the setup link is shown in the operator's session.
Run the target client normally and establish [web trust](enrollment.md)
first. Provide two choices in the installation process.

1. **Create a Hive** starts `janusd --create-hive NAME IP:PORT` on a new
   server. Supply an absent absolute JANUSD_CONFIG in a private settings
   directory and an empty private CREDENTIALS_DIRECTORY (0700), owned by
   the service account. Read one stdout line. The process keeps serving.
   Preserve its settings and protect its identity with the platform's
   credential store before switching to normal service startup. On systemd
   wrap the identity as the encrypted identity credential. Never start
   creation from a service unit. Activation of new settings or a restart
   cancels an unused invitation. Recover an interrupted installation
   explicitly. Existing or formerly populated servers cannot self-enroll.
2. **Join a Hive** calls `janusd --issue-client NAME [PORT]` on an enrolled
   Linux client. NAME identifies the issuing server. Finish its database
   setup before issuing ordinary invitations.

Carry the one-line reply through private anonymous pipes and authenticated
management transport to `janusd --setup-client [PORT]` on the new client.
Keep stderr separate. Never log the handoff, put it in argv or persist it.
The private terminal shows a QR and link. A private pipe returns the link
alone. Enrollment needs a reachable server and the operator's click within
ten minutes of issue. No extra listener is used.

Prefer **Request access** on enrolled devices. For local recovery only,
`janusd --recover-browser [PORT]` supplies a single-use link for two minutes.
A replacement invalidates its predecessor. Recovery preserves membership.
