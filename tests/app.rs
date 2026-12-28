//! Uses the built app like a person: Notepad, Edge, killing it, waiting out a session.
//! Run in CI with `cargo test --release --test app -- --ignored`; it closes Edge and Notepad.
#![cfg(windows)]
// Notepad and Edge are ended with taskkill.
#![allow(clippy::zombie_processes)]

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command},
    thread::sleep,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT, WPARAM},
        UI::WindowsAndMessaging::{
            FindWindowW, GA_ROOT, GetAncestor, GetWindowRect, IsIconic, IsWindowVisible, PostMessageW,
            SMTO_ABORTIFHUNG, SW_RESTORE, SendMessageTimeoutW, ShowWindow, WM_CLOSE, WM_NULL, WindowFromPoint,
        },
    },
    core::{HSTRING, PCWSTR},
};

fn titled(title: &str) -> Option<HWND> {
    unsafe { FindWindowW(None, &HSTRING::from(title)) }.ok()
}

fn notepad() -> Option<HWND> {
    unsafe { FindWindowW(&HSTRING::from("Notepad"), PCWSTR::null()) }.ok()
}

fn visible(title: &str) -> bool {
    titled(title).is_some_and(|window| unsafe { IsWindowVisible(window) }.as_bool())
}

/// Whether this window is what someone would see in the middle of the page.
fn on_top(title: &str) -> bool {
    let seen = unsafe { GetAncestor(WindowFromPoint(POINT { x: 300, y: 300 }), GA_ROOT) };
    titled(title) == Some(seen)
}

fn minimised(window: HWND) -> bool {
    unsafe { IsIconic(window) }.as_bool()
}

fn restore(window: HWND) {
    let _ = unsafe { ShowWindow(window, SW_RESTORE) };
}

fn close(title: &str) {
    let window = titled(title).expect("a window to close");
    unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
}

fn place() -> (i32, i32) {
    let mut bounds = RECT::default();
    unsafe { GetWindowRect(titled("Loaf").unwrap(), &mut bounds) }.unwrap();
    (bounds.left, bounds.top)
}

fn picture(name: &str) {
    fs::create_dir_all("seen").unwrap();
    let file = std::env::current_dir().unwrap().join("seen").join(format!("{name}.png"));
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms, System.Drawing
         $area = [System.Windows.Forms.SystemInformation]::VirtualScreen
         $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
         [System.Drawing.Graphics]::FromImage($image).CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
         $image.Save('{}')",
        file.display()
    );
    Command::new("powershell").args(["-NoProfile", "-Command", &script]).status().unwrap();
}

fn until(what: &str, seconds: u64, mut holds: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(seconds);
    while !holds() {
        if Instant::now() > end {
            // TEMPORARY: which thread is stuck.
            for title in ["Loaf", "Loaf is in the way"] {
                if let Some(window) = titled(title) {
                    let mut bounds = RECT::default();
                    let _ = unsafe { GetWindowRect(window, &mut bounds) };
                    let answer = unsafe {
                        SendMessageTimeoutW(window, WM_NULL, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 3000, None)
                    };
                    println!("{title}: {bounds:?}, answers {}", answer.0 != 0);
                }
            }
            let _ = Command::new("C:/Program Files (x86)/Windows Kits/10/Debuggers/x64/cdb.exe")
                .args(["-pv", "-pn", "Loaf.exe", "-c", "~*kn 30; q"])
                .status();
            picture("failed");
            panic!("Never happened: {what}");
        }
        sleep(Duration::from_millis(100));
    }
    println!("ok    {what}");
}

fn second(count: u64) {
    sleep(Duration::from_secs(count));
}

fn kill(name: &str) {
    let _ = Command::new("taskkill").args(["/F", "/T", "/IM", name]).status();
}

struct Loaf {
    data: PathBuf,
    process: Child,
}

impl Loaf {
    fn launch(data: &Path) -> Child {
        Command::new(env!("CARGO_BIN_EXE_Loaf")).env("APPDATA", data).spawn().unwrap()
    }

    fn file(data: &Path) -> PathBuf {
        data.join("io.github.spreadsheets600.loaf").join("loaf.json")
    }

    fn with(data: PathBuf, state: &Value) -> Self {
        fs::create_dir_all(Self::file(&data).parent().unwrap()).unwrap();
        fs::write(Self::file(&data), state.to_string()).unwrap();
        let process = Self::launch(&data);
        until("the widget shows", 60, || visible("Loaf"));
        second(2);
        Self { data, process }
    }

