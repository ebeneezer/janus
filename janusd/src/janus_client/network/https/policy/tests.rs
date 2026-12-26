// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
fn explicit_authority() {
	let mut p = Settings {
		host: "client.example.org".into(),
		mode: Mode::Custom,
		..Settings::default()
	};
	assert!(p.validate().is_err());
	p.terms = true;
	for url in [
		"http://ca.example.org/dir",
		"https://u@ca.example.org/dir",
		"https://ca.example.org?token=a",
	] {
		p.directory = url.into();
		assert!(p.validate().is_err())
	}
	p.directory = "https://ca.example.org/dir".into();
	assert!(p.validate().is_ok());
	let rev = p.revision();
	p.zone = "a".repeat(32);
	assert!(p.validate().is_err());
	p.token = "test".into();
	assert!(p.validate().is_ok());
	assert_ne!(p.revision(), rev);
}
