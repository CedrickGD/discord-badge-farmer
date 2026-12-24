//! Carrier mode: the tray app copies this executable to a game's .exe name and
//! launches it with `--carrier <parent_pid> <window title...>`. The carrier is
//! a tiny idle GUI process with an off-screen, minimised, titled top-level
//! window, which is what Discord's game detection and overlay look for.

use std::cell::Cell;
use std::ffi::OsString;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const TIMER_PARENT: usize = 1;

thread_local! {
    static PARENT_PID: Cell<u32> = const { Cell::new(0) };
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn parent_alive(pid: u32) -> bool {
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if h == 0 {
            return false;
        }
        let result = WaitForSingleObject(h, 0);
        CloseHandle(h);
        result == WAIT_TIMEOUT
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wp == TIMER_PARENT => {
            let pid = PARENT_PID.with(|c| c.get());
            if pid != 0 && !parent_alive(pid) {
                PostQuitMessage(0);
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// Entry point for the carrier process. `args` is the full argv vector.
pub fn run(args: &[OsString]) -> i32 {
    let parent_pid: u32 = args
        .get(2)
        .and_then(|s| s.to_string_lossy().trim().parse().ok())
        .unwrap_or(0);
    let title = if args.len() > 3 {
        args[3..]
            .iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        "Game".to_string()
    };
    PARENT_PID.with(|c| c.set(parent_pid));

    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let class_name = wide("UnityWndClass");
        let wc = WNDCLASSW {
            style: CS_OWNDC,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: 0,
            hCursor: 0,
            hbrBackground: 0,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let title_w = wide(&title);
        // Real top-level window so process/window scanners see a game window.
        // It is parked off-screen, minimised, and never shown on the taskbar.
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title_w.as_ptr(),
            WS_POPUP | WS_VISIBLE | WS_MINIMIZE,
            -32000,
            -32000,
            2,
            2,
            0,
            0,
            hinst,
            std::ptr::null(),
        );
        if hwnd == 0 {
            return 1;
        }

        if parent_pid != 0 {
            SetTimer(hwnd, TIMER_PARENT, 2000, None);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    0
}
