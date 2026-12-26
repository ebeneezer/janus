// SPDX-License-Identifier: GPL-3.0-or-later
use objc2::{
	ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
	rc::{Allocated, Retained},
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString};
use objc2_ui_kit::{
	UIApplication, UIApplicationDelegate, UIScene, UISceneConnectionOptions, UISceneDelegate, UISceneSession, UIWindow,
	UIWindowScene, UIWindowSceneDelegate,
};
use std::cell::RefCell;

type State = RefCell<Option<Retained<UIWindow>>>;

define_class!(
	// SAFETY: UIKit creates separate app and scene delegates on its main thread.
	#[unsafe(super(NSObject))]
	#[thread_kind = MainThreadOnly]
	#[name = "JanusScene"]
	#[ivars = State]
	struct Delegate;

	impl Delegate {
		#[unsafe(method_id(init))]
		fn init(this: Allocated<Self>) -> Retained<Self> {
			let this = this.set_ivars(State::default());
			// SAFETY: NSObject's designated initializer, after setting all ivars.
			unsafe { msg_send![super(this), init] }
		}
	}

	// SAFETY: Standard NSObject behavior. Only the typed scene callback is overridden.
	unsafe impl NSObjectProtocol for Delegate {}
	unsafe impl UIApplicationDelegate for Delegate {}
	unsafe impl UIWindowSceneDelegate for Delegate {}
	unsafe impl UISceneDelegate for Delegate {
		#[unsafe(method(scene:willConnectToSession:options:))]
		fn connect(&self, scene: &UIScene, _: &UISceneSession, _: &UISceneConnectionOptions) {
			if let Some(scene) = scene.downcast_ref::<UIWindowScene>() {
				let window = UIWindow::initWithWindowScene(UIWindow::alloc(self.mtm()), scene);
				crate::view::open(&window);
				self.ivars().replace(Some(window));
			}
		}
	}
);

// SAFETY: The iOS example disables Rust's CLI entry point and exports exactly one main.
#[unsafe(export_name = "main")]
extern "C" fn launch() -> ! {
	let mtm = MainThreadMarker::new().expect("UIKit requires the main thread");
	let name = NSString::from_class(Delegate::class());
	UIApplication::main(None, Some(&name), mtm)
}
