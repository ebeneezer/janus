// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The issuer alone holds signing material. Replicas keep a permanent public pin.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(untagged, deny_unknown_fields)]
pub(crate) enum WebCa {
	Issuer {
		root: String,
		key: String,
		confirmed: BTreeSet<String>,
	},
	Replica {
		pin: String,
	},
}
