// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

thread_local! {
	static NAME: std::cell::Cell<Option<&'static CStr>> = const { std::cell::Cell::new(None) };
}

pub(super) unsafe fn find(key: *const c_char) -> *const c_void {
	// SAFETY: read supplies a static property key.
	assert_eq!(unsafe { CStr::from_ptr(key) }, c"persist.sys.device_name");
	NAME.get().map_or(std::ptr::null(), |name| name.as_ptr().cast())
}

pub(super) unsafe fn get(info: *const c_void, callback: Callback, data: *mut c_void) {
	assert!(!info.is_null());
	// SAFETY: find returns the static C string. read keeps the output slot live.
	unsafe { callback(data, c"persist.sys.device_name".as_ptr(), info.cast(), 0) };
}

#[test]
fn inaccessible_changed_and_invalid_properties() {
	for (name, expected) in [
		(None, "POCO X8 Pro Max"),
		(Some(c"Office phone"), "Office phone"),
		(Some(c"Küche 📱"), "Küche 📱"),
		(Some(c" "), "POCO X8 Pro Max"),
		(Some(c"bad\nname"), "POCO X8 Pro Max"),
		(Some(c"\xff"), "POCO X8 Pro Max"),
		(None, "POCO X8 Pro Max"),
	] {
		NAME.set(name);
		let shown = super::super::label(read(), || Some("POCO X8 Pro Max".into()), || panic!());
		assert_eq!(shown, expected);
	}
}
