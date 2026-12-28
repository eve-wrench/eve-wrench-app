// Works around a platform crash on macOS 26/27: when a window is torn down,
// AppKit's display-cycle flush runs `-[_NSTouchBarFinderObservation
// invalidate]`, which removes a KVO observer for the key path
// "nextResponder" that is no longer registered — the uncaught NSException
// aborts the whole process. A known issue in the UI stack
// (longbridge/gpui-kit#3192); winit fixed it by wrapping the private method
// in an exception catcher (storytold/winit#71) — the observation is being
// torn down anyway, so swallowing the exception is safe.
// Same here: at startup the IMP is replaced with an @try/@catch wrapper.

use objc2::exception::catch;
use objc2::ffi::{class_getInstanceMethod, method_getImplementation, method_setImplementation};
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::sel;
use std::panic::AssertUnwindSafe;
use std::sync::OnceLock;

type InvalidateImp = unsafe extern "C-unwind" fn(*mut AnyObject, Sel);

static ORIGINAL: OnceLock<InvalidateImp> = OnceLock::new();

unsafe extern "C-unwind" fn catching_invalidate(this: *mut AnyObject, sel: Sel) {
    let Some(&original) = ORIGINAL.get() else {
        // The swizzle hasn't landed yet — the method can't exist without it
        return;
    };
    if let Err(exception) = catch(AssertUnwindSafe(|| unsafe { original(this, sel) })) {
        log::warn!("suppressed Touch Bar finder exception during window teardown: {exception:?}");
    }
}

/// Replace `-invalidate` on the private Touch Bar class when it exists on
/// this OS; a silent no-op on macOS versions without it.
pub fn install() {
    unsafe {
        let Some(class) = AnyClass::get(c"_NSTouchBarFinderObservation") else {
            return;
        };
        let method = class_getInstanceMethod(class, sel!(invalidate));
        if method.is_null() {
            return;
        }
        let Some(original) = method_getImplementation(method) else {
            return;
        };
        let original: InvalidateImp = std::mem::transmute(original);
        if ORIGINAL.set(original).is_err() {
            return; // already installed
        }
        let catcher: Imp = std::mem::transmute(catching_invalidate as *const ());
        method_setImplementation(method, catcher);
        log::info!("Touch Bar finder exception guard installed");
    }
}
