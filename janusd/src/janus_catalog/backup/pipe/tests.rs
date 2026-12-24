// SPDX-License-Identifier: GPL-3.0-or-later
use super::frames::transfer;
use std::io::Read;
pub(super) fn frame(path: &[u8]) -> Vec<u8> {
	let mut data = b"JNB1".to_vec();
	data.extend(1u64.to_be_bytes());
	data.extend(3u64.to_be_bytes());
	for n in [path.len() as u32, 0o100644, 10, 20] {
		data.extend(n.to_be_bytes());
	}
	data.extend(1234567890123456789i64.to_be_bytes());
	data.extend(3u64.to_be_bytes());
	data.extend(path);
	data.extend(b"abcDONE");
	data
}
#[test]
fn reject_partial_extra_and_unsafe_frames() {
	let mut data = frame(b"hello");
	for i in 0..data.len() {
		assert!(transfer(&mut &data[..i], &mut Vec::new()).is_err());
	}
	data.push(0);
	assert!(transfer(&mut data.as_slice(), &mut Vec::new()).is_err());
	for path in [b"".as_slice(), b"/abs", b"../x", b"a//b", b"x/./y", b"n\0l"] {
		assert!(transfer(&mut frame(path).as_slice(), &mut Vec::new()).is_err());
	}
}
#[test]
fn raw_path_payload_and_identity() {
	let mut out = Vec::new();
	let name = b"dir/\xff";
	assert_eq!(transfer(&mut frame(name).as_slice(), &mut out).unwrap(), (1, 3));
	let mut tar = tar::Archive::new(out.as_slice());
	let mut items = tar.entries().unwrap();
	let mut e = items.next().unwrap().unwrap();
	assert_eq!(e.path_bytes().as_ref(), name);
	assert_eq!(e.header().uid().unwrap(), 10);
	assert_eq!(e.header().gid().unwrap(), 20);
	let mut bytes = Vec::new();
	e.read_to_end(&mut bytes).unwrap();
	assert_eq!(bytes, b"abc");
	assert!(items.next().is_none());
}
