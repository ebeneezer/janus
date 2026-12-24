// SPDX-License-Identifier: GPL-3.0-or-later
//! Release gates shared by Cargo and the web build.
mod cargo;
mod registry;
mod stamp;
mod web;
use semver::Version;
use std::{error::Error, path::Path, thread};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
enum Source {
	Crates,
	Npm,
}
struct Check {
	source: Source,
	name: String,
	locked: Version,
}
impl Check {
	fn verify(&self) -> Result<()> {
		let latest = match self.source {
			Source::Crates => cargo::latest(&self.name)?,
			Source::Npm => web::latest(&self.name)?,
		};
		compare(&self.name, &self.locked, &latest)
	}
}
fn compare(name: &str, locked: &Version, latest: &Version) -> Result<()> {
	if !latest.pre.is_empty() || locked != latest {
		return Err(format!("{name}: found {locked}, expected stable {latest}. Update dependencies and rebuild.").into());
	}
	Ok(())
}

/// Validate installed web packages before Vite, or both lockfiles before embedding.
pub fn check(repo: &Path, embedding: bool) -> Result<()> {
	let mut jobs = web::direct(&repo.join("web"), !embedding)?;
	let web_count = jobs.len();
	if embedding {
		jobs.extend(cargo::direct(&repo.join("janusd/Cargo.lock"))?)
	}
	for chunk in jobs.chunks(8) {
		thread::scope(|scope| -> Result<()> {
			let batch = chunk
				.iter()
				.map(|job| scope.spawn(move || job.verify().map_err(|e| format!("Cannot verify {}: {e}", job.name))))
				.collect::<Vec<_>>();
			for result in batch {
				result.join().map_err(|_| "registry worker failed")??
			}
			Ok(())
		})?;
	}
	stamp::finish(&repo.join("web"), &jobs[..web_count], embedding)
}
#[cfg(test)]
mod tests;
