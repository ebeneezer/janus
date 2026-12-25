// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Lab {
	pub(super) fn catalog() -> Self {
		let l = Self::schema();
		l.borg(&["init", "--encryption=none", "./repo"]);
		l
	}
	pub(super) fn schema() -> Self {
		let l = Self::database();
		let mut cmd = l.psql();
		for dir in ["catalog", "browse"] {
			let mut files = fs::read_dir(format!("{ROOT}/sql/{dir}"))
				.unwrap()
				.map(|e| e.unwrap().path())
				.collect::<Vec<_>>();
			files.sort();
			for f in files {
				if f.extension().is_some_and(|v| v == "sql") {
					cmd.arg("-f").arg(l.script(&f));
				}
			}
		}
		for name in [
			"lookup",
			"projection",
			"clocks",
			"grants",
			"erase_versions",
			"erase_projection",
			"erase_contents",
			"erase_managed",
		] {
			cmd.arg("-f")
				.arg(l.script(Path::new(&format!("{ROOT}/sql/indexer/{name}.sql"))));
		}
		output(&mut cmd);
		l
	}
	pub(super) fn indexed(&self, storage: &str) {
		self.index_settings(&self.local(), storage)
	}
	pub(super) fn index_settings(&self, base: &str, storage: &str) {
		self.sql(
			"GRANT USAGE ON SCHEMA catalog,janus_browse TO janusd_state;
 GRANT SELECT ON ALL TABLES IN SCHEMA catalog,janus_browse TO janusd_state",
		);
		let cfg = base.replace(
			"[database]",
			&format!("[database]\nindexer=\"{}\"", self.dsn("one", "indexer")),
		);
		self.write(
			server::CONFIG,
			format!("{cfg}[indexer]\nenabled=true\ninterval_seconds=600\n{storage}"),
		);
	}
	pub(super) fn indexer(&self) -> Node {
		let root = self.base();
		let dsn = self.dsn("one", "indexer");
		self.write(
			"server.toml",
			format!(
				r#"name="lab"
[database]
indexer="{dsn}"
[repositories]
sample="{root}/repo"
[indexer]
enabled=true
interval_seconds=1
"#
			),
		);
		self.start("", "server.toml", port(), false)
	}
	pub(super) fn published(&self, node: &Node, count: u64) -> V {
		node.wait(|row| {
			row["stage"] == "ready" && self.sql("SELECT count(*) FROM janus_browse.published") == count.to_string()
		})
	}
}
