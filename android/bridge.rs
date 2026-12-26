// SPDX-License-Identifier: GPL-3.0-or-later
//! Android callbacks for camera access and default network changes.
use super::{Path, Result, env, fs, run};
#[path = "bridge/class.rs"]
mod class;

/// Generate platform callbacks without adding a second source language.
pub(super) fn compile(dir: &Path) -> Result<()> {
	class::write(
		dir,
		"JanusActivity",
		"android/app/NativeActivity",
		&[("onRequestPermissionsResult", "(I[Ljava/lang/String;[I)V")],
		&[],
	)?;
	class::write(
		dir,
		"CameraClient",
		"android/webkit/WebChromeClient",
		&[("onPermissionRequest", "(Landroid/webkit/PermissionRequest;)V")],
		&[("owner", "Landroid/app/Activity;"), ("origin", "Ljava/lang/String;")],
	)?;
	class::write(
		dir,
		"NetworkListener",
		"android/net/ConnectivityManager$NetworkCallback",
		&[
			(
				"onLinkPropertiesChanged",
				"(Landroid/net/Network;Landroid/net/LinkProperties;)V",
			),
			("onLost", "(Landroid/net/Network;)V"),
		],
		&[],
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
			"NetworkListener.class",
		],
	)
}
