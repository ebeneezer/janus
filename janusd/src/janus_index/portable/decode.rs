// SPDX-License-Identifier: GPL-3.0-or-later
//! Decode Borg's binary item spool off the async executor with bounded backpressure.
use super::{
	Result,
	batch::Batch,
	encode::{self, delta::Blocks},
	entry::Entry,
};
use tokio::sync::mpsc::Sender;

pub(super) struct Decoder {
	pub out: Sender<Batch>,
	pub modern: bool,
	pub imported: bool,
	pub batch: Batch,
	pub count: i64,
}
impl Decoder {
	fn flush(&mut self) -> Result<()> {
		let batch = std::mem::replace(&mut self.batch, Batch::new());
		if !batch.items.is_empty() {
			self.out.blocking_send(batch).map_err(|_| "import stopped")?;
		}
		Ok(())
	}
	pub fn read(mut self, work: tempfile::TempDir, chunks: Vec<String>) -> Result<(i64, Vec<String>)> {
		self.decode(work.path(), &chunks, encode::Prior::default())?;
		self.flush()?;
		if self.modern && self.count == 0 {
			return Err("incomplete archive".into());
		}
		Ok((self.count, chunks))
	}
}

impl Blocks for Decoder {
	fn reference(&mut self, _: i32, _: i32) -> Result<()> {
		Err("unexpected block reference".into())
	}
	fn unpack(&mut self, hash: Option<&[u8]>, data: &[u8], start: usize) -> Result<usize> {
		let (end, _) = encode::records(data, start, hash.is_none(), |_, value, raw| {
			let entry = Entry::decode(self.count, self.modern, self.imported, value, raw)?;
			self.batch.bytes += entry.doc.len() + raw.len();
			self.batch.items.push(entry);
			self.count += 1;
			if self.batch.items.len() >= 256 || self.batch.bytes >= 1_000_000 {
				self.flush()?;
			}
			Ok(())
		})?;
		Ok(end)
	}
}
