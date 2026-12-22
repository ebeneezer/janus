<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# 0002 · Janus Hive enrollment

**Design direction agreed. Enrollment implementation deferred.**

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

1. A member server creates a short-lived, single-use invitation.
2. On a client, open **Client settings** with the toolbar gear. Enter the
   Hive name and invitation in **Janus Hive**, alongside **Appearance**.
   Clear the masked invitation after use. Never store it in UI preferences.
   A second server joins through the same admission protocol.
3. The joining device generates its own local key pair. At least one server
   in the existing Hive must confirm admission and bind the device identity.
   The private Hive key stays on the issuing server.
4. Show the Hive name and membership state. Verify devices automatically
   on subsequent connections. A member has full Janus application access.
   Revocation ends that membership.

## Lifecycle

Renew device credentials in the background. Support revocation and planned
issuer changes with an overlap period. Invitation and certificate lifetimes,
revocation propagation and recovery procedures remain to be specified.
The current deployment uses explicitly provisioned TLS identities and LAN
address restrictions. There is no automatic enrollment yet. Hive sections
are not yet valid in the current server TOML schema.
