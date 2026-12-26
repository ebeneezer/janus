// SPDX-License-Identifier: GPL-3.0-or-later
//! Each delivery completes on the WebView thread before posting another.
use super::*;
use jni::{JValue::Object, jni_sig, jni_str};
use std::sync::Arc;
pub(super) struct Port(pub(super) Handle);

pub(super) async fn run(app: AndroidApp, port: Port, mut replies: mpsc::Receiver<String>) {
	let port = Arc::new(port);
	while let Some(data) = replies.recv().await {
		let (tx, rx) = tokio::sync::oneshot::channel();
		let output = port.clone();
		window::post(&app, move |e, _| {
			let text = e.new_string(data)?;
			let message = e.new_object(
				jni_str!("android/webkit/WebMessage"),
				jni_sig!("(Ljava/lang/String;)V"),
				&[Object(&text)],
			)?;
			e.call_method(
				&output.0,
				jni_str!("postMessage"),
				jni_sig!("(Landroid/webkit/WebMessage;)V"),
				&[Object(&message)],
			)?;
			let _ = tx.send(());
			Ok(())
		});
		if rx.await.is_err() {
			break;
		}
	}
	window::post(&app, move |e, _| {
		e.call_method(&port.0, jni_str!("close"), jni_sig!("()V"), &[])?;
		Ok(())
	});
}
