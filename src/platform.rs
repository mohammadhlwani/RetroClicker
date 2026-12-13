//! Windows-specific code (window list, background clicks and keys, recorder, tray,
//! global hotkeys, file dialogs). Other platforms get harmless stubs so the UI can still be built.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// One recorded input. Mouse positions are in the target window's client area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputEvent {
    MouseDown {
        button: MouseButton,
        x: i32,
        y: i32,
    },
    MouseUp {
        button: MouseButton,
        x: i32,
        y: i32,
    },
    KeyDown {
        vk: u16,
    },
    KeyUp {
        vk: u16,
    },
    /// A whole click (press + release at once), exactly like the original post_click.
    Click {
        button: MouseButton,
        x: i32,
        y: i32,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RecordedEvent {
    /// Milliseconds since the first recorded event.
    pub at_ms: u32,
    pub event: InputEvent,
}

/// The two global Ctrl+<key> hotkeys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hotkey {
    StartStop = 0,
    Record = 1,
}

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub handle: usize,
    pub title: String,
    pub process_id: u32,
    pub process_name: String,
    pub blocked_reason: Option<String>,
    pub minimized: bool,
}

static TRAY_MINIMIZE_ENABLED: AtomicBool = AtomicBool::new(false);
/// A recording keeps at most this many events (about 50 key or button changes a
/// second for over half an hour), so a forgotten recording can't eat the memory.
pub const MAX_RECORDED_EVENTS: usize = 100_000;

static MINIMIZED_TO_TRAY: AtomicBool = AtomicBool::new(false);
static TRAY_RESTORED: AtomicBool = AtomicBool::new(false);
static HOTKEY_PRESSED: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Whether the clicker is running, for the tray menu and tooltip.
static CLICKER_RUNNING: AtomicBool = AtomicBool::new(false);

/// Called by the app when clicking starts or stops; updates the tray tooltip.
pub fn set_clicker_running(running: bool) {
    if CLICKER_RUNNING.swap(running, Relaxed) != running {
        refresh_tray_tip();
        set_running_power(running);
    }
}

pub fn set_tray_minimize_enabled(enabled: bool) {
    TRAY_MINIMIZE_ENABLED.store(enabled, Relaxed);
}

pub fn is_tray_minimize_enabled() -> bool {
    TRAY_MINIMIZE_ENABLED.load(Relaxed)
}

pub fn is_minimized_to_tray() -> bool {
    MINIMIZED_TO_TRAY.load(Relaxed)
}

/// True once after the user restored the window from the tray icon.
pub fn take_tray_restored() -> bool {
    TRAY_RESTORED.swap(false, Relaxed)
}

/// True once per physical press of the given global hotkey.
pub fn take_hotkey_press(which: Hotkey) -> bool {
    HOTKEY_PRESSED[which as usize].swap(false, Relaxed)
}

/// Drops presses that were never released (e.g. the Ctrl of the stop hotkey), so
/// playback never leaves a key or button stuck down, and makes the first event 0 ms.
/// Also returns the length from the first event to `stop_ms` (when recording stopped).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn clean_recording(events: Vec<RecordedEvent>, stop_ms: u32) -> (Vec<RecordedEvent>, u32) {
    // One pass from the end: a press is kept only if its release comes later.
    // (Linear, so even a very long recording stops instantly.)
    let (mut keys_up, mut buttons_up) = (std::collections::HashSet::new(), [false; 3]);
    let mut keep = vec![true; events.len()];
    for (i, e) in events.iter().enumerate().rev() {
        match e.event {
            InputEvent::KeyUp { vk } => {
                keys_up.insert(vk);
            }
            InputEvent::MouseUp { button, .. } => buttons_up[button as usize] = true,
            InputEvent::KeyDown { vk } => keep[i] = keys_up.contains(&vk),
            InputEvent::MouseDown { button, .. } => keep[i] = buttons_up[button as usize],
            InputEvent::Click { .. } => {}
        }
    }
    let mut events: Vec<RecordedEvent> = events.into_iter().zip(keep).filter_map(|(e, k)| k.then_some(e)).collect();
    let first = events.first().map_or(0, |e| e.at_ms);
    for e in &mut events {
        e.at_ms = e.at_ms.saturating_sub(first);
    }
    let length = stop_ms.saturating_sub(first).max(events.last().map_or(0, |e| e.at_ms));
    (events, length)
}

#[cfg(target_os = "windows")]
pub use win_impl::*;

#[cfg(not(target_os = "windows"))]
mod stubs {
    use super::{Hotkey, InputEvent, RecordedEvent, WindowInfo};
    pub fn minimize_app_to_tray() -> bool {
        false
    }
    pub fn set_global_hotkey(_which: Hotkey, _label: &str) {}
    pub fn refresh_tray_tip() {}
    pub fn notify(_title: &str, _text: &str) {}
    pub fn release_held_inputs() {}
    pub fn cleanup_before_exit() {}
    pub fn activate_existing_instance() -> bool {
        false
    }
    pub fn vk_for_label(label: &str) -> u32 {
        label.chars().next().map_or(0, |c| c.to_ascii_uppercase() as u32)
    }
    pub fn start_recording(_target: usize) -> Result<(), String> {
        Ok(())
    }
    pub fn recorded_count() -> usize {
        0
    }
    pub fn stop_recording() -> (Vec<RecordedEvent>, u32) {
        (Vec::new(), 0)
    }
    pub fn post_input(_handle: usize, _event: InputEvent) -> Result<(), String> {
        Ok(())
    }
    pub fn set_running_power(_running: bool) {}
    pub fn keep_self_unthrottled() {}
    pub fn unthrottle_target(_handle: usize) {}
    pub fn is_supported_hotkey(_label: &str) -> bool {
        true
    }
    pub fn pick_json_file(save: bool, default_name: &str) -> Option<String> {
        save.then(|| default_name.to_string())
    }
    pub fn list_windows() -> Result<Vec<WindowInfo>, String> {
        Ok(Vec::new())
    }
    pub fn validate_target(_handle: usize) -> Result<(), String> {
        Ok(())
    }
    pub fn client_size(_handle: usize) -> Result<(i32, i32), String> {
        Ok((800, 600))
    }
    pub fn cursor_position_for_window(_handle: usize) -> Result<(i32, i32), String> {
        Ok((0, 0))
    }
    pub fn screen_size() -> Result<(i32, i32), String> {
        Ok((1920, 1080))
    }
}
#[cfg(not(target_os = "windows"))]
pub use stubs::*;

