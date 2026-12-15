// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::gdk;

#[cfg(windows)]
#[allow(non_camel_case_types)]
mod imp {
    use std::ffi::c_void;
    use std::path::PathBuf;
    use std::ptr;
    use std::sync::OnceLock;

    use gtk::glib;
    use gtk::glib::translate::ToGlibPtr;

    pub type HWND = *mut c_void;
    pub type HINSTANCE = *mut c_void;
    pub type HICON = *mut c_void;
    pub type HMODULE = *mut c_void;
    pub type HANDLE = *mut c_void;
    pub type HRESULT = i32;
    pub type LPARAM = isize;
    pub type WPARAM = usize;
    pub type LRESULT = isize;
    pub type LONG_PTR = isize;

    pub const IMAGE_ICON: u32 = 1;
    pub const LR_LOADFROMFILE: u32 = 0x0000_0010;
    pub const LR_SHARED: u32 = 0x0000_8000;
    pub const SM_CXICON: i32 = 11;
    pub const SM_CYICON: i32 = 12;
    pub const SM_CXSMICON: i32 = 49;
    pub const SM_CYSMICON: i32 = 50;
    pub const WM_SETICON: u32 = 0x0080;
    pub const ICON_SMALL: WPARAM = 0;
    pub const ICON_BIG: WPARAM = 1;
    pub const GCLP_HICON: i32 = -14;
    pub const GCLP_HICONSM: i32 = -34;
    pub const VT_LPWSTR: u16 = 31;

