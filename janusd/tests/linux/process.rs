// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod https;
mod session;
pub(super) struct Node {
	pub(super) addr: String,
	pub(super) child: Child,
	pub(super) cookie: Option<tempfile::NamedTempFile>,
	pub(super) ca: Option<tempfile::NamedTempFile>,
}
impl Drop for Node {
	fn drop(&mut self) {
		let _ = self.child.kill();
		let _ = self.child.wait();
	}
}
fn binary() -> String {
	std::env::var("JANUS_TEST_BINARY").unwrap_or_else(|_| BIN.to_owned())
}
impl Lab {
	pub(super) fn daemon(&self, who: &str, cfg: &str) -> Command {
		let mut c = self.cmd(&binary());
		c.env("JANUSD_CONFIG", self.p(cfg))
			.env("CREDENTIALS_DIRECTORY", self.p(who));
		c
	}
	pub(super) fn start(&self, who: &str, cfg: &str, addr: String, client: bool) -> Node {
		let mut n = self.spawn(who, cfg, addr, client);
		if client {
			n.authorize(self.daemon(who, cfg));
		}
		n
	}
	pub(super) fn unpaired(&self, cfg: &str) -> Node {
		self.spawn("", cfg, port(), true)
	}
	/// Start without a new browser grant so a saved session can be tested.
	pub(super) fn spawn(&self, who: &str, cfg: &str, addr: String, client: bool) -> Node {
		let mut cmd = self.daemon(who, cfg);
		cmd.args(["--bind", &addr]);
		if client {
			cmd.arg("--client");
		}
		let mut n = Node {
			child: cmd.spawn().unwrap(),
			cookie: None,
			ca: None,
			addr,
		};
		until(10, || {
			assert!(n.child.try_wait().unwrap().is_none(), "daemon exited during startup");
			std::net::TcpStream::connect(&n.addr).is_ok()
		});
		if client {
			n.trust();
		}
		n
	}
	pub(super) fn client(&self, who: &str, server: &str, addr: &str) -> Node {
		let file = format!("{who}-{server}.toml");
		self.write(&file, format!("[servers]\n{server}=\"{addr}\"\n"));
		self.start(who, &file, port(), true)
	}
	pub(super) fn pair(&self) -> (Node, Node) {
		let one = self.start("one", "one/server.toml", port(), false);
		let alice = self.client("alice", "one", &one.addr);
		(one, alice)
	}
}
