// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-process counters shared by the two runtime modes.

mod http;
mod rate;
mod transfers;
pub use transfers::Flow;
mod sample;

use std::sync::Arc;
use std::time::{Duration, Instant};

pub use sample::Sample;

/// Independent processing stages. Wall times can overlap.
#[derive(Clone, Copy)]
pub enum Stage {
	/// API and static page handling until response headers are ready.
	Http,
	/// Local Borg version detection at startup.
	BorgProbe,
	/// Read and decode archive metadata on a server.
	BorgRead,
	/// Persist and publish a SQL catalog batch.
	SqlImport,
	/// Receive restored file data on a client.
	RestoreReceive,
	/// Complete writes to the local destination.
	RestoreWrite,
	/// Payload streamed from the source.
	BackupSend,
	/// New archive committed by Borg.
	BackupWrite,
}

const NAMES: [&str; 8] = [
	"http",
	"borg_probe",
	"borg_read",
	"sql_import",
	"restore_receive",
	"restore_write",
	"backup_send",
	"backup_write",
];

/// Shared, bounded measurements without path or identity labels.
#[derive(Clone)]
pub struct Telemetry {
	started: Instant,
	rates: Arc<[rate::Rate; 3]>,
	mode: &'static str,
	samples: Arc<[Sample; NAMES.len()]>,
}

impl Telemetry {
	/// Initialize the process epoch before any startup probes.
	pub fn new(client: bool) -> Self {
		Self {
			started: Instant::now(),
			rates: Arc::default(),
			mode: if client { "client" } else { "server" },
			samples: Arc::new(std::array::from_fn(|_| Sample::default())),
		}
	}

	/// Record aggregate work once per completed request or transfer batch.
	pub fn record(&self, stage: Stage, elapsed: Duration, items: u64, bytes: u64, failed: bool) {
		self.samples[stage as usize].add(elapsed, items, bytes, failed);
	}
}
