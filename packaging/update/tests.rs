// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};

#[test]
fn signed_native_release() -> Result<()> {
	let tmp = tempfile::tempdir()?;
	let signer = Ed25519KeyPair::generate().unwrap();
	let mut der = vec![0x30, 0x2a, 0x30, 5, 6, 3, 0x2b, 0x65, 0x70, 3, 0x21, 0];
	der.extend(signer.public_key().as_ref());
	let path = tmp.path().join("key");
	fs::write(&path, der)?;
	let key = Public::load(&path)?;
	let n = version::number("1.2.3")?;
	for target in [platform::GNU, platform::MUSL] {
		let message = [target, &n.to_be_bytes(), b"package"].concat();
		let mut bytes = [signer.sign(&message).as_ref(), &message].concat();
		assert_eq!(key.verify(&bytes), (target == platform::TARGET).then_some(n));
		bytes.push(1);
		assert_eq!(key.verify(&bytes), None);
	}
	Ok(())
}

#[test]
fn download_only_newer_unblocked_tags() -> Result<()> {
	let active = version::number("1.2.3")?;
	let failed = version::number("1.2.4")?;
	for tag in ["1.2.2", "1.2.3", "1.2.4"] {
		assert_eq!(github::newer(tag, active, failed)?, None);
	}
	assert_eq!(github::newer("1.2.5", active, failed)?, Some(version::number("1.2.5")?));
	assert!(github::newer("1.2.preview", active, failed).is_err());
	Ok(())
}

#[path = "staged.rs"]
mod staged;
