// SPDX-License-Identifier: GPL-3.0-or-later
//! Accept only Borg's typed deletion question for this version, ID and location.
use super::{Path, Result, command::PROMPT};
use serde_json::Value;
use tokio::{
	io::{AsyncBufReadExt, AsyncReadExt, BufReader},
	process::ChildStderr,
};

pub(super) async fn verify(pipe: &mut ChildStderr, version: &str, id: &str, path: &Path) -> Result<()> {
	let bad = "Busy or unexpected Borg deletion prompt.";
	let mut lines = BufReader::new(pipe.take(65536)).lines();
	let mut matched = false;
	let version = version.replacen("borg ", "borgbackup version ", 1);
	while let Some(line) = lines.next_line().await.map_err(|_| bad)? {
		let row: Value = serde_json::from_str(&line).map_err(|_| bad)?;
		let msg = row["message"].as_str().ok_or(bad)?;
		match row["type"].as_str() {
			Some("log_message") => matched |= row["name"] == "borg.output.show-version" && msg == version,
			Some("question_prompt") if matched && row["msgid"] == PROMPT => {
				let mut rows = msg.lines();
				let repo = format!("Repository ID: {id}");
				let location = format!("Location: {}", path.display());
				let count = rows
					.next()
					.and_then(|s| s.split_once("*including* "))
					.and_then(|(_, s)| s.strip_suffix(" archives it contains:"))
					.and_then(|s| s.parse::<u64>().ok());
				let divider = "-".repeat(78);
				if count.is_some()
					&& rows.next() == Some(divider.as_str())
					&& rows.next() == Some(repo.as_str())
					&& rows.next() == Some(location.as_str())
					&& rows.next() == Some(divider.as_str())
					&& rows.next() == Some("Type 'YES' if you understand this and want to continue: ")
					&& rows.next().is_none()
				{
					return Ok(());
				}
				break;
			}
			_ => break,
		}
	}
	Err(bad)
}
