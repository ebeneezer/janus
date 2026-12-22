// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Bytes, Code, packet::Public};
use std::{fs, path::PathBuf, sync::Mutex};

pub(super) struct Store {
	key: Public,
	dir: PathBuf,
	data: Mutex<Option<(u64, Bytes)>>,
}
impl Store {
	pub fn load(dir: PathBuf) -> Result<Self, super::super::BoxError> {
		let key = Public::load(&super::super::janus_catalog::credential("release.der")?)?;
		let data = fs::read(dir.join("latest.janus"))
			.ok()
			.and_then(|bytes| key.verify(&bytes).map(|version| (version, Bytes::from(bytes))));
		Ok(Self {
			key,
			dir,
			data: Mutex::new(data),
		})
	}
	pub fn read(&self) -> Option<(u64, Bytes)> {
		self.data.lock().ok()?.clone()
	}
	pub fn save(&self, bytes: Bytes) -> Code {
		let Some(version) = self.key.verify(&bytes) else {
			return Code::UNPROCESSABLE_ENTITY;
		};
		let Ok(mut data) = self.data.lock() else {
			return Code::INTERNAL_SERVER_ERROR;
		};
		if data.as_ref().is_some_and(|(v, _)| *v >= version) {
			return Code::CONFLICT;
		}
		let tmp = self.dir.join("incoming.tmp");
		if fs::write(&tmp, &bytes)
			.and_then(|_| fs::rename(tmp, self.dir.join("latest.janus")))
			.is_err()
		{
			return Code::INTERNAL_SERVER_ERROR;
		}
		*data = Some((version, bytes));
		Code::CREATED
	}
}
