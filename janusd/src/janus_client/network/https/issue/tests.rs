// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[tokio::test]
async fn reject_plaintext_and_wrong_directory() {
	let error = register("http://127.0.0.1:1/dir").await.unwrap_err();
	assert!(error.to_string().contains("invalid HTTPS URL"));
	let credentials = r#"{"directory":"https://ca.invalid/dir"}"#;
	let Err(error) = restore("https://other.invalid/dir", credentials).await else {
		panic!()
	};
	assert_eq!(error.to_string(), "ACME account directory mismatch");
}
