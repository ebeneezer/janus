// SPDX-License-Identifier: GPL-3.0-or-later
//! Run the existing client only for the lifetime of this activity.
use crate::{BoxError, window};
use android_activity::{AndroidApp, MainEvent, PollEvent};
#[path = "../../mobile/local.rs"]
mod local;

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
	let mut done = false;
	while !done {
		app.poll_events(None, |event| {
			done = matches!(event, PollEvent::Main(MainEvent::Destroy));
		});
	}
}

async fn start(app: &AndroidApp) -> Result<(), BoxError> {
	let path = app
		.internal_data_path()
		.ok_or("missing private directory")?
		.join("janusd.toml");
	let (host, token) = local::start(path, |web| {
		let web = crate::update::attach(web, app.clone());
		crate::photo::attach(web, app.clone())
	})
	.await?;
	window::open(app, host, token);
	Ok(())
}
