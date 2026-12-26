// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Command, run};
use std::time::{Duration, Instant};

fn sim() -> Command {
	let mut cmd = Command::new("xcrun");
	cmd.arg("simctl");
	cmd
}
pub(super) fn check() {
	let list = sim().args(["list", "devices", "available"]).output().unwrap();
	assert!(list.status.success());
	let devices = String::from_utf8(list.stdout).unwrap();
	let id = devices
		.lines()
		.rev()
		.filter(|s| s.trim_start().starts_with("iPhone"))
		.flat_map(|s| s.split(['(', ')']))
		.find(|s| s.len() == 36 && s.matches('-').count() == 4)
		.expect("iPhone simulator required");
	run(sim().args(["bootstatus", id, "-b"]));
	run(sim().args(["install", id, "Janus.app"]));
	for i in 1..=2 {
		run(sim().args(["launch", "--terminate-running-process", id, "de.oldfire.janus.preview"]));
		let img = format!("launch-{i}.png");
		let deadline = Instant::now() + Duration::from_secs(90);
		loop {
			run(sim().args(["io", id, "screenshot", &img]));
			let scan = Command::new("tesseract")
				.args([&img, "stdout", "--psm", "11"])
				.output()
				.unwrap();
			assert!(scan.status.success());
			let text = String::from_utf8(scan.stdout).unwrap().to_lowercase();
			if text.contains("join a hive") && text.contains("photograph qr code") {
				println!("Launch {i} confirmed the mobile invitation screen.");
				break;
			}
			assert!(Instant::now() < deadline, "Mobile UI missing: {text}");
			std::thread::sleep(Duration::from_secs(1));
		}
	}
}
