// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{Host, Server};
const RAW: &str = r#"name="lab"
[database]
backend="postgresql"
host="db"
catalog="cat"
state="tasks"
user="service" # keep
trusted_endpoints=["next:7777"]
"#;

#[test]
fn single_identity() {
	let cfg = Server::parse(RAW).unwrap();
	let mut h = Host::from(&cfg);
	assert_eq!(h.render(RAW, &cfg).unwrap(), RAW);
	let v = serde_json::to_value(&h).unwrap();
	assert_eq!(v["database"]["user"], "service");
	assert!(!v.to_string().contains("trusted_endpoints"));
	assert!(Server::parse(&format!("{RAW}indexer='old'\n")).is_err());
	h.database.as_mut().unwrap().user = "updated".into();
	let text = h.render(RAW, &cfg).unwrap();
	assert!(text.contains("# keep"));
	let db = Server::parse(&text).unwrap().database;
	assert_eq!(db.trusted_endpoints, cfg.database.trusted_endpoints);
	assert_eq!(db.user, "updated");
}
#[test]
fn trusted_targets() {
	let cfg = Server::parse(RAW).unwrap();
	let mut h = Host::from(&cfg);
	h.database.as_mut().unwrap().host = "next".into();
	assert!(h.render(RAW, &cfg).is_err());
	h.database.as_mut().unwrap().port = 7777;
	assert!(h.render(RAW, &cfg).is_ok());
	h.database.as_mut().unwrap().user = "password = test".into();
	assert!(h.render(RAW, &cfg).is_err());
}
#[test]
fn fresh_server() {
	let cfg = Server::parse("name='lab'").unwrap();
	let host = Host::from(&cfg);
	let v = serde_json::to_value(&host).unwrap();
	assert!(v["database"]["backend"].is_null());
	assert_eq!(v["database"]["port"], 5432);
	assert_eq!(host.render("name='lab'", &cfg).unwrap().trim_end(), "name='lab'");
}
