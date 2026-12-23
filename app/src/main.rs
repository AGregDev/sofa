//! Sofa: one executable, no web engine (docs/port/DECISIONS.md, ADR-001, ADR-008 and ADR-010),
//! for Windows and Linux. On Windows, this file is the window and its message loop; on Linux
//! they are in `linux/app.rs`. Sofa draws only while something moves; otherwise it sleeps until
//! a message arrives (the DualSense thread posts one when a button changes; XInput pads are
//! polled at 60 Hz while Sofa is in front; evdev pads post their changes).
//!
//! The same file is the installer: named `Sofa-Setup-*.exe` (or `Sofa-Setup-*.AppImage`) it
//! installs itself, and `--uninstall` removes it (see `install.rs`, `linux/install.rs`).
#![windows_subsystem = "windows"]

#[cfg_attr(target_os = "linux", path = "linux/audio.rs")]
mod audio;
mod draw;
mod freeze;
#[cfg_attr(target_os = "linux", path = "linux/gfx.rs")]
mod gfx;
mod icons;
mod input;
#[cfg_attr(target_os = "linux", path = "linux/install.rs")]
mod install;
mod library;
#[cfg(target_os = "linux")]
mod linux;
#[cfg_attr(target_os = "linux", path = "linux/media.rs")]
mod media;
mod perf;
#[cfg_attr(target_os = "linux", path = "linux/platform.rs")]
mod platform;
mod shell;
mod social;
mod spotify;
mod sound;
#[cfg_attr(target_os = "linux", path = "linux/startmenu.rs")]
mod startmenu;
mod store;
mod ui;
mod view;

#[cfg(windows)]
use input::Action;
#[cfg(windows)]
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Instant;
#[cfg(windows)]
use windows::Win32::Foundation::*;
#[cfg(windows)]
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT};
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
#[cfg(windows)]
use windows::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
#[cfg(windows)]
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::*;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::*;
#[cfg(windows)]
use windows::core::*;

/// Figtree: the WOFF2 for DirectWrite, the same font as TrueType for swash (Linux).
#[cfg(windows)]
const FONT: &[u8] = include_bytes!("../assets/fonts/figtree.woff2");
#[cfg(target_os = "linux")]
pub(crate) const FONT: &[u8] = include_bytes!("../assets/fonts/figtree.ttf");
pub(crate) const ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");
pub(crate) const WELCOME_JPG: &[u8] = include_bytes!("../../assets/welcome.jpg");

/// Another start of Sofa asks the running one to come forward.
pub(crate) const WM_SHOW: u32 = 0x8000 + 7;
/// QA only: give memory back now, as after 15 s behind a game.
#[cfg(windows)]
const WM_QA_TRIM: u32 = 0x8000 + 9;
/// QA only: the PS button was pressed in the window `wparam` (a stand-in for a game).
#[cfg(windows)]
const WM_QA_RUN: u32 = 0x8000 + 10;
/// QA only: the sleep timer ends in a minute (its warning shows at once).
#[cfg(windows)]
const WM_QA_SLEEP: u32 = 0x8000 + 13;
/// QA only: the focused library tile stands for the program of window `wparam`, open already.
#[cfg(windows)]
const WM_QA_OPEN: u32 = 0x8000 + 18;

thread_local! {
    pub(crate) static START: Instant = Instant::now();
}

