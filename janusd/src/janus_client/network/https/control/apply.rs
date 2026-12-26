// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Change {
	revision: String,
	settings: Settings,
}

pub(super) fn error(msg: &'static str) -> (StatusCode, Json<Value>) {
	(StatusCode::BAD_REQUEST, Json(json!({"error":msg})))
}
pub(super) fn public(mut s: Settings) -> Value {
	let revision = s.revision();
	let has_token = !s.token.is_empty();
	s.token.clear();
	let mut result = json!({"revision":revision,"settings":s,"has_token":has_token});
	result["settings"].as_object_mut().unwrap().remove("token");
	result
}

pub(super) async fn save(State(c): State<Control>, Json(change): Json<Change>) -> Response {
	let old = file::load().map_err(|_| error("Cannot load settings."))?;
	let before = Settings::from(&old);
	if before.revision() != change.revision {
		return Err((
			StatusCode::CONFLICT,
			Json(json!({"error":"HTTPS settings changed. Refresh first."})),
		));
	}
	let mut s = change.settings;
	if s.mode == Mode::Automatic && matches!(before.mode, Mode::Custom | Mode::LetsEncrypt | Mode::Existing) {
		s = Settings {
			mode: Mode::Automatic,
			..before.clone()
		};
	} else if matches!(s.mode, Mode::Hive | Mode::Automatic | Mode::Tailscale) {
		s = Settings {
			mode: s.mode,
			..Default::default()
		};
	} else if s.mode == Mode::Existing {
		s.zone.clear();
		s.token.clear();
	} else if s.token.is_empty() && !s.zone.is_empty() && s.zone == before.zone {
		s.token = before.token.clone();
	}
	s.validate().map_err(error)?;
	let mut next = old.clone();
	if s.mode == Mode::Existing {
		next.https = None;
		next.acme = Some(s.files());
	} else if before.mode == Mode::Existing {
		next.acme = Some(before.files());
	}
	next.web_tls = Some(s);
	file::store(&old, &next).map_err(|_| error("Cannot save HTTPS settings. Refresh first."))?;
	c.wake.notify_one();
	let mut data = show(State(c)).await?;
	data.0["status"] = json!("Checking certificate. Refresh for the result.");
	Ok(data)
}
