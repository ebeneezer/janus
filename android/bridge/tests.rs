// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "Requires the build host's Android SDK and D8"]
fn callbacks() -> Result<()> {
	let dir = tempfile::tempdir()?;
	compile(dir.path())?;
	assert!(dir.path().join("classes.dex").is_file());
	let dex = fs::read(dir.path().join("classes.dex"))?;
	for callback in ["onActivityResult", "onRequestPermissionsResult", "onPermissionRequest"] {
		assert!(dex.windows(callback.len()).any(|name| name == callback.as_bytes()));
	}
	Ok(())
}
