// SPDX-License-Identifier: GPL-3.0-or-later
use std::collections::BTreeMap;

type Identity = BTreeMap<String, String>;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[path = "identity.rs"]
mod identity;

#[path = "tls.rs"]
mod tls;

#[test]
fn webview_only() {
	let xml = include_str!("../res/xml/network.xml");
	assert!(!xml.contains("cleartextTrafficPermitted=\"true\""));
	let mobile = include_str!("mobile.rs");
	assert!(!mobile.contains("TcpListener"));
	assert!(include_str!("window/view.rs").contains("setBlockNetworkLoads\"), true"));
	let page = include_str!("window/load.rs");
	assert!(page.contains("loadDataWithBaseURL"));
	assert!(!page.contains("loadUrl"));
	assert!(include_str!("../../web/src/mobilePort.ts").contains(crate::session::ORIGIN));
}
