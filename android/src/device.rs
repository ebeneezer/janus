// SPDX-License-Identifier: GPL-3.0-or-later
//! Local title only. Enrollment continues to use the device certificate.
#[cfg(target_os = "android")]
mod android;
mod native;
#[cfg(test)]
mod tests;

fn label(
	native: Option<String>,
	global: impl FnOnce() -> Option<String>,
	model: impl FnOnce() -> Option<String>,
) -> String {
	let present = |value: &String| !value.trim().is_empty();
	native
		.filter(present)
		.or_else(|| global().filter(present))
		.or_else(|| model().filter(present))
		.map(|s| s.trim().to_owned())
		.unwrap_or_else(|| "Device".into())
}

fn xiaomi(value: Option<String>) -> bool {
	value.is_some_and(|s| {
		["Xiaomi", "Redmi", "POCO"]
			.iter()
			.any(|id| id.eq_ignore_ascii_case(s.trim()))
	})
}

/// Xiaomi may expose a local name while Android reports the product name.
#[cfg(target_os = "android")]
pub(super) fn read(app: &android_activity::AndroidApp) -> String {
	use android::field;
	use jni::jni_str;
	let supported = xiaomi(field(app, jni_str!("MANUFACTURER"))) || xiaomi(field(app, jni_str!("BRAND")));
	let name = if supported { native::read() } else { None };
	label(name, || android::global(app), || field(app, jni_str!("MODEL")))
}

#[test]
fn only_xiaomi_devices() {
	for brand in ["POCO", "Xiaomi", "Redmi", "poco"] {
		assert!(xiaomi(Some(brand.into())));
	}
	assert!(!xiaomi(None));
	assert!(!xiaomi(Some("Other".into())));
}
