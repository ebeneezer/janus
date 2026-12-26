// SPDX-License-Identifier: GPL-3.0-or-later
use objc2::{MainThreadOnly, extern_class, msg_send, rc::Retained, runtime::AnyObject};
use objc2_foundation::{NSObject, NSRect, NSURL, ns_string};
use objc2_ui_kit::{UIResponder, UIView, UIViewController, UIWindow};
use objc2_web_kit::{WKWebViewConfiguration, WKWebsiteDataStore};

// objc2-web-kit 0.3 exposes WKWebView only for AppKit.
// SAFETY: On iOS WKWebView is a main-thread UIView subclass.
extern_class!(
	#[unsafe(super(UIView, UIResponder, NSObject))]
	#[thread_kind = MainThreadOnly]
	struct WKWebView;
);

pub(super) fn open(window: &UIWindow) {
	let mtm = window.mtm();
	let root = UIViewController::new(mtm);
	// SAFETY: Construct a fresh view on the main thread using the iOS WebKit selectors.
	let web: Retained<WKWebView> = unsafe {
		let cfg = WKWebViewConfiguration::new(mtm);
		cfg.setWebsiteDataStore(&WKWebsiteDataStore::nonPersistentDataStore(mtm));
		msg_send![WKWebView::alloc(mtm), initWithFrame: NSRect::default(), configuration: &*cfg]
	};
	root.setView(Some(&web));
	window.setRootViewController(Some(&root));
	window.makeKeyAndVisible();
	// SAFETY: The request or static error page is retained by WebKit during navigation.
	let _: Option<Retained<AnyObject>> = unsafe {
		if let Some(req) = crate::startup::request() {
			msg_send![&*web, loadRequest: &*req]
		} else {
			let page = ns_string!("<h1>Janus could not start.</h1><p>Check private storage and reopen the app.</p>");
			msg_send![&*web, loadHTMLString: page, baseURL: None::<&NSURL>]
		}
	};
}