    fn stored(&self) -> Value {
        let text = fs::read(Self::file(&self.data)).unwrap_or_default();
        serde_json::from_slice(&text).unwrap_or_default()
    }

    fn kill(&mut self) {
        self.process.kill().unwrap();
        self.process.wait().unwrap();
    }
}

fn session(focus: u64, left: u64) -> Value {
    json!({
        "subject": "Physics", "focusMs": focus, "breakMs": 9000, "rounds": 2,
        "round": 1, "phase": "focus", "leftMs": left, "strays": 0
    })
}

#[test]
#[ignore = "closes Edge and Notepad"]
fn loaf_keeps_someone_at_their_work() {
    let temp = std::env::temp_dir().join(format!("loaf-test-{}", std::process::id()));
    let settings = json!({ "blockedApps": ["notepad.exe"] });
    let start = json!({ "settings": settings, "session": session(600_000, 600_000) });
    let mut loaf = Loaf::with(temp.join("data"), &start);
    picture("1-focus");

    Command::new("notepad.exe").spawn().unwrap();
    until("Notepad opens", 20, || notepad().is_some());
    let window = notepad().unwrap();
    until("Notepad is minimised", 20, || minimised(window));
    picture("2-notepad-refused");
    for _ in 0..3 {
        restore(window);
        until("Notepad is minimised again", 3, || minimised(window));
    }

    for (name, title) in [("video", "Cats being cats - YouTube"), ("lesson", "Thermodynamics, lesson 4")] {
        let page = format!("<!doctype html><title>{title}</title><h1>{title}</h1>");
        fs::write(temp.join(format!("{name}.html")), page).unwrap();
    }
    let edge = |name: &str| {
        Command::new("C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe")
            .arg(format!("--user-data-dir={}", temp.join("edge").display()))
            .args(["--no-first-run", "--no-default-browser-check"])
            .arg(temp.join(format!("{name}.html")))
            .spawn()
            .unwrap();
    };
    edge("lesson");
    second(8);
    assert!(!visible("Loaf is in the way"), "a page that is not blocked stays open");
    edge("video");
    until("a blocked site is covered", 30, || visible("Loaf is in the way") && on_top("Loaf is in the way"));
    second(3);
    picture("3-site-covered");
    // A cover that took the focus would have the browser minimised and itself taken away.
    assert!(visible("Loaf is in the way"), "the cover stays over the browser");
    edge("lesson");
    until("another tab takes the cover away", 20, || !visible("Loaf is in the way"));
    kill("msedge.exe");

    close("Loaf");
    second(2);
    assert!(loaf.process.try_wait().unwrap().is_none(), "a session cannot be closed");
    let mut again = Loaf::launch(&loaf.data);
    until("a second Loaf leaves at once", 20, || again.try_wait().unwrap().is_some());
    until("and opens the room of the first", 20, || visible("Loaf room"));
    second(3);
    picture("4-room-at-night");

    second(16);
    let placed = place();
    let left = |loaf: &Loaf| loaf.stored()["session"]["leftMs"].as_u64().unwrap();
    let before = left(&loaf);
    loaf.kill();
    loaf.process = Loaf::launch(&loaf.data);
    until("the widget is back", 60, || visible("Loaf"));
    second(17);
    assert_eq!(place(), placed, "the widget is back in its place");
    assert!(left(&loaf) < before, "a killed session goes on where it was");
    assert!(loaf.stored()["days"].as_object().unwrap().values().any(|day| day["strays"].as_u64() >= Some(2)));
    loaf.kill();

    let start = json!({ "settings": settings, "session": session(60_000, 6000) });
    let mut loaf = Loaf::with(temp.join("short"), &start);
    until("a break follows the first round", 30, || loaf.stored()["session"]["phase"] == "break");
    restore(window);
    second(2);
    assert!(!minimised(window), "Notepad may stay open in a break");
    picture("5-break");
    until("the second round follows the break", 30, || loaf.stored()["session"]["round"] == 2);
    until("Notepad goes away with it", 3, || minimised(window));
    until("the session ends", 90, || loaf.stored()["session"].is_null() && !loaf.stored()["days"].is_null());

    let stored = loaf.stored();
    let day = stored["days"].as_object().unwrap().values().next().unwrap();
    assert_eq!(day["rounds"], 2);
    assert_eq!(stored["coins"], 2, "a coin for each minute of a finished round");
    picture("6-done");
    close("Loaf");
    until("Loaf quits when nothing runs", 20, || loaf.process.try_wait().unwrap().is_some());
    assert!(loaf.process.wait().unwrap().success(), "without an error");
    kill("notepad.exe");
}
