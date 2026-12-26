// SPDX-License-Identifier: GPL-3.0-or-later
//! Same trust roots for public providers and locally trusted private ACME.
use super::{Duration, Result};
use http_body_util::{BodyExt, Full, Limited};
use hyper::{Request, Response, body::Bytes};
use instant_acme::{Account, AccountBuilder, BodyWrapper, BytesResponse, Error, HttpClient};
use std::{future::Future, pin::Pin, sync::Arc};
use tokio_rustls::{
	TlsConnector,
	rustls::{ClientConfig, RootCertStore, crypto::aws_lc_rs::default_provider},
};
mod exchange;

/// Use only HTTPS with per-request time and response size limits.
pub(super) fn builder() -> Result<AccountBuilder> {
	Ok(Account::builder_with_http(Box::new(Transport::new()?)))
}

/// Bounded HTTPS without redirects.
pub(super) struct Transport(TlsConnector);

impl Transport {
	/// Load the system trust store once per account or DNS challenge.
	pub(super) fn new() -> Result<Self> {
		let mut roots = RootCertStore::empty();
		roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
		let config = ClientConfig::builder_with_provider(default_provider().into())
			.with_safe_default_protocol_versions()?
			.with_root_certificates(roots)
			.with_no_client_auth();
		Ok(Self(TlsConnector::from(Arc::new(config))))
	}
}

impl HttpClient for Transport {
	fn request(
		&self,
		req: Request<BodyWrapper<Bytes>>,
	) -> Pin<Box<dyn Future<Output = std::result::Result<BytesResponse, Error>> + Send>> {
		let tls = self.0.clone();
		Box::pin(async move {
			let response = exchange::send(tls, req).await.map_err(Error::Other)?;
			// Reject numeric Retry-After values that could overflow ACME time calculations.
			if response
				.headers()
				.get("retry-after")
				.and_then(|v| v.to_str().ok())
				.and_then(|s| s.trim().parse::<u64>().ok())
				.is_some_and(|s| s > u32::MAX as u64)
			{
				return Err(Error::Str("invalid Retry-After"));
			}
			Ok(response.into())
		})
	}
}