#[cfg(windows)]
thread_local! {
    static APP: RefCell<Option<ui::App>> = const { RefCell::new(None) };
    /// Window messages that arrived while the app was busy (a Win32 call inside an action
    /// sends messages back to this window); handled right after.
    static DEFERRED: RefCell<Vec<(u32, usize, isize)>> = const { RefCell::new(Vec::new()) };
    /// The pointer shows over Sofa, as last set: the mouse moved since the last press, or Sofa
    /// is not the window in front (a dock or launcher over it is used with the mouse).
    static POINTER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(crate) static LOG: OnceLock<PathBuf> = OnceLock::new();
pub(crate) static QA: OnceLock<bool> = OnceLock::new();
pub(crate) static FULLSCREEN: OnceLock<bool> = OnceLock::new();

/// Posts one of Sofa's messages (`WM_APP + n`) to its window, from any thread. On Linux the
/// event loop gets it (`linux::app::post`).
pub(crate) fn post(hwnd: isize, msg: u32, w: usize) {
    #[cfg(windows)]
    // SAFETY: posting to our window; a closed window drops it.
    unsafe {
        let _ = PostMessageW(Some(HWND(hwnd as *mut _)), msg, WPARAM(w), LPARAM(0));
    }
    #[cfg(target_os = "linux")]
    {
        let _ = hwnd;
        linux::app::post(msg, w);
    }
}

/// Ends Sofa's loop (Quit Sofa).
pub(crate) fn quit() {
    #[cfg(windows)]
    // SAFETY: posts WM_QUIT to this thread's queue.
    unsafe {
        PostQuitMessage(0)
    };
    #[cfg(target_os = "linux")]
    linux::app::post(linux::app::WM_QUIT, 0);
}

/// A diagnostic log, only with `--log` (`%TEMP%\sofa-native.log`) or in a QA run.
pub fn log(line: &str) {
    use std::io::Write;
    let Some(path) = LOG.get() else { return };
    if std::fs::metadata(path).is_ok_and(|m| m.len() > 500_000) {
        let _ = std::fs::remove_file(path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{:>9.0}  {line}", now());
    }
}

/// Waits until the threads have ended, at most `ms` in all, and returns the names of those that
/// still run. A thread stuck in a system call is left to the end of the process.
#[cfg(windows)]
pub(crate) fn join_within(threads: Vec<std::thread::JoinHandle<()>>, ms: u64) -> Vec<String> {
    let until = Instant::now() + std::time::Duration::from_millis(ms);
    let mut left = threads;
    while !left.is_empty() && Instant::now() < until {
        let (done, running): (Vec<_>, Vec<_>) = left.into_iter().partition(std::thread::JoinHandle::is_finished);
        for t in done {
            let _ = t.join();
        }
        left = running;
        if !left.is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    left.iter().map(|t| t.thread().name().unwrap_or("?").to_owned()).collect()
}

#[cfg(windows)]
fn qa() -> bool {
    QA.get().copied().unwrap_or(false)
}

pub(crate) fn now() -> f64 {
    START.with(|s| s.elapsed().as_secs_f64() * 1000.0)
}

#[cfg(windows)]
fn with_app<R>(f: impl FnOnce(&mut ui::App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

#[cfg(windows)]
fn log_state(app: &ui::App) {
    if LOG.get().is_some() {
        log(&app.state_line());
    }
}

/// The keys Sofa reads as actions (also the keys held back from other programs while Sofa is
/// in front, `platform::Hold::SofaKeys`).
#[cfg(windows)]
pub(crate) fn key_action(vk: VIRTUAL_KEY) -> Option<Action> {
    use input::Action::*;
    Some(match vk {
        VK_UP => Up,
        VK_DOWN => Down,
        VK_LEFT => Left,
        VK_RIGHT => Right,
        VK_RETURN | VK_SPACE => Accept,
        VK_ESCAPE | VK_BACK => Back,
        VK_HOME => Home,
        VIRTUAL_KEY(0x4D) => Menu,    // M
        VIRTUAL_KEY(0x46) => Search,  // F
        VIRTUAL_KEY(0x4F) => Options, // O
        VIRTUAL_KEY(0x51) => TabPrev, // Q
        VIRTUAL_KEY(0x45) => TabNext, // E
        VK_OEM_4 => TabPrev,          // [
        VK_OEM_6 => TabNext,          // ]
        VK_OEM_MINUS => VolDown,      // -
        VK_OEM_PLUS => VolUp,         // =
        _ => return None,
    })
}

/// The Home button, from a controller (`ps`: the PS button itself, which can be turned off).
#[cfg(windows)]
fn home_button(hwnd: HWND, ps: bool, t: f64) {
    with_app(|app| {
        if ps && !app.input.ps_home {
            return;
        }
        // One press can arrive twice (the HID thread and XInput through Steam).
        if t - app.last_home < 350.0 {
            return;
        }
        app.last_home = t;
        // SAFETY: plain queries.
        let front = unsafe { GetForegroundWindow() == hwnd && !IsIconic(hwnd).as_bool() };
        if front || app.qa {
            app.action(Action::Home, t);
        } else {
            let came = app.shell.home_pressed(t);
            platform::focus(hwnd);
            app.ps_home(came, t);
        }
        log_state(app);
    });
}

/// The messages `handle` acts on. Only these wait in DEFERRED while the app is busy; every
/// other message goes to DefWindowProc as usual. (Answering 0 to all of them broke restoring:
/// WM_QUERYOPEN answered 0 keeps a minimized window minimized, and WM_WINDOWPOSCHANGED never
/// reaching DefWindowProc loses WM_SIZE.)
#[cfg(windows)]
fn ours(msg: u32) -> bool {
    matches!(
        msg,
        WM_KEYDOWN
            | WM_SYSKEYDOWN
            | WM_KEYUP
            | WM_MOUSEMOVE
            | WM_LBUTTONUP
            | WM_RBUTTONUP
            | WM_MOUSEWHEEL
            | WM_MOUSEHWHEEL
            | WM_CHAR
            | WM_SIZE
            | WM_ACTIVATEAPP
            | WM_DISPLAYCHANGE
            | WM_HOTKEY
            | WM_SHOW
            | WM_QA_TRIM
            | WM_QA_RUN
            | WM_QA_SLEEP
            | WM_QA_OPEN
            | gfx::WM_IMAGE
            | input::WM_PAD_HOME
            | input::WM_PAD_INPUT
            | input::WM_PAD_MUTE
            | ui::WM_LIBRARY
            | ui::WM_ICON
            | ui::WM_STEAM
            | social::WM_SOCIAL
            | media::WM_MEDIA
            | spotify::WM_MUSIC
    )
}

/// The arrow over Sofa, or no pointer at all (a controller UI, until the mouse moves).
#[cfg(windows)]
fn set_pointer(on: bool) {
    // SAFETY: the system arrow is shared and never freed; SetCursor only changes what shows.
    unsafe { SetCursor(if on { LoadCursorW(None, IDC_ARROW).ok() } else { None }) };
}

/// Handles the messages that need the app. When it is busy, the message waits in DEFERRED.
#[cfg(windows)]
fn handle(hwnd: HWND, msg: u32, w: usize, l: isize) -> Option<LRESULT> {
    if !ours(msg) {
        return None;
    }
    if APP.with(|a| a.try_borrow_mut().is_err()) {
        DEFERRED.with(|d| d.borrow_mut().push((msg, w, l)));
        return Some(LRESULT(0));
    }
    let t = now();
    match msg {
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = VIRTUAL_KEY(w as u16);
            let repeat = l & (1 << 30) != 0;
            if msg == WM_KEYDOWN && key_action(vk).is_some() {
                with_app(|app| app.input.key_event(vk.0, true));
            }
            // SAFETY: plain query.
            let ctrl = unsafe { GetKeyState(i32::from(VK_CONTROL.0)) } < 0;
            if with_app(|app| app.text_mode()).unwrap_or(false) {
                // Typing: letters arrive as WM_CHAR; these keys edit or move.
                let done = with_app(|app| {
                    let handled = match vk {
                        VK_BACK => {
                            app.erase();
                            app.kb_mark_typed();
                            true
                        }
                        VIRTUAL_KEY(0x56) if ctrl => {
                            app.paste();
                            app.kb_mark_typed();
                            true
                        }
                        VK_RETURN => {
                            app.kb_enter(t);
                            true
                        }
                        VK_ESCAPE => {
                            app.action(Action::Back, t);
                            true
                        }
                        VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT => {
                            if let Some(a) = key_action(vk) {
                                app.action(a, t);
                            }
                            true
                        }
                        _ => false,
                    };
                    log_state(app);
                    handled
                });
                return done.unwrap_or(false).then_some(LRESULT(0));
            }
            let action = key_action(vk)?;
            let dir = matches!(action, Action::Up | Action::Down | Action::Left | Action::Right);
            if !repeat || dir {
                with_app(|app| {
                    // A QA run reads only its own keys: someone playing with the controller during
                    // the run must not make it drop them as that pad's presses.
                    if let Some(a) = if app.qa { Some(action) } else { app.input.key(action, t) } {
                        // Escape is Back, and on Home the quick menu (Quit and Power without a
                        // pad). Backspace and ○ stay Back.
                        if a == Action::Back && vk == VK_ESCAPE {
                            app.escape(t);
                        } else {
                            app.repeat = repeat;
                            app.action(a, t);
                            app.repeat = false;
                        }
                    }
                    log_state(app);
                });
            }
            Some(LRESULT(0))
        }
        // A window chosen with a key comes forward once the key is up (`App::resume`).
        WM_KEYUP => {
            with_app(|app| app.input.key_event(w as u16, false));
            None
        }
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_RBUTTONUP | WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            // Client pixels for moves and clicks (the wheel's are the screen's, and unused).
            let (x, y) = (f32::from(l as u16 as i16), f32::from((l >> 16) as u16 as i16));
            let delta = i32::from((w >> 16) as u16 as i16);
            with_app(|app| {
                let changed = match msg {
                    WM_MOUSEMOVE => app.mouse_moved(x, y, t),
                    WM_LBUTTONUP => {
                        app.mouse_click(x, y, t);
                        true
                    }
                    WM_RBUTTONUP => {
                        app.mouse_back(t);
                        true
                    }
                    // A tilt to the right is positive; Sofa's wheel counts left as positive.
                    WM_MOUSEHWHEEL => {
                        app.mouse_wheel(-delta, true, t);
                        true
                    }
                    _ => {
                        app.mouse_wheel(delta, w & 0x0004 != 0, t);
                        true
                    }
                };
                if changed {
                    log_state(app);
                }
            });
            Some(LRESULT(0))
        }
        WM_CHAR => {
            let c = char::from_u32(w as u32)?;
            with_app(|app| {
                if app.text_mode() && !c.is_control() {
                    app.type_char(c);
                    log_state(app);
                }
            });
            Some(LRESULT(0))
        }
        WM_SIZE => {
            if w as u32 != SIZE_MINIMIZED {
                with_app(|app| {
                    let _ = app.gfx.resize();
                    app.dirty = true;
                });
            }
            Some(LRESULT(0))
        }
        WM_ACTIVATEAPP => {
            if !qa() {
                with_app(|app| app.on_focus(w != 0, t));
            }
            Some(LRESULT(0))
        }
        WM_DISPLAYCHANGE => {
            if FULLSCREEN.get().copied().unwrap_or(false) {
                // SAFETY: resizing our own window to the new screen size.
                unsafe {
                    let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
                    let _ = SetWindowPos(hwnd, None, 0, 0, sw, sh, SWP_NOZORDER | SWP_NOACTIVATE);
                }
            }
            Some(LRESULT(0))
        }
        gfx::WM_IMAGE => {
            with_app(|app| {
                if app.gfx.take_decoded() {
                    app.dirty = true;
                }
            });
            Some(LRESULT(0))
        }
        // A QA run takes input only from its own posted keys: someone using the controller
        // during a run must not change its results.
        input::WM_PAD_HOME => {
            if !qa() {
                home_button(hwnd, w == 0, t);
            }
            Some(LRESULT(0))
        }
        // The DualSense's buttons changed: the loop wakes up and polls.
        input::WM_PAD_INPUT => Some(LRESULT(0)),
        input::WM_PAD_MUTE => {
            if !qa() {
                with_app(|app| {
                    app.mute_button(t);
                    log_state(app);
                });
            }
            Some(LRESULT(0))
        }
        ui::WM_LIBRARY => {
            with_app(|app| {
                app.library_changed();
                log(&format!("library: {} items", app.state_line()));
            });
            Some(LRESULT(0))
        }
        ui::WM_ICON => {
            with_app(|app| {
                app.gfx.retry_failed();
                app.dirty = true;
            });
            Some(LRESULT(0))
        }
        ui::WM_STEAM => {
            with_app(|app| app.steam_result(w));
            Some(LRESULT(0))
        }
        social::WM_SOCIAL => {
            with_app(|app| {
                app.social_changed(t);
                log_state(app);
            });
            Some(LRESULT(0))
        }
        media::WM_MEDIA => {
            with_app(|app| app.media_changed());
            Some(LRESULT(0))
        }
        spotify::WM_MUSIC => {
            with_app(|app| {
                app.music_changed(t);
                log_state(app);
            });
            Some(LRESULT(0))
        }
        WM_SHOW => {
            with_app(|app| {
                if !app.qa {
                    platform::focus(hwnd);
                }
                app.go_home(t);
            });
            Some(LRESULT(0))
        }
        WM_QA_TRIM if qa() => {
            with_app(|app| app.trim());
            Some(LRESULT(0))
        }
        WM_QA_SLEEP if qa() => {
            with_app(|app| {
                app.qa_sleep_soon();
                app.animating(t);
                log_state(app);
            });
            Some(LRESULT(0))
        }
        WM_QA_OPEN if qa() => {
            with_app(|app| {
                app.qa_open(w as isize);
                log_state(app);
            });
            Some(LRESULT(0))
        }
        WM_QA_RUN if qa() => {
            with_app(|app| {
                let win = shell::window(w as isize);
                if l == 1 {
                    app.qa_running(win, t);
                } else {
                    app.ps_home(Some(win), t);
                }
                log_state(app);
            });
            Some(LRESULT(0))
        }
        // Ctrl+Alt+H, from anywhere: the keyboard's Home button.
        WM_HOTKEY => {
            home_button(hwnd, false, t);
            Some(LRESULT(0))
        }
        _ => None,
    }
}

#[cfg(windows)]
extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            // SAFETY: validates the window's dirty region.
            unsafe {
                BeginPaint(hwnd, &mut ps);
                let _ = EndPaint(hwnd, &ps);
            }
            with_app(|app| app.dirty = true);
            return LRESULT(0);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_SETCURSOR if (lparam.0 & 0xffff) as u32 == HTCLIENT => {
            set_pointer(POINTER.with(|p| p.get()));
            return LRESULT(1);
        }
        // Alt alone would open the (absent) window menu and swallow the next key.
        WM_SYSCOMMAND if (wparam.0 & 0xfff0) as u32 == SC_KEYMENU => return LRESULT(0),
        WM_QUERYENDSESSION => return LRESULT(1),
        WM_ENDSESSION => {
            with_app(|app| {
                app.let_all_go();
                app.save();
            });
            perf::watch_frames(false);
            return LRESULT(0);
        }
        WM_DESTROY => {
            // SAFETY: ends the message loop.
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        _ => {
            if let Some(r) = handle(hwnd, msg, wparam.0, lparam.0) {
                return r;
            }
        }
    }
    // SAFETY: default handling for everything else.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// The overlay's window: clicks go through to whatever is under it.
#[cfg(windows)]
extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCHITTEST {
        return LRESULT(HTTRANSPARENT as isize);
    }
    // SAFETY: default handling for everything else.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[cfg(windows)]
fn message_box(title: &str, text: &str, question: bool) -> bool {
    let flags = if question { MB_YESNO | MB_ICONQUESTION } else { MB_OK | MB_ICONERROR };
    // SAFETY: a modal message box with owned strings.
    unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), flags | MB_SETFOREGROUND) == IDYES }
}

