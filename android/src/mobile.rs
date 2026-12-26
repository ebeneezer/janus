// SPDX-License-Identifier: GPL-3.0-or-later
//! Run the existing client only for the lifetime of this activity.
use crate::{BoxError, Telemetry, janus_client::file, janus_hive, session, window};
use android_activity::AndroidApp;
use axum::body::Bytes;

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
	let Ok(runtime) = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
	else {
		return;
	};
	if runtime.block_on(start(&app)).is_err() {
		window::failure(&app);
	}
	crate::network::poll(&app);
	session::stop();
}

async fn start(app: &AndroidApp) -> Result<(), BoxError> {
	let path = app
		.internal_data_path()
		.ok_or("missing private directory")?
		.join("janusd.toml");
	if file::CONFIG.get_or_init(|| path.clone()) != &path {
		return Err("private directory changed".into());
	}
	let stats = Telemetry::new(true);
	let client = janus_hive::client(stats.clone(), file::load()?).await?;
	let owner = app.clone();
	let web = janusd::janus_http::web::mount_named(
		stats.attach(client),
		Bytes::from_static(include_bytes!(concat!(env!("OUT_DIR"), "/index"))),
		Bytes::from_static(include_bytes!(concat!(env!("OUT_DIR"), "/icon"))),
		move || Some(crate::device::read(&owner)),
	);
	let web = crate::update::attach(web, app.clone());
	let web = crate::photo::attach(web, app.clone());
	session::start(app, web)?;
	Ok(())
}
