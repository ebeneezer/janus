// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Source, Value, hex};

pub(in crate::janus_index) struct Archive {
	pub meta: Value,
	pub name: String,
	pub host: Vec<u8>,
	pub chunks: Vec<String>,
	pub imported: bool,
	pub modern: bool,
	pub dump: Option<tempfile::TempDir>,
}
impl Source {
	pub(super) async fn legacy_header(&mut self, hash: &str) -> Result<Archive> {
		let mut meta = self.details.remove(hash).ok_or("archive missing")?;
		let name = meta["barchive"]
			.as_str()
			.or_else(|| meta["name"].as_str())
			.ok_or("missing name")?
			.to_owned();
		let comment = meta["bcomment"].as_str().ok_or("missing comment")?;
		let source = comment.strip_prefix("janus-v1:").filter(|s| !s.is_empty());
		let imported = source.is_some();
		let host = source
			.or(meta["hostname"].as_str())
			.ok_or("missing host")?
			.as_bytes()
			.to_vec();
		meta["comment"] = Value::String(format!("\x7f{}", hex(comment.as_bytes())));
		meta["username"] = Value::String(format!(
			"\x7f{}",
			hex(meta["username"].as_str().ok_or("missing user")?.as_bytes())
		));
		meta["time_end"] = meta["end"].take();
		if !meta["time_end"].is_string() {
			return Err("missing end time".into());
		}
		let (work, chunks) = self.dump(&name).await?;
		Ok(Archive {
			meta,
			name,
			host,
			chunks,
			imported,
			modern: false,
			dump: Some(work),
		})
	}
}
