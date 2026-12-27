// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) mod matrix;
pub(super) use matrix::matches_ticket;

pub(super) fn request(l: &Lab, n: &Node, method: &str, path: &str) -> std::process::Output {
	l.cmd("curl")
		.args([
			"-q",
			"-si",
			"--noproxy",
			"*",
			"-m",
			"5",
			"--cacert",
			"root.pem",
			"-X",
			method,
		])
		.arg(format!("https://{}{path}", n.addr))
		.output()
		.unwrap()
}

pub(super) fn page(l: &Lab, n: &Node) -> String {
	let res = request(l, n, "GET", "/");
	assert!(res.status.success(), "curl {}", res.status);
	let raw = std::str::from_utf8(&res.stdout).unwrap();
	let (headers, html) = raw.split_once("\r\n\r\n").unwrap();
	let lower = headers.to_ascii_lowercase();
	assert!(lower.starts_with("http/1.1 200 "));
	assert!(lower.contains("content-type: text/html") && lower.contains("cache-control: no-store"));
	assert!(html.contains("http-equiv=\"refresh\"") && !html.contains("<script"));
	let svg = html
		.split_once("<body>")
		.unwrap()
		.1
		.split_once("</body>")
		.unwrap()
		.0
		.trim();
	assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>") && svg.matches("<path ").count() == 1);
	svg.to_owned()
}

fn disconnected(r: &std::process::Output) -> bool {
	matches!(r.status.code(), Some(35 | 52 | 55 | 56)) && r.stdout.is_empty()
}

pub(super) fn closed(l: &Lab, n: &Node) {
	assert!(disconnected(&request(l, n, "GET", "/")));
}

pub(super) fn restricted(l: &Lab, n: &Node) {
	for path in [
		"/?ticket",
		"/api/health",
		"/api/host",
		"/api/hive/members",
		"/index.html",
	] {
		let r = request(l, n, "GET", path);
		assert!(
			disconnected(&r) || r.stdout.starts_with(b"HTTP/1.1 404 ") && r.stdout.ends_with(b"\r\n\r\n"),
			"{path}"
		);
	}
	for path in ["/", "/api/hive/invite"] {
		assert!(disconnected(&request(l, n, "POST", path)), "{path}");
	}
}
