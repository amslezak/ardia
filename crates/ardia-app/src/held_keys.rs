#[cfg(target_os = "macos")]
mod mac {
    use std::cell::RefCell;
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2::rc::{Retained, Weak};
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_app_kit::{NSEvent, NSEventType};

    thread_local! {
        static PRESSED_IN: RefCell<Option<Weak<AnyObject>>> = const { RefCell::new(None) };
        static MONITOR: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
    }

    fn still_open(window: &AnyObject) -> bool {
        unsafe {
            let visible: bool = msg_send![window, isVisible];
            let miniaturized: bool = msg_send![window, isMiniaturized];
            visible || miniaturized
        }
    }

    fn outlived_its_window(event: &NSEvent) -> bool {
        let window: Option<Retained<AnyObject>> = unsafe { msg_send![event, window] };
        if !event.isARepeat() {
            PRESSED_IN.set(window.as_ref().map(Weak::from_retained));
            return false;
        }
        let Some(pressed_in) = PRESSED_IN.with_borrow(Clone::clone) else {
            return false;
        };
        let Some(pressed_in) = pressed_in.load() else {
            return true;
        };
        let same_window = window.is_some_and(|window| std::ptr::eq(&*window, &*pressed_in));
        !same_window && !still_open(&pressed_in)
    }

    pub fn install() {
        if objc2_foundation::MainThreadMarker::new().is_none()
            || MONITOR.with_borrow(Option::is_some)
        {
            return;
        }
        let handler = RcBlock::new(|event: NonNull<NSEvent>| -> *mut NSEvent {
            if outlived_its_window(unsafe { event.as_ref() }) {
                std::ptr::null_mut()
            } else {
                event.as_ptr()
            }
        });
        let mask: u64 = 1 << NSEventType::KeyDown.0;
        MONITOR.set(unsafe {
            msg_send![class!(NSEvent), addLocalMonitorForEventsMatchingMask: mask, handler: &*handler]
        });
    }
}

pub fn install() {
    #[cfg(target_os = "macos")]
    mac::install();
}
