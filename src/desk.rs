use std::{ffi::c_void, path::PathBuf, sync::OnceLock, time::Duration};

use windows::{
    Win32::{
        Foundation::{
            CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, POINT, RECT, WAIT_OBJECT_0,
        },
        Graphics::{
            Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute},
            Gdi::{MONITOR_DEFAULTTONULL, MonitorFromPoint},
        },
        Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT},
        Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW},
        System::{
            SystemInformation::{GetLocalTime, GetTickCount},
            Threading::{
                CreateEventW, GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
                QueryFullProcessImageNameW, SetEvent, WaitForSingleObject,
            },
        },
        UI::{
            HiDpi::GetDpiForWindow,
            Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
            WindowsAndMessaging::{
                EnumWindows, FindWindowExW, GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
                GetWindowThreadProcessId, InternalGetWindowText, IsIconic, IsWindowVisible, SPI_GETCLIENTAREAANIMATION,
                SPI_GETWORKAREA, SW_MINIMIZE, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
                SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos, ShowWindowAsync, SystemParametersInfoW,
                WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
            },
        },
    },
    core::{BOOL, HSTRING, PCWSTR, PWSTR, w},
};

pub type Handle = isize;

pub struct Window {
    pub handle: Handle,
    pub path: PathBuf,
    pub exe: String,
    pub title: String,
    pub front: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

fn hwnd(handle: Handle) -> HWND {
    HWND(handle as *mut c_void)
}

fn handles() -> Vec<HWND> {
    unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
        list.push(window);
        true.into()
    }
    let mut found: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&raw mut found as isize)) };
    found
}

pub fn windows() -> Vec<Window> {
    let front = unsafe { GetForegroundWindow() };
    handles().into_iter().filter_map(|window| look_at(window, window == front)).collect()
}

fn look_at(window: HWND, front: bool) -> Option<Window> {
    if !unsafe { IsWindowVisible(window) }.as_bool() || unsafe { IsIconic(window) }.as_bool() {
        return None;
    }
    let title = title_of(window);
    if title.is_empty() && !front {
        return None;
    }
    if attribute::<u32>(window, DWMWA_CLOAKED).is_some_and(|cloaked| cloaked != 0) {
        return None;
    }
    let store_app = unsafe { FindWindowExW(Some(window), None, w!("Windows.UI.Core.CoreWindow"), None) };
    let path = store_app.ok().and_then(path_of).or_else(|| path_of(window))?;
    let exe = path.file_name()?.to_string_lossy().to_lowercase();
    Some(Window { handle: window.0 as isize, path, exe, title, front })
}

fn title_of(window: HWND) -> String {
    let mut text = [0u16; 512];
    // GetWindowText would message Loaf's own windows and wait; wgpu has one whose thread never answers.
    let length = unsafe { InternalGetWindowText(window, &mut text) };
    String::from_utf16_lossy(&text[..length.max(0) as usize])
}

fn attribute<T: Default>(window: HWND, name: DWMWINDOWATTRIBUTE) -> Option<T> {
    let mut value = T::default();
    unsafe { DwmGetWindowAttribute(window, name, (&raw mut value).cast(), size_of::<T>() as u32) }.ok()?;
    Some(value)
}

fn path_of(window: HWND) -> Option<PathBuf> {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut id)) };
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) }.ok()?;
    let mut text = [0u16; 1024];
    let mut length = text.len() as u32;
    let found =
        unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(text.as_mut_ptr()), &mut length) };
    let _ = unsafe { CloseHandle(process) };
    found.ok()?;
    Some(PathBuf::from(String::from_utf16_lossy(&text[..length as usize])))
}

pub fn minimise(window: Handle) {
    let _ = unsafe { ShowWindowAsync(hwnd(window), SW_MINIMIZE) };
}

pub fn area_below(window: Handle, strip: i32) -> Option<Area> {
    let bounds: RECT = attribute(hwnd(window), DWMWA_EXTENDED_FRAME_BOUNDS)?;
    let strip = strip * unsafe { GetDpiForWindow(hwnd(window)) } as i32 / 96;
    let area = Area {
        x: bounds.left,
        y: bounds.top + strip,
        width: bounds.right - bounds.left,
        height: bounds.bottom - bounds.top - strip,
    };
    (area.width > 0 && area.height > 0).then_some(area)
}

pub fn put_behind(window: Handle, above: Handle, area: Area) {
    let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_ASYNCWINDOWPOS;
    let _ = unsafe { SetWindowPos(hwnd(window), Some(hwnd(above)), area.x, area.y, area.width, area.height, flags) };
}

pub fn idle() -> Duration {
    let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    if !unsafe { GetLastInputInfo(&mut last) }.as_bool() {
        return Duration::ZERO;
    }
    Duration::from_millis(unsafe { GetTickCount() }.wrapping_sub(last.dwTime).into())
}

