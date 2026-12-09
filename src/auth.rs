//! Touch ID (falls back to the login password) via LocalAuthentication.

use std::sync::Mutex;
use std::sync::mpsc;

use block2::RcBlock;
use objc2::runtime::Bool;
use objc2_foundation::{NSError, NSString};
use objc2_local_authentication::{LAContext, LAPolicy};

/// Blocks until the user authenticates or cancels. Call off the main thread.
pub fn authenticate(reason: &str) -> bool {
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(Some(tx));
    let reply = RcBlock::new(move |ok: Bool, _err: *mut NSError| {
        if let Some(tx) = tx.lock().unwrap().take() {
            let _ = tx.send(ok.as_bool());
        }
    });
    let ctx = unsafe { LAContext::new() };
    unsafe {
        ctx.evaluatePolicy_localizedReason_reply(
            LAPolicy::DeviceOwnerAuthentication,
            &NSString::from_str(reason),
            &reply,
        );
    }
    rx.recv().unwrap_or(false)
}
