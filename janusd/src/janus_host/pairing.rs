// SPDX-License-Identifier: GPL-3.0-or-later
use super::disk::File;
use crate::{
	BoxError,
	janus_catalog::{devices, secret, tls},
};
use serde::{Deserialize, Serialize};
use std::{io::Read, net::SocketAddr};
use toml_edit::{DocumentMut, value};
mod accept;
mod card;
mod link;
pub(crate) use link::{attach, receive, resume};
mod issue;
type Result<T> = std::result::Result<T, BoxError>;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
struct Card {
	name: String,
	address: SocketAddr,
	ca: String,
	certificate: String,
}

pub(crate) async fn command() -> Option<Result<()>> {
	let args = std::env::args().skip(1).collect::<Vec<_>>();
	let [op] = args.as_slice() else { return None };
	match op.as_str() {
		#[cfg(all(
			target_os = "linux",
			target_arch = "x86_64",
			any(target_env = "gnu", target_env = "musl")
		))]
		"--release-target" => {
			println!("{}", crate::janus_release::platform::ABI);
			Some(Ok(()))
		}
		#[cfg(all(
			target_os = "linux",
			target_arch = "x86_64",
			any(target_env = "gnu", target_env = "musl")
		))]
		"--update" => Some(crate::janus_release::update::run().await),
		"--server-card" => Some(issue::export()),
		"--accept-server" => Some(accept::import()),
		_ => None,
	}
}

fn save(file: &File, doc: DocumentMut) -> Result<()> {
	let text = doc.to_string();
	let next = crate::configuration::Server::parse(&text)?;
	devices::load(&next, None)?;
	tls::server(&next.members, false)?;
	for name in next.replicas.keys() {
		tls::outbound(&next, name)?;
	}
	file.replace(&file.raw, &text)?;
	Ok(())
}
