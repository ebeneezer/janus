// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Archive, Result, Value, hex};
use base64::{Engine, engine::general_purpose::STANDARD};

fn text(meta: &Value, key: &str) -> Result<Vec<u8>> {
	if let Some(s) = meta.get(format!("{key}_b64")) {
		return Ok(STANDARD.decode(s.as_str().ok_or("invalid archive value")?)?);
	}
	Ok(meta[key].as_str().ok_or("invalid archive value")?.as_bytes().to_vec())
}

pub(super) fn header(mut meta: Value, chunks: Vec<String>, work: tempfile::TempDir) -> Result<Archive> {
	let name = meta["name"]
		.as_str()
		.filter(|s| !s.is_empty())
		.ok_or("inventory mismatch")?
		.to_owned();
	let host = text(&meta, "hostname")?;
	let comment = text(&meta, "comment")?;
	let source = comment.strip_prefix(b"janus-v1:").filter(|b| !b.is_empty());
	let imported = source.is_some();
	let host = source.map_or(host, |s| s.to_vec());
	// Adapt byte fields to the existing reversible header representation.
	for key in ["username", "comment"] {
		meta[key] = Value::String(format!("\x7f{}", hex(&text(&meta, key)?)));
	}
	meta["time"] = meta["start"].take();
	meta["time_end"] = meta["end"].take();
	if !meta["time_end"].is_string() || !meta["nfiles"].is_i64() || !meta["size"].is_i64() {
		return Err("incomplete archive".into());
	}
	Ok(Archive {
		meta,
		name,
		host,
		chunks,
		imported,
		modern: true,
		dump: Some(work),
	})
}
