//! Dock Clock: a large clock that sits on top of the PowerToys Command Palette Dock.
//!
//! The Dock gives extensions a fixed 12 px label, so this is a separate, very small program. It
//! finds the Dock's window, places one borderless see-through window per clock over it, and
//! redraws once a minute. Nothing runs in between: the program sleeps until the next minute,
//! until the Dock moves, or until the settings file is saved.

#![windows_subsystem = "windows"]

mod config;
mod layout;

use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicPtr, Ordering};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Globalization::{
    GetDateFormatEx, GetTimeFormatEx, TIME_NOSECONDS, ucal_getWindowsTimeZoneID,
};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FindFirstChangeNotificationW,
    FindNextChangeNotification,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
    RegSetKeyValueW,
};
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows_sys::Win32::System::Threading::{CreateMutexW, INFINITE};
use windows_sys::Win32::System::Time::{
    DYNAMIC_TIME_ZONE_INFORMATION, EnumDynamicTimeZoneInformation,
    SystemTimeToTzSpecificLocalTimeEx,
};
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::w;

use config::{Clock, Color, Config};

/// The Dock's window, as created by Command Palette.
const DOCK_CLASS: *const u16 = w!("WinUIDesktopWin32WindowClass");
const DOCK_TITLE: *const u16 = w!("PowerDock");

const CLOCK_CLASS: *const u16 = w!("DockClock.Clock");
const CONTROL_CLASS: *const u16 = w!("DockClock.Control");

const RUN_KEY: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: *const u16 = w!("DockClock");

/// Fires on the minute.
const TIMER_TICK: usize = 1;
/// Short delay that folds a burst of Dock or system changes into one redraw.
const TIMER_REFRESH: usize = 2;
/// Looks for the Dock while Command Palette isn't running.
const TIMER_RETRY: usize = 3;
/// Short delay after the settings file changes, so a save in progress has finished.
const TIMER_RELOAD: usize = 4;

const MENU_SETTINGS: usize = 1;
const MENU_STARTUP: usize = 2;
const MENU_EXIT: usize = 3;

const EVENT_OBJECT_DESTROY: u32 = 0x8001;
const EVENT_OBJECT_LOCATIONCHANGE: u32 = 0x800B;

static CONTROL: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static DOCK: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

type Zone = Option<DYNAMIC_TIME_ZONE_INFORMATION>;