/// A warning with Retry and Cancel: true for Retry.
#[cfg(windows)]
fn retry_box(title: &str, text: &str) -> bool {
    // SAFETY: a modal message box with owned strings.
    unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), MB_RETRYCANCEL | MB_ICONWARNING | MB_SETFOREGROUND) == IDRETRY }
}

/// `--size 1600x900`: a borderless window of that size (screenshots in the QA run).
pub(crate) fn size_arg(args: &[String]) -> Option<(i32, i32)> {
    let i = args.iter().position(|a| a == "--size")?;
    let (w, h) = args.get(i + 1)?.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::app::main()
}

#[cfg(windows)]
fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let qa_run = has("--qa");
    let _ = QA.set(qa_run);

    // `--scan <cache> [--jobs <file>] [--no-startmenu]`: the background child that lists the
    // Start menu and extracts program icons, then exits (see `ui::spawn_scan`).
    if let Some(i) = args.iter().position(|a| a == "--scan") {
        let Some(cache) = args.get(i + 1).map(PathBuf::from) else { return Ok(()) };
        // SAFETY: COM for this process's only thread.
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED) };
        if !has("--no-startmenu") {
            startmenu::scan(&cache);
        }
        if let Some(file) = args.iter().position(|a| a == "--jobs").and_then(|j| args.get(j + 1)).map(PathBuf::from) {
            let jobs: Vec<(String, String)> = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            for (exe, png) in jobs {
                let png = std::path::Path::new(&png);
                if !startmenu::save_exe_icon(&exe, png) && !exe.to_lowercase().ends_with(".exe") {
                    startmenu::save_icon(&exe, png);
                }
            }
            let _ = std::fs::remove_file(&file);
        }
        return Ok(());
    }

    if has("--uninstall") {
        // `--quiet` skips the questions (scripts, and the QA install check).
        let quiet = has("--quiet");
        if quiet || message_box("Uninstall Sofa", "Remove Sofa from this PC? Your settings stay, so installing it again picks up where you left off.", true) {
            while matches!(install::uninstall(), Err(install::Failure::StillOpen)) {
                if quiet || !retry_box("Uninstall Sofa", "Sofa is still open, and it can't be closed from here (it was probably started as administrator). Quit Sofa from its Settings, then choose Retry.") {
                    break;
                }
            }
        }
        return Ok(());
    }
    if install::is_setup() && !qa_run {
        let autostart = store::Store::open(&store::data_dir()).flag("launchAtLogin");
        loop {
            match install::install(env!("CARGO_PKG_VERSION"), autostart) {
                Ok(exe) => {
                    let _ = std::process::Command::new(&exe).spawn();
                }
                // A Sofa started as administrator outlives this setup's stop: ask to quit it.
                Err(install::Failure::StillOpen) => {
                    if retry_box("Sofa", "Sofa is still open, and this setup can't close it (it was probably started as administrator). Quit Sofa from its Settings, then choose Retry.") {
                        continue;
                    }
                }
                Err(install::Failure::Error(e)) => {
                    message_box("Sofa", &format!("Sofa couldn't be installed. {e}"), false);
                }
            }
            break;
        }
        return Ok(());
    }

    let data = if qa_run { std::env::temp_dir().join("sofa-qa") } else { store::data_dir() };
    if qa_run {
        let _ = std::fs::create_dir_all(&data);
        let path = data.join("qa.log");
        let _ = std::fs::remove_file(&path);
        let _ = LOG.set(path);
    } else if has("--log") {
        let _ = LOG.set(std::env::temp_dir().join("sofa-native.log"));
    }
    let size = size_arg(&args);
    let windowed = has("--windowed");
    let _ = FULLSCREEN.set(size.is_none() && !windowed);
    let class = if qa_run { w!("SofaNativeQA") } else { w!("SofaNative") };
    let mut relaunch = false;

    // SAFETY: Win32 setup calls with valid arguments, in order, on the UI thread.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        // One Sofa at a time: a second start brings the first one forward.
        let mutex = CreateMutexW(None, true, if qa_run { w!("Local\\SofaNativeQA") } else { w!("Local\\SofaNative") })?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if has("--relaunch") {
                // Restarting after a graphics failure: wait for the old process to end.
                let _ = WaitForSingleObject(mutex, 10_000);
            } else {
                if let Ok(other) = FindWindowW(class, None) {
                    let mut pid = 0u32;
                    GetWindowThreadProcessId(other, Some(&mut pid));
                    let _ = AllowSetForegroundWindow(pid);
                    let _ = PostMessageW(Some(other), WM_SHOW, WPARAM(0), LPARAM(0));
                }
                return Ok(());
            }
        }
        let instance = GetModuleHandleW(None)?;
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: instance.into(),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: LoadIconW(Some(instance.into()), PCWSTR(1 as _)).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let (style, x, y, w, h) = match (size, windowed) {
            (Some((w, h)), _) => (WS_POPUP, 40, 40, w, h),
            (None, true) => (WS_OVERLAPPEDWINDOW, 80, 60, 1600, 900),
            (None, false) => (WS_POPUP, 0, 0, sw, sh),
        };
        let hwnd = CreateWindowExW(WS_EX_APPWINDOW, class, w!("Sofa"), style, x, y, w, h, None, None, Some(instance.into()), None)?;
        // The performance overlay: a window of its own over every program, games included,
        // layered, click-through and never activated; drawn by `App::draw_overlay`. Unowned, so
        // it stays up while Sofa is minimized.
        let overlay_class = if qa_run { w!("SofaOverlayQA") } else { w!("SofaOverlay") };
        RegisterClassExW(&WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(overlay_proc), hInstance: instance.into(), lpszClassName: overlay_class, ..Default::default() });
        let topmost = if qa_run { WINDOW_EX_STYLE(0) } else { WS_EX_TOPMOST };
        let overlay = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | topmost, overlay_class, w!("Sofa overlay"), WS_POPUP, 0, 0, 1, 1, None, None, Some(instance.into()), None).map_or(0, |o| o.0 as isize);

        let cache = data.join("cache");
        let _ = std::fs::create_dir_all(&cache);
        let asset = |name: &str, bytes: &[u8]| {
            let p = cache.join(name);
            if std::fs::metadata(&p).map_or(true, |m| m.len() != bytes.len() as u64) {
                let _ = std::fs::write(&p, bytes);
            }
            p
        };
        let icon_png = asset("sofa-icon.png", ICON_PNG);
        let welcome_jpg = asset("sofa-welcome.jpg", WELCOME_JPG);
        let started = now();
        let mut g = gfx::Gfx::new(hwnd, FONT)?;
        g.set_overlay(overlay);
        let inp = input::Input::new(hwnd, START.with(|s| *s));
        let sh = shell::Shell::new(hwnd.0 as isize, false);
        let mut app = ui::App::new(g, inp, sh, data, icon_png, welcome_jpg, qa_run, now());
        if !qa_run {
            shell::watch_foreground();
            let _ = RegisterHotKey(Some(hwnd), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x48);
            // A frame rate session left by a Sofa that was ended (an update stops it hard).
            perf::watch_frames(false);
        }
        app.startup(now());
        app.boot_at = now();
        app.draw(now());
        log(&format!("ready in {:.0} ms ({} items)", now() - started, app.state_line()));
        APP.with(|a| *a.borrow_mut() = Some(app));
        if qa_run {
            let _ = ShowWindow(hwnd, SW_SHOWNA);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
        }

        let mut msg = MSG::default();
        // Windows shows its "starting" pointer (arrow and spinner) from the launch until the
        // program's first GetMessage. The loop below only peeks, so without this the spinner
        // stayed until Windows gave up on its own, and over Sofa until the mouse moved. One
        // GetMessage on a message of our own ends it; nothing waits, as the message is there.
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        match GetMessageW(&mut msg, None, 0, 0).0 {
            // WM_QUIT: hand it back to the loop.
            0 => PostQuitMessage(msg.wParam.0 as i32),
            -1 => {}
            _ => {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        // The pointer over Sofa is hidden; set it now rather than on the next mouse move.
        SetCursor(None);
        'run: loop {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    break 'run;
                }
                // Keys Sofa maps to actions make no characters (F opens search: no "f" in it).
                let mapped = msg.message == WM_KEYDOWN && key_action(VIRTUAL_KEY(msg.wParam.0 as u16)).is_some() && !with_app(|a| a.text_mode()).unwrap_or(false);
                if !mapped {
                    let _ = TranslateMessage(&msg);
                }
                DispatchMessageW(&msg);
            }
            for (m, w, l) in DEFERRED.with(|d| std::mem::take(&mut *d.borrow_mut())) {
                handle(hwnd, m, w, l);
            }
            let t = now();
            let front = GetForegroundWindow() == hwnd && !IsIconic(hwnd).as_bool();
            let visible = !IsIconic(hwnd).as_bool();
            let step = with_app(|app| {
                // Focus as Windows sees it (WM_ACTIVATEAPP can arrive while the app is busy).
                if !app.qa {
                    app.on_focus(front, t);
                }
                let mut events = Vec::new();
                if !app.qa {
                    for fg in shell::take_foreground_events() {
                        app.thaw_front(fg);
                        events.extend(app.shell.on_foreground(fg, t));
                    }
                    events.extend(app.shell.tick(t, app.focused));
                }
                for e in events {
                    log(&format!("shell {e:?}"));
                    match e {
                        shell::Event::BringBack => {
                            platform::focus(hwnd);
                            app.go_home(t);
                        }
                        shell::Event::SteamGrab => app.steam_grab(),
                        shell::Event::Ended(h) => app.running_ended(h),
                        shell::Event::Ready(h) => app.media_ready(h),
                    }
                }
                let mut home = false;
                let focused = app.focused;
                // The streaming window Sofa opened is in front: the controller is its remote.
                let remote = app.remote_active();
                // Polled in a QA run too (it keeps track of connected pads), but a QA run takes
                // input only from its own posted keys.
                let pads = app.input.poll(t, focused || remote);
                let qa_run = app.qa;
                for a in pads.into_iter().filter(|_| !qa_run) {
                    if a == Action::Home {
                        home = true;
                    } else if focused {
                        if !app.qa {
                            platform::user_active();
                        }
                        app.repeat = app.input.repeated.contains(&a);
                        app.action(a, t);
                        app.repeat = false;
                        log_state(app);
                    } else if remote {
                        app.remote_action(a);
                    }
                }
                // Sofa turns the controller into input itself: while the streaming window it
                // opened is in front, other programs' keys and clicks are held back; while Sofa
                // is in front with a pad it reads (a DualSense or an XInput pad), only their keys
                // that Sofa reads as actions are (Steam's desktop layout sent Enter for ○).
                let reads_pad = app.input.info().connected || app.input.xinput_active();
                let hold = if remote {
                    platform::Hold::All
                } else if !qa_run && focused && reads_pad {
                    platform::Hold::SofaKeys
                } else {
                    platform::Hold::Off
                };
                platform::hold_synthetic_input(hold);
                app.trim_if_idle(t);
                let anim = app.animating(t);
                // While Sofa's launch screen covers a starting browser, it keeps animating.
                let live = focused || app.qa || app.shell.covering();
                let draw = visible && if live { anim } else { app.dirty };
                let busy = app.input.holding() || app.shell.busy() || app.resume_waiting();
                let wait = match (live || remote, app.input.xinput_active()) {
                    (true, true) => 16,
                    (true, false) => 250,
                    (false, true) => 50,
                    (false, false) => 500,
                };
                (draw, if busy { wait.min(16) } else { wait }, home, app.draw_errors)
            });
            let Some((draw, wait, home, errors)) = step else { continue };
            if home {
                home_button(hwnd, false, t);
            }
            if errors >= 3 {
                log("graphics failed three times; restarting Sofa");
                relaunch = true;
                break 'run;
            }
            // The pointer follows the mouse: shown once it moves, put away by a press, and hidden
            // only while Sofa is the window in front.
            let pointer = with_app(|app| app.pointer).unwrap_or(false) || !front;
            if POINTER.with(|p| p.replace(pointer)) != pointer {
                set_pointer(pointer);
            }
            if draw {
                with_app(|app| app.draw(t));
            } else {
                MsgWaitForMultipleObjects(None, false, wait, QS_ALLINPUT);
            }
        }
        // Shutdown, in order. Until 2.4 the app was left in its thread-local and dropped while
        // Windows was already ending the process, and releasing Direct2D and the swap chain
        // there raised exception 0x87A on every exit.
        let app = APP.with(|a| a.borrow_mut().take());
        if let Some(mut app) = app {
            app.let_all_go();
            app.save();
            // The frame rate's ETW session outlives Sofa unless it is stopped.
            perf::watch_frames(false);
            // Worker threads end first (at most a second in all), so nothing of theirs runs
            // while what they post to goes away.
            let left = app.shutdown();
            log(&format!("quit: threads stopped, still running: {left:?}"));
            // Direct2D, DXGI, DirectWrite and the overlay's bitmap, released here on the
            // thread that made them, while the window is still there.
            drop(app);
        }
        shell::unwatch_foreground();
        platform::release_input();
        let _ = UnregisterHotKey(Some(hwnd), 1);
        if overlay != 0 {
            let _ = DestroyWindow(HWND(overlay as *mut _));
        }
        let _ = DestroyWindow(hwnd);
        windows::Win32::System::Com::CoUninitialize();
        log("quit: done");
        if relaunch && let Ok(exe) = std::env::current_exe() {
            let mut rest: Vec<String> = args.iter().skip(1).filter(|a| *a != "--relaunch").cloned().collect();
            rest.push("--relaunch".into());
            let _ = std::process::Command::new(exe).args(rest).spawn();
        }
    }
    Ok(())
}
