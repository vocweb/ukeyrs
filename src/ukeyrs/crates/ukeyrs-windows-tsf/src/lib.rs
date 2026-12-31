//! COM の境界で OS の呼び出し規約を維持します。
//! Giữ quy ước gọi của Windows tại biên COM.

#[cfg(any(windows, test))]
mod config_sync;

#[cfg(windows)]
mod dll {
    use crate::config_sync::Bridge;
    use std::{
        ffi::c_void,
        panic::{AssertUnwindSafe, catch_unwind},
        ptr,
    };
    use ukeyrs_config::ConfigPaths;
    use unikey_ffi::UnikeyConfig;

    unsafe extern "system" {
        fn bridge_class_object(
            class: *const c_void,
            iid: *const c_void,
            result: *mut *mut c_void,
        ) -> i32;
        fn bridge_can_unload() -> i32;
        fn bridge_register() -> i32;
        fn bridge_unregister() -> i32;
    }
    #[unsafe(no_mangle)]
    unsafe extern "system" fn DllGetClassObject(
        class: *const c_void,
        iid: *const c_void,
        result: *mut *mut c_void,
    ) -> i32 {
        if class.is_null() || iid.is_null() || result.is_null() {
            return 0x80004003u32 as i32;
        }
        unsafe { bridge_class_object(class, iid, result) }
    }
    #[unsafe(no_mangle)]
    extern "system" fn DllCanUnloadNow() -> i32 {
        unsafe { bridge_can_unload() }
    }
    #[unsafe(no_mangle)]
    extern "system" fn DllRegisterServer() -> i32 {
        unsafe { bridge_register() }
    }
    #[unsafe(no_mangle)]
    extern "system" fn DllUnregisterServer() -> i32 {
        unsafe { bridge_unregister() }
    }

    #[unsafe(no_mangle)]
    extern "C" fn bridge_open(app_container: bool) -> *mut Bridge {
        catch_unwind(|| {
            let bridge = if app_container {
                Bridge::isolated()
            } else {
                ConfigPaths::resolve().ok().and_then(Bridge::open)
            };
            bridge.map_or(ptr::null_mut(), |b| Box::into_raw(Box::new(b)))
        })
        .unwrap_or(ptr::null_mut())
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn bridge_apply_input(handle: *mut Bridge, word: u32) -> bool {
        catch_unwind(AssertUnwindSafe(|| {
            unsafe { handle.as_ref() }.is_some_and(|b| b.apply_input(word).is_some())
        }))
        .unwrap_or(false)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn bridge_close(handle: *mut Bridge) {
        if !handle.is_null() {
            let _ = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(handle)) }));
        }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn bridge_focus(handle: *mut Bridge, focused: bool) {
        // ワーカーの JoinHandle は操作せず、パニックを ABI の内側に閉じ込める。
        // Không thao tác JoinHandle của luồng nền, giữ panic trong biên ABI.
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if let Some(b) = unsafe { handle.as_ref() } {
                b.focus(focused)
            }
        }));
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn bridge_toggle(handle: *mut Bridge) -> bool {
        catch_unwind(AssertUnwindSafe(|| {
            unsafe { handle.as_ref() }.is_some_and(Bridge::toggle)
        }))
        .unwrap_or(false)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn bridge_snapshot(
        handle: *mut Bridge,
        config: *mut UnikeyConfig,
        mods: *mut u32,
        vk: *mut u32,
    ) -> bool {
        if config.is_null() || mods.is_null() || vk.is_null() {
            return false;
        }
        catch_unwind(AssertUnwindSafe(|| {
            let Some((settings, m, key)) = unsafe { handle.as_ref() }.and_then(Bridge::snapshot)
            else {
                return false;
            };
            unsafe {
                config.write(settings);
                mods.write(m);
                vk.write(key);
            }
            true
        }))
        .unwrap_or(false)
    }
}
