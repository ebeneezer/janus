// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn application_id() {
	assert_eq!(env!("JANUS_ANDROID_ID"), "io.github.ebeneezer.janus");
	assert_eq!(crate::ota::ASSET, "janusd-android-arm64-v8a-v2.janus");
}

#[test]
#[ignore = "Requires the build host's Android SDK and D8"]
fn callbacks() -> Result<()> {
	let dir = tempfile::tempdir()?;
	compile(dir.path())?;
	assert!(dir.path().join("classes.dex").is_file());
	let dex = fs::read(dir.path().join("classes.dex"))?;
	for class in [
		"JanusActivity",
		"CameraClient",
		"NetworkListener",
		"PageClient",
		"MessageClient",
	] {
		let descriptor = format!("L{}/{class};", env!("JANUS_ANDROID_ID").replace('.', "/"));
		assert!(
			dex.windows(descriptor.len()).any(|name| name == descriptor.as_bytes()),
			"{class}"
		);
	}
	for callback in ["onActivityResult", "onRequestPermissionsResult", "onPermissionRequest"] {
		assert!(dex.windows(callback.len()).any(|name| name == callback.as_bytes()));
	}
	Ok(())
}
