//! Windows process, window and shell helpers.
//!
//! Only std + windows-sys are used here; everything is safe code on our side
//! with the FFI calls wrapped in small, focused functions.

#![cfg(windows)]

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::process::Command;

use windows_sys::Win32::Foundation::{
    CloseHandle, HWND, INVALID_HANDLE_VALUE, LPARAM, WAIT_OBJECT_0,
};
use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::ProcessStatus::{
    K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_QUERY_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, PROCESS_VM_READ,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW,
    SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOWNORMAL, WM_CLOSE,
};

#[derive(Clone, Copy)]
struct ProcEntry {
    pid: u32,
    ppid: u32,
}

fn snapshot_processes() -> Vec<ProcEntry> {
    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                out.push(ProcEntry {
                    pid: entry.th32ProcessID,
                    ppid: entry.th32ParentProcessID,
                });
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    out
}

fn descendants(root: u32) -> Vec<u32> {
    let procs = snapshot_processes();
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for p in &procs {
        children.entry(p.ppid).or_default().push(p.pid);
    }
    let mut seen: HashSet<u32> = HashSet::new();
    let mut ordered: Vec<u32> = Vec::new();
    let mut queue: Vec<u32> = vec![root];
    seen.insert(root);
    while let Some(pid) = queue.pop() {
        ordered.push(pid);
        if let Some(kids) = children.get(&pid) {
            for &kid in kids {
                if seen.insert(kid) {
                    queue.push(kid);
                }
            }
        }
    }
    ordered
}

fn process_private_bytes(pid: u32) -> u64 {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid);
        if handle.is_null() {
            return 0;
        }
        let mut counters: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        counters.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        let ok = K32GetProcessMemoryInfo(
            handle,
            &mut counters as *mut PROCESS_MEMORY_COUNTERS_EX as *mut PROCESS_MEMORY_COUNTERS,
            counters.cb,
        );
        CloseHandle(handle);
        if ok != 0 {
            counters.PrivateUsage as u64
        } else {
            0
        }
    }
}

/// Sum of private committed memory for a process and all of its descendants.
pub fn process_tree_memory_mb(root: u32) -> f64 {
    if root == 0 {
        return 0.0;
    }
    let bytes: u64 = descendants(root)
        .into_iter()
        .map(process_private_bytes)
        .sum();
    let mb = bytes as f64 / 1_048_576.0;
    (mb * 10.0).round() / 10.0
}

/// Ask every visible top-level window in the process tree to close, wait, then
/// force-terminate whatever is left. The PID entry is removed from state before
/// calling this, so the player monitor treats the exit as intentional.
pub fn stop_process_tree(root: u32) {
    if root == 0 {
        return;
    }
    let pids: HashSet<u32> = descendants(root).into_iter().collect();
    let mut ctx = CloseCtx { pids, hwnds: Vec::new() };
    unsafe {
        EnumWindows(
            Some(close_enum_cb),
            &mut ctx as *mut CloseCtx as LPARAM,
        );
    }
    for hwnd in ctx.hwnds {
        unsafe {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
    }

    let exited = unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, root);
        if handle.is_null() {
            true
        } else {
            let result = WaitForSingleObject(handle, 2800);
            CloseHandle(handle);
            result == WAIT_OBJECT_0
        }
    };
    if exited {
        return;
    }

    // Graceful close timed out: terminate children first, then the browser root.
    let ordered = descendants(root);
    for pid in ordered.into_iter().rev() {
        unsafe {
            let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if !handle.is_null() {
                TerminateProcess(handle, 1);
                CloseHandle(handle);
            }
        }
    }
}

struct CloseCtx {
    pids: HashSet<u32>,
    hwnds: Vec<HWND>,
}

unsafe extern "system" fn close_enum_cb(hwnd: HWND, lparam: LPARAM) -> i32 {
    let ctx = &mut *(lparam as *mut CloseCtx);
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if ctx.pids.contains(&pid) {
        ctx.hwnds.push(hwnd);
    }
    1
}

