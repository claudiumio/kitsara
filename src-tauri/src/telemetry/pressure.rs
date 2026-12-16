//! macOS thermal pressure level: the system's own judgement of how thermally stressed it is.

use super::ThermalPressure;

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use std::sync::OnceLock;

    use super::ThermalPressure;

    const NOTIFY_STATUS_OK: u32 = 0;
    const FALLBACK_NAME: &str = "com.apple.system.thermalpressurelevel";

    #[link(name = "System")]
    unsafe extern "C" {
        fn notify_register_check(name: *const c_char, out_token: *mut c_int) -> u32;
        fn notify_get_state(token: c_int, state: *mut u64) -> u32;
        fn notify_cancel(token: c_int) -> u32;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }

    fn rtld_default() -> *mut c_void {
        -2isize as *mut c_void
    }

    /// Resolves `kOSThermalNotificationPressureLevelName` from the loaded system libraries.
    fn notification_name() -> &'static CStr {
        static NAME: OnceLock<CString> = OnceLock::new();
        NAME.get_or_init(|| {
            let found = unsafe {
                let symbol = dlsym(
                    rtld_default(),
                    c"kOSThermalNotificationPressureLevelName".as_ptr(),
                );
                if symbol.is_null() {
                    None
                } else {
                    let name_ptr = *(symbol as *const *const c_char);
                    (!name_ptr.is_null())
                        .then(|| CStr::from_ptr(name_ptr).to_str().ok().map(str::to_owned))
                        .flatten()
                }
            };
            CString::new(found.unwrap_or_else(|| FALLBACK_NAME.to_string()))
                .unwrap_or_else(|_| CString::new(FALLBACK_NAME).unwrap())
        })
    }

    pub struct PressureReader {
        token: Option<c_int>,
    }

    impl PressureReader {
        pub fn new() -> Self {
            let name = notification_name();
            let mut token: c_int = 0;
            let status = unsafe { notify_register_check(name.as_ptr(), &mut token) };
            Self {
                token: (status == NOTIFY_STATUS_OK).then_some(token),
            }
        }

        pub fn read(&self) -> ThermalPressure {
            let Some(token) = self.token else {
                return ThermalPressure::Unknown;
            };
            let mut state: u64 = 0;
            let status = unsafe { notify_get_state(token, &mut state) };
            if status != NOTIFY_STATUS_OK {
                return ThermalPressure::Unknown;
            }
            ThermalPressure::from_level(state as i64)
        }
    }

    impl Drop for PressureReader {
        fn drop(&mut self) {
            if let Some(token) = self.token {
                unsafe {
                    notify_cancel(token);
                }
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::ThermalPressure;

    pub struct PressureReader;

    impl PressureReader {
        pub fn new() -> Self {
            Self
        }

        pub fn read(&self) -> ThermalPressure {
            ThermalPressure::Unknown
        }
    }
}

pub use imp::PressureReader;
