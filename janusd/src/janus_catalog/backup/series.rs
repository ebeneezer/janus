// SPDX-License-Identifier: GPL-3.0-or-later
//! Bind each Borg 2 series to the authenticated client and one persistent task.
use super::Code;
use aws_lc_rs::digest::{SHA256, digest};
use axum::http::HeaderMap;

pub(super) fn name(client: &str, headers: &HeaderMap) -> Result<String, Code> {
	let task = headers
		.get("x-janus-task")
		.and_then(|v| v.to_str().ok())
		.ok_or(Code::PRECONDITION_FAILED)?;
	if task.len() != 32 || !task.bytes().all(|b| b.is_ascii_hexdigit()) {
		return Err(Code::BAD_REQUEST);
	}
	use std::fmt::Write;
	let id = digest(&SHA256, format!("{client}/{task}").as_bytes());
	let mut s = String::from("janus-task-");
	for b in &id.as_ref()[..16] {
		write!(s, "{b:02x}").unwrap();
	}
	Ok(s)
}

#[test]
fn separate_tasks_and_origins() {
	let archive = |client: &str, id: u32| {
		let mut h = HeaderMap::new();
		h.insert("x-janus-task", format!("{id:032x}").parse().unwrap());
		name(client, &h).unwrap()
	};
	assert_eq!(archive("a", 3), archive("a", 3));
	assert_ne!(archive("a", 3), archive("b", 3));
	assert_ne!(archive("a", 3), archive("a", 4));
}