/// Bring the biggest visible window of a process tree to the foreground.
pub fn focus_window(root: u32) -> bool {
    if root == 0 {
        return false;
    }
    let pids: HashSet<u32> = descendants(root).into_iter().collect();
    let mut ctx = FocusCtx {
        pids,
        best: std::ptr::null_mut(),
        best_area: 0,
    };
    unsafe {
        EnumWindows(
            Some(focus_enum_cb),
            &mut ctx as *mut FocusCtx as LPARAM,
        );
    }
    if ctx.best.is_null() {
        return false;
    }
    unsafe {
        ShowWindow(ctx.best, SW_RESTORE);
        SetForegroundWindow(ctx.best);
        IsIconic(ctx.best);
    }
    true
}

struct FocusCtx {
    pids: HashSet<u32>,
    best: HWND,
    best_area: i64,
}

unsafe extern "system" fn focus_enum_cb(hwnd: HWND, lparam: LPARAM) -> i32 {
    let ctx = &mut *(lparam as *mut FocusCtx);
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if !ctx.pids.contains(&pid) {
        return 1;
    }
    let mut rect = std::mem::zeroed();
    if GetWindowRect(hwnd, &mut rect) == 0 {
        return 1;
    }
    let w = (rect.right - rect.left) as i64;
    let h = (rect.bottom - rect.top) as i64;
    let area = w.abs() * h.abs();
    if area > ctx.best_area {
        ctx.best_area = area;
        ctx.best = hwnd;
    }
    1
}

fn to_wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(std::iter::once(0)).collect()
}

/// Open an https URL in the user's default browser.
pub fn open_external(url: &str) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Only web links can be opened.".to_string());
    }
    let op = to_wide(OsStr::new("open"));
    let file = to_wide(OsStr::new(url));
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize > 32 {
        Ok(())
    } else {
        Err("Windows could not open the link.".to_string())
    }
}

/// Open a folder in File Explorer.
pub fn open_folder(path: &Path) -> Result<(), String> {
    Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Could not open the folder: {e}"))
}

/// Listen for `SHMETA:` messages posted by the player page script (Media
/// Session metadata + artwork). Uses WebView2's native web message channel so
/// no Tauri IPC or ACL access is exposed to the remote streaming pages.
pub fn attach_player_message_handler<F>(webview: &tauri::Webview, on_message: F)
where
    F: Fn(String) + Send + Sync + 'static,
{
    use std::sync::Arc;
    use webview2_com::{CoTaskMemPWSTR, WebMessageReceivedEventHandler};
    use windows::core::PWSTR;

    let cb: Arc<dyn Fn(String) + Send + Sync> = Arc::new(on_message);
    let _ = webview.with_webview(move |platform| {
        let controller = platform.controller();
        let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
            return;
        };
        let cb = cb.clone();
        let handler = WebMessageReceivedEventHandler::create(Box::new(move |_sender, args| {
            if let Some(args) = args {
                let mut pw = PWSTR::null();
                unsafe {
                    args.TryGetWebMessageAsString(&mut pw)?;
                }
                let text = CoTaskMemPWSTR::from(pw).to_string();
                if text.starts_with("SHMETA:")
                    || text.starts_with("SHKEY:")
                    || text.starts_with("SHEVT:")
                    || text.starts_with("SHHOVER:")
                {
                    cb(text);
                }
            }
            Ok(())
        }));
        let mut token = 0i64;
        unsafe {
            let _ = core.add_WebMessageReceived(&handler, &mut token);
        }
    });
}

/// Two-letter region from the Windows display locale (e.g. en-IN -> IN).
pub fn locale_region() -> Option<String> {
    let mut buf = [0u16; 96];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 {
        return None;
    }
    let text = String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)]);
    let region = text.rsplit('-').next()?.trim().to_uppercase();
    if region.len() == 2 && region.chars().all(|c| c.is_ascii_alphabetic()) {
        Some(region)
    } else {
        None
    }
}