struct App {
    config: Config,
    config_path: PathBuf,
    /// One per clock: the resolved time zone, or `None` for this PC's own.
    zones: Vec<Zone>,
    dock: HWND,
    hook: HWINEVENTHOOK,
    /// One per clock. Windows destroys these along with the Dock, so each is checked before use.
    windows: Vec<HWND>,
    /// The Dock's last known place and visibility, so the log only records changes.
    last_rect: Option<(i32, i32, i32, i32, bool)>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Runs `f` with the app state. Returns false if the state is already in use further up the
/// call stack, which can happen when Windows delivers a message in the middle of a redraw.
fn with_app(f: impl FnOnce(&mut App)) -> bool {
    APP.with(|cell| match cell.try_borrow_mut() {
        Ok(mut guard) => {
            if let Some(app) = guard.as_mut() {
                f(app);
            }
            true
        }
        Err(_) => false,
    })
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn main() {
    // If the program ever stops because of a bug, leave a note saying where.
    std::panic::set_hook(Box::new(|info| log(&format!("Stopped unexpectedly: {info}"))));

    unsafe {
        let mutex = CreateMutexW(null(), 0, w!("Local\\DockClock.SingleInstance"));
        if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }

        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(null());

        let mut class: WNDCLASSW = zeroed();
        class.hInstance = instance;
        class.lpfnWndProc = Some(control_proc);
        class.lpszClassName = CONTROL_CLASS;
        RegisterClassW(&class);

        class.lpfnWndProc = Some(clock_proc);
        class.lpszClassName = CLOCK_CLASS;
        class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        RegisterClassW(&class);

        // A hidden window that receives the timers and system notices.
        let control = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CONTROL_CLASS,
            w!("Dock Clock"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if control.is_null() {
            return;
        }
        CONTROL.store(control, Ordering::Relaxed);
        log(concat!("Started, version ", env!("CARGO_PKG_VERSION")));

        let config_path = config_path();
        let (config, zones) = load_config(&config_path);
        APP.with(|cell| {
            *cell.borrow_mut() = Some(App {
                config,
                config_path: config_path.clone(),
                zones,
                dock: null_mut(),
                hook: null_mut(),
                windows: Vec::new(),
                last_rect: None,
            });
        });

        // Wakes the loop below when the settings file is saved.
        let watch = match config_path.parent() {
            Some(dir) => FindFirstChangeNotificationW(
                wide(&dir.to_string_lossy()).as_ptr(),
                0,
                FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME,
            ),
            None => INVALID_HANDLE_VALUE,
        };
        let mut watching = watch != INVALID_HANDLE_VALUE && !watch.is_null();

        with_app(refresh);

        loop {
            let handles = [watch];
            let count = u32::from(watching);
            let woke = MsgWaitForMultipleObjectsEx(
                count,
                handles.as_ptr(),
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            );
            if woke == WAIT_FAILED {
                // Carry on without watching the file, not in a tight loop.
                watching = false;
                continue;
            }
            if watching && woke == WAIT_OBJECT_0 {
                if FindNextChangeNotification(watch) == 0 {
                    watching = false;
                }
                SetTimer(control, TIMER_RELOAD, 250, None);
                continue;
            }

            let mut msg: MSG = zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    log("Exited");
                    return;
                }
                DispatchMessageW(&msg);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Settings

/// The folder for the settings file and the log.
///
/// Deliberately in the user's home folder, not AppData. Windows gives Store-packaged apps a
/// private copy of AppData, so Notepad would not find a settings file saved there.
fn data_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(".dock-clock")
}

fn config_path() -> PathBuf {
    data_dir().join("config.toml")
}

/// Adds a line to `dock-clock.log`. Only called when something notable happens, never on the
/// minute tick, so the file stays tiny.
fn log(message: &str) {
    use std::io::Write;
    let path = data_dir().join("dock-clock.log");
    // Start again once the file reaches 64 KB.
    let fresh = std::fs::metadata(&path).is_ok_and(|m| m.len() > 64 * 1024);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(!fresh)
        .truncate(fresh)
        .open(&path);
    if let Ok(mut file) = file {
        let mut now: SYSTEMTIME = unsafe { zeroed() };
        unsafe { GetLocalTime(&mut now) };
        let _ = writeln!(
            file,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {message}",
            now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond
        );
    }
}

/// Reads the settings file, creating it with the defaults the first time.
fn load_config(path: &PathBuf) -> (Config, Vec<Zone>) {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if !path.exists() {
                let _ = std::fs::write(path, config::DEFAULT_TEXT);
            }
            config::DEFAULT_TEXT.to_string()
        }
    };

    let mut config = config::parse(&text);
    let mut zones = Vec::with_capacity(config.clocks.len());
    for clock in &config.clocks {
        if clock.timezone.trim().is_empty() {
            zones.push(None);
            continue;
        }
        let zone = find_zone(clock.timezone.trim());
        if zone.is_none() {
            config.warnings.push(format!(
                "Unknown time zone \"{}\". Showing this PC's time.",
                clock.timezone
            ));
        }
        zones.push(zone);
    }
    (config, zones)
}

/// Looks up a time zone by its Windows name, or by an IANA name such as "Europe/London".
fn find_zone(name: &str) -> Zone {
    if let Some(zone) = find_windows_zone(&name.encode_utf16().collect::<Vec<_>>()) {
        return Some(zone);
    }

    let iana: Vec<u16> = name.encode_utf16().collect();
    let mut windows_name = [0u16; 128];
    let mut status = 0;
    let len = unsafe {
        ucal_getWindowsTimeZoneID(
            iana.as_ptr(),
            iana.len() as i32,
            windows_name.as_mut_ptr(),
            windows_name.len() as i32,
            &mut status,
        )
    };
    if status > 0 || len <= 0 || len as usize > windows_name.len() {
        return None;
    }
    find_windows_zone(&windows_name[..len as usize])
}

fn find_windows_zone(name: &[u16]) -> Zone {
    let wanted = String::from_utf16_lossy(name).to_lowercase();
    let mut index = 0;
    loop {
        let mut zone: DYNAMIC_TIME_ZONE_INFORMATION = unsafe { zeroed() };
        if unsafe { EnumDynamicTimeZoneInformation(index, &mut zone) } != ERROR_SUCCESS {
            return None;
        }
        let key = &zone.TimeZoneKeyName;
        let len = key.iter().position(|&c| c == 0).unwrap_or(key.len());
        if String::from_utf16_lossy(&key[..len]).to_lowercase() == wanted {
            return Some(zone);
        }
        index += 1;
    }
}

fn windows_uses_light_theme() -> bool {
    let mut value: u32 = 0;
    let mut size = size_of::<u32>() as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut value).cast(),
            &mut size,
        )
    };
    result == ERROR_SUCCESS && value != 0
}

