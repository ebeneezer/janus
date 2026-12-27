<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# HTTPS and first access

Linux clients default to loopback on 8420. For LAN access bind a
private address or select a private interface in **Client settings**.
Keep the port private.

## First browser

Use the [trusted installer](handoff.md). Its private HTML page grants
full Hive access once within ten minutes. Replacing it or restarting
the client daemon cancels unused access. Show it only to the installing
administrator. If needed, create a temporary copy on the browser host
with owner-only permissions (0600) and delete it immediately after use.
Never distribute this page with the public CA.

Skip import if the site certificate is already trusted.
With **Janus Hive**, select **Download Janus Certificate**. Verify the
SHA-256 fingerprint against the trusted installer and import the root
once per browser trust store for websites. Janus opens automatically
where supported. Otherwise select **Open Janus** on the private page.
No further approval is needed. Stop at any certificate warning.

## Additional browsers

For Janus Hive, run `janusd --web-bootstrap [PORT]` as
the service user without `--first` for a public CA page with no secret.
Deliver it over an authenticated channel. After import choose **Request access** and
approve on a trusted device. For local recovery only, use
`janusd --recover-browser [PORT]`. Its private link works once within
two minutes. A new link cancels the last one.

## Managed certificates

Janus detects a matching Certbot lineage in `/etc/letsencrypt/live/`.
For another issuer, set `host`, `fullchain` and `privkey` under `[acme]`
in `/etc/janusd.toml`. Use a dedicated hostname and absolute PEM paths.
Put the leaf first. The service or root must own the files. Use 0644
for the chain and 0600 for the key (0640 with a dedicated service group).
Trust the CA on client and browser. Janus reloads valid replacements.
See the [illustrated guide](../../manual/manual.pdf).
