#![windows_subsystem = "windows"]

mod carrier;
mod games;

use games::{Game, GAMES};
use std::cell::RefCell;
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const APP_NAME: &str = "Playtime Farmer";
const TRAY_UID: u32 = 1;
const WM_TRAY: u32 = WM_APP + 1;
const TIMER_WATCHDOG: usize = 1;
const TIMER_TIP: usize = 2;

const CMD_TOGGLE: u32 = 100;
const CMD_AUTOSTART: u32 = 101;
const CMD_OPEN_CONFIG: u32 = 102;
const CMD_QUIT: u32 = 103;
const CMD_GAME_BASE: u32 = 200;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "PlaytimeFarmer";
const MUTEX_NAME: &str = "Local\\PlaytimeFarmerTray";

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| cell.borrow_mut().as_mut().map(f))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn set_wide(dst: &mut [u16], s: &str) {
    for slot in dst.iter_mut() {
        *slot = 0;
    }
    for (slot, unit) in dst.iter_mut().zip(s.encode_utf16()) {
        *slot = unit;
    }
}

// ---------------------------------------------------------------------------
// Config
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct GameCfg {
    name: String,
    exe: String,
    title: String,
}

impl GameCfg {
    fn from_game(g: Game) -> Self {
        Self {
            name: g.name.to_string(),
            exe: g.exe.to_string(),
            title: g.title.to_string(),
        }
    }
}

/// Validate and normalise a carrier executable path. Relative folders are
/// allowed (for example `win64/cs2.exe` or `game/eldenring.exe`) because some
/// Discord detectable entries are matched against the process path suffix.
/// Backslashes are converted to forward slashes; absolute paths, drive letters
/// and `..` traversal are rejected.
fn normalize_exe_path(input: &str) -> Option<String> {
    let mut s = input.trim().replace('\\', "/");
    while let Some(rest) = s.strip_prefix("./") {
        s = rest.to_string();
    }
    if s.is_empty() || s.len() > 200 || s.starts_with('/') || s.ends_with('/') {
        return None;
    }
    let mut segments = s.split('/').peekable();
    while let Some(segment) = segments.next() {
        if segment.is_empty() || segment == "." || segment == ".." {
            return None;
        }
        if segment.ends_with(' ') || segment.ends_with('.') {
            return None;
        }
        if segment.chars().any(|c| {
            matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || (c as u32) < 0x20
        }) {
            return None;
        }
        if segments.peek().is_none() && !segment.to_ascii_lowercase().ends_with(".exe") {
            return None;
        }
    }
    Some(s)
}

fn clean_value(value: &str) -> String {
    value
        .trim()
        .chars()
        .filter(|c| *c != '\r' && *c != '\n')
        .take(160)
        .collect()
}

fn load_config(dir: &Path) -> (GameCfg, bool) {
    let mut name: Option<String> = None;
    let mut exe: Option<String> = None;
    let mut title: Option<String> = None;
    let mut paused = false;

    if let Ok(text) = fs::read_to_string(dir.join("config.ini")) {
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = clean_value(value);
            match key.trim().to_ascii_lowercase().as_str() {
                "name" if !value.is_empty() => name = Some(value),
                "exe" if !value.is_empty() => exe = Some(value),
                "title" if !value.is_empty() => title = Some(value),
                "paused" => paused = matches!(value.as_str(), "1" | "true" | "yes" | "on"),
                _ => {}
            }
        }
    }

    let game = match exe.and_then(|e| normalize_exe_path(&e)) {
        Some(exe) => {
            let builtin = games::find_by_exe(&exe);
            let fallback_name = builtin.map(|g| g.name.to_string()).unwrap_or_else(|| {
                let file = exe.rsplit('/').next().unwrap_or(&exe);
                let stem = &file[..file.len().saturating_sub(4)];
                if stem.is_empty() {
                    "Custom Game".to_string()
                } else {
                    stem.to_string()
                }
            });
            let fallback_title = builtin
                .map(|g| g.title.to_string())
                .unwrap_or_else(|| fallback_name.clone());
            GameCfg {
                name: name.unwrap_or(fallback_name),
                exe,
                title: title.unwrap_or(fallback_title),
            }
        }
        None => GameCfg::from_game(games::default_game()),
    };

    (game, paused)
}

