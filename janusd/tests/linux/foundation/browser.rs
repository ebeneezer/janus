// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod post;
const CONFIG: &str = "client.toml";
#[test]
#[ignore = "disposable Linux installation over HTTPS"]
fn private_link() {
	let l = lab();
	let (_server, ticket) = launch(&l);
	let mut n = client(&l, CONFIG);
	let cookie = n.cookie.take();
	let port = n.addr.split_once(':').unwrap().1;
	let mut cmd = l.daemon("", CONFIG);
	cmd.args(["--setup-client", port])
		.stdin(Stdio::piped())
		.stdout(Stdio::piped());
	let mut cli = cmd.spawn().unwrap();
	writeln!(cli.stdin.take().unwrap(), "{}", ticket.as_str().unwrap()).unwrap();
	let out = cli.wait_with_output().unwrap();
	assert!(out.status.success());
	let url = String::from_utf8(out.stdout).unwrap();
	let token = url.trim().strip_prefix(&format!("https://{}/#setup=", n.addr)).unwrap();
	assert!(token.len() == 32 && token.bytes().all(|b| b.is_ascii_hexdigit()));
	assert!(!l.text(CONFIG).contains(token));
	let origin = format!("https://{}", n.addr);
	let exchange = |n: &mut Node, origin: &str, t: &str| post::send(n, origin, t);
	assert_eq!(exchange(&mut n, "https://wrong.example", token), 403);
	assert_eq!(exchange(&mut n, &origin, "bad"), 410);
	n.bytes("GET", "api/client", None, 401);
	assert_eq!(exchange(&mut n, &origin, token), 204);
	n.hive_ca();
	assert_eq!(n.get("client/peers"), json!(["one"]));
	assert_eq!(exchange(&mut n, &origin, token), 410);
	assert!(!l.text(CONFIG).contains(token));
	n.cookie = cookie;
	n.bytes("GET", "api/client", None, 401);
}
