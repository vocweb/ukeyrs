//! レジストリを変更せずに DLL の寿命と COM ファクトリを検証します。
//! Kiểm tra vòng đời DLL và class factory mà không thay đổi registry.

#[cfg(not(windows))]
fn main() {
    panic!("Windows MSVC required");
}

#[cfg(windows)]
fn main() {
    use std::ffi::{c_char, c_void};
    use std::os::windows::ffi::OsStrExt;
    type Ptr = *mut c_void;
    type Factory = unsafe extern "system" fn(*const u128, *const u128, *mut Ptr) -> i32;
    type Create = unsafe extern "system" fn(Ptr, Ptr, *const u128, *mut Ptr) -> i32;
    type Release = unsafe extern "system" fn(Ptr) -> u32;
    type CanUnload = unsafe extern "system" fn() -> i32;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(path: *const u16) -> Ptr;
        fn GetProcAddress(module: Ptr, name: *const c_char) -> Ptr;
        fn FreeLibrary(module: Ptr) -> i32;
    }
    let path: Vec<u16> = std::fs::canonicalize(std::env::args_os().nth(1).unwrap())
        .unwrap()
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let clsid = u128::from_le_bytes([
        0x52, 0x5a, 0x0c, 0x7c, 0x8e, 0x6b, 0x37, 0x4e, 0x9e, 0x1a, 0x2f, 0x4b, 0x7d, 0x91, 0xc3,
        0xa1,
    ]);
    let factory_id = u128::from_le_bytes([1, 0, 0, 0, 0, 0, 0, 0, 0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    let tip_id = u128::from_le_bytes([
        0x02, 0x21, 0x4e, 0x6e, 0xcd, 0xf9, 0x3d, 0x43, 0xb4, 0x96, 0x30, 0x3c, 0xe0, 0x3a, 0x65,
        0x07,
    ]);
    unsafe {
        let dll = LoadLibraryW(path.as_ptr());
        assert!(!dll.is_null(), "{}", std::io::Error::last_os_error());
        let export = |name: &std::ffi::CStr| {
            let p = GetProcAddress(dll, name.as_ptr());
            assert!(!p.is_null(), "{name:?}");
            p
        };
        export(c"DllRegisterServer");
        export(c"DllUnregisterServer");
        let get: Factory = std::mem::transmute(export(c"DllGetClassObject"));
        let unload: CanUnload = std::mem::transmute(export(c"DllCanUnloadNow"));
        let mut factory = std::ptr::null_mut();
        assert_eq!(unload(), 0);
        assert_eq!(get(&0, &factory_id, &mut factory), 0x80040111u32 as i32);
        assert!(factory.is_null());
        assert_eq!(get(&clsid, &factory_id, &mut factory), 0);
        assert!(!factory.is_null());
        assert_eq!(unload(), 1);
        let slot = |obj: Ptr, index: usize| *(*(obj as *const *const Ptr)).add(index);
        let create: Create = std::mem::transmute(slot(factory, 3));
        let mut tip = std::ptr::null_mut();
        assert_eq!(create(factory, std::ptr::null_mut(), &tip_id, &mut tip), 0);
        assert!(!tip.is_null());
        let release: Release = std::mem::transmute(slot(factory, 2));
        release(factory);
        assert_eq!(unload(), 1);
        let release: Release = std::mem::transmute(slot(tip, 2));
        release(tip);
        assert_eq!(unload(), 0);
        assert_ne!(FreeLibrary(dll), 0);
        println!("COM OK: {} bits", usize::BITS);
    }
}
