// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, Result, Server, command, prompt, storage};
use tokio::{
	io::{AsyncWriteExt, copy, sink},
	process::Child,
	time::{Duration, timeout},
};

/// A live Borg command waiting for the decision under its exclusive lock.
pub(in crate::janus_host::create) struct Locked<'a>(Child, super::identity::Pin<'a>);
impl<'a> Locked<'a> {
	pub(in crate::janus_host::create) async fn open(
		c: &Server,
		path: &'a Path,
		id: &str,
		two: bool,
		dry: bool,
	) -> Result<Self> {
		let version = crate::configuration::borg::probe().await.ok_or("Borg unavailable.")?;
		if super::super::borg::modern(c, Some(&version))? != two {
			return Err("Borg version changed.");
		}
		storage::target(c, path, id, two)?;
		let pin = super::identity::Pin::new(path, two)?;
		let mut op = Self(command::start(c, path, two, dry)?, pin);
		let read = prompt::verify(op.0.stderr.as_mut().unwrap(), &version, id, path);
		let result = timeout(Duration::from_secs(30), read)
			.await
			.unwrap_or(Err("Borg prompt timed out."));
		if let Err(e) = result {
			let _ = op.answer(Err(e)).await;
			return Err(e);
		}
		Ok(op)
	}

	pub(in crate::janus_host::create) async fn answer(mut self, checks: Result<()>) -> Result<()> {
		let checks = checks.and_then(|()| self.1.check());
		let mut input = self.0.stdin.take().unwrap();
		let sent = checks.is_ok() && input.write_all(b"YES\n").await.is_ok();
		drop(input);
		let mut output = self.0.stderr.take().unwrap();
		let drained = copy(&mut output, &mut sink()).await;
		drop(output);
		let status = self.0.wait().await;
		checks?;
		if !sent || drained.is_err() || !status.is_ok_and(|s| s.success()) {
			return Err("Borg deletion failed. Check the repository and key.");
		}
		Ok(())
	}
}