fn starts_with_windows() -> bool {
    let mut size = 0u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            RUN_VALUE,
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut size,
        )
    };
    result == ERROR_SUCCESS
}

fn set_starts_with_windows(on: bool) {
    unsafe {
        if !on {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE);
            return;
        }
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let command = wide(&format!("\"{}\"", exe.display()));
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            RUN_VALUE,
            REG_SZ,
            command.as_ptr().cast(),
            (command.len() * size_of::<u16>()) as u32,
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Finding the Dock and placing the clocks

fn refresh(app: &mut App) {
    unsafe {
        let control = CONTROL.load(Ordering::Relaxed);
        let dock = find_dock();

        if dock != app.dock {
            destroy_windows(app);
            if !app.hook.is_null() {
                UnhookWinEvent(app.hook);
                app.hook = null_mut();
            }
            app.dock = dock;
            app.last_rect = None;
            DOCK.store(dock, Ordering::Relaxed);
            log(if dock.is_null() {
                "Dock not found; waiting for it"
            } else {
                "Dock found"
            });
            if !dock.is_null() {
                // Tells us when the Dock moves, resizes, hides or closes, so nothing has to poll.
                let mut process = 0;
                GetWindowThreadProcessId(dock, &mut process);
                app.hook = SetWinEventHook(
                    EVENT_OBJECT_DESTROY,
                    EVENT_OBJECT_LOCATIONCHANGE,
                    null_mut(),
                    Some(dock_event),
                    process,
                    0,
                    WINEVENT_OUTOFCONTEXT,
                );
            }
        }

        if dock.is_null() {
            KillTimer(control, TIMER_TICK);
            SetTimer(control, TIMER_RETRY, 3000, None);
            return;
        }
        KillTimer(control, TIMER_RETRY);

        let mut rect: RECT = zeroed();
        GetWindowRect(dock, &mut rect);
        let dock_width = rect.right - rect.left;
        let height = rect.bottom - rect.top;

        // A Dock on the left or right edge is a tall strip with no room for a wide clock.
        let visible = IsWindowVisible(dock) != 0;
        // Also ignore anything too tall to be the Dock bar, so the clock can never fill the screen.
        let usable = visible && height > 0 && dock_width > height * 4;
        let seen = (rect.left, rect.top, rect.right, rect.bottom, visible);
        if app.last_rect != Some(seen) {
            app.last_rect = Some(seen);
            log(&format!(
                "Dock at {},{} size {dock_width}x{height} visible={visible} usable={usable}",
                rect.left, rect.top
            ));
        }
        if !usable {
            for &window in &app.windows {
                if IsWindow(window) != 0 {
                    ShowWindow(window, SW_HIDE);
                }
            }
        } else {
            draw_clocks(app, &rect, dock_width, height);
        }

        let mut now: SYSTEMTIME = zeroed();
        GetSystemTime(&mut now);
        let wait = layout::ms_until_next_minute(now.wSecond.into(), now.wMilliseconds.into());
        SetTimer(control, TIMER_TICK, wait, None);
    }
}

/// Finds the Dock's window. For testing, the DOCK_CLOCK_TEST_TITLE environment variable names
/// a stand-in window to attach to instead.
fn find_dock() -> HWND {
    unsafe {
        match std::env::var("DOCK_CLOCK_TEST_TITLE") {
            Ok(title) if !title.is_empty() => FindWindowW(null(), wide(&title).as_ptr()),
            _ => FindWindowW(DOCK_CLASS, DOCK_TITLE),
        }
    }
}

fn draw_clocks(app: &mut App, dock: &RECT, dock_width: i32, height: i32) {
    unsafe {
        let instance = GetModuleHandleW(null());
        app.windows.resize(app.config.clocks.len(), null_mut());
        for window in &mut app.windows {
            if window.is_null() || IsWindow(*window) == 0 {
                *window = create_clock_window(app.dock, instance);
            }
        }

        let light = windows_uses_light_theme();
        let measure = CreateCompatibleDC(null_mut());
        let prepared: Vec<Prepared> = app
            .config
            .clocks
            .iter()
            .zip(&app.zones)
            .map(|(clock, zone)| prepare(measure, clock, zone, height))
            .collect();
        DeleteDC(measure);

        let items: Vec<layout::Item> = app
            .config
            .clocks
            .iter()
            .zip(&prepared)
            .map(|(clock, p)| layout::Item {
                position: clock.position,
                offset: clock.offset,
                width: p.width(),
            })
            .collect();
        let xs = layout::layout(dock_width, &items, app.config.margin, app.config.gap);

        for (((clock, p), &window), x) in app
            .config
            .clocks
            .iter()
            .zip(&prepared)
            .zip(&app.windows)
            .zip(xs)
        {
            if !window.is_null() {
                paint(window, clock, p, dock.left + x, dock.top, height, light);
            }
            DeleteObject(p.time_font);
            DeleteObject(p.side_font);
        }
    }
}

fn destroy_windows(app: &mut App) {
    for window in app.windows.drain(..) {
        unsafe {
            if !window.is_null() && IsWindow(window) != 0 {
                DestroyWindow(window);
            }
        }
    }
}

/// Creates one clock window. It is owned by the Dock, which keeps it directly above the Dock
/// and below anything that covers the Dock, such as a full-screen app.
fn create_clock_window(dock: HWND, instance: HINSTANCE) -> HWND {
    unsafe {
        let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let create = |extra, owner| {
            CreateWindowExW(
                style | extra,
                CLOCK_CLASS,
                w!("Dock Clock"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                owner,
                null_mut(),
                instance,
                null(),
            )
        };

        let window = create(0, dock);
        if !window.is_null() {
            return window;
        }
        // If Windows won't let us attach to the Dock, float above everything instead.
        create(WS_EX_TOPMOST, null_mut())
    }
}

/// Called by Windows when something in the Dock's process moves, shows, hides or closes.
unsafe extern "system" fn dock_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    window: HWND,
    object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    // Only the Dock window itself matters, not the buttons and text inside it.
    if object == OBJID_WINDOW && !window.is_null() && window == DOCK.load(Ordering::Relaxed) {
        unsafe { SetTimer(CONTROL.load(Ordering::Relaxed), TIMER_REFRESH, 30, None) };
    }
}

// ---------------------------------------------------------------------------------------------
// Drawing

/// A clock's text, fonts and measurements, worked out before the clocks are positioned.
struct Prepared {
    time: Vec<u16>,
    side: Vec<u16>,
    time_font: HFONT,
    side_font: HFONT,
    time_width: i32,
    side_width: i32,
    time_y: i32,
    side_y: i32,
    /// Space on each side of the text, so the edges of letters aren't cut off.
    pad: i32,
    /// Space between the time and the date.
    inner_gap: i32,
}

impl Prepared {
    fn width(&self) -> i32 {
        let side = if self.side.is_empty() {
            0
        } else {
            self.inner_gap + self.side_width
        };
        self.pad * 2 + self.time_width + side
    }
}

fn prepare(hdc: HDC, clock: &Clock, zone: &Zone, height: i32) -> Prepared {
    let now = now_in(zone);
    let time = format_time(&now, &clock.time_format);

    let mut side_text = String::new();
    if !clock.label.is_empty() {
        side_text.push_str(&clock.label);
    }
    let date = format_date(&now, &clock.date_format);
    if !date.is_empty() {
        if !side_text.is_empty() {
            side_text.push_str("  ");
        }
        side_text.push_str(&date);
    }
    let side: Vec<u16> = side_text.encode_utf16().collect();

    let (time_font, time_y) = fit_font(
        hdc,
        &clock.font,
        clock.time_weight,
        height * clock.time_size / 100,
        height,
    );
    let (side_font, side_y) = fit_font(
        hdc,
        &clock.font,
        clock.date_weight,
        height * clock.date_size / 100,
        height,
    );

    Prepared {
        time_width: text_width(hdc, time_font, &time),
        side_width: text_width(hdc, side_font, &side),
        time,
        side,
        time_font,
        side_font,
        time_y,
        side_y,
        pad: (height / 6).max(4),
        inner_gap: (height / 4).max(6),
    }
}

fn now_in(zone: &Zone) -> SYSTEMTIME {
    unsafe {
        let mut local: SYSTEMTIME = zeroed();
        if let Some(zone) = zone {
            let mut utc: SYSTEMTIME = zeroed();
            GetSystemTime(&mut utc);
            if SystemTimeToTzSpecificLocalTimeEx(zone, &utc, &mut local) != 0 {
                return local;
            }
        }
        GetLocalTime(&mut local);
        local
    }
}

fn format_time(time: &SYSTEMTIME, format: &str) -> Vec<u16> {
    let mut buffer = [0u16; 128];
    let format_wide = wide(format);
    let len = unsafe {
        if format.is_empty() {
            GetTimeFormatEx(
                null(),
                TIME_NOSECONDS,
                time,
                null(),
                buffer.as_mut_ptr(),
                buffer.len() as i32,
            )
        } else {
            GetTimeFormatEx(
                null(),
                0,
                time,
                format_wide.as_ptr(),
                buffer.as_mut_ptr(),
                buffer.len() as i32,
            )
        }
    };
    // The length includes the closing zero.
    buffer[..(len - 1).max(0) as usize].to_vec()
}

fn format_date(time: &SYSTEMTIME, format: &str) -> String {
    if format.is_empty() {
        return String::new();
    }
    let mut buffer = [0u16; 128];
    let format_wide = wide(format);
    let len = unsafe {
        GetDateFormatEx(
            null(),
            0,
            time,
            format_wide.as_ptr(),
            buffer.as_mut_ptr(),
            buffer.len() as i32,
            null(),
        )
    };
    String::from_utf16_lossy(&buffer[..(len - 1).max(0) as usize])
}

fn make_font(face: &str, weight: i32, em: i32) -> HFONT {
    let mut font: LOGFONTW = unsafe { zeroed() };
    font.lfHeight = -em.max(1);
    font.lfWeight = weight;
    // Greyscale smoothing: its brightness is used as the see-through level when painting.
    font.lfQuality = ANTIALIASED_QUALITY as _;
    for (to, from) in font.lfFaceName.iter_mut().take(31).zip(face.encode_utf16()) {
        *to = from;
    }
    unsafe { CreateFontIndirectW(&font) }
}

/// How far the top of a "0" is above the text baseline, and how tall it is, in the selected font.
fn digit_box(hdc: HDC) -> Option<(i32, i32)> {
    unsafe {
        let mut metrics: GLYPHMETRICS = zeroed();
        let mut identity: MAT2 = zeroed();
        identity.eM11.value = 1;
        identity.eM22.value = 1;
        let result = GetGlyphOutlineW(
            hdc,
            '0' as u32,
            GGO_METRICS,
            &mut metrics,
            0,
            null_mut(),
            &identity,
        );
        if result == GDI_ERROR as u32 || metrics.gmBlackBoxY == 0 {
            return None;
        }
        Some((metrics.gmptGlyphOrigin.y, metrics.gmBlackBoxY as i32))
    }
}

/// Makes a font whose digits are `digit_height` pixels tall, and returns it with the vertical
/// position that centers those digits in a strip `height` pixels tall.
fn fit_font(hdc: HDC, face: &str, weight: i32, digit_height: i32, height: i32) -> (HFONT, i32) {
    unsafe {
        // Measure a big sample to learn how tall this font's digits are for a given font size.
        const SAMPLE: i32 = 400;
        let sample = make_font(face, weight, SAMPLE);
        let previous = SelectObject(hdc, sample);
        let ratio = digit_box(hdc)
            .map(|(_, tall)| tall as f32 / SAMPLE as f32)
            .unwrap_or(0.7);
        SelectObject(hdc, previous);
        DeleteObject(sample);

        let em = (digit_height.max(1) as f32 / ratio).round() as i32;
        let font = make_font(face, weight, em);
        let previous = SelectObject(hdc, font);
        let mut metrics: TEXTMETRICW = zeroed();
        GetTextMetricsW(hdc, &mut metrics);
        let y = match digit_box(hdc) {
            Some((top, tall)) => (height - tall) / 2 - (metrics.tmAscent - top),
            None => (height - metrics.tmHeight) / 2,
        };
        SelectObject(hdc, previous);
        (font, y)
    }
}

fn text_width(hdc: HDC, font: HFONT, text: &[u16]) -> i32 {
    if text.is_empty() {
        return 0;
    }
    unsafe {
        let previous = SelectObject(hdc, font);
        let mut size: SIZE = zeroed();
        GetTextExtentPoint32W(hdc, text.as_ptr(), text.len() as i32, &mut size);
        SelectObject(hdc, previous);
        size.cx
    }
}

/// Draws one clock and puts its window at (`x`, `y`) on screen.
fn paint(window: HWND, clock: &Clock, p: &Prepared, x: i32, y: i32, height: i32, light: bool) {
    let width = p.width();
    if width <= 0 || height <= 0 {
        return;
    }

    unsafe {
        let hdc = CreateCompatibleDC(null_mut());
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height; // top row first
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits: *mut c_void = null_mut();
        let bitmap = CreateDIBSection(hdc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            DeleteDC(hdc);
            return;
        }
        let previous_bitmap = SelectObject(hdc, bitmap);

        // Draw the text in white and grey on black. Brightness becomes the see-through level
        // below, so the date is simply drawn in a dimmer grey than the time.
        SetBkMode(hdc, TRANSPARENT as _);
        let previous_font = SelectObject(hdc, p.time_font);
        SetTextColor(hdc, 0x00FF_FFFF);
        TextOutW(hdc, p.pad, p.time_y, p.time.as_ptr(), p.time.len() as i32);
        if !p.side.is_empty() {
            let grey = (255 * clock.date_opacity.clamp(0, 100) / 100) as u32;
            SelectObject(hdc, p.side_font);
            SetTextColor(hdc, grey | grey << 8 | grey << 16);
            TextOutW(
                hdc,
                p.pad + p.time_width + p.inner_gap,
                p.side_y,
                p.side.as_ptr(),
                p.side.len() as i32,
            );
        }
        SelectObject(hdc, previous_font);
        GdiFlush();

        let (red, green, blue) = match clock.color {
            Color::Rgb(r, g, b) => (r as u32, g as u32, b as u32),
            Color::Auto if light => (26, 26, 26),
            Color::Auto => (255, 255, 255),
        };
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (width * height) as usize);
        for pixel in pixels {
            let alpha = *pixel & 0xFF;
            *pixel = if alpha == 0 {
                // Almost, but not quite, see-through: Windows passes clicks straight through
                // fully see-through pixels, and the whole clock should be clickable.
                0x0100_0000
            } else {
                alpha << 24
                    | (red * alpha / 255) << 16
                    | (green * alpha / 255) << 8
                    | (blue * alpha / 255)
            };
        }

        let position = POINT { x, y };
        let size = SIZE {
            cx: width,
            cy: height,
        };
        let origin = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        UpdateLayeredWindow(
            window,
            null_mut(),
            &position,
            &size,
            hdc,
            &origin,
            0,
            &blend,
            ULW_ALPHA,
        );
        ShowWindow(window, SW_SHOWNOACTIVATE);

        SelectObject(hdc, previous_bitmap);
        DeleteObject(bitmap);
        DeleteDC(hdc);
    }
}

