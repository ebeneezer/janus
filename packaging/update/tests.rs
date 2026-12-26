// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};
use std::os::unix::fs::symlink;

#[tokio::test]
async fn reject_tampering_downgrade_and_failed_release() -> Result<()> {
	let tmp = tempfile::tempdir()?;
	let server = Ed25519KeyPair::generate().unwrap();
	let mut der = vec![0x30, 0x2a, 0x30, 5, 6, 3, 0x2b, 0x65, 0x70, 3, 0x21, 0];
	der.extend(server.public_key().as_ref());
	let path = tmp.path().join("key");
	fs::write(&path, der)?;
	let key = Public::load(&path)?;
	let other = if cfg!(target_env = "musl") {
		platform::GNU
	} else {
		platform::MUSL
	};
	let msg = [other, &5u64.to_be_bytes()].concat();
	assert!(key.verify(&[server.sign(&msg).as_ref(), &msg].concat()).is_none());
	let mut files = vec![];
	for n in [1u64, 2, 4, 3, 9] {
		let mut msg = crate::janus_release::platform::TARGET.to_vec();
		msg.extend(n.to_be_bytes());
		let sig = server.sign(&msg);
		if n == 9 {
			msg.push(1)
		}
		let data = [sig.as_ref(), &msg].concat();
		let file = tmp.path().join(format!("{n}.janus"));
		fs::write(&file, data)?;
		files.push(file);
	}
	let best = select::Choice::find(&key, 2, 4, &files, &[]).await;
	assert_eq!(best.number, 3);
	let no = select::Choice::find(&key, 3, 4, &files, &[]).await;
	assert!(no.data.is_empty());
	Ok(())
}
#[test]
fn reject_links_and_oversize() -> Result<()> {
	let dir = tempfile::tempdir()?;
	let big = dir.path().join("a.janus");
	let link = dir.path().join("b.janus");
	fs::write(&big, b"ok")?;
	symlink(&big, &link)?;
	assert!(storage::read(&link).is_err());
	File::create(&big)?.set_len(version::LIMIT as u64 + 1)?;
	assert!(storage::read(&big).is_err());
	Ok(())
}

#[path = "staged.rs"]
mod staged;
