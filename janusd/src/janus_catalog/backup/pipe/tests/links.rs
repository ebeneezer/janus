// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::janus_catalog::backup::wire::options::{ATTRS, FIRST, LINK};
#[test]
fn reference_uses_a_previous_regular_file_and_no_second_body() {
	let mut bytes = b"JNB3".to_vec();
	item(&mut bytes, b"one", 0o100600 | FIRST | ATTRS, 1);
	bytes.extend(13u32.to_be_bytes());
	bytes.extend(b"\x06\0\0\0\x02user.xab!");
	item(&mut bytes, b"two", 0o100600 | LINK, 0);
	bytes.extend(0u32.to_be_bytes());
	let mut out = Vec::new();
	assert_eq!(transfer(&mut finish(bytes, 2, 1).as_slice(), &mut out).unwrap(), (2, 1));
	let mut archive = tar::Archive::new(out.as_slice());
	let mut items = archive.entries().unwrap();
	let mut first = items.next().unwrap().unwrap();
	assert!(
		first
			.pax_extensions()
			.unwrap()
			.unwrap()
			.flatten()
			.any(|p| p.key_bytes() == b"SCHILY.xattr.user.x" && p.value_bytes() == b"ab")
	);
	let second = items.next().unwrap().unwrap();
	assert!(second.header().entry_type().is_hard_link());
	assert_eq!(second.link_name_bytes().unwrap().as_ref(), b"one");
	assert_eq!(second.size(), 0);
}
#[test]
fn missing_master_is_rejected() {
	let mut bytes = b"JNB3".to_vec();
	item(&mut bytes, b"x", 0o100600 | LINK, 0);
	bytes.extend(0u32.to_be_bytes());
	assert!(transfer(&mut finish(bytes, 1, 0).as_slice(), &mut Vec::new()).is_err());
}
