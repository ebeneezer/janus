// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reject(mut data: &[u8]) {
	let mut out = Vec::new();
	assert!(transfer(&mut data, &mut out).is_err());
	assert!(!out.ends_with(&[0; 1024]));
}

#[test]
fn reject_partial_extra_and_unsafe_frames() {
	let mut data = frame(b"hello", b"abc");
	for i in 0..data.len() {
		reject(&data[..i]);
		// Includes metadata, payload, delimiter, both counts, digest and DONE.
		data[i] ^= 1;
		reject(&data);
		data[i] ^= 1;
	}
	data.push(0);
	reject(&data);
	for path in [b"".as_slice(), b"/abs", b"../x", b"a//b", b"x/./y", b"n\0l"] {
		reject(&frame(path, b"abc"));
	}
}

#[test]
fn reject_empty_and_legacy_streams() {
	reject(&finish(b"JNB2".to_vec(), 0, 0));
	let mut old = b"JNB1".to_vec();
	old.extend(1u64.to_be_bytes());
	old.extend(3u64.to_be_bytes());
	item(&mut old, b"x", 0o100644, 3);
	old.extend(b"abcDONE");
	reject(&old);
}

#[test]
fn reject_overflow_before_copy() {
	let mut data = b"JNB2".to_vec();
	item(&mut data, b"x", 0o100644, 1);
	data.push(1);
	item(&mut data, b"y", 0o100644, u64::MAX);
	let error = transfer(&mut data.as_slice(), &mut Vec::new()).unwrap_err();
	assert_eq!(error.to_string(), "size overflow");
}

#[test]
fn count_directory_link_and_empty_file() {
	let mut data = b"JNB2".to_vec();
	item(&mut data, b"d", 0o040755, 0);
	item(&mut data, b"d/l", 0o120777, 0);
	data.extend(1u32.to_be_bytes());
	data.push(b'x');
	item(&mut data, b"d/x", 0o100644, 0);
	let mut out = Vec::new();
	assert_eq!(transfer(&mut finish(data, 3, 0).as_slice(), &mut out).unwrap(), (1, 0));
	let mut tar = tar::Archive::new(out.as_slice());
	let mut entries = tar.entries().unwrap();
	assert!(entries.next().unwrap().unwrap().header().entry_type().is_dir());
	let link = entries.next().unwrap().unwrap();
	assert_eq!(link.link_name_bytes().unwrap().as_ref(), b"x");
	assert_eq!(entries.next().unwrap().unwrap().size(), 0);
}