fn save_config(app: &App) {
    let _ = fs::create_dir_all(&app.config_dir);
    let body = format!(
        "# Playtime Farmer config\n\
         # Built-in games are selected from the tray menu. For a custom game:\n\
         # close the app, edit exe/title/name below, then launch it again.\n\
         # exe is relative to Discord's detectable-applications list entry and may\n\
         # include folders, e.g. celeste.exe or win64/cs2.exe (no drive or ..).\n\
         name={}\n\
         exe={}\n\
         title={}\n\
         paused={}\n",
        app.game.name,
        app.game.exe,
        app.game.title,
        if app.paused { 1 } else { 0 }
    );
    let _ = fs::write(app.config_dir.join("config.ini"), body);
}

// ---------------------------------------------------------------------------
// Logging / helpers
// ---------------------------------------------------------------------------

fn log_line(config_dir: &Path, message: &str) {
    let _ = fs::create_dir_all(config_dir);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(config_dir.join("farmer.log"))
    {
        let _ = writeln!(file, "[{stamp}] {message}");
    }
}

fn format_duration(total: Duration) -> String {
    let secs = total.as_secs();
    format!("{:02}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
}

fn show_error(title: &str, message: &str) {
    let t = wide(title);
    let m = wide(message);
    unsafe {
        MessageBoxW(0, m.as_ptr(), t.as_ptr(), MB_OK | MB_ICONERROR | MB_SETFOREGROUND);
    }
}

fn appdata_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("PlaytimeFarmer")
}

fn local_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("PlaytimeFarmer")
}

// ---------------------------------------------------------------------------
// Auto-start (HKCU Run)
// ---------------------------------------------------------------------------

fn autostart_enabled() -> bool {
    let sub = wide(RUN_KEY);
    let value = wide(RUN_VALUE);
    unsafe {
        let mut key: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_QUERY_VALUE, &mut key)
            != ERROR_SUCCESS
        {
            return false;
        }
        let mut size: u32 = 0;
        let rc = RegQueryValueExW(
            key,
            value.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut size,
        );
        RegCloseKey(key);
        rc == ERROR_SUCCESS
    }
}

fn set_autostart(enable: bool) -> Result<(), String> {
    let sub = wide(RUN_KEY);
    let value = wide(RUN_VALUE);
    unsafe {
        let mut key: HKEY = 0;
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut key);
        if rc != ERROR_SUCCESS {
            return Err(format!("cannot open HKCU Run key (error {rc})"));
        }
        let result = if enable {
            let exe = std::env::current_exe()
                .map_err(|e| format!("cannot resolve executable path: {e}"))?;
            let quoted = format!("\"{}\"", exe.display());
            let data = wide(&quoted);
            RegSetValueExW(
                key,
                value.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * 2) as u32,
            )
        } else {
            let rc = RegDeleteValueW(key, value.as_ptr());
            if rc == ERROR_SUCCESS || rc == 2 {
                ERROR_SUCCESS
            } else {
                rc
            }
        };
        RegCloseKey(key);
        if result == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!("registry update failed (error {result})"))
        }
    }
}

// ---------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------

struct Carrier {
    proc: Child,
    pid: u32,
    started: Instant,
}

struct App {
    hwnd: HWND,
    hicon: HICON,
    exe_path: PathBuf,
    config_dir: PathBuf,
    carrier_dir: PathBuf,
    game: GameCfg,
    paused: bool,
    child: Option<Carrier>,
    accumulated: Duration,
    tray_added: bool,
    tray_error_logged: bool,
    last_spawn_error: Option<String>,
}

impl App {
    fn elapsed(&self) -> Duration {
        self.accumulated
            + self
                .child
                .as_ref()
                .map(|c| c.started.elapsed())
                .unwrap_or_default()
    }

    /// Map a detectable-list relative exe entry (e.g. `game/eldenring.exe` or
    /// `overwatch.exe`) to its path inside the carrier directory.
    fn carrier_path(&self, exe: &str) -> PathBuf {
        let mut path = self.carrier_dir.clone();
        for segment in exe.replace('\\', "/").split('/') {
            if !segment.is_empty() && segment != "." && segment != ".." {
                path.push(segment);
            }
        }
        path
    }

    /// Remove a carrier executable and any now-empty folders under
    /// `carrier_dir` that held it. `carrier_dir` itself is kept.
    fn remove_carrier_file(&self, exe: &str) {
        let path = self.carrier_path(exe);
        let _ = fs::remove_file(&path);
        let mut parent = path.parent();
        while let Some(dir) = parent {
            if dir == self.carrier_dir || !dir.starts_with(&self.carrier_dir) {
                break;
            }
            if fs::remove_dir(dir).is_err() {
                break; // non-empty or already gone
            }
            parent = dir.parent();
        }
    }

