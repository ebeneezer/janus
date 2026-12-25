// SPDX-License-Identifier: GPL-3.0-or-later
//! Drain both outputs independently so neither can block the child.
use super::{
	child::{BorgChild, read_line},
	error::Error,
};
impl BorgChild {
	pub(crate) async fn drain(&mut self) -> Result<(), Error> {
		let out = async {
			if let Some(reader) = self.stdout.as_mut() {
				tokio::io::copy(reader, &mut tokio::io::sink()).await?;
			}
			Ok::<_, Error>(())
		};
		let err = async {
			if let Some(reader) = self.stderr.as_mut() {
				while let Some(line) = read_line(reader).await? {
					if !line.is_empty() {
						self.last_stderr = line;
					}
				}
			}
			Ok::<_, Error>(())
		};
		tokio::try_join!(out, err)?;
		Ok(())
	}
}
