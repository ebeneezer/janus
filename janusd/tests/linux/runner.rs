// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "private PostgreSQL and Borg 1.4"]
fn restores() {
	let l = Lab::database();
	let data = random(16 * 1024 * 1024);
	l.write("probe", &data);
	l.borg(&["init", "--encryption=none", "./repo"]);
	l.borg(&["create", "-C", "none", "./repo::trial", "probe"]);
	let list = decode(&l.borg(&["list", "--json", "./repo"]));
	let archive = list["archives"][0]["id"].as_str().unwrap();
	output(
		l.psql().args([
			"-v",
			&format!("hash={archive}"),
			"-f",
			l.script(Path::new(&format!("{ROOT}/tests/linux/fixture.sql")))
				.to_str()
				.unwrap(),
		]),
	);
	l.write(server::CONFIG, l.local());
	let pair = l.pair();
	let a = &pair.1;
	let save = |name: &str| {
		let mut item = json!({"repo":"sample","generation":"1","origin":1,"file":1,"path":"probe","folder":false,
 "version":{"ordinal":0,"started":"now","archive":archive}});
		if name == "b" {
			item["folder"] = json!(true);
			item["path"] = json!("");
			item["file"] = V::Null;
			item["version"] = V::Null;
		}
		let mut task =
			json!({"schema_version":1,"server":"one","action":{"kind":"restore","items":[item],"target":l.p(name)}});
		if name == "e" {
			task["interval_minutes"] = json!(1);
		}
		a.put(&entry(name), &task);
	};
	save("a");
	save("b");
	crossing::check(&l, a);
	a.monitor(2, "complete", 2);
	for n in ["a/probe", "b/probe"] {
		assert!(fs::read(l.p(n)).unwrap() == data, "{n} mismatch");
	}
	save("c");
	l.mkdir("c");
	l.write("c/probe", "untouched");
	a.arm();
	a.monitor(3, "complete", 1);
	assert!(fs::read(l.p("c/probe")).unwrap() == data);
	control::check(&l, a, save);
}