    /// Make sure `<carrier_dir>/<game exe>` exists and is current. The carrier
    /// is just a copy of this executable.
    fn ensure_carrier_file(&self) -> Result<PathBuf, String> {
        let dest = self.carrier_path(&self.game.exe);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        let src_meta = fs::metadata(&self.exe_path)
            .map_err(|e| format!("cannot read own executable: {e}"))?;
        let fresh = match fs::metadata(&dest) {
            Ok(dst_meta) => {
                dst_meta.len() == src_meta.len()
                    && match (dst_meta.modified().ok(), src_meta.modified().ok()) {
                        (Some(dst), Some(src)) => dst >= src,
                        _ => false,
                    }
            }
            Err(_) => false,
        };
        if !fresh {
            if let Err(first) = fs::copy(&self.exe_path, &dest) {
                // A previous carrier may still be releasing the file lock.
                let _ = fs::remove_file(&dest);
                fs::copy(&self.exe_path, &dest).map_err(|e| {
                    format!(
                        "cannot copy carrier to {}: {e} (first attempt: {first})",
                        dest.display()
                    )
                })?;
            }
        }
        Ok(dest)
    }

    fn start_child(&mut self) -> Result<(), String> {
        if self.paused || self.child.is_some() {
            return Ok(());
        }
        let carrier_file = self.ensure_carrier_file()?;
        let child = Command::new(&carrier_file)
            .arg("--carrier")
            .arg(std::process::id().to_string())
            .arg(&self.game.title)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("cannot launch {}: {e}", carrier_file.display()))?;
        let pid = child.id();
        self.child = Some(Carrier {
            proc: child,
            pid,
            started: Instant::now(),
        });
        self.last_spawn_error = None;
        log_line(
            &self.config_dir,
            &format!("started carrier '{}' pid={pid}", self.game.exe),
        );
        Ok(())
    }

    fn try_start(&mut self, show_dialog: bool) {
        if let Err(err) = self.start_child() {
            if self.last_spawn_error.as_deref() != Some(err.as_str()) {
                log_line(&self.config_dir, &format!("start failed: {err}"));
                self.last_spawn_error = Some(err.clone());
            }
            if show_dialog {
                show_error(
                    APP_NAME,
                    &format!(
                        "Could not start the game carrier.\n\n{err}\n\nCheck that security software is not blocking the carrier folder:\n{}",
                        self.carrier_dir.display()
                    ),
                );
            }
        }
    }

    /// Terminate the carrier, optionally banking elapsed time into the session
    /// total, and remove its copied executable.
    fn stop_child(&mut self, bank_time: bool) {
        if let Some(mut carrier) = self.child.take() {
            if bank_time {
                self.accumulated += carrier.started.elapsed();
            }
            let _ = carrier.proc.kill();
            let _ = carrier.proc.wait();
            self.remove_carrier_file(&self.game.exe);
            log_line(
                &self.config_dir,
                &format!("stopped carrier '{}' pid={}", self.game.exe, carrier.pid),
            );
        }
    }

    fn check_child(&mut self) {
        let exited = match self.child.as_mut() {
            Some(carrier) => !matches!(carrier.proc.try_wait(), Ok(None)),
            None => false,
        };
        if exited {
            if let Some(mut carrier) = self.child.take() {
                self.accumulated += carrier.started.elapsed();
                let _ = carrier.proc.wait();
                log_line(
                    &self.config_dir,
                    &format!(
                        "carrier '{}' pid={} exited; restarting",
                        self.game.exe, carrier.pid
                    ),
                );
            }
        }
        if self.child.is_none() && !self.paused {
            self.try_start(false);
        }
    }

    fn switch_game(&mut self, game: GameCfg) {
        if games::same_exe(&game.exe, &self.game.exe)
            && game.title == self.game.title
            && game.name == self.game.name
        {
            return;
        }
        // Bank time under the old game, then stop so its carrier file unlocks.
        self.stop_child(true);
        let old_exe = self.game.exe.clone();
        self.game = game;
        self.remove_carrier_file(&old_exe);
        save_config(self);
        log_line(
            &self.config_dir,
            &format!("switched game to '{}' ({})", self.game.name, self.game.exe),
        );
        if !self.paused {
            self.try_start(true);
        }
        self.update_tip();
    }

    fn toggle_paused(&mut self) {
        if self.paused {
            self.paused = false;
            save_config(self);
            self.try_start(true);
        } else {
            self.paused = true;
            self.stop_child(true);
            save_config(self);
        }
        self.update_tip();
    }

    fn handle_command(&mut self, cmd: u32) {
        if cmd == CMD_TOGGLE {
            self.toggle_paused();
        } else if cmd == CMD_AUTOSTART {
            let enable = !autostart_enabled();
            if let Err(err) = set_autostart(enable) {
                log_line(&self.config_dir, &format!("autostart failed: {err}"));
                show_error(APP_NAME, &format!("Could not update auto-start.\n\n{err}"));
            } else {
                log_line(
                    &self.config_dir,
                    &format!("autostart {}", if enable { "enabled" } else { "disabled" }),
                );
            }
        } else if cmd == CMD_OPEN_CONFIG {
            let _ = fs::create_dir_all(&self.config_dir);
            let _ = Command::new("explorer.exe").arg(&self.config_dir).spawn();
        } else if cmd >= CMD_GAME_BASE {
            let index = (cmd - CMD_GAME_BASE) as usize;
            if let Some(game) = GAMES.get(index) {
                self.switch_game(GameCfg::from_game(*game));
            }
        }
    }

    // ----- tray -----------------------------------------------------------

    fn tray_tip_text(&self) -> String {
        let state = if self.paused {
            "Paused".to_string()
        } else {
            self.game.name.clone()
        };
        format!("{APP_NAME} | {state} | {}", format_duration(self.elapsed()))
    }

    fn tray_add(&mut self) -> bool {
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_UID;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY;
        nid.hIcon = self.hicon;
        set_wide(&mut nid.szTip, &self.tray_tip_text());
        let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &nid) } != 0;
        if ok {
            self.tray_added = true;
        }
        ok
    }

    fn ensure_tray(&mut self) {
        if self.tray_added {
            return;
        }
        if self.tray_add() {
            self.tray_error_logged = false;
            log_line(&self.config_dir, "tray icon added");
        } else if !self.tray_error_logged {
            self.tray_error_logged = true;
            let err = unsafe { GetLastError() };
            log_line(
                &self.config_dir,
                &format!("tray icon add failed (error {err}); retrying"),
            );
        }
    }

    fn update_tip(&mut self) {
        if !self.tray_added {
            return;
        }
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_UID;
        nid.uFlags = NIF_TIP;
        set_wide(&mut nid.szTip, &self.tray_tip_text());
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn tray_remove(&mut self) {
        if !self.tray_added {
            return;
        }
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_UID;
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
        self.tray_added = false;
    }

    fn shutdown(&mut self) {
        self.tray_remove();
        self.stop_child(true);
        save_config(self);
        log_line(&self.config_dir, "tray app stopped");
    }
}