// ---------------------------------------------------------------------------------------------
// Window messages

unsafe extern "system" fn control_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match message {
            WM_TIMER => {
                match wparam {
                    TIMER_RELOAD => {
                        KillTimer(window, TIMER_RELOAD);
                        let done = with_app(|app| {
                            let (config, zones) = load_config(&app.config_path);
                            app.config = config;
                            app.zones = zones;
                            destroy_windows(app);
                            refresh(app);
                        });
                        if !done {
                            SetTimer(window, TIMER_RELOAD, 250, None);
                        }
                    }
                    TIMER_TICK | TIMER_REFRESH | TIMER_RETRY => {
                        // Each of these is a one-shot. `refresh` starts whichever is needed next.
                        KillTimer(window, wparam);
                        if !with_app(refresh) {
                            SetTimer(window, TIMER_REFRESH, 30, None);
                        }
                    }
                    _ => {}
                }
                0
            }
            // The clock was changed, the PC woke up, or the theme, region or screen changed.
            WM_TIMECHANGE | WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_POWERBROADCAST => {
                SetTimer(window, TIMER_REFRESH, 200, None);
                DefWindowProcW(window, message, wparam, lparam)
            }
            _ => DefWindowProcW(window, message, wparam, lparam),
        }
    }
}

unsafe extern "system" fn clock_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match message {
            WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
            WM_LBUTTONUP => {
                // The same as the stock Dock clock: open Notification Center.
                ShellExecuteW(
                    null_mut(),
                    w!("open"),
                    w!("ms-actioncenter:"),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                );
                0
            }
            WM_RBUTTONUP => {
                show_menu(window);
                0
            }
            _ => DefWindowProcW(window, message, wparam, lparam),
        }
    }
}

