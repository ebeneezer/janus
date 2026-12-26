// SPDX-License-Identifier: GPL-3.0-or-later
//! The expected origin comes from the private IPv4 loopback listener.
pub(super) const VIDEO: &str = "android.webkit.resource.VIDEO_CAPTURE";

pub(super) fn allows(expected: &str, actual: &str, count: usize, first: &str, granted: bool) -> bool {
	granted && count == 1 && first == VIDEO && actual.strip_suffix('/').unwrap_or(actual) == expected
}

#[cfg(test)]
mod tests {
	use super::*;

	const APP: &str = "http://127.0.0.1:43871";

	#[test]
	fn binds_video_to_the_current_webview_origin() {
		for uri in [APP, "http://127.0.0.1:43871/"] {
			assert!(allows(APP, uri, 1, VIDEO, true));
		}
		for uri in [
			"http://127.0.0.1:43870/",
			"http://127.0.0.1:43871@other.example/",
			"http://127.0.0.1:43871/path",
			"http://127.0.0.1:43871//",
			"https://127.0.0.1:43871/",
			"http://localhost:43871/",
			"null",
			"",
		] {
			assert!(!allows(APP, uri, 1, VIDEO, true));
		}
	}

	#[test]
	fn requires_camera_access_and_video_alone() {
		assert!(!allows(APP, APP, 1, VIDEO, false));
		assert!(!allows(APP, APP, 0, "", true));
		assert!(!allows(APP, APP, 2, VIDEO, true));
		assert!(!allows(APP, APP, 1, "android.webkit.resource.AUDIO_CAPTURE", true));
		assert!(!allows(APP, APP, 1, "unknown", true));
	}
}