#[cfg(target_os = "windows")]
#[allow(clippy::upper_case_acronyms)]
mod win_impl {
    use super::*;
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicIsize, AtomicU32};
    use std::time::Duration;

    type BOOL = i32;
    type HANDLE = *mut core::ffi::c_void;
    type HWND = HANDLE;
    type HICON = HANDLE;
    type HMENU = HANDLE;
    type LPARAM = isize;
    type WPARAM = usize;
    type LRESULT = isize;

    const TRUE: BOOL = 1;
    const SW_HIDE: i32 = 0;
    const SW_SHOW: i32 = 5;
    const SW_MINIMIZE: i32 = 6;
    const SW_RESTORE: i32 = 9;
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    const IDI_APPLICATION: *const u16 = 32512 as *const u16;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_LBUTTONDBLCLK: u32 = 0x0203;
    const WM_RBUTTONDOWN: u32 = 0x0204;
    const WM_RBUTTONUP: u32 = 0x0205;
    const WM_MBUTTONDOWN: u32 = 0x0207;
    const WM_MBUTTONUP: u32 = 0x0208;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_KEYDOWN: u32 = 0x0100;
    const CWP_SKIPINVISIBLE: u32 = 0x0001;
    const CWP_SKIPDISABLED: u32 = 0x0002;
    const CWP_SKIPTRANSPARENT: u32 = 0x0004;
    const WM_KEYUP: u32 = 0x0101;
    const WM_APP_TRAY: u32 = 0x8001;
    const WM_ACTIVATE: u32 = 0x0006;
    const WM_SETFOCUS: u32 = 0x0007;
    const WM_ACTIVATEAPP: u32 = 0x001C;
    const WM_NCACTIVATE: u32 = 0x0086;
    const WA_ACTIVE: usize = 1;
    const VK_CONTROL: i32 = 0x11;
    const NIM_ADD: u32 = 0;
    const NIM_MODIFY: u32 = 1;
    const NIM_DELETE: u32 = 2;
    const MF_SEPARATOR: u32 = 0x800;
    const NIF_MESSAGE: u32 = 1;
    const NIF_ICON: u32 = 2;
    const NIF_TIP: u32 = 4;
    const NIF_INFO: u32 = 0x10;
    const NIIF_INFO: u32 = 1;
    const ERROR_ALREADY_EXISTS: u32 = 183;
    const GWLP_WNDPROC: i32 = -4;
    const MF_STRING: u32 = 0;
    const TPM_RIGHTBUTTON: u32 = 0x0002;
    const TPM_RETURNCMD: u32 = 0x0100;
    const TRAY_CMD_OPEN: usize = 1;
    const TRAY_CMD_EXIT: usize = 2;
    const TRAY_CMD_TOGGLE: usize = 3;
    /// Window that owns the tray icon while it is shown (0 when there is none).
    static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
    const OFN_OVERWRITEPROMPT: u32 = 0x0002;
    const OFN_NOCHANGEDIR: u32 = 0x0008;
    const OFN_PATHMUSTEXIST: u32 = 0x0800;
    const OFN_FILEMUSTEXIST: u32 = 0x1000;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    /// Global hotkey polling interval. Key presses last far longer than this.
    const HOTKEY_POLL: Duration = Duration::from_millis(25);

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct POINT {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct RECT {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct GUITHREADINFO {
        cb_size: u32,
        flags: u32,
        hwnd_active: usize,
        hwnd_focus: usize,
        hwnd_capture: usize,
        hwnd_menu_owner: usize,
        hwnd_move_size: usize,
        hwnd_caret: usize,
        rc_caret: RECT,
    }

    #[repr(C)]
    struct NOTIFYICONDATAW {
        cb_size: u32,
        h_wnd: HWND,
        u_id: u32,
        u_flags: u32,
        u_callback_message: u32,
        h_icon: HICON,
        sz_tip: [u16; 128],
        dw_state: u32,
        dw_state_mask: u32,
        sz_info: [u16; 256],
        u_timeout_or_version: u32,
        sz_info_title: [u16; 64],
        dw_info_flags: u32,
        guid_item: [u8; 16],
        h_balloon_icon: HICON,
    }

    #[repr(C)]
    struct OPENFILENAMEW {
        l_struct_size: u32,
        hwnd_owner: HWND,
        h_instance: HANDLE,
        lpstr_filter: *const u16,
        lpstr_custom_filter: *mut u16,
        n_max_cust_filter: u32,
        n_filter_index: u32,
        lpstr_file: *mut u16,
        n_max_file: u32,
        lpstr_file_title: *mut u16,
        n_max_file_title: u32,
        lpstr_initial_dir: *const u16,
        lpstr_title: *const u16,
        flags: u32,
        n_file_offset: u16,
        n_file_extension: u16,
        lpstr_def_ext: *const u16,
        l_cust_data: LPARAM,
        lpfn_hook: *const core::ffi::c_void,
        lp_template_name: *const u16,
        pv_reserved: *mut core::ffi::c_void,
        dw_reserved: u32,
        flags_ex: u32,
    }

    type EnumWindowsProc = unsafe extern "system" fn(HWND, LPARAM) -> BOOL;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(lp_enum_func: Option<EnumWindowsProc>, l_param: LPARAM) -> BOOL;
        fn IsWindowVisible(h_wnd: HWND) -> BOOL;
        fn IsWindow(h_wnd: HWND) -> BOOL;
        fn IsIconic(h_wnd: HWND) -> BOOL;
        fn GetWindowTextLengthW(h_wnd: HWND) -> i32;
        fn GetWindowTextW(h_wnd: HWND, lp_string: *mut u16, n_max_count: i32) -> i32;
        fn GetWindowRect(h_wnd: HWND, lp_rect: *mut RECT) -> BOOL;
        fn GetClientRect(h_wnd: HWND, lp_rect: *mut RECT) -> BOOL;
        fn GetWindowThreadProcessId(h_wnd: HWND, lpdw_process_id: *mut u32) -> u32;
        fn GetCursorPos(lp_point: *mut POINT) -> BOOL;
        fn ScreenToClient(h_wnd: HWND, lp_point: *mut POINT) -> BOOL;
        fn GetSystemMetrics(n_index: i32) -> i32;
        fn MapVirtualKeyW(code: u32, map_type: u32) -> u32;
        fn GetGUIThreadInfo(thread_id: u32, info: *mut GUITHREADINFO) -> BOOL;
        fn IsChild(parent: HWND, h_wnd: HWND) -> BOOL;
        fn ChildWindowFromPointEx(h_wnd: HWND, pt: POINT, flags: u32) -> HWND;
        fn MapWindowPoints(from: HWND, to: HWND, points: *mut POINT, count: u32) -> i32;
        fn PostMessageW(h_wnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> BOOL;
        fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> BOOL;
        fn LoadIconW(h_instance: HANDLE, lp_icon_name: *const u16) -> HICON;
        fn GetAsyncKeyState(v_key: i32) -> i16;
        fn SetForegroundWindow(h_wnd: HWND) -> BOOL;
        fn CreatePopupMenu() -> HMENU;
        fn AppendMenuW(h_menu: HMENU, u_flags: u32, u_id_new_item: usize, lp_new_item: *const u16) -> BOOL;
        fn TrackPopupMenu(
            h_menu: HMENU,
            u_flags: u32,
            x: i32,
            y: i32,
            n_reserved: i32,
            h_wnd: HWND,
            prc_rect: *const RECT,
        ) -> BOOL;
        fn DestroyMenu(h_menu: HMENU) -> BOOL;
        fn SetWindowLongPtrW(h_wnd: HWND, n_index: i32, dw_new_long: isize) -> isize;
        fn CallWindowProcW(prev: isize, h_wnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NOTIFYICONDATAW) -> BOOL;
    }

    #[link(name = "comdlg32")]
    unsafe extern "system" {
        fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
        fn GetSaveFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(module_name: *const u16) -> HANDLE;
        fn CreateMutexW(attributes: *const core::ffi::c_void, initial_owner: BOOL, name: *const u16) -> HANDLE;
        fn GetLastError() -> u32;
        fn OpenProcess(dw_desired_access: u32, b_inherit_handle: BOOL, dw_process_id: u32) -> HANDLE;
        fn CloseHandle(h_object: HANDLE) -> BOOL;
        fn GetCurrentProcess() -> HANDLE;
        fn SetProcessInformation(process: HANDLE, class: i32, info: *const core::ffi::c_void, size: u32) -> BOOL;
        fn GetPriorityClass(process: HANDLE) -> u32;
        fn SetPriorityClass(process: HANDLE, class: u32) -> BOOL;
        fn SetThreadExecutionState(flags: u32) -> u32;
    }

    #[link(name = "winmm")]
    unsafe extern "system" {
        fn timeBeginPeriod(period: u32) -> u32;
        fn timeEndPeriod(period: u32) -> u32;
        fn QueryFullProcessImageNameW(h_process: HANDLE, flags: u32, exe_name: *mut u16, size: *mut u32) -> BOOL;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn hwnd(handle: usize) -> HWND {
        handle as HWND
    }

    /// The handle as a live window, or an error naming it.
    fn live(handle: usize) -> Result<HWND, String> {
        let h = hwnd(handle);
        if h.is_null() || unsafe { IsWindow(h) } == 0 {
            return Err(format!("Target window {handle} no longer exists."));
        }
        Ok(h)
    }

    fn window_title(h: HWND) -> String {
        let len = unsafe { GetWindowTextLengthW(h) };
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = unsafe { GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32) }.max(0) as usize;
        String::from_utf16_lossy(&buf[..copied]).trim().to_string()
    }

    fn process_name(pid: u32) -> Option<String> {
        let full = process_path(pid)?;
        full.rsplit(['\\', '/']).next().map(str::to_string)
    }

    /// Full path of the process's .exe.
    fn process_path(pid: u32) -> Option<String> {
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if process.is_null() {
            return None;
        }
        let mut buf = [0u16; 512];
        let mut size = buf.len() as u32;
        let ok = unsafe { QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut size) };
        unsafe { CloseHandle(process) };
        if ok == 0 || size == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..size as usize]))
    }

    // ------------------------------------------------------------------ power throttling

    /// SetProcessInformation class for power throttling (EcoQoS / "Efficiency mode").
    const PROCESS_POWER_THROTTLING: i32 = 4;
    const POWER_THROTTLING_VERSION: u32 = 1;
    const THROTTLE_EXECUTION_SPEED: u32 = 0x1;
    const THROTTLE_IGNORE_TIMER_RESOLUTION: u32 = 0x4;
    const PROCESS_SET_INFORMATION: u32 = 0x0200;
    const IDLE_PRIORITY_CLASS: u32 = 0x40;
    const NORMAL_PRIORITY_CLASS: u32 = 0x20;
    const ES_CONTINUOUS: u32 = 0x8000_0000;
    const ES_SYSTEM_REQUIRED: u32 = 0x1;

    #[repr(C)]
    struct PowerThrottlingState {
        version: u32,
        control_mask: u32,
        state_mask: u32,
    }

    /// Opts a process out of power throttling: the control bits say "I decide", the
    /// empty state says "don't throttle". Works on Windows 10 1709+ and 11; older
    /// systems refuse it harmlessly.
    fn opt_out_of_throttling(process: HANDLE) -> bool {
        let state = PowerThrottlingState {
            version: POWER_THROTTLING_VERSION,
            control_mask: THROTTLE_EXECUTION_SPEED | THROTTLE_IGNORE_TIMER_RESOLUTION,
            state_mask: 0,
        };
        let size = size_of::<PowerThrottlingState>() as u32;
        unsafe {
            SetProcessInformation(process, PROCESS_POWER_THROTTLING, &state as *const _ as *const _, size) != 0
        }
    }

    /// Keeps RetroClicker itself at full speed while it is in the background or the tray,
    /// so Windows never slows its timers down. Called once at startup.
    pub fn keep_self_unthrottled() {
        opt_out_of_throttling(unsafe { GetCurrentProcess() });
    }

    /// While a run is going: 1 ms timer precision (short delays stay accurate) and no
    /// automatic sleep. Both are undone when the run ends.
    pub fn set_running_power(running: bool) {
        unsafe {
            if running {
                timeBeginPeriod(1);
                SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
            } else {
                timeEndPeriod(1);
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        }
    }

    /// Takes a target window's program out of "Efficiency mode": no power throttling,
    /// and normal priority if Windows had dropped it to idle. Skipped for games
    /// protected by anti-cheat. Quietly does nothing if Windows refuses (for example
    /// when the program runs as administrator and RetroClicker does not).
    pub fn unthrottle_target(handle: usize) {
        if is_protected_game(handle) {
            return;
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd(handle), &mut pid) };
        if pid == 0 || pid == std::process::id() {
            return;
        }
        let access = PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION;
        let process = unsafe { OpenProcess(access, 0, pid) };
        if process.is_null() {
            return;
        }
        opt_out_of_throttling(process);
        unsafe {
            if GetPriorityClass(process) == IDLE_PRIORITY_CLASS {
                SetPriorityClass(process, NORMAL_PRIORITY_CLASS);
            }
            CloseHandle(process);
        }
    }

    // ------------------------------------------------------------------ fake foreground

    /// Games known to run anti-cheat, by .exe name (lower case).
    const PROTECTED_EXES: [&str; 14] = [
        "fortniteclient-win64-shipping.exe",
        "valorant-win64-shipping.exe",
        "league of legends.exe",
        "cs2.exe",
        "r5apex.exe",
        "r5apex_dx12.exe",
        "tslgame.exe",
        "rainbowsix.exe",
        "rainbowsix_be.exe",
        "cod.exe",
        "overwatch.exe",
        "eldenring.exe",
        "rustclient.exe",
        "dayz_x64.exe",
    ];
    /// Folders that anti-cheat systems install next to (or above) a game's .exe.
    const ANTI_CHEAT_DIRS: [&str; 5] = ["easyanticheat", "easyanticheat_eos", "battleye", "anticheat", "eac"];

    /// True when the process looks like a game protected by anti-cheat: a known .exe name,
    /// or an anti-cheat folder in its .exe folder or up to three folders above it.
    /// Only the game's files on disk are looked at, never the running game itself.
    fn is_protected_game_path(path: &str) -> bool {
        let path = std::path::Path::new(path);
        let exe = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        if PROTECTED_EXES.contains(&exe.as_str()) {
            return true;
        }
        path.ancestors().skip(1).take(4).any(|dir| {
            std::fs::read_dir(dir).is_ok_and(|entries| {
                entries.flatten().any(|e| {
                    let name = e.file_name().to_string_lossy().to_lowercase();
                    ANTI_CHEAT_DIRS.contains(&name.as_str()) && e.file_type().is_ok_and(|t| t.is_dir())
                })
            })
        })
    }

    /// Per process id: is it a protected game? (Checked once per process, not per click.)
    static PROTECTED_PIDS: std::sync::Mutex<Option<std::collections::HashMap<u32, bool>>> =
        std::sync::Mutex::new(None);

    /// True when the window belongs to a game protected by anti-cheat.
    fn is_protected_game(handle: usize) -> bool {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd(handle), &mut pid) };
        if pid == 0 {
            return false;
        }
        let Ok(mut cache) = PROTECTED_PIDS.lock() else { return false };
        *cache.get_or_insert_with(Default::default).entry(pid).or_insert_with(|| {
            // A path that can't be read is treated as protected, to be safe.
            process_path(pid).is_none_or(|p| is_protected_game_path(&p))
        })
    }

    /// Tells a background window it was just activated, so apps that ignore input while
    /// inactive (browsers, Steam, ...) handle the click or key. Never sent to games
    /// protected by anti-cheat. `inner` is the child that gets the input.
    fn fake_foreground(h: HWND, inner: HWND) {
        // A minimized window is left alone: many apps restore themselves when they are
        // told they were activated, which would pop the window back up.
        if unsafe { IsIconic(h) } != 0 || is_protected_game(h as usize) {
            return;
        }
        unsafe {
            PostMessageW(h, WM_ACTIVATEAPP, 1, 0);
            PostMessageW(h, WM_NCACTIVATE, 1, 0);
            PostMessageW(h, WM_ACTIVATE, WA_ACTIVE, 0);
            if inner != h {
                PostMessageW(inner, WM_SETFOCUS, 0, 0);
            }
        }
    }

    struct EnumContext {
        self_pid: u32,
        seen: std::collections::HashMap<(u32, String), usize>,
        windows: Vec<WindowInfo>,
    }

    unsafe extern "system" fn enum_windows_proc(h: HWND, lparam: LPARAM) -> BOOL {
        let ctx = unsafe { &mut *(lparam as *mut EnumContext) };
        if unsafe { IsWindowVisible(h) } == 0 {
            return TRUE;
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(h, &mut pid) };
        if pid == 0 || pid == ctx.self_pid {
            return TRUE;
        }
        let title = window_title(h);
        if title.is_empty() {
            return TRUE;
        }
        let minimized = unsafe { IsIconic(h) } != 0;
        let mut r = RECT::default();
        if unsafe { GetWindowRect(h, &mut r) } == 0 {
            return TRUE;
        }
        // Skip invisible helper windows (0-1 px) unless they are just minimized.
        if !minimized && (r.right - r.left <= 1 || r.bottom - r.top <= 1) {
            return TRUE;
        }
        // Every window is listed, even two with the same title in the same program
        // (e.g. two browser windows on the same site); those get " #2", " #3", ...
        let n = ctx.seen.entry((pid, title.clone())).or_insert(0);
        *n += 1;
        let title = if *n == 1 { title } else { format!("{title} #{n}") };
        ctx.windows.push(WindowInfo {
            handle: h as usize,
            title,
            process_id: pid,
            process_name: process_name(pid).unwrap_or_else(|| "unknown.exe".into()),
            blocked_reason: None,
            minimized,
        });
        TRUE
    }

    pub fn list_windows() -> Result<Vec<WindowInfo>, String> {
        let mut ctx = EnumContext { self_pid: std::process::id(), seen: Default::default(), windows: Vec::new() };
        if unsafe { EnumWindows(Some(enum_windows_proc), &mut ctx as *mut EnumContext as LPARAM) } == 0 {
            return Err("EnumWindows failed.".into());
        }
        ctx.windows.sort_by_cached_key(|w| w.title.to_lowercase());
        Ok(ctx.windows)
    }

    pub fn validate_target(handle: usize) -> Result<(), String> {
        if unsafe { IsWindowVisible(live(handle)?) } == 0 {
            return Err(format!("Target window {handle} is hidden."));
        }
        Ok(())
    }

    /// Size of the window's client area (the same space clicks and captures use).
    pub fn client_size(handle: usize) -> Result<(i32, i32), String> {
        let mut r = RECT::default();
        if unsafe { GetClientRect(live(handle)?, &mut r) } == 0 {
            return Err("GetClientRect failed.".into());
        }
        Ok(((r.right - r.left).max(1), (r.bottom - r.top).max(1)))
    }

    pub fn cursor_position_for_window(handle: usize) -> Result<(i32, i32), String> {
        let h = live(handle)?;
        let mut pt = POINT::default();
        if unsafe { GetCursorPos(&mut pt) } == 0 {
            return Err("GetCursorPos failed.".into());
        }
        if unsafe { ScreenToClient(h, &mut pt) } == 0 {
            return Err("ScreenToClient failed.".into());
        }
        Ok((pt.x, pt.y))
    }

    pub fn screen_size() -> Result<(i32, i32), String> {
        let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        if w <= 0 || h <= 0 {
            return Err("GetSystemMetrics failed.".into());
        }
        Ok((w, h))
    }

    /// The window that should get keyboard input: the focused child of the target
    /// (e.g. a text box) when there is one, otherwise the target itself.
    fn keyboard_target(h: HWND) -> HWND {
        let thread = unsafe { GetWindowThreadProcessId(h, null_mut()) };
        let mut info = GUITHREADINFO { cb_size: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        if unsafe { GetGUIThreadInfo(thread, &mut info) } != 0 {
            let focus = info.hwnd_focus as HWND;
            if !focus.is_null() && unsafe { IsChild(h, focus) } != 0 {
                return focus;
            }
        }
        h
    }

    /// The window that should get a mouse event at (x, y) in `h`'s client area: the deepest
    /// visible child under that point, with the point moved into that child's client area.
    /// Apps built on Chromium/Electron (Steam, Discord, browsers) draw their content in an
    /// inner child window and ignore mouse messages sent to the outer one.
    fn mouse_target(h: HWND, x: i32, y: i32) -> (HWND, i32, i32) {
        let flags = CWP_SKIPINVISIBLE | CWP_SKIPDISABLED | CWP_SKIPTRANSPARENT;
        let (mut cur, mut pt) = (h, POINT { x, y });
        // A few levels are plenty; the limit only guards against odd window trees.
        for _ in 0..16 {
            let child = unsafe { ChildWindowFromPointEx(cur, pt, flags) };
            if child.is_null() || child == cur {
                break;
            }
            // Move the point into the child's client area (unchanged if the mapping fails).
            let mut moved = pt;
            unsafe { MapWindowPoints(cur, child, &mut moved, 1) };
            (cur, pt) = (child, moved);
        }
        (cur, pt.x, pt.y)
    }

    /// Posts one mouse or keyboard event straight to the window (works in the background).
    pub fn post_input(handle: usize, event: InputEvent) -> Result<(), String> {
        let h = live(handle)?;
        let mouse_lparam = |x: i32, y: i32| (((y.max(0) as u16) as isize) << 16) | (x.max(0) as u16) as isize;
        // Mouse events go to the inner window under the point, after a move to that point,
        // because Chromium-based apps only accept a click where they saw the cursor arrive.
        let move_to = |x: i32, y: i32| {
            let (target, cx, cy) = mouse_target(h, x, y);
            fake_foreground(h, target);
            let lparam = mouse_lparam(cx, cy);
            unsafe { PostMessageW(target, WM_MOUSEMOVE, 0, lparam) };
            (target, lparam)
        };
        let (target, msg, wparam, lparam) = match event {
            InputEvent::Click { button, x, y } => {
                let (down, up, flag) = match button {
                    MouseButton::Left => (WM_LBUTTONDOWN, WM_LBUTTONUP, 0x0001),
                    MouseButton::Right => (WM_RBUTTONDOWN, WM_RBUTTONUP, 0x0002),
                    MouseButton::Middle => (WM_MBUTTONDOWN, WM_MBUTTONUP, 0x0010),
                };
                let (target, lparam) = move_to(x, y);
                unsafe {
                    PostMessageW(target, down, flag, lparam);
                    PostMessageW(target, up, 0, lparam);
                }
                return Ok(());
            }
            InputEvent::MouseDown { button, x, y } => {
                let (msg, flag) = match button {
                    MouseButton::Left => (WM_LBUTTONDOWN, 0x0001),
                    MouseButton::Right => (WM_RBUTTONDOWN, 0x0002),
                    MouseButton::Middle => (WM_MBUTTONDOWN, 0x0010),
                };
                let (target, lparam) = move_to(x, y);
                (target, msg, flag, lparam)
            }
            InputEvent::MouseUp { button, x, y } => {
                let msg = match button {
                    MouseButton::Left => WM_LBUTTONUP,
                    MouseButton::Right => WM_RBUTTONUP,
                    MouseButton::Middle => WM_MBUTTONUP,
                };
                let (target, cx, cy) = mouse_target(h, x, y);
                (target, msg, 0, mouse_lparam(cx, cy))
            }
            InputEvent::KeyDown { vk } | InputEvent::KeyUp { vk } => {
                let up = matches!(event, InputEvent::KeyUp { .. });
                let scan = unsafe { MapVirtualKeyW(vk as u32, 0) } as isize;
                // Arrows, Insert/Delete/Home/End/PageUp/PageDown are "extended" keys.
                let extended = matches!(vk, 0x21..=0x28 | 0x2D | 0x2E) as isize;
                let lparam = 1 | (scan << 16) | (extended << 24) | if up { (1 << 30) | (1 << 31) } else { 0 };
                let target = keyboard_target(h);
                if !up {
                    fake_foreground(h, target);
                }
                (target, if up { WM_KEYUP } else { WM_KEYDOWN }, vk as usize, lparam)
            }
        };
        unsafe { PostMessageW(target, msg, wparam, lparam) };
        track_held(handle, event);
        Ok(())
    }

    /// Keys and buttons that playback pressed and has not released yet, per window.
    static HELD: std::sync::Mutex<Vec<(usize, InputEvent)>> = std::sync::Mutex::new(Vec::new());

    fn track_held(handle: usize, event: InputEvent) {
        let Ok(mut held) = HELD.lock() else { return };
        match event {
            InputEvent::KeyDown { .. } | InputEvent::MouseDown { .. } => held.push((handle, event)),
            InputEvent::KeyUp { vk } => held.retain(|e| *e != (handle, InputEvent::KeyDown { vk })),
            InputEvent::MouseUp { button, .. } => held.retain(|&(h, e)| {
                !(h == handle && matches!(e, InputEvent::MouseDown { button: b, .. } if b == button))
            }),
            InputEvent::Click { .. } => {}
        }
    }

    /// Releases every key and button that a stopped run left pressed in a target,
    /// so nothing stays stuck down there (e.g. a recording stopped half-way).
    pub fn release_held_inputs() {
        let held = HELD.lock().map(|mut h| std::mem::take(&mut *h)).unwrap_or_default();
        for (handle, event) in held.into_iter().rev() {
            let up = match event {
                InputEvent::KeyDown { vk } => InputEvent::KeyUp { vk },
                InputEvent::MouseDown { button, x, y } => InputEvent::MouseUp { button, x, y },
                _ => continue,
            };
            if unsafe { IsWindow(hwnd(handle)) } != 0 {
                let _ = post_input(handle, up);
            }
        }
    }

    /// Last words before the app quits (normally or after a crash): let go of any held
    /// input and remove the tray icons, so no ghost icon stays in the tray.
    pub fn cleanup_before_exit() {
        release_held_inputs();
        RECORDING.store(false, Relaxed);
        let h = TRAY_HWND.swap(0, Relaxed) as HWND;
        let own = if h.is_null() { find_own_visible_hwnd() } else { h };
        if !own.is_null() {
            let mut data = tray_icon_data(own);
            unsafe { Shell_NotifyIconW(NIM_DELETE, &data) };
            data.u_id = 2; // the temporary notification icon, if one is showing
            unsafe { Shell_NotifyIconW(NIM_DELETE, &data) };
        }
    }

    // ------------------------------------------------------------------ recorder

    static RECORDING: AtomicBool = AtomicBool::new(false);
    static RECORDED: std::sync::Mutex<Vec<RecordedEvent>> = std::sync::Mutex::new(Vec::new());
    static RECORDER: std::sync::Mutex<Option<std::thread::JoinHandle<()>>> = std::sync::Mutex::new(None);
    /// When the current recording started (event times are measured from it).
    static RECORD_START: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
    /// How often the recorder samples the keyboard and mouse buttons.
    const RECORD_POLL: Duration = Duration::from_millis(8);

    /// Starts recording mouse buttons and keys. Mouse positions are taken relative to
    /// `target`; clicks outside it are skipped. The record hotkey itself is ignored.
    pub fn start_recording(target: usize) -> Result<(), String> {
        let h = live(target)?;
        if RECORDING.swap(true, Relaxed) {
            return Err("already recording".into());
        }
        if let Ok(mut events) = RECORDED.lock() {
            events.clear();
        }
        let record_vk = HOTKEYS[Hotkey::Record as usize].load(Relaxed) as usize;
        let target_addr = h as usize; // raw pointers can't cross threads; the address can
        let start = std::time::Instant::now();
        if let Ok(mut slot) = RECORD_START.lock() {
            *slot = Some(start);
        }
        let handle =
            std::thread::Builder::new().name("retroclick-recorder".into()).stack_size(128 * 1024).spawn(move || {
                let h = target_addr as HWND;
                // Keys held when recording starts (e.g. Ctrl of the hotkey) are ignored until released.
                let mut was_down = [false; 256];
                let mut ignore = [false; 256];
                for vk in 1..256 {
                    was_down[vk] = key_down(vk as i32);
                    ignore[vk] = was_down[vk];
                }
                let mut mouse_ok = [false; 3];
                while RECORDING.load(Relaxed) {
                    for vk in 1..256usize {
                        // Skip left/right duplicates of Shift/Ctrl/Alt (0xA0-0xA5) and X buttons.
                        if matches!(vk, 0x05 | 0x06 | 0xA0..=0xA5) || vk == record_vk {
                            continue;
                        }
                        let down = key_down(vk as i32);
                        if down == was_down[vk] {
                            continue;
                        }
                        was_down[vk] = down;
                        if std::mem::take(&mut ignore[vk]) {
                            continue;
                        }
                        let event = match vk {
                            0x01 | 0x02 | 0x04 => {
                                let (button, slot) = match vk {
                                    0x01 => (MouseButton::Left, 0),
                                    0x02 => (MouseButton::Right, 1),
                                    _ => (MouseButton::Middle, 2),
                                };
                                let Some((x, y, inside)) = cursor_in(h) else { continue };
                                if down {
                                    mouse_ok[slot] = inside;
                                    if !inside {
                                        continue;
                                    }
                                    InputEvent::MouseDown { button, x, y }
                                } else {
                                    if !std::mem::take(&mut mouse_ok[slot]) {
                                        continue;
                                    }
                                    let (w, hgt) = client_size(h as usize).unwrap_or((1, 1));
                                    InputEvent::MouseUp { button, x: x.clamp(0, w - 1), y: y.clamp(0, hgt - 1) }
                                }
                            }
                            _ if down => InputEvent::KeyDown { vk: vk as u16 },
                            _ => InputEvent::KeyUp { vk: vk as u16 },
                        };
                        let at_ms = start.elapsed().as_millis() as u32;
                        if let Ok(mut events) = RECORDED.lock()
                            && events.len() < MAX_RECORDED_EVENTS
                        {
                            events.push(RecordedEvent { at_ms, event });
                        }
                    }
                    std::thread::sleep(RECORD_POLL);
                }
            });
        match handle {
            Ok(handle) => {
                if let Ok(mut slot) = RECORDER.lock() {
                    *slot = Some(handle);
                }
                Ok(())
            }
            Err(e) => {
                RECORDING.store(false, Relaxed);
                Err(e.to_string())
            }
        }
    }

    /// Cursor position in `h`'s client area and whether it is inside it.
    fn cursor_in(h: HWND) -> Option<(i32, i32, bool)> {
        let mut pt = POINT::default();
        if unsafe { GetCursorPos(&mut pt) == 0 || ScreenToClient(h, &mut pt) == 0 } {
            return None;
        }
        let (w, hgt) = client_size(h as usize).ok()?;
        Some((pt.x, pt.y, pt.x >= 0 && pt.y >= 0 && pt.x < w && pt.y < hgt))
    }

    /// Events recorded so far (for a live counter in the UI).
    pub fn recorded_count() -> usize {
        RECORDED.lock().map_or(0, |e| e.len())
    }

    /// Stops recording and returns the cleaned-up events (starting at 0 ms) and the
    /// recording's length up to now, so playback keeps the pause before the stop key.
    pub fn stop_recording() -> (Vec<RecordedEvent>, u32) {
        let stop_ms = RECORD_START.lock().ok().and_then(|mut s| s.take()).map_or(0, |t| t.elapsed().as_millis() as u32);
        RECORDING.store(false, Relaxed);
        if let Some(handle) = RECORDER.lock().ok().and_then(|mut slot| slot.take()) {
            let _ = handle.join();
        }
        clean_recording(RECORDED.lock().map(|mut e| std::mem::take(&mut *e)).unwrap_or_default(), stop_ms)
    }

    // ------------------------------------------------------------------ tray

    static OLD_WNDPROC: AtomicIsize = AtomicIsize::new(0);

    /// The icon embedded in the .exe by build.rs (resource id 1), or the stock one.
    fn app_icon() -> HICON {
        let own = unsafe { LoadIconW(GetModuleHandleW(null()), std::ptr::without_provenance::<u16>(1)) };
        if own.is_null() { unsafe { LoadIconW(null_mut(), IDI_APPLICATION) } } else { own }
    }

    /// Hover text of the tray icon: the app name and whether it is clicking.
    fn tray_tip() -> &'static str {
        let m = crate::i18n::msg();
        if super::CLICKER_RUNNING.load(Relaxed) { m.tray_tip_running } else { m.tray_tip_stopped }
    }

    /// Updates the tray icon's hover text after the running state changed.
    pub fn refresh_tray_tip() {
        let h = TRAY_HWND.load(Relaxed) as HWND;
        if !h.is_null() {
            unsafe { Shell_NotifyIconW(NIM_MODIFY, &tray_icon_data(h)) };
        }
    }

    fn tray_icon_data(h: HWND) -> NOTIFYICONDATAW {
        let mut tip = [0u16; 128];
        for (dst, src) in tip.iter_mut().zip(tray_tip().encode_utf16()) {
            *dst = src;
        }
        NOTIFYICONDATAW {
            cb_size: size_of::<NOTIFYICONDATAW>() as u32,
            h_wnd: h,
            u_id: 1,
            u_flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            u_callback_message: WM_APP_TRAY,
            h_icon: app_icon(),
            sz_tip: tip,
            dw_state: 0,
            dw_state_mask: 0,
            sz_info: [0; 256],
            u_timeout_or_version: 0,
            sz_info_title: [0; 64],
            dw_info_flags: 0,
            guid_item: [0; 16],
            h_balloon_icon: null_mut(),
        }
    }

    /// Shows a Windows notification (a toast on Windows 10/11). Uses the tray icon when
    /// the app is in the tray; otherwise adds a temporary icon for a few seconds.
    pub fn notify(title: &str, text: &str) {
        let tray = TRAY_HWND.load(Relaxed) as HWND;
        let temporary = tray.is_null();
        let h = if temporary { find_own_visible_hwnd() } else { tray };
        if h.is_null() {
            return;
        }
        let mut data = tray_icon_data(h);
        if temporary {
            data.u_id = 2;
            data.u_flags = NIF_ICON | NIF_TIP | NIF_INFO;
        } else {
            data.u_flags = NIF_INFO;
        }
        for (dst, src) in data.sz_info_title.iter_mut().take(63).zip(title.encode_utf16()) {
            *dst = src;
        }
        for (dst, src) in data.sz_info.iter_mut().take(255).zip(text.encode_utf16()) {
            *dst = src;
        }
        data.dw_info_flags = NIIF_INFO;
        let shown = unsafe { Shell_NotifyIconW(if temporary { NIM_ADD } else { NIM_MODIFY }, &data) } != 0;
        if temporary && shown {
            // Remove the temporary icon once the notification has had time to show.
            let addr = h as usize; // raw pointers can't cross threads; the address can
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(10));
                let mut gone = tray_icon_data(addr as HWND);
                gone.u_id = 2;
                unsafe { Shell_NotifyIconW(NIM_DELETE, &gone) };
            });
        }
    }

    /// Allows one running copy. If RetroClicker is already open, brings its window
    /// forward (or back from the tray) and returns true, so this copy can quit.
    pub fn activate_existing_instance() -> bool {
        let name = wide("Local\\RetroClicker.SingleInstance");
        // The mutex stays open for the life of the process; that is what marks it as running.
        let mutex = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
        if mutex.is_null() || unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
            return false;
        }
        unsafe extern "system" fn find(h: HWND, lparam: LPARAM) -> BOOL {
            let data = unsafe { &mut *(lparam as *mut (Option<String>, HWND)) };
            let mut title = [0u16; 64];
            let len = unsafe { GetWindowTextW(h, title.as_mut_ptr(), title.len() as i32) };
            if String::from_utf16_lossy(&title[..len.max(0) as usize]) != "RetroClicker" {
                return TRUE;
            }
            let mut pid = 0u32;
            unsafe { GetWindowThreadProcessId(h, &mut pid) };
            if pid != std::process::id() && process_name(pid) == data.0 {
                data.1 = h;
                return 0;
            }
            TRUE
        }
        let own_exe =
            std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
        let mut found: (Option<String>, HWND) = (own_exe, null_mut());
        unsafe { EnumWindows(Some(find), &mut found as *mut _ as LPARAM) };
        let h = found.1;
        if !h.is_null() {
            unsafe {
                if IsWindowVisible(h) == 0 {
                    // Hidden in the tray: act as if its tray icon was clicked.
                    PostMessageW(h, WM_APP_TRAY, 1, WM_LBUTTONUP as LPARAM);
                } else {
                    ShowWindow(h, SW_RESTORE);
                    SetForegroundWindow(h);
                }
            }
        }
        true
    }

    fn find_own_visible_hwnd() -> HWND {
        unsafe extern "system" fn find(h: HWND, lparam: LPARAM) -> BOOL {
            let data = unsafe { &mut *(lparam as *mut (u32, HWND)) };
            let mut pid = 0u32;
            unsafe { GetWindowThreadProcessId(h, &mut pid) };
            if pid == data.0 && unsafe { IsWindowVisible(h) } != 0 {
                data.1 = h;
                return 0;
            }
            TRUE
        }
        let mut pair: (u32, HWND) = (std::process::id(), null_mut());
        unsafe { EnumWindows(Some(find), &mut pair as *mut _ as LPARAM) };
        pair.1
    }

    fn restore_main_window(h: HWND) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &tray_icon_data(h));
            TRAY_HWND.store(0, Relaxed);
            ShowWindow(h, SW_RESTORE);
            ShowWindow(h, SW_SHOW);
            SetForegroundWindow(h);
        }
        MINIMIZED_TO_TRAY.store(false, Relaxed);
        TRAY_RESTORED.store(true, Relaxed);
    }

    fn show_tray_menu(h: HWND) {
        let menu = unsafe { CreatePopupMenu() };
        if menu.is_null() {
            return;
        }
        let m = crate::i18n::msg();
        let (open, exit) = (wide(m.tray_open), wide(m.tray_exit));
        // One item that starts or stops, depending on what the clicker is doing now.
        let toggle = wide(if super::CLICKER_RUNNING.load(Relaxed) { m.tray_stop } else { m.tray_start });
        let mut pt = POINT::default();
        let cmd = unsafe {
            AppendMenuW(menu, MF_STRING, TRAY_CMD_TOGGLE, toggle.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, TRAY_CMD_OPEN, open.as_ptr());
            AppendMenuW(menu, MF_STRING, TRAY_CMD_EXIT, exit.as_ptr());
            GetCursorPos(&mut pt);
            // Required so the menu closes when the user clicks elsewhere.
            SetForegroundWindow(h);
            let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, h, null());
            DestroyMenu(menu);
            cmd as usize
        };
        match cmd {
            // Same as pressing the start/stop hotkey; the app's tick picks it up.
            TRAY_CMD_TOGGLE => super::HOTKEY_PRESSED[Hotkey::StartStop as usize].store(true, Relaxed),
            TRAY_CMD_OPEN => restore_main_window(h),
            TRAY_CMD_EXIT => {
                cleanup_before_exit();
                std::process::exit(0);
            }
            _ => {}
        }
    }

    unsafe extern "system" fn tray_wndproc(h: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if msg == WM_APP_TRAY {
            match (lparam as u32) & 0xFFFF {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => restore_main_window(h),
                WM_RBUTTONUP => show_tray_menu(h),
                _ => {}
            }
            return 0;
        }
        unsafe { CallWindowProcW(OLD_WNDPROC.load(Relaxed), h, msg, wparam, lparam) }
    }

    fn install_tray_proc(h: HWND) -> bool {
        if OLD_WNDPROC.load(Relaxed) != 0 {
            return true;
        }
        let old = unsafe { SetWindowLongPtrW(h, GWLP_WNDPROC, tray_wndproc as *const () as isize) };
        OLD_WNDPROC.store(old, Relaxed);
        old != 0
    }

    /// Hides the main window behind a tray icon. If the icon cannot be created the
    /// window is minimized to the taskbar instead, so the app never vanishes.
    /// Returns true when the window was handled.
    pub fn minimize_app_to_tray() -> bool {
        let h = find_own_visible_hwnd();
        if h.is_null() {
            return false;
        }
        if install_tray_proc(h) && unsafe { Shell_NotifyIconW(NIM_ADD, &tray_icon_data(h)) } != 0 {
            TRAY_HWND.store(h as isize, Relaxed);
            MINIMIZED_TO_TRAY.store(true, Relaxed);
            unsafe { ShowWindow(h, SW_HIDE) };
        } else {
            unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        true
    }

    // ------------------------------------------------------------------ hotkey

    static HOTKEYS: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
    static HOTKEY_THREAD_STARTED: AtomicBool = AtomicBool::new(false);

    /// Windows virtual-key code for a hotkey label ("F9", "A", "Space", ...), 0 if unsupported.
    pub fn vk_for_label(label: &str) -> u32 {
        let label = label.trim();
        let upper = label.to_ascii_uppercase();
        if let Some(n) = upper.strip_prefix('F').and_then(|n| n.parse::<u32>().ok())
            && (1..=24).contains(&n)
        {
            return 0x70 + n - 1;
        }
        let mut chars = upper.chars();
        if let (Some(c), None) = (chars.next(), chars.next())
            && (c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            return c as u32;
        }
        match label {
            "Backspace" => 0x08,
            "Tab" => 0x09,
            "Enter" => 0x0D,
            "Pause" => 0x13,
            "Space" => 0x20,
            "PageUp" => 0x21,
            "PageDown" => 0x22,
            "End" => 0x23,
            "Home" => 0x24,
            "ArrowLeft" => 0x25,
            "ArrowUp" => 0x26,
            "ArrowRight" => 0x27,
            "ArrowDown" => 0x28,
            "PrintScreen" => 0x2C,
            "Insert" => 0x2D,
            "Delete" => 0x2E,
            "NumLock" => 0x90,
            "ScrollLock" => 0x91,
            _ => 0,
        }
    }

    pub fn is_supported_hotkey(label: &str) -> bool {
        vk_for_label(label) != 0
    }

    fn key_down(vk: i32) -> bool {
        (unsafe { GetAsyncKeyState(vk) } as u16) & 0x8000 != 0
    }

    /// Sets Ctrl+<label> as a global hotkey (works while unfocused or in the tray).
    /// Ctrl is fixed as a guard against accidental presses.
    pub fn set_global_hotkey(which: Hotkey, label: &str) {
        HOTKEYS[which as usize].store(vk_for_label(label), Relaxed);
        if HOTKEY_THREAD_STARTED.swap(true, Relaxed) {
            return;
        }
        let _ = std::thread::Builder::new().name("retroclick-hotkey".into()).stack_size(64 * 1024).spawn(|| {
            let (mut last_vk, mut was_down) = ([0u32; 2], [false; 2]);
            loop {
                // Only look at the second keys while Ctrl is held.
                let ctrl = key_down(VK_CONTROL);
                for i in 0..2 {
                    let vk = HOTKEYS[i].load(Relaxed);
                    let down = ctrl && vk != 0 && key_down(vk as i32);
                    // Right after a hotkey change, never fire for a key that is already held.
                    if vk == last_vk[i] && down && !was_down[i] {
                        HOTKEY_PRESSED[i].store(true, Relaxed);
                    }
                    (last_vk[i], was_down[i]) = (vk, down);
                }
                std::thread::sleep(HOTKEY_POLL);
            }
        });
    }

    // ------------------------------------------------------------------ file dialogs

    /// Shows the Windows Save (`save = true`) or Open dialog for a .json file.
    pub fn pick_json_file(save: bool, default_name: &str) -> Option<String> {
        let mut file = [0u16; 260];
        for (dst, src) in file.iter_mut().zip(default_name.encode_utf16().take(259)) {
            *dst = src;
        }
        let filter = wide("JSON Files (*.json)\0*.json\0All Files (*.*)\0*.*\0");
        let m = crate::i18n::msg();
        let title = wide(if save { m.export_title } else { m.import_title });
        let def_ext = wide("json");
        let flags = OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | if save { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST };

        let mut ofn = OPENFILENAMEW {
            l_struct_size: size_of::<OPENFILENAMEW>() as u32,
            hwnd_owner: null_mut(),
            h_instance: null_mut(),
            lpstr_filter: filter.as_ptr(),
            lpstr_custom_filter: null_mut(),
            n_max_cust_filter: 0,
            n_filter_index: 1,
            lpstr_file: file.as_mut_ptr(),
            n_max_file: file.len() as u32,
            lpstr_file_title: null_mut(),
            n_max_file_title: 0,
            lpstr_initial_dir: null(),
            lpstr_title: title.as_ptr(),
            flags,
            n_file_offset: 0,
            n_file_extension: 0,
            lpstr_def_ext: def_ext.as_ptr(),
            l_cust_data: 0,
            lpfn_hook: null(),
            lp_template_name: null(),
            pv_reserved: null_mut(),
            dw_reserved: 0,
            flags_ex: 0,
        };
        let ok = unsafe { if save { GetSaveFileNameW(&mut ofn) } else { GetOpenFileNameW(&mut ofn) } };
        if ok == 0 {
            return None;
        }
        let end = file.iter().position(|&c| c == 0).unwrap_or(file.len());
        let path = OsString::from_wide(&file[..end]).to_string_lossy().into_owned();
        (!path.trim().is_empty()).then_some(path)
    }
}