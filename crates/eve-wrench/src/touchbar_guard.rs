// Works around a crash when a window closes while macOS has a Touch Bar (real
// or mirrored). AccessKit's SubclassingAdapter, which GPUI uses, swaps the
// class of the window's content view and restores it on close. That wipes the
// KVO registration AppKit's Touch Bar finder made on the view in between, so
// its later `-[_NSTouchBarFinderObservation invalidate]` throws and aborts the
// app. The observation is going away anyway, so the exception is caught here.
//
// Remove this once gpui-kit ships a GPUI with the actual fix:
// https://github.com/zed-industries/zed/pull/65186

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
