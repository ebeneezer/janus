// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::{env, fs, process::Command};

#[test]
fn android_workspace_restart() {
	if env::var_os("JANUS_WORKSPACE_TEST_DIR").is_none() {
		let dir = tempfile::tempdir().unwrap();
		let path = dir.path().join("janusd.toml");
		for phase in ["save", "restart", "upgrade", "restart"] {
			let status = Command::new(env::current_exe().unwrap())
				.arg("android_workspace_restart")
				.env("JANUS_WORKSPACE_TEST_DIR", dir.path())
				.env("JANUSD_CONFIG", &path)
				.env("JANUS_TEST_PHASE", phase)
				.status()
				.unwrap();
			assert!(status.success());
			assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
		}
		return;
	}
	let dark = Layout {
		schema_version: 1,
		left: 279,
		mid: 380,
		theme: "dark".into(),
	};
	let light = Layout {
		theme: "light".into(),
		..dark.clone()
	};
	match env::var("JANUS_TEST_PHASE").unwrap().as_str() {
		"save" => {
			assert!(local().unwrap().is_none());
			save(&dark, false).unwrap();
		}
		"upgrade" => {
			let old = file::load().unwrap();
			let mut new = old.clone();
			new.identity.insert("test".into(), "preserve".into());
			file::store(&old, &new).unwrap();
			save(&light, true).unwrap();
			assert_eq!(local().unwrap(), Some(dark.clone()));
			save(&light, false).unwrap();
			assert_eq!(local().unwrap(), Some(light));
			save(&dark, false).unwrap();
			assert_eq!(file::load().unwrap().identity, new.identity);
		}
		_ => {}
	}
	assert_eq!(local().unwrap(), Some(dark));
}
