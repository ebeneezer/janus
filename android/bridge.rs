// SPDX-License-Identifier: GPL-3.0-or-later
//! Android callbacks for secure content, camera and network changes.
use super::{Path, Result, env, fs, run};
#[path = "bridge/class.rs"]
mod class;

/// Generate platform callbacks without adding a second source language.
pub(super) fn compile(dir: &Path) -> Result<()> {
	class::write(
		dir,
		"JanusActivity",
		"android/app/NativeActivity",
		&[
			("onRequestPermissionsResult", "(I[Ljava/lang/String;[I)V"),
			("onActivityResult", "(IILandroid/content/Intent;)V"),
		],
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
	class::write(
		dir,
		"PageClient",
		"android/webkit/WebViewClient",
		&[
			("onPageFinished", "(Landroid/webkit/WebView;Ljava/lang/String;)V"),
			(
				"shouldOverrideUrlLoading",
				"(Landroid/webkit/WebView;Landroid/webkit/WebResourceRequest;)Z",
			),
		],
		&[
			("peer", "Landroid/webkit/WebMessagePort;"),
			("nonce", "Ljava/lang/String;"),
		],
	)?;
	class::write(
		dir,
		"MessageClient",
		"android/webkit/WebMessagePort$WebMessageCallback",
		&[(
			"onMessage",
			"(Landroid/webkit/WebMessagePort;Landroid/webkit/WebMessage;)V",
		)],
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
			"PageClient.class",
			"MessageClient.class",
		],
	)
}

#[cfg(test)]
#[path = "bridge/tests.rs"]
mod tests;
