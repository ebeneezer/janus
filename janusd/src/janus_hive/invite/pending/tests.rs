// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::sync::Arc;
use tokio_rustls::rustls::{ServerConfig, crypto::aws_lc_rs::default_provider, server::ResolvesServerCertUsingSni};

#[test]
fn proof_deadline_and_one_winner() {
	// No certificates, sockets or handshakes are needed to exercise the final grant check.
	let tls = ServerConfig::builder_with_provider(default_provider().into())
		.with_safe_default_protocol_versions()
		.unwrap()
		.with_no_client_auth()
		.with_cert_resolver(Arc::new(ResolvesServerCertUsingSni::new()));
	let grant = || {
		set(
			"key".into(),
			Arc::new(tls.clone()).into(),
			Some(("snapshot".into(), Arc::new(View::new(b"ticket".to_vec())))),
		)
	};
	grant();
	assert!(check("wrong", true).is_err());
	assert!(check("key", false).is_ok());
	CURRENT.lock().unwrap().as_mut().unwrap().end = Instant::now();
	assert!(check("key", true).is_err());
	assert!(gate().is_none());
	grant();
	invalidate(true);
	assert!(gate().is_none());
	grant();
	invalidate(false);
	assert!(gate().is_none());
	// The first check may precede the exclusion, the final check must still fail.
	set("ordinary".into(), Arc::new(tls.clone()).into(), None);
	invalidate(false);
	assert!(check("ordinary", false).is_ok());
	invalidate(true);
	assert!(check("ordinary", true).is_err());
	assert!(gate().is_none());
	grant();
	let wait = Arc::new(std::sync::Barrier::new(4));
	let contenders: Vec<_> = (0..4)
		.map(|_| {
			let wait = wait.clone();
			std::thread::spawn(move || {
				assert!(check("key", false).is_ok());
				wait.wait();
				check("key", true).ok().flatten()
			})
		})
		.collect();
	let outcomes: Vec<_> = contenders.into_iter().filter_map(|t| t.join().unwrap()).collect();
	assert_eq!(outcomes, ["snapshot"]);
	assert!(gate().is_none());
}
