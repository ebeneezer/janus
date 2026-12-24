// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) struct Lab {
	pub(super) root: tempfile::TempDir,
	pub(super) db: bool,
}
impl Lab {
	pub(super) fn new() -> Self {
		Self {
			root: tempfile::tempdir().unwrap(),
			db: false,
		}
	}
	pub(super) fn p(&self, name: &str) -> PathBuf {
		self.root.path().join(name)
	}
	pub(super) fn base(&self) -> &str {
		self.root.path().to_str().unwrap()
	}
	pub(super) fn write(&self, name: &str, data: impl AsRef<[u8]>) {
		fs::write(self.p(name), data).unwrap()
	}
	pub(super) fn text(&self, name: &str) -> String {
		fs::read_to_string(self.p(name)).unwrap()
	}
	pub(super) fn mkdir(&self, name: &str) {
		fs::create_dir_all(self.p(name)).unwrap()
	}
	pub(super) fn replace(&self, name: &str, data: impl AsRef<[u8]>) {
		self.write("pending", data);
		fs::rename(self.p("pending"), self.p(name)).unwrap()
	}
	pub(super) fn cmd(&self, bin: &str) -> Command {
		let mut c = Command::new(bin);
		c.env_clear().current_dir(self.base());
		for key in ["PATH", "LD_LIBRARY_PATH"] {
			if let Some(val) = std::env::var_os(key) {
				c.env(key, val);
			}
		}
		c.env("HOME", self.base())
			.env("LC_ALL", "C.UTF-8")
			.env("PGHOST", self.base())
			.env("PGUSER", "lab")
			.env("PGOPTIONS", "-c jit=off")
			.env("TOKIO_WORKER_THREADS", "2")
			.env("BORG_BASE_DIR", self.p("borg"))
			.env("BORG_UNKNOWN_UNENCRYPTED_REPO_ACCESS_IS_OK", "yes")
			.env("JANUSD_BACKUP_ROOTS", self.base())
			.env("JANUSD_RESTORE_ROOTS", self.base());
		c
	}
	pub(super) fn borg(&self, args: &[&str]) -> Vec<u8> {
		let mut cmd = self.cmd("borg");
		if self.p("one/borg-pass").exists() {
			cmd.env("BORG_PASSPHRASE", self.text("one/borg-pass"));
		}
		output(cmd.args(args))
	}
}
