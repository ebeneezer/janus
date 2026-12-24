// SPDX-License-Identifier: GPL-3.0-or-later
//! Keep the Janus source tree free of Python, including extensionless launchers.
use std::{fs, path::Path, process::Command};

#[test]
fn language_contract() {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
	if !root.join(".git").exists() {
		return;
	}
	let files = Command::new("git")
		.current_dir(root)
		.args(["ls-files", "--cached", "--others", "--exclude-standard", "-z"])
		.output()
		.unwrap();
	assert!(files.status.success());
	for file in files.stdout.split(|b| *b == 0).filter(|b| !b.is_empty()) {
		let name = std::str::from_utf8(file).unwrap();
		let path = root.join(name);
		if !path.exists() {
			continue;
		}
		let ext = path
			.extension()
			.and_then(|x| x.to_str())
			.unwrap_or("")
			.to_ascii_lowercase();
		assert!(
			!matches!(ext.as_str(), "py" | "pyc" | "pyo" | "pyi" | "pyw" | "pyz"),
			"Unexpected source: {name}"
		);
		if !path.is_file() || path.is_symlink() || path.metadata().unwrap().len() > 4_000_000 {
			continue;
		}
		let Ok(body) = fs::read_to_string(path) else { continue };
		let script = body
			.lines()
			.next()
			.is_some_and(|line| line.starts_with("#!") && line.contains("python"));
		let launcher = matches!(ext.as_str(), "rs" | "service" | "sh")
			&& body.lines().any(|line| {
				line.contains("Command::new(\"python") || line.starts_with("ExecStart=") && line.contains("python")
			});
		assert!(!script && !launcher, "Unexpected interpreter: {name}");
	}
}
