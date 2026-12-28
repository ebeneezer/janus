// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::fs::{self, File};

#[test]
fn growth_is_reported_but_short_reads_fail() -> Result<()> {
	let mut file = tempfile::tempfile()?;
	let data = fs::read("Cargo.toml")?;
	file.write_all(&data)?;
	let meta = file.metadata()?;
	let stamp = Stamp::new(&meta, meta.len());
	file.write_all(&fs::read("rustfmt.toml")?)?;
	let mut saved = Vec::new();
	let mut read = |fd: &mut File| {
		std::io::Seek::rewind(fd)?;
		entry::copy(&mut saved, fd, &mut [0; 512], &Meter::default(), stamp, &meta)
	};
	assert!(read(&mut file)?);
	file.set_len(meta.len() - 93)?;
	assert!(read(&mut file).is_err());
	assert!(saved.starts_with(&data));
	Ok(())
}

#[test]
fn no_empty_commit_when_sources_vanish() -> Result<()> {
	let d = tempfile::tempdir()?;
	let file = d.path().join("file");
	fs::copy("Cargo.toml", &file)?;
	let m = Meter::default();
	let paths = vec![file.to_str().unwrap().to_owned()];
	let plan = Snapshot::scan(&paths, &m)?;
	fs::remove_file(file)?;
	let mut out = Vec::new();
	assert!(write(paths, plan, &m, &mut out, false).is_err());
	assert!(!out.ends_with(b"DONE"));
	Ok(())
}

#[test]
fn bounded_report_keeps_exact_count() -> Result<()> {
	let mut c = Changes::default();
	let stamp = Stamp::new(&fs::metadata("Cargo.toml")?, u64::MAX);
	for i in 0..1000 {
		c.record(Path::new(&format!("quotes\"\n{i}")), Some(stamp), None, false);
	}
	let report = c.finish(u64::MAX).unwrap();
	let rows = report["items"].as_array().unwrap();
	assert!(!rows.is_empty() && rows.len() < 1000);
	assert!(report["items"].to_string().len() <= crate::janus_hive::CHANGE_BYTES + 1);
	assert_eq!(report["count"], 1000);
	Ok(())
}
mod special;
