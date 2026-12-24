// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::io::Read;

#[test]
fn duplicate_paths_restore_only_selected_occurrence() {
	let mut input = tar::Builder::new(Vec::new());
	for payload in [b"first", b"later"] {
		let mut h = tar::Header::new_gnu();
		h.set_size(5);
		h.set_mode(0o600);
		h.set_mtime(100);
		input.append_data(&mut h, "same", payload.as_slice()).unwrap();
	}
	let mut out = tar::Builder::new(Vec::new());
	let mut times = select::Times::from([(b"same".to_vec(), (1, None))]);
	entries::copy(&mut times, &mut out, input.into_inner().unwrap().as_slice()).unwrap();
	assert!(times.is_empty());
	let raw = out.into_inner().unwrap();
	let mut tar = tar::Archive::new(raw.as_slice());
	let mut items = tar.entries().unwrap();
	let mut payload = Vec::new();
	items.next().unwrap().unwrap().read_to_end(&mut payload).unwrap();
	assert_eq!(payload, b"later");
	assert!(items.next().is_none());
}
