// SPDX-License-Identifier: GPL-3.0-or-later
//! Prefix complete log lines with systemd priorities when attached to journald.
use std::io::{self, Write};
use tracing::{Level, Metadata};
use tracing_subscriber::fmt::MakeWriter;

pub(crate) struct Output(pub bool);
pub(crate) struct Line(Option<u8>);
impl<'a> MakeWriter<'a> for Output {
	type Writer = Line;
	fn make_writer(&'a self) -> Line {
		Line(None)
	}
	fn make_writer_for(&'a self, meta: &Metadata<'_>) -> Line {
		Line(self.0.then_some(match *meta.level() {
			Level::ERROR => 3,
			Level::WARN => 4,
			Level::INFO => 6,
			_ => 7,
		}))
	}
}
impl Write for Line {
	fn write(&mut self, data: &[u8]) -> io::Result<usize> {
		let mut out = io::stdout().lock();
		if let Some(p) = self.0.take() {
			write!(out, "<{p}>")?
		}
		out.write_all(data)?;
		Ok(data.len())
	}
	fn flush(&mut self) -> io::Result<()> {
		io::stdout().flush()
	}
}
