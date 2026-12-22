// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Inventory, Result};
use std::{path::Path, process::Stdio};
use tokio::{
	io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
	process::{Child, Command},
};
const SCRIPT: &str = concat!(
	include_str!("copy.py"),
	"\n",
	include_str!("item.py"),
	"\n",
	include_str!("blocks.py"),
	"\n",
	include_str!("delta.py"),
	"\n",
	include_str!("read.py")
);
pub struct Source {
	child: Child,
	data: Lines<BufReader<tokio::process::ChildStdout>>,
	pub dir: tempfile::TempDir,
}
impl Source {
	pub async fn open(path: &Path) -> Result<(Self, Inventory)> {
		let dir = tempfile::tempdir()?;
		let mut cmd = Command::new("python3");
		let pass = crate::janus_catalog::credential("borg-pass")?;
		if pass.is_file() {
			cmd.env("BORG_PASSCOMMAND", format!("cat {}", pass.display()));
		}
		let mut child = cmd
			.kill_on_drop(true)
			.args(["-I", "-c", SCRIPT])
			.arg(path)
			.env("BORG_BASE_DIR", dir.path())
			.current_dir(dir.path())
			.stdout(Stdio::piped())
			.stdin(Stdio::piped())
			.stderr(Stdio::null())
			.spawn()?;
		let data = BufReader::new(child.stdout.take().unwrap()).lines();
		let mut src = Self { child, data, dir };
		let state = src.read().await?;
		Ok((src, state))
	}
	pub async fn read<T: serde::de::DeserializeOwned>(&mut self) -> Result<T> {
		let line = self.data.next_line().await?.ok_or("Borg reader stopped")?;
		Ok(serde_json::from_str(&line)?)
	}
	pub async fn send(&mut self, mut s: String) -> Result<()> {
		s.push('\n');
		self.child.stdin.as_mut().unwrap().write_all(s.as_bytes()).await?;
		Ok(())
	}
	pub async fn finish(mut self) -> Result<()> {
		drop(self.child.stdin.take());
		if !self.child.wait().await?.success() {
			return Err("Borg failed".into());
		}
		Ok(())
	}
}
