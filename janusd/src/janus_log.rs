// SPDX-License-Identifier: GPL-3.0-or-later
//! Runtime filtering for the server. The client keeps RUST_LOG.
use crate::BoxError;
use std::sync::atomic::{AtomicU8, Ordering};
use tracing_subscriber::{EnvFilter, Registry, layer::SubscriberExt, reload, util::SubscriberInitExt};
static LEVEL: AtomicU8 = AtomicU8::new(3);
pub(crate) struct Log(reload::Handle<EnvFilter, Registry>);
pub(crate) fn level() -> u8 {
	LEVEL.load(Ordering::Relaxed)
}
impl Log {
	pub(crate) fn start() -> Self {
		let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
		let (layer, handle) = reload::Layer::new(filter);
		let journal = std::env::var_os("JOURNAL_STREAM").is_some();
		let fmt = tracing_subscriber::fmt::layer()
			.with_writer(crate::journal::Output(journal))
			.with_ansi(false);
		tracing_subscriber::registry().with(layer).with(fmt).init();
		Self(handle)
	}
	pub(crate) fn set(&self, value: Option<u8>) -> Result<(), BoxError> {
		let n = value.unwrap_or(3);
		let lvl = match n {
			1 => "error",
			2 => "warn",
			3 => "info",
			4 => "debug",
			_ => return Err("invalid loglevel".into()),
		};
		// Exclude driver debug events, including SQL and connection parameters.
		self.0.reload(EnvFilter::new(format!("off,janusd={lvl}")))?;
		LEVEL.store(n, Ordering::Relaxed);
		Ok(())
	}
}
