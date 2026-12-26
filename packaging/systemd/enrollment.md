<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# HTTPS and first access

New Linux clients bind to loopback on 8420. A private LAN also works.
Bind a specific private address, or select a private interface under
**Client settings**. Keep the UI port private. An unqualified wildcard
listener grants no remote LAN access. A requesting browser needs no DNS
entry. Tailscale is optional.

## Certificates

The client discovers a Certbot lineage named for the local FQDN in
`/etc/letsencrypt/live/`. The name comes from the system hostname or
a matching local hosts entry. For another ACME manager or an internal CA,
provision the existing `/etc/janusd.toml` on the client. Example values follow.

```toml
bind = "192.168.20.5:8420"

[acme]
host = "client.example.org"
fullchain = "/etc/site/tls/fullchain.pem"
privkey = "/etc/site/tls/privkey.pem"
```

Use a dedicated host and certificate with the leaf first. Root or the
service account owns the files. Grant the service read access. Use 0644
for the chain, 0600 for the key or 0640 with a dedicated service group.
The client validates the chain against its system roots. Browsers must
trust the CA too. The site's existing certificate manager controls issuance
and renewal. Janus reads only the two PEM files. It checks for replacements
every minute. A broken pair cannot replace a valid one.

Without a managed source Janus creates a separate 90-day leaf in the
protected client settings. A trusted installer can export the public leaf
using `janusd --web-certificate [PORT]` as the service user. Provision trust
through site policy. Plan for rotation seven days before expiry. Never
accept a browser warning or distribute the settings file.

See [installer handoff](handoff.md) and the [illustrated guide](../../manual/manual.pdf).
