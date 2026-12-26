// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Ui, api::Change, file::Client};
use serde_json::{Value, json};

#[test]
fn network_defaults_preserve_membership() {
	let mut new = Client::default().normalize();
	assert_eq!(new.bind.as_deref(), Some("127.0.0.1:8420"));
	new.servers.insert("hive".into(), "127.0.0.1:8421".parse().unwrap());
	let saved: Client = toml::from_str(&toml::to_string(&new).unwrap()).unwrap();
	assert_eq!(saved.normalize().bind.as_deref(), Some("127.0.0.1:8420"));
	new.bind = None;
	assert_eq!(new.normalize().bind.as_deref(), Some("127.0.0.1:8420"));
}

#[test]
fn explicit_selection_or_all() {
	let names = |selected: Value| {
		Change {
			selected,
			revision: String::new(),
		}
		.names(&["lo".into(), "eth0".into()].into())
	};
	assert!(names(Value::Null).unwrap().is_empty());
	assert_eq!(names(json!(["lo", "eth0"])).unwrap(), ["eth0", "lo"]);
	for bad in [
		json!([]),
		json!(["lo", "lo"]),
		json!(["missing"]),
		json!("lo"),
		json!([null]),
	] {
		assert!(names(bad).is_err());
	}
	assert!(serde_json::from_value::<Change>(json!({"revision":"a"})).is_err());
}

#[tokio::test]
async fn fixed_bind_wins_and_conflicting_settings_fail_closed() {
	let cfg = Client {
		bind: Some("127.0.0.1:0".into()),
		web_interfaces: Some(vec![]),
		..Client::default()
	};
	assert!(Ui::prepare(&cfg, None).await.is_err());
	let ui = Ui::prepare(&cfg, cfg.bind.clone()).await.unwrap();
	assert!(ui.fixed);
	assert_eq!(ui.view(&Default::default())["selected"], json!(["lo"]));
}