pub fn today() -> String {
    let now = unsafe { GetLocalTime() };
    format!("{:04}-{:02}-{:02}", now.wYear, now.wMonth, now.wDay)
}

pub fn minute_of_day() -> u32 {
    let now = unsafe { GetLocalTime() };
    u32::from(now.wHour) * 60 + u32::from(now.wMinute)
}

pub fn product_name(path: &std::path::Path) -> Option<String> {
    let file = HSTRING::from(path);
    let size = unsafe { GetFileVersionInfoSizeW(&file, None) };
    if size == 0 {
        return None;
    }
    let mut info = vec![0u8; size as usize];
    unsafe { GetFileVersionInfoW(&file, None, size, info.as_mut_ptr().cast()) }.ok()?;
    let query = |name: String| {
        let mut value = std::ptr::null_mut();
        let mut length = 0;
        let found = unsafe { VerQueryValueW(info.as_ptr().cast(), &HSTRING::from(name), &mut value, &mut length) };
        (found.as_bool() && length > 0).then_some((value.cast::<u16>().cast_const(), length as usize))
    };
    let (language, bytes) = query(r"\VarFileInfo\Translation".into())?;
    if bytes < 4 {
        return None;
    }
    let (language, page) = unsafe { (*language, *language.add(1)) };
    let (text, length) = query(format!(r"\StringFileInfo\{language:04x}{page:04x}\FileDescription"))?;
    let text = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, length) });
    let name = text.trim_matches(['\0', ' ']);
    (!name.is_empty()).then(|| name.to_owned())
}

/// One of Loaf's own windows.
pub fn own_window(title: &str) -> Option<Handle> {
    let own = unsafe { GetCurrentProcessId() };
    let ours = |window: &HWND| {
        let mut id = 0;
        unsafe { GetWindowThreadProcessId(*window, Some(&mut id)) };
        id == own && title_of(*window) == title
    };
    handles().into_iter().find(ours).map(|window| window.0 as isize)
}

pub fn place_of(window: Handle) -> Option<(i32, i32)> {
    let mut bounds = RECT::default();
    unsafe { GetWindowRect(hwnd(window), &mut bounds) }.ok()?;
    Some((bounds.left, bounds.top))
}

/// Puts the widget where it was, or in the bottom right corner if that screen is gone.
pub fn settle(window: Handle, place: Option<(i32, i32)>) {
    let mut bounds = RECT::default();
    if unsafe { GetWindowRect(hwnd(window), &mut bounds) }.is_err() {
        return;
    }
    let (width, height) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
    let on_screen = place.filter(|&(x, y)| {
        let middle = POINT { x: x + width / 2, y: y + height / 2 };
        !unsafe { MonitorFromPoint(middle, MONITOR_DEFAULTTONULL) }.is_invalid()
    });
    let (x, y) = match on_screen {
        Some(place) => place,
        None => {
            let mut area = RECT::default();
            let found =
                unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&raw mut area).cast()), Default::default()) };
            if found.is_err() {
                return;
            }
            let gap = 16 * unsafe { GetDpiForWindow(hwnd(window)) } as i32 / 96;
            (area.right - width - gap, area.bottom - height - gap)
        }
    };
    let _ = unsafe { SetWindowPos(hwnd(window), None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
}

fn summons() -> (HANDLE, bool) {
    let event = unsafe { CreateEventW(None, false, false, w!("io.github.spreadsheets600.loaf")) };
    let existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    (event.unwrap_or_default(), existed)
}

/// True for the first Loaf. A later one asks the first to open its room.
pub fn claim_instance() -> bool {
    let (event, existed) = summons();
    if existed {
        let _ = unsafe { SetEvent(event) };
        return false;
    }
    SUMMONED.set(event.0 as isize).is_ok()
}

static SUMMONED: OnceLock<isize> = OnceLock::new();

pub fn summoned() -> bool {
    SUMMONED
        .get()
        .is_some_and(|&event| unsafe { WaitForSingleObject(HANDLE(event as *mut c_void), 0) } == WAIT_OBJECT_0)
}

/// The cover never takes the keyboard from what it covers.
pub fn never_focus(window: Handle) {
    let style = unsafe { GetWindowLongPtrW(hwnd(window), GWL_EXSTYLE) };
    let wanted = style | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as isize;
    if wanted != style {
        unsafe { SetWindowLongPtrW(hwnd(window), GWL_EXSTYLE, wanted) };
    }
}

pub fn play(wave: &'static [u8]) {
    let flags = SND_MEMORY | SND_ASYNC | SND_NODEFAULT;
    let _ = unsafe { PlaySoundW(PCWSTR(wave.as_ptr().cast()), None, flags) };
}

/// Whether someone turned animations off in Windows.
pub fn still() -> bool {
    let mut animations = BOOL(1);
    let found = unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut animations).cast()), Default::default())
    };
    found.is_ok() && !animations.as_bool()
}
