// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
fn bound_and_expiring() {
	let host = "https://127.0.0.1:8420";
	let mut g = Grant {
		code: "secret".into(),
		origin: host.into(),
		created: Instant::now(),
		joining: false,
	};
	assert!(g.valid("secret", host));
	assert!(!g.valid("secret", "https://localhost:8420"));
	g.created -= Duration::from_secs(600);
	assert!(!g.valid("secret", host));
}
