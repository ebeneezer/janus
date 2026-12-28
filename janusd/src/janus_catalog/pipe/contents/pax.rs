// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, metadata::Meta};
use crate::janus_catalog::backup::wire::options::{LIMIT, MAX_VALUE, allowed};

fn hex(data: &[u8]) -> String {
	const HEX: &[u8] = b"0123456789abcdef";
	let mut text = String::with_capacity(2 * data.len());
	for &b in data {
		text.push(HEX[(b >> 4) as usize] as char);
		text.push(HEX[(b & 15) as usize] as char);
	}
	text
}
impl Meta {
	/// Use PAX byte lengths, as paths, ACLs and user attributes can contain newlines.
	pub(super) fn parse(&mut self, mut data: &[u8]) -> Result<()> {
		while !data.is_empty() {
			let i = data.iter().position(|&b| b == b' ').ok_or("bad length")?;
			let n = std::str::from_utf8(&data[..i])?.parse::<usize>()?;
			let field = data
				.get(i + 1..n)
				.and_then(|s| s.strip_suffix(b"\n"))
				.ok_or("bad field")?;
			let j = field.iter().position(|&b| b == b'=').ok_or("bad value")?;
			let (k, v) = (&field[..j], &field[j + 1..]);
			match k {
				b"path" => self.path = Some(v.to_vec()),
				b"linkpath" => self.link = Some(v.to_vec()),
				b"size" => self.size = Some(std::str::from_utf8(v)?.parse()?),
				b"uid" => self.uid = Some(std::str::from_utf8(v)?.parse()?),
				b"gid" => self.gid = Some(std::str::from_utf8(v)?.parse()?),
				key if key.starts_with(b"SCHILY.") => {
					if let Some(name) = key.strip_prefix(b"SCHILY.xattr.")
						&& allowed(name)
						&& v.len() <= MAX_VALUE
						&& self.bytes + name.len() + v.len() <= LIMIT
					{
						self.bytes += name.len() + v.len();
						self.fields.push((format!("JANUS.xattr.{}", hex(name)), hex(v)));
					} else {
						self.omitted = true;
					}
				}
				_ => {}
			}
			data = &data[n..];
		}
		Ok(())
	}
}
