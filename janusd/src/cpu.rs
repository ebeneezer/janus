// SPDX-License-Identifier: GPL-3.0-or-later
//! CPU busy percentage over the latest host sample interval.
use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::Duration,
};

fn ticks() -> Option<(u64, u64)> {
	let raw = std::fs::read_to_string("/proc/stat").ok()?;
	let mut line = raw.lines().next()?.split_whitespace();
	if line.next()? != "cpu" {
		return None;
	}
	let v: Vec<_> = line.take(8).map(str::parse::<u64>).collect::<Result<_, _>>().ok()?;
	Some((v.iter().sum(), v.get(3)? + v.get(4)?))
}

fn percent(a: (u64, u64), b: (u64, u64)) -> Option<f32> {
	let total = b.0.checked_sub(a.0)?;
	let idle = b.1.checked_sub(a.1)?;
	let busy = total.checked_sub(idle)?;
	(total > 0).then(|| (busy as f32 * 1000.0 / total as f32).round() / 10.0)
}

pub(crate) fn sample() -> impl Fn() -> Option<f32> + Clone {
	let slot = Arc::new(AtomicU32::new(f32::NAN.to_bits()));
	let writer = slot.clone();
	tokio::spawn(async move {
		let mut last = ticks();
		loop {
			tokio::time::sleep(Duration::from_secs(2)).await;
			let now = ticks();
			let load = last.zip(now).and_then(|(a, b)| percent(a, b)).unwrap_or(f32::NAN);
			writer.store(load.to_bits(), Ordering::Relaxed);
			last = now;
		}
	});
	move || {
		let x = f32::from_bits(slot.load(Ordering::Relaxed));
		x.is_finite().then_some(x)
	}
}

#[test]
fn interval() {
	assert_eq!(percent((10, 5), (110, 85)), Some(20.0));
	assert_eq!(percent((1, 1), (1, 1)), None);
	assert_eq!(percent((55, 40), (1, 0)), None);
}
