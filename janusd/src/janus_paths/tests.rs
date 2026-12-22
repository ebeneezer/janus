// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Query, listing::list};
use std::{env, fs, os::unix::fs::symlink};

#[test]
fn local_tree() {
	let dir = env::temp_dir()
		.canonicalize()
		.unwrap()
		.join(format!("picker-{}", std::process::id()));
	let root = dir.to_str().unwrap();
	fs::create_dir(&dir).unwrap();
	fs::create_dir(dir.join("sub")).unwrap();
	symlink("/", dir.join("link")).unwrap();
	for n in 0..100 {
		fs::write(dir.join(format!("file-{n:03}")), []).unwrap();
	}
	let query = || Query {
		path: root.into(),
		backup: true,
		..Default::default()
	};
	let first = list(query(), root).unwrap();
	assert_eq!(first.rows.len(), 96);
	assert_eq!(first.rows[0].name, "sub");
	assert_eq!(first.skipped, 1);
	let last = list(
		Query {
			after: first.next,
			..query()
		},
		root,
	)
	.unwrap();
	assert_eq!(last.rows.len(), 5);
	assert_eq!(last.rows[0].name, "file-095");
	assert!(last.next.is_none());
	let folders = list(
		Query {
			backup: false,
			..query()
		},
		root,
	)
	.unwrap();
	assert_eq!(folders.rows.len(), 1);
	assert!(folders.writable);
	let hit = list(
		Query {
			filter: "Le-09".into(),
			..query()
		},
		root,
	)
	.unwrap();
	assert_eq!(hit.rows.len(), 10);
	for tail in ["/..", "/sub/..", "/link", "/link/etc", "-other", "//sub", "/./sub"] {
		assert!(
			list(
				Query {
					path: format!("{root}{tail}"),
					..query()
				},
				root
			)
			.is_err()
		);
	}
	assert!(list(query(), "").is_err());
	fs::remove_dir_all(&dir).unwrap();
}
