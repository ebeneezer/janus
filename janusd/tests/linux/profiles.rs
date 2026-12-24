// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "requires built web assets and curl"]
fn profiles_and_paths() {
	let l = Lab::new();
	l.write("server.toml", "name=\"test\"");
	l.write("client.toml", "");
	let s = l.start("", "server.toml", port(), false);
	let c = l.start("", "client.toml", port(), true);
	for path in [
		"",
		"api/cfg",
		"api/repos",
		"api/host",
		"api/client",
		"api/client/definitions",
	] {
		s.bytes("GET", path, None, 404);
	}
	assert_eq!(c.get(DEF), json!([]));
	c.bytes("GET", "api/server", None, 404);
	assert_eq!(
		c.bytes("GET", "", None, 200),
		fs::read(format!("{ROOT}/../web/dist/index.html")).unwrap()
	);
	for (n, role) in [(&c, "client"), (&s, "server")] {
		assert_eq!(n.get("health")["status"], "ok");
		assert_eq!(n.get(role)["profile"], role);
		let stats = n.get("telemetry");
		assert_eq!(stats["profile"], role);
		assert_eq!(!stats["stages"]["borg_probe"].is_null(), role == "server");
	}
	let p = "client/paths";
	s.expect("POST", p, &json!({"path":"","backup":true}), 404);
	let ask = |path: &str, b: bool, status| c.expect("POST", p, &json!({"path":path,"backup":b}), status);
	l.mkdir("part 1");
	l.write("part 1/hello", "");
	symlink("/", l.p("part 1/link")).unwrap();
	ask("", true, 200);
	assert_eq!(ask(l.base(), false, 200)["writable"], true);
	let folder = format!("{}/part 1", l.base());
	assert_eq!(ask(&folder, false, 200)["rows"], json!([]));
	assert_eq!(
		ask(&folder, true, 200)["rows"],
		json!(["hello", "link"].map(|n| json!({"name":n,"available":true,"file":true})))
	);
	for path in [
		l.p("").parent().unwrap().to_owned(),
		l.p("part 1/link"),
		l.p("part 1/hello"),
	] {
		ask(path.to_str().unwrap(), true, 403);
	}
}