    static APP_ICO_BYTES: &[u8] = include_bytes!("../build-aux/win32/org.flash.Editor.ico");

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct GUID {
        pub data1: u32,
        pub data2: u16,
        pub data3: u16,
        pub data4: [u8; 8],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct PROPERTYKEY {
        pub fmtid: GUID,
        pub pid: u32,
    }

    #[repr(C)]
    pub struct PROPVARIANT {
        pub vt: u16,
        pub w_reserved1: u16,
        pub w_reserved2: u16,
        pub w_reserved3: u16,
        pub ptr_val: *mut c_void,
        pub pad: usize,
    }

    #[repr(C)]
    pub struct IPropertyStoreVtbl {
        pub query_interface: unsafe extern "system" fn(
            this: *mut IPropertyStore,
            riid: *const GUID,
            ppv: *mut *mut c_void,
        ) -> HRESULT,
        pub add_ref: unsafe extern "system" fn(this: *mut IPropertyStore) -> u32,
        pub release: unsafe extern "system" fn(this: *mut IPropertyStore) -> u32,
        pub get_count:
            unsafe extern "system" fn(this: *mut IPropertyStore, c_props: *mut u32) -> HRESULT,
        pub get_at: unsafe extern "system" fn(
            this: *mut IPropertyStore,
            i_prop: u32,
            pkey: *mut PROPERTYKEY,
        ) -> HRESULT,
        pub get_value: unsafe extern "system" fn(
            this: *mut IPropertyStore,
            key: *const PROPERTYKEY,
            pv: *mut PROPVARIANT,
        ) -> HRESULT,
        pub set_value: unsafe extern "system" fn(
            this: *mut IPropertyStore,
            key: *const PROPERTYKEY,
            pv: *const PROPVARIANT,
        ) -> HRESULT,
        pub commit: unsafe extern "system" fn(this: *mut IPropertyStore) -> HRESULT,
    }

    #[repr(C)]
    pub struct IPropertyStore {
        pub lp_vtbl: *const IPropertyStoreVtbl,
    }

    const IID_IPROPERTYSTORE: GUID = GUID {
        data1: 0x886D_8EEB,
        data2: 0x8CF2,
        data3: 0x4446,
        data4: [0x8D, 0x02, 0xCD, 0xBA, 0x1D, 0xBD, 0xCF, 0x99],
    };

    const FMTID_APPUSERMODEL: GUID = GUID {
        data1: 0x9F4C_2855,
        data2: 0x9F79,
        data3: 0x4B39,
        data4: [0xA8, 0xD0, 0xE1, 0xD4, 0x2D, 0xE1, 0xD5, 0xF3],
    };

    extern "system" {
        pub fn GetModuleHandleW(lp_module_name: *const u16) -> HMODULE;
        pub fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> HRESULT;
        pub fn SHGetPropertyStoreForWindow(
            hwnd: HWND,
            riid: *const GUID,
            ppv: *mut *mut c_void,
        ) -> HRESULT;
        pub fn CoTaskMemAlloc(cb: usize) -> *mut c_void;
        pub fn PropVariantClear(pvar: *mut PROPVARIANT) -> HRESULT;
        pub fn GetSystemMetrics(n_index: i32) -> i32;
        pub fn LoadImageW(
            h_inst: HINSTANCE,
            name: *const u16,
            img_type: u32,
            cx: i32,
            cy: i32,
            fu_load: u32,
        ) -> HANDLE;
        pub fn SendMessageW(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
        pub fn SetClassLongPtrW(hwnd: HWND, n_index: i32, dw_new_long: LONG_PTR) -> usize;
    }

    extern "C" {
        pub fn gdk_win32_surface_get_handle(surface: *mut gtk::gdk::ffi::GdkSurface) -> HWND;
    }

    pub fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn set_prop_string(store: *mut IPropertyStore, pid: u32, value: &str) {
        let wide = to_wide(value);
        let byte_len = wide.len() * std::mem::size_of::<u16>();
        let mem = CoTaskMemAlloc(byte_len) as *mut u16;
        if mem.is_null() {
            return;
        }
        ptr::copy_nonoverlapping(wide.as_ptr(), mem, wide.len());

        let key = PROPERTYKEY {
            fmtid: FMTID_APPUSERMODEL,
            pid,
        };
        let mut pv = PROPVARIANT {
            vt: VT_LPWSTR,
            w_reserved1: 0,
            w_reserved2: 0,
            w_reserved3: 0,
            ptr_val: mem as *mut c_void,
            pad: 0,
        };
        let _ = ((*(*store).lp_vtbl).set_value)(store, &key, &pv);
        let _ = PropVariantClear(&mut pv);
    }

    fn resolve_flash_ico_path() -> Option<PathBuf> {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(root) = exe.parent().and_then(|p| p.parent()) {
                let icons_dir = root.join("share").join("icons");
                if let Ok(rd) = std::fs::read_dir(&icons_dir) {
                    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
                    for entry in rd.flatten() {
                        let name = entry.file_name();
                        let s = name.to_string_lossy();
                        if s.starts_with("flash-logo-") && s.ends_with(".ico") {
                            let mtime = entry
                                .metadata()
                                .and_then(|m| m.modified())
                                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                            if best.as_ref().is_none_or(|(t, _)| mtime >= *t) {
                                best = Some((mtime, entry.path()));
                            }
                        }
                    }
                    if let Some((_, p)) = best {
                        return Some(p);
                    }
                }
                let candidate = icons_dir.join("flash.ico");
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        let cache_dir = glib::user_cache_dir().join(crate::config::APP_ID);
        let _ = std::fs::create_dir_all(&cache_dir);
        let _ = std::fs::remove_file(cache_dir.join("flash-grenade-v1.ico"));
        let ico_path = cache_dir.join("flash-m84-shred-v4.ico");
        let need_write = std::fs::metadata(&ico_path)
            .map(|m| m.len() != APP_ICO_BYTES.len() as u64)
            .unwrap_or(true);
        if need_write {
            let _ = std::fs::write(&ico_path, APP_ICO_BYTES);
        }
        ico_path.exists().then_some(ico_path)
    }

    static CACHED_ICONS: OnceLock<(usize, usize)> = OnceLock::new();

    unsafe fn get_cached_icons(ico_path: Option<&PathBuf>) -> (HICON, HICON) {
        let &(big, small) = CACHED_ICONS.get_or_init(|| {
            let cx_big = GetSystemMetrics(SM_CXICON);
            let cy_big = GetSystemMetrics(SM_CYICON);
            let cx_sm = GetSystemMetrics(SM_CXSMICON);
            let cy_sm = GetSystemMetrics(SM_CYSMICON);

            let (mut hbig, mut hsmall): (HICON, HICON) = (ptr::null_mut(), ptr::null_mut());
            if let Some(p) = ico_path {
                let wide_ico = to_wide(&p.to_string_lossy());
                hbig = LoadImageW(
                    ptr::null_mut(),
                    wide_ico.as_ptr(),
                    IMAGE_ICON,
                    cx_big,
                    cy_big,
                    LR_LOADFROMFILE,
                ) as HICON;
                hsmall = LoadImageW(
                    ptr::null_mut(),
                    wide_ico.as_ptr(),
                    IMAGE_ICON,
                    cx_sm,
                    cy_sm,
                    LR_LOADFROMFILE,
                ) as HICON;
            }
            if hbig.is_null() || hsmall.is_null() {
                let hinst = GetModuleHandleW(ptr::null());
                let res_id = 1usize as *const u16;
                if hbig.is_null() {
                    hbig = LoadImageW(hinst, res_id, IMAGE_ICON, cx_big, cy_big, LR_SHARED) as HICON;
                }
                if hsmall.is_null() {
                    hsmall =
                        LoadImageW(hinst, res_id, IMAGE_ICON, cx_sm, cy_sm, LR_SHARED) as HICON;
                }
            }
            (hbig as usize, hsmall as usize)
        });
        (big as HICON, small as HICON)
    }

    pub fn set_app_user_model_id(aumid: &str) {
        let wide = to_wide(aumid);
        unsafe {
            let _ = SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
        }
    }

    pub fn apply_surface_icon(surface: &gtk::gdk::Surface) {
        unsafe {
            let surf_ptr: *mut gtk::gdk::ffi::GdkSurface = surface.to_glib_none().0;
            if surf_ptr.is_null() {
                return;
            }
            let hwnd = gdk_win32_surface_get_handle(surf_ptr);
            if hwnd.is_null() {
                return;
            }

            let ico_path = resolve_flash_ico_path();

            let mut store_raw: *mut c_void = ptr::null_mut();
            if SHGetPropertyStoreForWindow(hwnd, &IID_IPROPERTYSTORE, &mut store_raw) >= 0
                && !store_raw.is_null()
            {
                let store = store_raw as *mut IPropertyStore;
                set_prop_string(store, 5, crate::config::WIN32_APP_USER_MODEL_ID);
                set_prop_string(store, 4, crate::config::APP_NAME);
                if let Ok(exe) = std::env::current_exe() {
                    let cmd = format!("\"{}\"", exe.to_string_lossy());
                    set_prop_string(store, 2, &cmd);
                }
                if let Some(ref p) = ico_path {
                    let icon_res = format!("{},0", p.to_string_lossy());
                    set_prop_string(store, 3, &icon_res);
                }
                let _ = ((*(*store).lp_vtbl).commit)(store);
                let _ = ((*(*store).lp_vtbl).release)(store);
            }

            let (hbig, hsmall) = get_cached_icons(ico_path.as_ref());
            if !hbig.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_BIG, hbig as LPARAM);
                SetClassLongPtrW(hwnd, GCLP_HICON, hbig as LONG_PTR);
            }
            if !hsmall.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL, hsmall as LPARAM);
                SetClassLongPtrW(hwnd, GCLP_HICONSM, hsmall as LONG_PTR);
            }
        }
    }
}

