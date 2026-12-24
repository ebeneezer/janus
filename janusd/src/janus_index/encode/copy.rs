// SPDX-License-Identifier: GPL-3.0-or-later
//! PostgreSQL COPY binary rows. Fields borrow their native big-endian buffers.
use super::{Path, Result};
use std::{
	fs::File,
	io::{BufWriter, Write},
};

pub(super) struct Output(BufWriter<File>);
impl Output {
	fn new(path: &Path, name: &str) -> Result<Self> {
		let mut f = BufWriter::with_capacity(131072, File::create(path.join(format!("{name}.bin")))?);
		f.write_all(b"PGCOPY\n\xff\r\n\0\0\0\0\0\0\0\0\0")?;
		Ok(Self(f))
	}
	pub(super) fn row(&mut self, cols: &[Option<&[u8]>]) -> Result<()> {
		self.0.write_all(&i16::try_from(cols.len())?.to_be_bytes())?;
		for v in cols {
			if let Some(b) = v {
				self.0.write_all(&i32::try_from(b.len())?.to_be_bytes())?;
				self.0.write_all(b)?;
			} else {
				self.0.write_all(&(-1i32).to_be_bytes())?;
			}
		}
		Ok(())
	}
	fn close(mut self) -> Result<()> {
		self.0.write_all(&[255, 255])?;
		self.0.flush()?;
		Ok(())
	}
}

macro_rules! files {
	($($name:ident),*) => {
		pub(super) struct Files { $(pub(super) $name: Output),* }
		impl Files {
			pub(super) fn new(path: &Path) -> Result<Self> {
				Ok(Self { $($name: Output::new(path, stringify!($name))?),* })
			}
			pub(super) fn finish(self) -> Result<()> {
				$(self.$name.close()?;)*
				Ok(())
			}
		}
	};
}
files!(
	archive,
	item_block,
	archive_block,
	member,
	attributes,
	xattr,
	payload,
	extent,
	chunk,
	file_path,
	file_version
);
