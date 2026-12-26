// SPDX-License-Identifier: GPL-3.0-or-later
use super::BoxError;
use std::{
	fs,
	io::{IsTerminal, Read, stdin, stdout},
	os::unix::fs::MetadataExt,
};
pub(super) fn pipe(fd: u8) -> Result<(), BoxError> {
	let path = format!("/proc/self/fd/{fd}");
	let target = fs::read_link(&path)?;
	let meta = fs::metadata(&path)?;
	if !target.as_os_str().as_encoded_bytes().starts_with(b"pipe:[")
		|| ![0, fs::metadata("/proc/self")?.uid()].contains(&meta.uid())
		|| std::env::var_os("JOURNAL_STREAM").is_some()
		|| meta.mode() & 0o077 != 0
		|| target == fs::read_link("/proc/self/fd/2")?
	{
		return Err("installer requires a private pipe".into());
	}
	Ok(())
}
pub(super) fn read(op: u8) -> Result<String, BoxError> {
	use std::io::BufRead;
	pipe(0)?;
	if op == b'S' && !stdout().is_terminal() {
		pipe(1)?
	}
	let mut data = String::new();
	std::io::BufReader::new(stdin().take(16386)).read_line(&mut data)?;
	if !data.ends_with('\n') {
		return Err("incomplete invitation".into());
	}
	Ok(data.trim().to_owned())
}
pub(super) fn show(op: u8, text: &str) -> Result<(), BoxError> {
	if matches!(op, b'P' | b'A') {
		println!("-----BEGIN CERTIFICATE-----");
		for chunk in text.as_bytes().chunks(64) {
			println!("{}", std::str::from_utf8(chunk)?);
		}
		println!("-----END CERTIFICATE-----");
		return Ok(());
	}
	if matches!(op, b'S' | b'R') && stdout().is_terminal() {
		use qrcode::{QrCode, render::unicode::Dense1x2};
		let symbol = QrCode::new(text)
			.map_err(|_| "setup link too long")?
			.render::<Dense1x2>()
			.build();
		println!("Open the private link or scan it on a trusted browser. Use promptly.");
		for row in symbol.lines() {
			println!("\x1b[30;107m{row}\x1b[0m");
		}
	}
	println!("{text}");
	Ok(())
}
