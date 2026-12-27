// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::{Extension, body::Body, http::Request, routing::get};
use tower::ServiceExt;

#[tokio::test]
async fn all_routes_require_a_session() {
	let auth = Sessions::new(&file::Client::default()).unwrap();
	let host = "127.0.0.1:8420";
	let link = Link {
		local: host.parse().unwrap(),
		peer: "127.0.0.1".parse().unwrap(),
		reach: crate::janus_client::network::Reach::Local,
	};
	let base = Router::new().route("/api/client/interfaces", get(async || "ok"));
	let app = guard::attach(base, auth.clone()).layer(Extension(link));
	let send = |method: &str, path: &str, origin: &str, cookie: &str| {
		let req = Request::builder()
			.method(method)
			.uri(path)
			.header("host", host)
			.header("origin", origin)
			.header("cookie", cookie)
			.body(Body::from("code"))
			.unwrap();
		app.clone().oneshot(req)
	};
	let origin = "https://127.0.0.1:8420";
	let url = "/api/client/interfaces";
	let pair = || send("POST", PATH, origin, "");
	let status = |origin: &str, cookie: &str| send("GET", url, origin, cookie);
	assert_eq!(status(origin, "").await.unwrap().status(), 401);
	*auth.ticket.lock().unwrap() = Some((
		Instant::now() - std::time::Duration::from_secs(121),
		"code".into(),
		false,
	));
	assert_eq!(pair().await.unwrap().status(), 401);
	*auth.ticket.lock().unwrap() = Some((Instant::now(), "code".into(), false));
	assert_eq!(send("POST", PATH, "http://bad", "").await.unwrap().status(), 403);
	let r = pair().await.unwrap();
	assert_eq!(r.status(), 204);
	let cookie = r.headers()["set-cookie"].to_str().unwrap().split(';').next().unwrap();
	assert_eq!(pair().await.unwrap().status(), 401);
	assert_eq!(status(origin, cookie).await.unwrap().status(), 200);
	assert_eq!(status("http://bad", cookie).await.unwrap().status(), 403);
	assert_eq!(status(origin, &format!("{cookie}a")).await.unwrap().status(), 401);
}