pub fn init_early_win32() {
    #[cfg(windows)]
    {
        imp::set_app_user_model_id(crate::config::WIN32_APP_USER_MODEL_ID);

        unsafe {
            let _ = gtk::glib::setenv("GSK_RENDERER", "cairo", false);
            let _ = gtk::glib::setenv(
                "GDK_DISABLE",
                "vulkan:gl:egl:wgl:d3d11:d3d12:offload",
                false,
            );
            let _ = gtk::glib::setenv("PANGOCAIRO_BACKEND", "fc", false);
        }

        if let Ok(exe) = std::env::current_exe() {
            if let Some(root) = exe.parent().and_then(|p| p.parent()) {
                let schemas = root.join("share").join("glib-2.0").join("schemas");
                if schemas.is_dir() {
                    unsafe {
                        let _ = gtk::glib::setenv("GSETTINGS_SCHEMA_DIR", &schemas, false);
                    }
                }
                let share = root.join("share");
                if share.is_dir() {
                    unsafe {
                        let _ = gtk::glib::setenv("XDG_DATA_DIRS", &share, false);
                    }
                }
                let fonts = root.join("etc").join("fonts");
                if fonts.is_dir() {
                    unsafe {
                        let _ = gtk::glib::setenv("FONTCONFIG_PATH", &fonts, false);
                    }
                }
            }
        }
    }
}

pub fn apply_window_icon(surface: &gdk::Surface) {
    #[cfg(windows)]
    imp::apply_surface_icon(surface);
    #[cfg(not(windows))]
    let _ = surface;
}
