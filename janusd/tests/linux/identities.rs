// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Lab {
	pub(super) fn identities(&self) {
		let run = |args: &[&str]| {
			output(self.cmd("openssl").args(args));
		};
		run(&[
			"req",
			"-x509",
			"-newkey",
			"ed25519",
			"-nodes",
			"-days",
			"1",
			"-addext",
			"keyUsage=critical,keyCertSign,cRLSign",
			"-subj",
			"/CN=lab",
			"-keyout",
			"ca.key",
			"-out",
			"ca.pem",
		]);
		self.write(
			"ext",
			"subjectAltName=IP:127.0.0.1\nextendedKeyUsage=serverAuth,clientAuth\n",
		);
		let names = ["alice", "bob", "one", "two"];
		for name in names {
			self.mkdir(name);
			run(&[
				"req",
				"-new",
				"-newkey",
				"ed25519",
				"-nodes",
				"-subj",
				&format!("/CN={name}"),
				"-out",
				"csr",
				"-keyout",
				&format!("{name}/key.pem"),
			]);
			run(&[
				"x509",
				"-req",
				"-in",
				"csr",
				"-CA",
				"ca.pem",
				"-CAkey",
				"ca.key",
				"-CAcreateserial",
				"-days",
				"1",
				"-extfile",
				"ext",
				"-out",
				&format!("{name}/cert.pem"),
			]);
			for tag in names.into_iter().chain(["ca"]) {
				let source = if tag == "ca" {
					self.p("ca.pem")
				} else {
					self.p(&format!("{tag}/cert.pem"))
				};
				symlink(source, self.p(&format!("{name}/{tag}.pem"))).unwrap();
			}
		}
	}
}