// ---------------------------------------------------------------------------
// Tray menu
// ---------------------------------------------------------------------------

struct MenuModel {
    status_line: String,
    time_line: String,
    paused: bool,
    game_exe: String,
    game_name: String,
    autostart: bool,
}

fn show_menu() {
    let model = match with_app(|app| {
        let status = if app.paused {
            format!("Status: Paused ({} saved)", format_duration(app.elapsed()))
        } else {
            format!("Status: Farming {} ({})", app.game.name, format_duration(app.elapsed()))
        };
        MenuModel {
            status_line: status,
            time_line: format!("Session playtime: {}", format_duration(app.elapsed())),
            paused: app.paused,
            game_exe: app.game.exe.clone(),
            game_name: app.game.name.clone(),
            autostart: autostart_enabled(),
        }
    }) {
        Some(m) => m,
        None => return,
    };

    let hwnd = match with_app(|app| app.hwnd) {
        Some(h) => h,
        None => return,
    };

    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 {
            return;
        }

        let status_w = wide(&model.status_line);
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, status_w.as_ptr());

        let time_w = wide(&model.time_line);
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, time_w.as_ptr());

        if model.paused {
            AppendMenuW(menu, MF_STRING, CMD_TOGGLE as usize, wide("Resume farming").as_ptr());
        } else {
            AppendMenuW(menu, MF_STRING, CMD_TOGGLE as usize, wide("Pause farming").as_ptr());
        }

        let game_menu = CreatePopupMenu();
        let selected_is_builtin = games::find_by_exe(&model.game_exe).is_some();
        if !selected_is_builtin {
            let custom = format!("Custom: {} ({})", model.game_name, model.game_exe);
            AppendMenuW(game_menu, MF_STRING | MF_GRAYED, 0, wide(&custom).as_ptr());
            AppendMenuW(game_menu, MF_SEPARATOR, 0, std::ptr::null());
        }
        for category in games::CATEGORIES {
            let cat_menu = CreatePopupMenu();
            let mut count = 0usize;
            let mut has_current = false;
            for (i, game) in GAMES.iter().enumerate() {
                if game.category != *category {
                    continue;
                }
                count += 1;
                let is_current = games::same_exe(game.exe, &model.game_exe);
                if is_current {
                    has_current = true;
                }
                let mut flags = MF_STRING;
                if is_current {
                    flags |= MF_CHECKED;
                }
                AppendMenuW(
                    cat_menu,
                    flags,
                    (CMD_GAME_BASE as usize) + i,
                    wide(game.name).as_ptr(),
                );
            }
            if count == 0 {
                DestroyMenu(cat_menu);
                continue;
            }
            let label = if has_current {
                format!("{category}  (current)")
            } else {
                (*category).to_string()
            };
            AppendMenuW(
                game_menu,
                MF_POPUP,
                cat_menu as usize,
                wide(&label).as_ptr(),
            );
        }
        AppendMenuW(menu, MF_POPUP, game_menu as usize, wide("Game").as_ptr());

        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());

        let mut auto_flags = MF_STRING;
        if model.autostart {
            auto_flags |= MF_CHECKED;
        }
        AppendMenuW(
            menu,
            auto_flags,
            CMD_AUTOSTART as usize,
            wide("Start with Windows").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING,
            CMD_OPEN_CONFIG as usize,
            wide("Open config folder").as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(
            menu,
            MF_STRING,
            CMD_QUIT as usize,
            wide("Quit Playtime Farmer").as_ptr(),
        );

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);

        if cmd != 0 {
            if cmd as u32 == CMD_QUIT {
                PostQuitMessage(0);
            } else {
                with_app(|app| app.handle_command(cmd as u32));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Window procedure / startup
// ---------------------------------------------------------------------------

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TRAY => {
            let event = (lp & 0xFFFF) as u32;
            if matches!(event, WM_LBUTTONUP | WM_RBUTTONUP | WM_CONTEXTMENU | WM_LBUTTONDBLCLK) {
                show_menu();
            }
            0
        }
        WM_TIMER => {
            match wp {
                TIMER_WATCHDOG => {
                    with_app(|app| {
                        app.ensure_tray();
                        app.check_child();
                    });
                }
                TIMER_TIP => {
                    with_app(|app| app.update_tip());
                }
                _ => {}
            }
            0
        }
        WM_ENDSESSION => {
            if wp != 0 {
                with_app(|app| app.shutdown());
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn main() {
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let is_carrier = args
        .get(1)
        .map(|a| a == OsStr::new("--carrier"))
        .unwrap_or(false);
    if is_carrier {
        std::process::exit(carrier::run(&args));
    }

    // One tray instance per logon session.
    let mutex_name = wide(MUTEX_NAME);
    let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr()) };
    let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_running {
        show_error(APP_NAME, "Playtime Farmer is already running in the system tray.");
        return;
    }

    let exe_path = std::env::current_exe().unwrap_or_default();
    let config_dir = appdata_dir();
    let carrier_dir = local_dir().join("carrier");
    let _ = fs::create_dir_all(&config_dir);
    let (game, paused) = load_config(&config_dir);

    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) };
    let class_name = wide("PlaytimeFarmerTrayWindow");
    let window_name = wide(APP_NAME);
    let wc = WNDCLASSW {
        style: 0,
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
    unsafe {
        RegisterClassW(&wc);
    }
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_name.as_ptr(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            0,
            0,
            hinst,
            std::ptr::null(),
        )
    };
    if hwnd == 0 {
        show_error(APP_NAME, "Could not create the tray window.");
        return;
    }

    let mut hicon = unsafe { LoadIconW(hinst, 1 as *const u16) };
    if hicon == 0 {
        hicon = unsafe { LoadIconW(0, IDI_APPLICATION) };
    }

    APP.with(|cell| {
        *cell.borrow_mut() = Some(App {
            hwnd,
            hicon,
            exe_path,
            config_dir,
            carrier_dir,
            game,
            paused,
            child: None,
            accumulated: Duration::new(0, 0),
            tray_added: false,
            tray_error_logged: false,
            last_spawn_error: None,
        });
    });

    with_app(|app| {
        log_line(
            &app.config_dir,
            &format!(
                "tray app started (game='{}', exe={}, paused={})",
                app.game.name, app.game.exe, app.paused
            ),
        );
        save_config(app);
        app.ensure_tray();
        if !app.paused {
            app.try_start(true);
        }
        app.update_tip();
        unsafe {
            SetTimer(hwnd, TIMER_WATCHDOG, 2000, None);
            SetTimer(hwnd, TIMER_TIP, 15000, None);
        }
    });

    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    with_app(|app| app.shutdown());
    APP.with(|cell| {
        *cell.borrow_mut() = None;
    });
    if mutex != 0 {
        unsafe {
            CloseHandle(mutex);
        }
    }
}
