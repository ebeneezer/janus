// SPDX-License-Identifier: GPL-3.0-or-later
//! Run the existing client only for the lifetime of this activity.
use crate::{BoxError, Telemetry, janus_client::file, janus_hive, session, window};
use android_activity::{AndroidApp, MainEvent, PollEvent};
use axum::body::Bytes;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use tokio::net::TcpListener;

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
	if file::CONFIG.get_or_init(|| path.clone()) != &path {
		return Err("private directory changed".into());
	}
	let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
	let host = listener.local_addr()?.to_string();
	let mut random = [0u8; 32];
	aws_lc_rs::rand::fill(&mut random).map_err(|_| "random source unavailable")?;
	let token = URL_SAFE_NO_PAD.encode(random);
	let stats = Telemetry::new(true);
	let client = janus_hive::client(stats.clone(), file::load()?).await?;
	let web = janusd::janus_http::web::mount(
		stats.attach(client),
		Bytes::from_static(include_bytes!(concat!(env!("OUT_DIR"), "/index"))),
		Bytes::from_static(include_bytes!(concat!(env!("OUT_DIR"), "/icon"))),
	);
	let web = crate::update::attach(web, app.clone());
	let web = crate::photo::attach(web, app.clone());
	let web = session::protect(web, host.clone(), token.clone());
	tokio::spawn(async move {
		if axum::serve(listener, web).await.is_err() {
			eprintln!("Local UI stopped");
		}
	});
	window::open(app, host, token);
	Ok(())
}
