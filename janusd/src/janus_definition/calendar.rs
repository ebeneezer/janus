// SPDX-License-Identifier: GPL-3.0-or-later
//! Calendar rules describe subsequent runs, after the explicit first run.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Calendar {
	Weekdays {
		days: Vec<u8>,
		at: String,
		zone: String,
	},
	Monthly {
		days: Vec<u8>,
		every: u16,
		at: String,
		zone: String,
	},
	Cron {
		expression: String,
		zone: String,
	},
}

fn zone_ok(z: &str) -> bool {
	!z.is_empty()
		&& z.len() <= 80
		&& z
			.split('/')
			.all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_alphanumeric() || b"_+-".contains(&c)))
}
fn check(days: &[u8], max: u8, at: &str, zone: &str) -> bool {
	let Some((h, m)) = at.split_once(':') else { return false };
	let digits = |s: &str, max: u8| {
		s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<u8>().is_ok_and(|n| n <= max)
	};
	zone_ok(zone)
		&& digits(h, 23)
		&& digits(m, 59)
		&& !days.is_empty()
		&& days.len() <= max as usize
		&& days.iter().all(|n| (1..=max).contains(n))
		&& days.iter().collect::<BTreeSet<_>>().len() == days.len()
}

impl Calendar {
	pub fn valid(&self) -> bool {
		match self {
			Self::Weekdays { days, at, zone } => check(days, 7, at, zone),
			Self::Monthly { days, every, at, zone } => (1..=1200).contains(every) && check(days, 31, at, zone),
			Self::Cron { expression, zone } => zone_ok(zone) && super::cron::valid(expression),
		}
	}
}
