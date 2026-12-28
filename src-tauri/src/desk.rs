use std::{ffi::c_void, path::PathBuf, time::Duration};

use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, RECT},
        Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute},
        Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW},
        System::{
            SystemInformation::{GetLocalTime, GetTickCount},
            Threading::{
                OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
            },
        },
        UI::{
            HiDpi::GetDpiForWindow,
            Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
            WindowsAndMessaging::{
                EnumWindows, FindWindowExW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
                IsWindowVisible, SW_HIDE, SW_MINIMIZE, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_SHOWWINDOW,
                SetWindowPos, ShowWindowAsync,
            },
        },
    },
    core::{BOOL, HSTRING, PWSTR, w},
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

pub fn windows() -> Vec<Window> {
    unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
        list.push(window);
        true.into()
    }
    let mut found: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&raw mut found as isize)) };
    let front = unsafe { GetForegroundWindow() };
    found.into_iter().filter_map(|window| look_at(window, window == front)).collect()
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
    let length = unsafe { GetWindowTextW(window, &mut text) };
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

pub fn hide(window: Handle) {
    let _ = unsafe { ShowWindowAsync(hwnd(window), SW_HIDE) };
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
