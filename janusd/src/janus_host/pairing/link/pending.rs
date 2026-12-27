// SPDX-License-Identifier: GPL-3.0-or-later
//! A prepared card confers no rights. Only a verified commit can activate it.
use super::*;
mod recovery;
pub(super) use recovery::receipt;
pub(crate) use recovery::resume;

#[derive(Serialize, Deserialize, PartialEq)]
pub(super) struct Intent {
	actor: String,
	peer: Card,
	expires: i64,
}

impl Intent {
	pub(super) async fn stage(file: &File, actor: String, own: &Card, peer: Card) -> Result<Self> {
		let intent = Self {
			actor,
			peer,
			expires: chrono::Utc::now().timestamp() + 600,
		};
		let mut doc = file.raw.parse::<DocumentMut>()?;
		doc["outbound_cert"] = value(&own.certificate);
		doc["pairing"] = value(serde_json::to_string(&intent)?);
		config::install(file, doc).await?;
		Ok(intent)
	}

	pub(super) async fn finish(&self, ack: bool) -> Result<()> {
		let f = File::load()?;
		if f
			.cfg
			.pairing
			.as_deref()
			.map(serde_json::from_str::<Self>)
			.transpose()?
			.as_ref()
			!= Some(self)
		{
			return Err("pairing superseded".into());
		}
		let own = issue::card(&f.cfg)?;
		if self.expires < chrono::Utc::now().timestamp() || authorize(&f.cfg, &self.actor).is_err() {
			let mut doc = f.raw.parse::<DocumentMut>()?;
			doc.remove("pairing");
			config::install(&f, doc).await?;
			return Err("expired pairing".into());
		}
		if !ack {
			recovery::verify(&own, &self.peer).await?;
		}
		config::install(&f, config::document(&f, &own, &self.peer)?).await
	}
}
