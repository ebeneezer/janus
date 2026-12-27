// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use toml_edit::{DocumentMut, value};

/// Recreate the saved state between the remote commit and its acknowledgement.
fn prepared(l: &Lab, expires: i64) -> String {
	let mut d: DocumentMut = l.text(SETTINGS).parse().unwrap();
	let cert = existing::identity(l, ALICE)[0].clone();
	let der = rustls_pemfile::certs(&mut cert.as_bytes()).next().unwrap().unwrap();
	let actor = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, &der)
		.as_ref()
		.iter()
		.map(|b| format!("{b:02x}"))
		.collect::<String>();
	let peer = json!({"name":"one","address":d["replicas"]["one"].as_str(),"ca":d["replica_ca"]["one"].as_str(),"certificate":d["members"]["one"].as_str()});
	for k in ["replicas", "replica_ca", "members"] {
		d[k].as_table_like_mut().unwrap().remove("one");
	}
	d["pairing"] = value(json!({"actor":actor,"peer":peer,"expires":expires}).to_string());
	d.to_string()
}

#[test]
#[ignore = "disposable server pair and lost acknowledgement"]
fn resume_only_after_authenticated_receipt() {
	let l = lab();
	let (home, a, b) = established(&l);
	let other = lab();
	let (one, _) = install(&other);
	let (w, img) = scan::render(&page(&other, &one));
	assert_eq!(scan::post(&a, "servers", &img, w, true, None), 204);
	let addr = home.addr.clone();
	drop((a, b, home));
	let ready = prepared(&l, chrono::Utc::now().timestamp() + 300);
	let expired = prepared(&l, 0);
	for (state, count) in [(expired, 0), (ready, 1)] {
		l.write(SETTINGS, state);
		let live = l.start("one", SETTINGS, addr.clone(), false);
		until(10, || !l.text(SETTINGS).contains("pairing ="));
		let d: DocumentMut = l.text(SETTINGS).parse().unwrap();
		assert_eq!(d["replicas"].as_table_like().unwrap().len(), count);
		drop(live);
	}
	drop(one)
}
