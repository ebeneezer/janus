// SPDX-License-Identifier: GPL-3.0-or-later
//! The updater identifies a staged executable before activating it.
use super::{Result, fs, version};

#[tokio::test]
async fn identify_different_release() -> Result<()> {
	let dir = tempfile::tempdir()?;
	let staged = dir.path().join("staged");
	let source = dir.path().join("sample.rs");
	fs::write(&source, r#"fn main(){println!("janusd 777.5.3");}"#)?;
	let status = std::process::Command::new("rustc")
		.arg(source)
		.arg("-o")
		.arg(&staged)
		.status()?;
	assert!(status.success());
	assert_eq!(version::build(&staged).await?, version::number("777.5.3")?);
	Ok(())
}
