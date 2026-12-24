// SPDX-License-Identifier: GPL-3.0-or-later
//! Move only the disposable database deadline, never the host clock.
use super::*;
#[test]
#[ignore = "local PostgreSQL and Borg"]
fn schedule_is_durable() {
	let l = Lab::catalog();
	l.write("one/borg-pass", "test");
	let cfg = format!(
		"{}[repository_ids]\nsample=\"{}\"\n[backup]\nprune_days=8\nprune_interval_days=3\ncompact_days=6\n",
		l.local(),
		l.pin("repo")
	);
	l.write(server::CONFIG, &cfg);
	let (one, a) = l.pair();
	let path = "client/hosts/one/maintenance";
	let get = || a.get(path);
	until(5, || get()["prune"]["next"].is_number());
	let first = get();
	let addr = one.addr.clone();
	drop(one);
	let one = l.start("one", server::CONFIG, addr, false);
	pause(800);
	assert_eq!(get()["prune"]["next"], first["prune"]["next"]);
	l.sql("UPDATE hive.maintenance SET due=1 WHERE job='prune'");
	l.replace(server::CONFIG, format!("loglevel=4\n{cfg}"));
	until(15, || get()["prune"]["report"]["time"].is_number());
	let after = get();
	assert_eq!(after["prune"]["report"]["failed"], false);
	assert!(after["compact"]["report"].is_null());
	assert_eq!(after["compact"]["next"], first["compact"]["next"]);
	l.replace(server::CONFIG, cfg.replace("prune_days=8", "prune_days=0"));
	until(7, || get()["prune"]["next"].is_null());
	assert!(get()["compact"]["next"].is_number());
	drop(one);
}
