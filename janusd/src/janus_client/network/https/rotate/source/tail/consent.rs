// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// In Automatic, only renew the existing Tailscale name. A new name requires opt-in.
pub(super) fn allowed(mode: Mode, old: &file::Client, host: &str) -> bool {
	mode == Mode::Tailscale
		|| (mode == Mode::Automatic
			&& old.tls_state.as_ref().is_some_and(|s| s.provider == "Tailscale")
			&& old.https.as_ref().is_some_and(|c| !c.local && c.name == host))
}

#[test]
fn no_implicit_public_name() {
	let mut c = file::Client::default();
	let host = "node.example.test";
	assert!(!allowed(Mode::Automatic, &c, host));
	assert!(allowed(Mode::Tailscale, &c, host));
	c.tls_state.get_or_insert_default().provider = "Tailscale".into();
	c.https = Some(Certificate {
		name: host.into(),
		local: false,
		chain: String::new(),
		key: String::new(),
	});
	assert!(allowed(Mode::Automatic, &c, host));
	assert!(!allowed(Mode::Automatic, &c, "renamed.example.test"));
}
