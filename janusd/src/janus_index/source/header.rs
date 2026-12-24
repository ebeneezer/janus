// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Result, Source, Value,
	bytes::{bytes, id},
	command, view,
};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};

pub(in crate::janus_index) struct Archive {
	pub meta: Value,
	pub name: String,
	pub host: Vec<u8>,
	pub chunks: Vec<String>,
	pub imported: bool,
	pub dump: Option<tempfile::TempDir>,
}
impl Source {
	pub(super) async fn legacy_header(&self, hash: &str) -> Result<Archive> {
		let name = self.names.get(hash).ok_or("archive missing")?.clone();
		let work = tempfile::tempdir_in(&self.dir)?;
		let target = view::location(&self.repo, work.path(), &name)?;
		let mut child = command::borg(work.path())?
			.args(["debug", "dump-archive"])
			.arg(target)
			.arg("-")
			.stdout(Stdio::piped())
			.spawn()?;
		let mut out = BufReader::new(child.stdout.take().ok_or("Borg failed")?.take(64 << 20));
		let mut buf = Vec::new();
		loop {
			let start = buf.len();
			if out.read_until(b'\n', &mut buf).await? == 0 {
				return Err("Borg reader stopped".into());
			}
			if buf[start..].starts_with(b"    \"_items\": [") {
				buf.truncate(start);
				buf.extend_from_slice(b"\"end\":true}");
				break;
			}
		}
		child.start_kill()?;
		child.wait().await?;
		self.check()?;
		let mut h: Value = serde_json::from_slice(&buf)?;
		if id(&h["_manifest_entry"]["id"])? != hash || h["_name"] != name {
			return Err("inventory mismatch".into());
		}
		let mut meta = h["_meta"].take();
		let chunks = meta["items"]
			.take()
			.as_array()
			.ok_or("missing items")?
			.iter()
			.map(id)
			.collect::<Result<_>>()?;
		let source = meta["comment"]
			.as_str()
			.and_then(|s| s.strip_prefix("janus-v1:"))
			.filter(|s| !s.is_empty());
		let imported = source.is_some();
		let host = match source {
			Some(s) => s.as_bytes().to_vec(),
			None => bytes(&meta["hostname"])?,
		};
		Ok(Archive {
			meta,
			name,
			host,
			chunks,
			imported,
			dump: None,
		})
	}
}
