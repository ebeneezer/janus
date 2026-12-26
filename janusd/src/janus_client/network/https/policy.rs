// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[cfg(test)]
mod tests;
mod validate;

#[derive(Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Mode {
	#[default]
	Automatic,
	Hive,
	LetsEncrypt,
	Custom,
	Tailscale,
	Existing,
}

#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Settings {
	pub mode: Mode,
	pub host: String,
	pub directory: String,
	pub fullchain: String,
	pub privkey: String,
	pub zone: String,
	pub token: String,
	pub terms: bool,
}
#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Record {
	pub root: String,
	pub names: Vec<String>,
	pub account: String,
	pub directory: String,
	pub provider: String,
	pub renew: i64,
	pub check: i64,
	pub issuer: String,
}
impl Settings {
	pub(super) fn from(cfg: &file::Client) -> Self {
		if let Some(s) = &cfg.web_tls {
			return s.clone();
		}
		if let Some(a) = &cfg.acme {
			return Self {
				mode: Mode::Existing,
				host: a.host.clone(),
				fullchain: a.fullchain.display().to_string(),
				privkey: a.privkey.display().to_string(),
				..Self::default()
			};
		}
		Self::default()
	}
	pub(super) fn ca(&self) -> &str {
		if self.mode == Mode::Custom {
			&self.directory
		} else {
			"https://acme-v02.api.letsencrypt.org/directory"
		}
	}
	pub(super) fn files(&self) -> acme::Source {
		acme::Source {
			host: self.host.clone(),
			fullchain: self.fullchain.clone().into(),
			privkey: self.privkey.clone().into(),
		}
	}
	pub(super) fn revision(&self) -> String {
		use aws_lc_rs::digest::{SHA256, digest};
		use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
		URL_SAFE_NO_PAD.encode(digest(&SHA256, &serde_json::to_vec(self).expect("serializable settings")).as_ref())
	}
}
