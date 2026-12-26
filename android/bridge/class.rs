// SPDX-License-Identifier: GPL-3.0-or-later
//! A subclass with a default constructor and one public native override (JVMS §4).
use super::{Path, Result, fs};

fn words(class: &mut Vec<u8>, values: &[u16]) {
	class.extend(values.iter().flat_map(|v| v.to_be_bytes()));
}

pub(super) fn write(
	dir: &Path,
	name: &str,
	base: &str,
	callback: &str,
	sig: &str,
	fields: &[(&str, &str)],
) -> Result<()> {
	let mut c = vec![0xca, 0xfe, 0xba, 0xbe];
	let n = u16::try_from(fields.len())?;
	words(&mut c, &[0, 52, 12 + 2 * n]);
	let mut utf = |text: &str| -> Result<()> {
		c.push(1); // CONSTANT_Utf8, ASCII only
		words(&mut c, &[text.len().try_into()?]);
		c.extend(text.as_bytes());
		Ok(())
	};
	let path = format!("de/oldfire/janus/preview/{name}");
	for text in [path.as_str(), base, "<init>", "()V", "Code", callback, sig] {
		utf(text)?;
	}
	for &(key, ty) in fields {
		utf(key)?;
		utf(ty)?;
	}
	let id = 8 + 2 * n; // this class, superclass, constructor type and constructor
	c.extend([7, 0, 1, 7, 0, 2]);
	c.push(12);
	words(&mut c, &[3, 4]);
	c.push(10);
	words(&mut c, &[id + 1, id + 2]);
	words(&mut c, &[0x21, id, id + 1, 0, n]);
	for i in 0..n {
		words(&mut c, &[1, 8 + 2 * i, 9 + 2 * i, 0]);
	}
	words(&mut c, &[2, 1, 3, 4, 1, 5, 0, 17, 1, 1, 0, 5]);
	c.extend([0x2a, 0xb7]); // aload_0, invokespecial super()
	words(&mut c, &[id + 3]);
	c.push(0xb1); // return
	words(&mut c, &[0, 0, 0x101, 6, 7, 0, 0]);
	fs::write(dir.join(format!("{name}.class")), c)?;
	Ok(())
}
