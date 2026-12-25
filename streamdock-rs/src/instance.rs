//! Single-instance enforcement using a session-scoped Windows named mutex.
//!
//! Ensures launching StreamDock a second time brings the existing window to
//! the foreground instead of opening a competing SQLite/WebView2 session, and
//! coordinates cleanly with Inno Setup (`AppMutex`) during silent updates.

pub const SINGLE_INSTANCE_MUTEX_NAME: &str = r"Local\StreamDock_SingleInstance";
pub const MAIN_WINDOW_TITLE: &str = "StreamDock";

pub struct SingleInstanceGuard {
    #[cfg(target_os = "windows")]
    handle: *mut core::ffi::c_void,
}

#[cfg(target_os = "windows")]
unsafe impl Send for SingleInstanceGuard {}

impl SingleInstanceGuard {
    pub fn acquire_default() -> Result<Option<Self>, String> {
        Self::acquire_named(SINGLE_INSTANCE_MUTEX_NAME)
    }

    pub fn acquire_named(name: &str) -> Result<Option<Self>, String> {
        win_impl::acquire_named(name)
    }

    pub fn empty() -> Self {
        Self {
            #[cfg(target_os = "windows")]
            handle: core::ptr::null_mut(),
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        win_impl::close_handle(&mut self.handle);
    }
}

pub fn focus_existing_instance() {
    win_impl::focus_window_by_title(MAIN_WINDOW_TITLE);
}

#[cfg(target_os = "windows")]
mod win_impl {
    use core::ffi::c_void;
    use std::ptr;

    use super::SingleInstanceGuard;

    const ERROR_ALREADY_EXISTS: u32 = 183;
    const SW_SHOW: i32 = 5;
    const SW_RESTORE: i32 = 9;

    type Handle = *mut c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(
            lp_mutex_attributes: *const c_void,
            b_initial_owner: i32,
            lp_name: *const u16,
        ) -> Handle;
        fn GetLastError() -> u32;
        fn CloseHandle(h_object: Handle) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> Handle;
        fn IsIconic(hwnd: Handle) -> i32;
        fn ShowWindow(hwnd: Handle, n_cmd_show: i32) -> i32;
        fn SetForegroundWindow(hwnd: Handle) -> i32;
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub(super) fn acquire_named(name: &str) -> Result<Option<SingleInstanceGuard>, String> {
        let wide = to_wide_null(name);
        let handle = unsafe { CreateMutexW(ptr::null(), 0, wide.as_ptr()) };
        if handle.is_null() {
            let err = unsafe { GetLastError() };
            return Err(format!("CreateMutexW failed with Win32 error {err}"));
        }

        let last_err = unsafe { GetLastError() };
        if last_err == ERROR_ALREADY_EXISTS {
            unsafe {
                CloseHandle(handle);
            }
            return Ok(None);
        }

        Ok(Some(SingleInstanceGuard { handle }))
    }

    pub(super) fn close_handle(handle: &mut Handle) {
        if !handle.is_null() {
            unsafe {
                CloseHandle(*handle);
            }
            *handle = ptr::null_mut();
        }
    }

    pub(super) fn focus_window_by_title(title: &str) {
        let wide = to_wide_null(title);
        let hwnd = unsafe { FindWindowW(ptr::null(), wide.as_ptr()) };
        if hwnd.is_null() {
            return;
        }
        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            } else {
                ShowWindow(hwnd, SW_SHOW);
            }
            SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod win_impl {
    use super::SingleInstanceGuard;

    pub(super) fn acquire_named(_name: &str) -> Result<Option<SingleInstanceGuard>, String> {
        Ok(Some(SingleInstanceGuard {}))
    }

    pub(super) fn focus_window_by_title(_title: &str) {}
}

#[cfg(test)]
mod tests {
    use super::SingleInstanceGuard;

    #[test]
    fn single_instance_mutex_blocks_duplicate_until_dropped() {
        let name = format!("Local\\StreamDock_Test_{}", uuid::Uuid::new_v4());
        let first = SingleInstanceGuard::acquire_named(&name)
            .expect("first acquire")
            .expect("primary instance");
        let second = SingleInstanceGuard::acquire_named(&name).expect("second acquire");
        assert!(second.is_none());
        drop(first);
        let third = SingleInstanceGuard::acquire_named(&name)
            .expect("third acquire after drop")
            .expect("re-acquired after drop");
        drop(third);
    }
}
