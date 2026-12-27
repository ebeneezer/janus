// SPDX-License-Identifier: GPL-3.0-or-later
//! Read a single property with the app's normal access. A missing or denied entry has no value.
use std::ffi::{CStr, c_char, c_void};

type Callback = unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, u32);
#[cfg(target_os = "android")]
unsafe extern "C" {
	#[link_name = "__system_property_find"]
	fn find(key: *const c_char) -> *const c_void;
	#[link_name = "__system_property_read_callback"]
	fn get(info: *const c_void, callback: Callback, data: *mut c_void);
}

pub(super) fn read() -> Option<String> {
	// SAFETY: the property key is a static C string.
	let info = unsafe { find(c"persist.sys.device_name".as_ptr()) };
	if info.is_null() {
		return None;
	}
	let mut result: Option<String> = None;
	// SAFETY: Bionic owns the property and calls copy synchronously before get returns.
	unsafe { get(info, copy, std::ptr::from_mut(&mut result).cast()) };
	result.filter(|s| !s.chars().any(char::is_control))
}

unsafe extern "C" fn copy(data: *mut c_void, _: *const c_char, value: *const c_char, _: u32) {
	// SAFETY: Bionic supplies a non-null C string valid during this call. Only this
	// callback uses the output slot passed from read, and no borrowed data escapes.
	let name = unsafe { CStr::from_ptr(value) };
	let output = unsafe { &mut *data.cast::<Option<String>>() };
	*output = name.to_str().ok().map(str::to_owned);
	#[cfg(target_os = "android")]
	if output.is_none() {
		*output = jni::strings::JNIStr::from_cstr(name).map(|s| s.to_str().into_owned());
	}
}

#[cfg(not(target_os = "android"))]
mod tests;
#[cfg(not(target_os = "android"))]
use tests::{find, get};
