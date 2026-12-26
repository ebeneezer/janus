// SPDX-License-Identifier: GPL-3.0-or-later
//! Android callbacks for camera access.
use super::{Path, Result, env, fs, run};
#[path = "bridge/class.rs"]
mod class;

/// Keep the trusted origin and Android permission owner on each WebView's client.
pub(super) fn compile(dir: &Path) -> Result<()> {
	class::write(
		dir,
		"JanusActivity",
		"android/app/NativeActivity",
		"onRequestPermissionsResult",
		"(I[Ljava/lang/String;[I)V",
		&[],
	)?;
	class::write(
		dir,
		"CameraClient",
		"android/webkit/WebChromeClient",
		"onPermissionRequest",
		"(Landroid/webkit/PermissionRequest;)V",
		&[("owner", "Landroid/app/Activity;"), ("origin", "Ljava/lang/String;")],
	)?;
	run(
		"d8",
		dir,
		&[
			"--release",
			"--min-api",
			"29",
			"--lib",
			&env::var("ANDROID_JAR")?,
			"JanusActivity.class",
			"CameraClient.class",
		],
	)
}
