// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::fs;
#[test]
fn raw_path_split_over_three_chunks() -> Result<()> {
	let out = tempfile::tempdir()?;
	let work = tempfile::tempdir()?;
	let hashes: Vec<_> = (1..=3).map(|i| format!("{i:064x}")).collect();
	let mut item = b"\x83\xa4path\xa2a\xff\xa4user\xabJANUS.ns.42\xa5mtime\x00".to_vec();
	let mut a = Archive {
		meta: serde_json::json!({"time":"2025-01-01T00:00:00"}),
		name: "test".into(),
		host: Vec::new(),
		chunks: hashes.clone(),
		imported: true,
		modern: false,
		dump: None,
	};
	let ids = Ids {
		repo: 1,
		origin: 1,
		archive: 1,
		version: 0,
		file: 0,
		attr: 0,
		block: 0,
		payload: 0,
		chunk: 0,
	};
	let end = item.split_off(14);
	let middle = item.split_off(10);
	for (i, b) in [item, middle, end].iter().enumerate() {
		fs::write(work.path().join(format!("{i:06}_{}.items", hashes[i])), b)?;
	}
	a.dump = Some(work);
	let got = run(out.path(), "00".repeat(32), a, ids, Prior(vec![]))?;
	assert_eq!(got, (1, 1, 3));
	let read = |s: &str| fs::read(out.path().join(format!("{s}.bin")));
	assert!(read("file_path")?.ends_with(b"a\xff\xff\xff"));
	assert!(read("file_version")?.windows(8).any(|b| b == 42i64.to_be_bytes()));
	assert!(!read("attributes")?.windows(5).any(|b| b == b"JANUS"));
	Ok(())
}
#[test]
fn preserve_signed_nanoseconds() {
	let mut f = fields::Fields(vec![("ctime".into(), Value::Binary(vec![0xfc]))]);
	assert_eq!(f.number("ctime"), Some(-4));
	assert_eq!(f.number("ctime"), None);
}
#[test]
fn binary_catalog_keys() -> Result<()> {
	let mut f = fields::Fields(vec![("user".into(), "a".into())]);
	assert_eq!(f.pack()?, b"\x81\xc4\x04user\xc4\x01a");
	assert_eq!(f.take("user").as_slice(), Some(b"a".as_slice()));
	Ok(())
}
