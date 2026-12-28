// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Group, Result, archive};
use janusd::janus_borg::BorgChild;
use std::{
	io::{PipeReader, PipeWriter, pipe},
	path::{Path, PathBuf},
	process::Stdio,
};
mod legacy;
mod revision;

pub(super) struct Source<'a> {
	path: PathBuf,
	cache: &'a Path,
	manifest: Option<legacy::Manifest>,
}

impl<'a> Source<'a> {
	pub fn open(groups: &[Group], cache: &'a Path, v2: bool) -> Result<Self> {
		let path = groups[0].0.clone();
		let manifest = if v2 {
			None
		} else {
			Some(legacy::Manifest::load(&path, cache, groups)?)
		};
		Ok(Self { path, cache, manifest })
	}
	pub fn verify(&self) -> Result<()> {
		if let Some(manifest) = &self.manifest
			&& manifest.before != revision::revision(&self.path)?
		{
			return Err("repository changed during export".into());
		}
		Ok(())
	}
	pub fn export(&self, id: &str) -> Result<(BorgChild, PipeWriter, PipeReader)> {
		let (input, patterns) = pipe()?;
		let (stream, output) = pipe()?;
		let mut command = archive::command(Some(self.cache))?;
		command
			.arg("export-tar")
			.arg("--lock-wait=30")
			.stdin(input)
			.stdout(output)
			.stderr(Stdio::null());
		let target = if let Some(manifest) = &self.manifest {
			command.arg("--consider-part-files");
			manifest.target(&self.path, id)?
		} else {
			command.arg("-r").arg(&self.path).args(["--tar-format", "PAX"]);
			format!("aid:{id}").into()
		};
		command.args(["--patterns-from", "/dev/stdin"]).arg(target).arg("-");
		Ok((BorgChild::spawn(command.into())?, patterns, stream))
	}
}
