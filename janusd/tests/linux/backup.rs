// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "private PostgreSQL and Borg 1.4"]
fn upload_and_restore() {
	let l = Lab::catalog();
	l.indexed("");
	let pair = l.pair();
	let a = &pair.1;
	for (target, status) in [("unknown", "404"), ("sample", "502")] {
		let code = output(l.cmd("curl").args([
			"-q",
			"-sS",
			"--noproxy",
			"*",
			"--max-time",
			"20",
			"--cacert",
			"ca.pem",
			"--cert",
			"alice/cert.pem",
			"--key",
			"alice/key.pem",
			"--data-binary",
			"JNB1",
			"-o",
			"/dev/null",
			"-w",
			"%{http_code}",
			&format!("https://{}/api/backup/{target}", pair.0.addr),
		]));
		assert_eq!(code, status.as_bytes());
	}
	let listing = a.catalog("repositories");
	assert_eq!(listing["repositories"], json!(["sample"]));
	assert!(listing.get("backup").is_none());
	assert!(a.catalog("status")["ping_ms"].as_f64().unwrap() >= 0.);
	assert_eq!(a.post("client/hosts/one/check", &json!({}))["queued"], true);
	l.mkdir("src");
	let data = random(5_000_000);
	l.write("src/ä", &data);
	l.write("src/empty", "");
	links::create(&l);
	let name = "Source Sicherung täglich";
	let task = json!({"schema_version":1,"name":name,"server":"one","action":{
 "kind":"backup","repo":"sample","paths":[l.p("src"),l.p("src/ä")]}});
	a.put(&format!("{}?activate=true", entry("a")), &task);
	let row = &a.get(DEF)[0];
	assert_eq!(row["name"], name);
	assert!(row.get("run").is_some());
	let run = a.completed("a");
	assert_eq!(run["files"], 9);
	assert_eq!(run["bytes"], data.len());
	restored::check(&l, a, &data);
}