fn show_menu(window: HWND) {
    // Read what the menu needs first. The menu runs its own message loop, during which the
    // clock may redraw, so the app state must not be held while it is open.
    let mut warning = None;
    let mut path = PathBuf::new();
    with_app(|app| {
        warning = app.config.warnings.first().cloned();
        path = app.config_path.clone();
    });
    let startup = starts_with_windows();

    unsafe {
        let menu = CreatePopupMenu();
        if let Some(warning) = warning {
            let text = wide(&format!("Settings problem: {warning}"));
            AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, text.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        }
        AppendMenuW(menu, MF_STRING, MENU_SETTINGS, w!("Open settings"));
        AppendMenuW(
            menu,
            MF_STRING | if startup { MF_CHECKED } else { 0 },
            MENU_STARTUP,
            w!("Start with Windows"),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, MENU_EXIT, w!("Exit Dock Clock"));

        let mut cursor: POINT = zeroed();
        GetCursorPos(&mut cursor);
        // Needed so the menu closes when you click somewhere else.
        SetForegroundWindow(window);
        let choice = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            cursor.x,
            cursor.y,
            0,
            window,
            null(),
        );
        DestroyMenu(menu);

        match choice as usize {
            MENU_SETTINGS => {
                ShellExecuteW(
                    null_mut(),
                    w!("open"),
                    w!("notepad.exe"),
                    wide(&format!("\"{}\"", path.display())).as_ptr(),
                    null(),
                    SW_SHOWNORMAL,
                );
            }
            MENU_STARTUP => set_starts_with_windows(!startup),
            MENU_EXIT => {
                log("Exit chosen from the menu");
                PostQuitMessage(0);
            }
            _ => {}
        }
    }
}
