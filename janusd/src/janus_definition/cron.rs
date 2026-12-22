// SPDX-License-Identifier: GPL-3.0-or-later
//! Five numeric cron fields. A definition is data, never a shell command.
pub(super) fn valid(expr: &str) -> bool {
	if expr.len() > 512 || expr.bytes().any(|b| !b.is_ascii_digit() && !b" ,*/-".contains(&b)) {
		return false;
	}
	let mut parts = expr.split_ascii_whitespace();
	[(0, 59), (0, 23), (1, 31), (1, 12), (0, 7)]
		.into_iter()
		.all(|(lo, hi)| parts.next().is_some_and(|f| f.split(',').all(|v| term(v, lo, hi))))
		&& parts.next().is_none()
}
fn term(s: &str, lo: u8, hi: u8) -> bool {
	let base = if let Some((base, n)) = s.split_once('/') {
		if !n.parse::<u8>().is_ok_and(|v| v > 0 && v <= hi - lo + 1) || (base != "*" && !base.contains('-')) {
			return false;
		}
		base
	} else {
		s
	};
	if base == "*" {
		return true;
	}
	let (a, b) = base.split_once('-').unwrap_or((base, base));
	matches!((a.parse::<u8>(),b.parse::<u8>()),(Ok(x),Ok(y)) if lo<=x&&x<=y&&y<=hi)
}
#[test]
fn numeric_cron() {
	let selected = (0..60).map(|n| n.to_string()).collect::<Vec<_>>().join(",");
	assert!(valid(&format!("{selected} * * * *")));
	for s in ["0 9 * * 1,3,5", "*/15 8-17 * 1-12/2 1-5", "5 0 1,15,31 * *"] {
		assert!(valid(s))
	}
	for s in [
		"5 * * *",
		"60 * * * *",
		"* * * * 6-2",
		"*/0 * * * *",
		"* * * * * run",
		"* 24 * * *",
		"* * * * 1\n",
	] {
		assert!(!valid(s))
	}
}
