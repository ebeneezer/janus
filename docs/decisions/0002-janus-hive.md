<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# 0002 · Janus Hive enrollment

**Client invitations implemented. First server creation remains a separate step.**

One Janus Hive is one [trust domain](0001-network-trust.md). A symbolic
name helps people recognize their Hive. Independent Hives isolate devices
and their data. Only server instances of `janusd` hold SQL credentials.

## First server

**Create Hive** is an explicit, one-time operation. The first server creates
a local identity and protects the Hive signing material in its restricted
TOML configuration under `/etc`. Never create a second identity or silently
start a new Hive when an existing server loses its configuration. A regular
startup with missing identity must report an unconfigured or recovery state.
Keep the Hive key out of client settings, invitations, URLs, telemetry,
source control and logs. Use separate release signing keys.

## Joining

A connected member opens the gear beside any connected server in
**Servers** and chooses **Create invitation QR code**. That server issues
the key even when a different server is focused. Closing the editor
hides the QR code. Each issuer keeps one invitation in memory. The key contains
an endpoint, public trust anchor and random one-use secret. It expires
after ten minutes, on replacement or on server restart. It grants full
membership. Transfer it privately and keep it out of URLs and logs.
Removing a client cancels every unused admission ticket at each issuer when it applies the revocation, including during synchronization. The final invitation check and membership changes share one writer.

Android starts the camera with **Scan QR code and join**. One valid invitation triggers enrollment automatically. For Linux, the [trusted installer](../../packaging/systemd/handoff.md) supplies an HTTPS link with a single-use local grant. After confirmation the client creates its own
device key and certificate. During a pending invitation a separate handler
on the same TLS socket accepts enrollment only. It cannot reach the HTTP
router. The server checks the device key via a TLS handshake, consumes the invitation
and pins the device certificate. Client IPs can change. Replicas
exchange new public pins. The client verifies peer identities before
storing the server list in its single protected TOML. No broadcast occurs.

## Server admission

Exchange public server cards through an authenticated administrative
channel as described in the [manual](../../manual/manual.pdf). Each host
retains its private key. Pair the new server first, then accept its card
on the established server. The latter notifies enrolled clients. Each
client verifies the advertised server's TLS identity and name before
adding it to the existing server list. Each extra trust anchor is scoped
to that named server. This is separate from client invitations.

## Limits

Server peers still require mutual provisioning. Automatic discovery adds
reachable servers. Renames, server removal, key renewal
and device replacement need separate handling. A lost enrollment response
can be retried with the same invitation and device key. Servers retain revoked certificate fingerprints and propagate them when peers synchronize.

## Exclusion confirmation

Each server compares its durable revocations with each configured replica's own
authenticated membership snapshot. A matching server name and the complete local
revocation set are required for confirmation. An older response without a name
cannot confirm. A later stale list reopens the warning. A restart rebuilds the
confirmation state from the regular exchange. Clients receive counts and a
bounded list of pending server names through the event stream. A disconnected
replica may still serve an excluded client until it receives the revocation.
