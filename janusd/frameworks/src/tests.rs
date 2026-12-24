// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
fn ignore_withdrawn_and_previews() -> Result<()> {
	let listing = r#"{"vers":"1.4.3","yanked":false}
{"vers":"2.0.1","yanked":true}
{"vers":"2.1.0-rc.2","yanked":false}
{"vers":"1.3.0","yanked":false}"#;
	let latest = registry::stable(listing)?;
	assert_eq!(latest, Version::new(1, 4, 3));
	assert!(compare("test", &Version::new(1, 3, 0), &latest).is_err());
	compare("test", &latest, &latest)?;
	assert!(registry::stable("").is_err());
	assert!(registry::stable("not json").is_err());
	Ok(())
}
#[test]
fn reject_latest_tag_on_preview() -> Result<()> {
	let latest = Version::parse("2.0.0-beta")?;
	assert!(compare("test", &latest, &latest).is_err());
	Ok(())
}
#[test]
fn reject_stale_ui() -> Result<()> {
	let base = std::env::temp_dir().join(format!("janus-ui-test-{}", std::process::id()));
	std::fs::create_dir(&base)?;
	let dist = base.join("dist");
	std::fs::create_dir(&dist)?;
	let html = dist.join("index.html");
	let mut jobs = [Check {
		name: "ui".to_owned(),
		locked: Version::new(1, 0, 0),
		source: Source::Npm,
	}];
	std::fs::write(&html, "<html></html>")?;
	assert!(stamp::finish(&base, &jobs, true).is_err());
	std::fs::write(&html, "<html></html>\n<!-- Janus direct dependencies: ui@1.0.0 -->\n")?;
	stamp::finish(&base, &jobs, true)?;
	jobs[0].locked = Version::new(1, 1, 0);
	assert!(stamp::finish(&base, &jobs, true).is_err());
	std::fs::remove_dir_all(base)?;
	Ok(())
}
