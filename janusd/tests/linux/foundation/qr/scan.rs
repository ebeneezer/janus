// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn post(n: &Node, path: &str, pixels: &[u8], width: usize, authenticated: bool, jar: Option<&Path>) -> u16 {
	with_id(n, path, pixels, width, authenticated, jar, None)
}
pub(super) fn with_id(
	n: &Node,
	path: &str,
	pixels: &[u8],
	width: usize,
	authenticated: bool,
	jar: Option<&Path>,
	id: Option<&str>,
) -> u16 {
	let mut curl = if authenticated {
		n.curl()
	} else {
		let mut c = n.anonymous();
		c.args(["-H", &format!("Origin: https://{}", n.addr)]);
		c
	};
	let url = format!("https://{}/api/client/{path}/qr?width={width}&height={width}", n.addr);
	if let Some(file) = jar {
		curl.arg("--cookie-jar").arg(file);
	}
	if let Some(id) = id {
		curl.args(["-H", &format!("Janus-Import: {id}")]);
	}
	let mut child = curl
		.args([
			"-sS",
			"--noproxy",
			"*",
			"-m",
			"30",
			"-o",
			"/dev/null",
			"-w",
			"%{http_code}",
			"-H",
			"Content-Type: application/octet-stream",
			"-H",
			"Expect: 100-continue",
			"--data-binary",
			"@-",
			&url,
		])
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.spawn()
		.unwrap();
	child.stdin.take().unwrap().write_all(pixels).unwrap();
	let out = child.wait_with_output().unwrap();
	assert!(out.status.success());
	std::str::from_utf8(&out.stdout).unwrap().parse().unwrap()
}

/// Rasterize the SVG actually served by the vacant server, including its quiet zone.
pub(super) fn render(svg: &str) -> (usize, Vec<u8>) {
	let view = svg.split_once("viewBox=\"-5 -5 ").unwrap().1.split_once('"').unwrap().0;
	let (x, y) = view.split_once(' ').unwrap();
	assert_eq!(x, y);
	let side = x.parse::<usize>().unwrap();
	let width = side - 10;
	let w = side * 5;
	let mut img = vec![255; w * w];
	for i in https::matrix::cells(svg, width) {
		let x = (i % width + 5) * 5;
		let y = (i / width + 5) * 5;
		for row in y..y + 5 {
			let first = row * w + x;
			img[first..first + 5].fill(0);
		}
	}
	(w, img)
}
