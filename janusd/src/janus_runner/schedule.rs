// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Definition, Result, cron};
use crate::janus_definition::Calendar;
use chrono::{DateTime, Datelike, TimeZone};
use chrono_tz::Tz;

pub(super) fn next(d: &Definition, anchor: i64, now: i64) -> Result<Option<i64>> {
	if let Some(n) = d.interval_minutes {
		return Ok(Some(now + i64::from(n) * 60000));
	}
	let Some(c) = &d.calendar else { return Ok(None) };
	let stamp = |at: &str| format!("{} {} * * *", &at[3..], &at[..2]);
	let (z, expr) = match c {
		Calendar::Weekdays { zone, at, .. } | Calendar::Monthly { zone, at, .. } => (zone, stamp(at)),
		Calendar::Cron { zone, expression } => (zone, expression.clone()),
	};
	let zone = z.parse::<Tz>()?;
	let f: Vec<_> = expr.split_ascii_whitespace().collect();
	let date = |ms| {
		DateTime::from_timestamp_millis(ms)
			.unwrap()
			.with_timezone(&zone)
			.date_naive()
	};
	let mut d = date(now);
	let start = date(anchor);
	let month = |d: chrono::NaiveDate| d.year() * 12 + d.month0() as i32;
	for _ in 0..146097 {
		let match_day = match c {
			Calendar::Weekdays { days, .. } => days.contains(&(d.weekday().number_from_monday() as u8)),
			Calendar::Monthly { days, every, .. } => {
				(month(d) - month(start)) % i32::from(*every) == 0 && days.contains(&(d.day() as u8))
			}
			Calendar::Cron { .. } => cron::day(&f, d),
		};
		if match_day {
			for h in (0..24).filter(|h| cron::matches(f[1], *h, 23)) {
				for m in (0..60).filter(|m| cron::matches(f[0], *m, 59)) {
					let t = d.and_hms_opt(h, m, 0).unwrap();
					if let Some(next) = zone
						.from_local_datetime(&t)
						.earliest()
						.filter(|t| t.timestamp_millis() > now)
					{
						return Ok(Some(next.timestamp_millis()));
					}
				}
			}
		}
		d = d.succ_opt().ok_or("date overflow")?;
	}
	Err("no next date".into())
}
