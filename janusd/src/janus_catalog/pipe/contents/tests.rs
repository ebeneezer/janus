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
	let mut times = select::write(vec![(1, b"same".to_vec(), None)], std::io::sink()).unwrap();
	entries::copy(&mut times, &mut out, input.into_inner().unwrap().as_slice()).unwrap();
	assert!(times.complete());
	let raw = out.into_inner().unwrap();
	let mut tar = tar::Archive::new(raw.as_slice());
	let mut items = tar.entries().unwrap();
	let mut payload = Vec::new();
	items.next().unwrap().unwrap().read_to_end(&mut payload).unwrap();
	assert_eq!(payload, b"later");
	assert!(items.next().is_none());
}

#[test]
fn only_selected_regular_occurrence_can_supply_a_hard_link() {
	let mut times = select::write(vec![(1, vec![255], Some(-1)), (0, vec![254], None)], std::io::sink()).unwrap();
	assert_eq!(times.take(&[255], true), None);
	assert!(!times.original(&[255]));
	assert_eq!(times.take(&[255], true), Some(Some(-1)));
	assert!(times.original(&[255]));
	assert_eq!(times.take(&[255], true), None);
	assert!(!times.original(&[255]));
	assert!(!times.complete());
	assert_eq!(times.take(&[254], false), Some(None));
	assert!(!times.original(&[254]));
	assert!(times.complete());
}
