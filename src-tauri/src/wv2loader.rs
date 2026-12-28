//! Self-contained WebView2 loader for GNU-toolchain builds.
//!
//! `webview2-com-sys` links `WebView2Loader.dll` as a normal import on
//! non-MSVC targets, which forces a separate `WebView2Loader.dll` next to
//! `StreamHub.exe`. On MSVC the same crate links `WebView2LoaderStatic.lib`
//! statically instead.
//!
//! This module gives GNU builds the same single-file result: Microsoft's
//! loader DLL is embedded in the executable, extracted once to
//! `%LOCALAPPDATA%\StreamHub\runtime\WebView2Loader.dll`, loaded with
//! `LoadLibraryW`, and the exported entry points are forwarded to it. Because
//! the entry points are defined here, the linker resolves the references
//! locally and the final exe has no import of `WebView2Loader.dll`.

#![cfg(all(target_os = "windows", target_env = "gnu"))]

use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

/// Microsoft's x64 WebView2 loader (same binary previously shipped next to
/// the exe). Redistributed under the Microsoft WebView2 SDK license.
const LOADER_DLL: &[u8] = include_bytes!("../resources/WebView2Loader.dll");
const E_FAIL: i32 = 0x8000_4005u32 as i32;

type HResult = i32;

#[derive(Clone, Copy)]
struct Loader {
    compare_browser_versions: unsafe extern "system" fn(*const u16, *const u16, *mut i32) -> HResult,
    create_environment: unsafe extern "system" fn(*mut c_void) -> HResult,
    create_environment_with_options:
        unsafe extern "system" fn(*const u16, *const u16, *mut c_void, *mut c_void) -> HResult,
    browser_version: unsafe extern "system" fn(*const u16, *mut *mut u16) -> HResult,
    browser_version_with_options:
        unsafe extern "system" fn(*const u16, *mut c_void, *mut *mut u16) -> HResult,
}

// Function pointers obtained from LoadLibrary/GetProcAddress are safe to call
// from any thread (the loader itself is stateless apart from OS lookups).
unsafe impl Send for Loader {}
unsafe impl Sync for Loader {}

fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    value.encode_wide().chain(std::iter::once(0)).collect()
}

/// Extract the embedded loader next to StreamHub's local data (never beside
/// the exe, which may live in a read-only or synced folder) and return its
/// path. Skips writing when an identical copy is already there.
fn extract_loader() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = local.join("StreamHub").join("runtime");
    fs::create_dir_all(&dir).ok()?;
    let dest = dir.join("WebView2Loader.dll");
    if fs::read(&dest).map(|b| b == LOADER_DLL).unwrap_or(false) {
        return Some(dest);
    }
    // Write atomically so a second instance launching at the same time never
    // sees a half-written DLL.
    let tmp = dir.join(format!("WebView2Loader.{}.tmp", std::process::id()));
    fs::write(&tmp, LOADER_DLL).ok()?;
    if fs::rename(&tmp, &dest).is_err() {
        let _ = fs::remove_file(&tmp);
        // Another instance may have replaced/locked the file first.
        if !fs::read(&dest).map(|b| b == LOADER_DLL).unwrap_or(false) {
            return None;
        }
    }
    Some(dest)
}

fn load_embedded() -> Option<Loader> {
    use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;

    let module = match extract_loader() {
        Some(path) => {
            let wide_path = wide(path.as_os_str());
            let module = unsafe { LoadLibraryW(wide_path.as_ptr()) };
            if module.is_null() {
                // Fall back to the normal search path (e.g. a copy placed next
                // to the exe or on PATH by an administrator).
                let fallback = wide(std::ffi::OsStr::new("WebView2Loader.dll"));
                unsafe { LoadLibraryW(fallback.as_ptr()) }
            } else {
                module
            }
        }
        None => {
            let fallback = wide(std::ffi::OsStr::new("WebView2Loader.dll"));
            unsafe { LoadLibraryW(fallback.as_ptr()) }
        }
    };
    if module.is_null() {
        return None;
    }

    unsafe fn symbol<T>(module: *mut c_void, name: &[u8]) -> Option<T> {
        use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
        let proc = unsafe { GetProcAddress(module, name.as_ptr()) }?;
        Some(unsafe { std::mem::transmute_copy(&proc) })
    }

    unsafe {
        Some(Loader {
            compare_browser_versions: symbol(module, b"CompareBrowserVersions\0")?,
            create_environment: symbol(module, b"CreateCoreWebView2Environment\0")?,
            create_environment_with_options: symbol(
                module,
                b"CreateCoreWebView2EnvironmentWithOptions\0",
            )?,
            browser_version: symbol(
                module,
                b"GetAvailableCoreWebView2BrowserVersionString\0",
            )?,
            browser_version_with_options: symbol(
                module,
                b"GetAvailableCoreWebView2BrowserVersionStringWithOptions\0",
            )?,
        })
    }
}

fn loader() -> Option<&'static Loader> {
    static LOADER: OnceLock<Option<Loader>> = OnceLock::new();
    LOADER.get_or_init(load_embedded).as_ref()
}

// ---------------------------------------------------------------------------
// WebView2Loader.dll exports, forwarded to the embedded loader.
// The parameter shapes mirror webview2-com-sys/src/bindings.rs (all pointer
// sized; PCWSTR -> *const u16, PWSTR* -> *mut *mut u16).
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "system" fn CompareBrowserVersions(
    version1: *const u16,
    version2: *const u16,
    result: *mut i32,
) -> HResult {
    match loader() {
        Some(l) => (l.compare_browser_versions)(version1, version2, result),
        None => E_FAIL,
    }
}

#[no_mangle]
pub unsafe extern "system" fn CreateCoreWebView2Environment(
    environment_created_handler: *mut c_void,
) -> HResult {
    match loader() {
        Some(l) => (l.create_environment)(environment_created_handler),
        None => E_FAIL,
    }
}

#[no_mangle]
pub unsafe extern "system" fn CreateCoreWebView2EnvironmentWithOptions(
    browser_executable_folder: *const u16,
    user_data_folder: *const u16,
    environment_options: *mut c_void,
    environment_created_handler: *mut c_void,
) -> HResult {
    match loader() {
        Some(l) => (l.create_environment_with_options)(
            browser_executable_folder,
            user_data_folder,
            environment_options,
            environment_created_handler,
        ),
        None => E_FAIL,
    }
}

#[no_mangle]
pub unsafe extern "system" fn GetAvailableCoreWebView2BrowserVersionString(
    browser_executable_folder: *const u16,
    version_info: *mut *mut u16,
) -> HResult {
    match loader() {
        Some(l) => (l.browser_version)(browser_executable_folder, version_info),
        None => E_FAIL,
    }
}

#[no_mangle]
pub unsafe extern "system" fn GetAvailableCoreWebView2BrowserVersionStringWithOptions(
    browser_executable_folder: *const u16,
    environment_options: *mut c_void,
    version_info: *mut *mut u16,
) -> HResult {
    match loader() {
        Some(l) => (l.browser_version_with_options)(
            browser_executable_folder,
            environment_options,
            version_info,
        ),
        None => E_FAIL,
    }
}
