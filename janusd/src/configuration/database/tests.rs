// SPDX-License-Identifier: GPL-3.0-or-later
use super::{SslMode, parse};

#[test]
fn require_postgres_tls() {
	for suffix in ["", " sslmode=prefer", " sslmode=require"] {
		let cfg = parse(&format!("host=192.0.2.1{suffix}")).unwrap();
		assert_eq!(cfg.get_ssl_mode(), SslMode::Require);
	}
	for dsn in [
		"host=192.0.2.1 sslmode=disable",
		"postgresql://192.0.2.1/test?sslmode=disable",
		"host=/tmp",
		"host=server,/tmp",
		"hostaddr=192.0.2.1",
		"host=server password=example",
	] {
		assert!(parse(dsn).is_err(), "{dsn}");
	}
}
