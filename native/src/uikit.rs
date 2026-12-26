//! What UIKit knows of the screen and winit does not say.

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use objc2_core_foundation::CGRect;
use objc2_foundation::{NSNotification, NSNotificationCenter, NSString};

/// Whether the system draws dark, by the screen's traits and not
/// `currentTraitCollection`, which outside a draw is whatever UIKit last set
/// up for one.
pub fn dark() -> Option<bool> {
    // SAFETY: UIKit's own getters, asked on the main thread, where the
    // window is; each may answer nil, and is asked nothing if it does.
    unsafe {
        let screen: *mut AnyObject = msg_send![class!(UIScreen), mainScreen];
        let screen = screen.as_ref()?;
        let traits: *mut AnyObject = msg_send![screen, traitCollection];
        let style: isize = msg_send![traits.as_ref()?, userInterfaceStyle];
        // UIUserInterfaceStyle: unspecified 0, light 1, dark 2.
        (style != 0).then_some(style == 2)
    }
}

/// Whether Reduce Motion is on.
pub fn still() -> Option<bool> {
    #[link(name = "UIKit", kind = "framework")]
    unsafe extern "C" {
        fn UIAccessibilityIsReduceMotionEnabled() -> bool;
    }
    // SAFETY: a function of no arguments that reads a setting, called on the
    // main thread.
    Some(unsafe { UIAccessibilityIsReduceMotionEnabled() })
}

/// Hear the keyboard's frame change, and the app come back to the front,
/// when the system may have gone dark or Settings been changed.
pub fn observe() {
    // UIKit's names are strings whose value is their own name.
    let key = NSString::from_str("UIKeyboardFrameEndUserInfoKey");
    on("UIKeyboardWillChangeFrameNotification", move |n| {
        let Some(frame) = n.userInfo().and_then(|i| i.objectForKey(&key)) else {
            return;
        };
        let frame: &AnyObject = &frame;
        // SAFETY: the key's value is an NSValue of a rect.
        let rect: CGRect = unsafe { msg_send![frame, CGRectValue] };
        crate::host::keyboard_moved(rect.origin.y);
    });
    for name in [
        "UIApplicationDidBecomeActiveNotification",
        "UIAccessibilityReduceMotionStatusDidChangeNotification",
    ] {
        on(name, |_| crate::host::changed());
    }
}

/// Call `f` on each notification called `name`, for the life of the app.
fn on(name: &str, f: impl Fn(&NSNotification) + 'static) {
    // SAFETY: the centre calls with a notification it holds.
    let block = RcBlock::new(move |n: NonNull<NSNotification>| f(unsafe { n.as_ref() }));
    // SAFETY: with no queue the block runs on the thread that posts, which
    // for UIKit's is the main one, where it was made.
    let token = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(&NSString::from_str(name)),
            None,
            None,
            &block,
        )
    };
    std::mem::forget(token);
}
