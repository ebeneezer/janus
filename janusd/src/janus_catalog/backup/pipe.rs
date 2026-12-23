// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{Result, credential};
use axum::body::Body;
use futures_util::StreamExt;
use std::{path::Path, process::Stdio, time::Duration};
use tokio::{io::AsyncWriteExt, process::Command, time::timeout};

pub(super) async fn send(
	path: &Path,
	id: String,
	device: String,
	body: Body,
	server: std::sync::Arc<crate::configuration::Server>,
) -> Result<(u64, u64)> {
	let mut cmd = Command::new("python3");
	let policy = &server.backup;
	if let Some(dir) = &server.storage.cache {
		cmd.env("BORG_BASE_DIR", dir);
	}
	let name = format!("janus-{device}-{}", chrono::Utc::now().format("%Y-%m-%dT%H-%M-%S%.9fZ"));
	cmd.args([
		"-I",
		"-c",
		concat!(include_str!("frames.py"), "\n", include_str!("writer.py")),
	])
	.arg(path)
	.args([id, device, name, policy.spec(), policy.lock_seconds.to_string()]);
	let pass = credential("borg-pass")?;
	if pass.is_file() {
		cmd.env("BORG_PASSCOMMAND", format!("cat {}", pass.display()));
	}
	let mut proc = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
	let mut input = proc.stdin.take().unwrap();
	let mut src = body.into_data_stream();
	let sent = async {
		while let Some(chunk) = timeout(Duration::from_secs(policy.idle_seconds.into()), src.next()).await? {
			input.write_all(&chunk?).await?;
		}
		input.write_all(b"OK").await?;
		Result::Ok(())
	}
	.await;
	drop(input);
	let out = proc.wait_with_output().await?;
	sent?;
	if !out.status.success() {
		return Err("archive not confirmed".into());
	}
	let (n, b) = std::str::from_utf8(&out.stdout)?
		.trim()
		.split_once(' ')
		.ok_or("missing receipt")?;
	Ok((n.parse()?, b.parse()?))
}
