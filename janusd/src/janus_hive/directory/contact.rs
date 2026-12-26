// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Remote, file::Identity};
use crate::janus_catalog::transport::contact::valid;
use std::{
	net::SocketAddr,
	sync::{LazyLock, RwLock},
};

static CONTACTS: LazyLock<RwLock<Identity>> = LazyLock::new(Default::default);

pub(super) fn known() -> Identity {
	CONTACTS.read().unwrap().clone()
}
pub(crate) fn local(addr: SocketAddr) -> Option<String> {
	if addr.ip().is_loopback() {
		return None;
	}
	let hosts = std::fs::read_to_string("/etc/hosts").ok()?;
	lookup(&hosts, addr)
}
fn lookup(hosts: &str, addr: SocketAddr) -> Option<String> {
	hosts.lines().find_map(|line| {
		let mut fields = line.split('#').next()?.split_whitespace();
		if fields.next()?.parse::<std::net::IpAddr>().ok()? != addr.ip() {
			return None;
		}
		fields.find(|n| valid(n)).map(str::to_owned)
	})
}
pub(crate) async fn observe(p: &Remote, name: &str) {
	if let Ok(d) = super::fetch(p).await
		&& d.name == name
		&& let Some(host) = d.contacts.get(name)
		&& valid(host)
	{
		CONTACTS.write().unwrap().insert(name.to_string(), host.clone());
	}
}
#[test]
fn only_publish_own_name() {
	let hosts = "192.0.2.9 other.example.org\n192.0.2.1 host.example.org host # ignore";
	assert_eq!(
		lookup(hosts, "192.0.2.1:8421".parse().unwrap()).as_deref(),
		Some("host.example.org")
	);
	assert!(lookup(hosts, "192.0.2.3:8421".parse().unwrap()).is_none());
}
