// SPDX-License-Identifier: GPL-3.0-or-later
//! Only public error categories cross the device boundary.
pub(super) fn code(e: &crate::BoxError) -> &'static str {
	if e.is::<tokio::time::error::Elapsed>() {
		return "timeout";
	}
	if e.is::<tokio_postgres::Error>() || e.is::<sqlx::Error>() {
		return "database";
	}
	if e.is::<std::io::Error>() {
		return "io";
	}
	match e.to_string().as_str() {
		"writer busy" => "writer_busy",
		"repository busy" => "borg_busy",
		"incompatible Borg" => "version",
		"repository identity changed" => "identity",
		"Borg reader stopped" | "Borg failed" => "borg_read",
		"inventory mismatch" | "incomplete archive" | "invalid timestamp" | "missing mtime" | "truncated item"
		| "bad extent" => "incomplete",
		_ => "unknown",
	}
}

pub(super) fn failed(state: &super::status::Status, name: &str, e: &crate::BoxError) {
	use super::json;
	let pg = e
		.downcast_ref::<tokio_postgres::Error>()
		.and_then(|e| e.code())
		.map(|c| c.code());
	let cause = code(e);
	tracing::warn!(repo=%name,sqlstate=pg,cause,"index not published");

	state.record(name, "retry", Some(json!({"sqlstate":pg,"reason":cause})));
}
