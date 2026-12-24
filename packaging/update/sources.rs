// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, version::MAX_BINARY};
use std::{
	fs::{self, File},
	io::{Cursor, copy},
	path::Path,
};
use zip::{ZipWriter, write::SimpleFileOptions};
type Archive = ZipWriter<Cursor<Vec<u8>>>;

fn add(zip: &mut Archive, path: &Path, name: &str) -> Result<()> {
	let mut input = File::open(path)?;
	let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
	zip.start_file(name, options)?;
	copy(&mut input, zip)?;
	Ok(())
}
fn tree(zip: &mut Archive, root: &Path, path: &Path) -> Result<()> {
	let mut paths = fs::read_dir(path)?.collect::<std::io::Result<Vec<_>>>()?;
	paths.sort_by_key(|item| item.file_name());
	for item in paths {
		let path = item.path();
		let kind = item.file_type()?;
		if kind.is_dir() {
			tree(zip, root, &path)?
		}
		if kind.is_file() {
			let rel = path.strip_prefix(root)?.to_str().ok_or("invalid web source path")?;
			add(zip, &path, &format!("sources/{rel}"))?;
		}
	}
	Ok(())
}
pub(super) fn archive(base: &Path, binary: &Path) -> Result<Vec<u8>> {
	if binary.metadata()?.len() > MAX_BINARY {
		return Err("oversized binary".into());
	}
	let mut zip = ZipWriter::new(Cursor::new(vec![]));
	add(&mut zip, binary, "janusd")?;
	for name in [
		"index.html",
		"package.json",
		"package-lock.json",
		"tsconfig.json",
		"vite.config.ts",
	] {
		add(&mut zip, &base.join(name), &format!("sources/{name}"))?;
	}
	tree(&mut zip, base, &base.join("src"))?;
	Ok(zip.finish()?.into_inner())
}
