// SPDX-License-Identifier: GPL-3.0-or-later
//! Resolve a planned restore folder without creating it.
use super::access::open;
use nix::errno::Errno;
use std::path::Path;

pub(super) fn existing<'a>(root: &str, mut path: &'a str) -> Result<&'a str, ()> {
	if path.split('/').any(|name| name.len() > 255) {
		return Err(());
	}
	loop {
		match open(path) {
			Ok(_) => return Ok(path),
			Err(Errno::ENOENT) if path != root => {
				path = Path::new(path).parent().and_then(Path::to_str).ok_or(())?;
			}
			_ => return Err(()),
		}
	}
}

#[cfg(test)]
mod tests {
	use crate::janus_paths::{Query, listing::list};
	use std::{env, fs, os::unix::fs::symlink};
	#[test]
	fn plan_only() {
		let dir = env::temp_dir()
			.canonicalize()
			.unwrap()
			.join(format!("target-{}", std::process::id()));
		fs::create_dir(&dir).unwrap();
		fs::create_dir(dir.join("nested")).unwrap();
		symlink("/", dir.join("link")).unwrap();
		fs::write(dir.join("file"), []).unwrap();
		let root = dir.to_str().unwrap();
		let plan = |s: &str| {
			list(
				Query {
					plan: true,
					path: format!("{root}/{s}"),
					..Default::default()
				},
				"/",
			)
		};
		assert!(plan("nested").is_ok());
		assert_eq!(plan("nested/new folder/one").unwrap().base, format!("{root}/nested"));
		assert!(!dir.join("nested/new folder").exists());
		for s in ["file", "file/new", "link", "link/new", "nested/../new", "new/.", "/tmp"] {
			assert!(plan(s).is_err())
		}
		let top = list(
			Query {
				path: "/".into(),
				..Default::default()
			},
			"/",
		)
		.unwrap();
		assert_eq!(top.root, "/");
		assert!(top.rows.iter().any(|r| r.name == "usr"));
		fs::remove_dir_all(dir).unwrap();
	}
}
