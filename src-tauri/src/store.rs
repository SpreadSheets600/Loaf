use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

use serde::{Deserialize, Serialize};

use crate::{rules, session::Session};

const RESUMABLE: Duration = Duration::from_secs(3 * 60 * 60);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Look {
    pub companion: String,
    pub coat: String,
    pub tree: String,
    pub view: String,
    pub weather: String,
    pub wall: String,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            companion: "cat".into(),
            coat: "ginger".into(),
            tree: "cherry".into(),
            view: "hills".into(),
            weather: "clear".into(),
            wall: "pistachio".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub subject: String,
    pub focus_minutes: u32,
    pub break_minutes: u32,
    pub rounds: u32,
    pub blocked_apps: Vec<String>,
    pub blocked_sites: Vec<String>,
    pub look: Look,
    pub sounds: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let list = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        Self {
            subject: String::new(),
            focus_minutes: 50,
            break_minutes: 10,
            rounds: 2,
            blocked_apps: list(&[
                "discord.exe",
                "epicgameslauncher.exe",
                "steam.exe",
                "steamwebhelper.exe",
                "telegram.exe",
                "whatsapp.exe",
                "whatsapp.root.exe",
            ]),
            blocked_sites: list(&[
                "YouTube",
                "Instagram",
                "Reddit",
                "Netflix",
                "Prime Video",
                "TikTok",
                "Twitch",
                "Facebook",
                "Discord",
                "/ X",
                "Picture in picture",
                "Picture-in-Picture",
            ]),
            look: Look::default(),
            sounds: true,
        }
    }
}

impl Settings {
    pub fn tidy(mut self) -> Self {
        self.subject = self.subject.trim().chars().take(60).collect();
        self.focus_minutes = self.focus_minutes.clamp(5, 180);
        self.break_minutes = self.break_minutes.min(60);
        self.rounds = self.rounds.clamp(1, 8);

        let mut apps: Vec<String> = Vec::new();
        for app in &self.blocked_apps {
            let name = app.trim().trim_matches('"').rsplit(['\\', '/']).next().unwrap_or_default().to_lowercase();
            let exe = if name.ends_with(".exe") { name } else { format!("{name}.exe") };
            if exe != ".exe" && !rules::is_system(&exe) && !apps.contains(&exe) {
                apps.push(exe);
            }
        }
        self.blocked_apps = apps;

        let mut sites: Vec<String> = Vec::new();
        for site in &self.blocked_sites {
            let site = site.trim();
            let known = sites.iter().any(|other| other.to_lowercase() == site.to_lowercase());
            if site.chars().any(char::is_alphanumeric) && !known {
                sites.push(site.to_owned());
            }
        }
        self.blocked_sites = sites;
        self
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Day {
    pub focus_ms: u64,
    pub rounds: u32,
    pub strays: u32,
    pub subjects: BTreeMap<String, u64>,
    pub apps: BTreeMap<String, u64>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Data {
    pub settings: Settings,
    pub session: Option<Session>,
    pub days: BTreeMap<String, Day>,
    pub names: BTreeMap<String, String>,
}

pub struct Store {
    path: PathBuf,
    pub data: Data,
    pub is_new: bool,
}

impl Store {
    pub fn open(path: PathBuf) -> io::Result<Self> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let text = match fs::read(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Self { path, data: Data::default(), is_new: true });
            }
            Err(error) => return Err(error),
        };
        let mut data: Data = match serde_json::from_slice(&text) {
            Ok(data) => data,
            Err(_) => {
                fs::rename(&path, path.with_extension("broken.json"))?;
                Data::default()
            }
        };
        data.settings = data.settings.tidy();
        if is_stale(&path) {
            data.session = None;
        }
        Ok(Self { path, data, is_new: false })
    }

    pub fn save(&self) -> io::Result<()> {
        let fresh = self.path.with_extension("new.json");
        fs::write(&fresh, serde_json::to_vec(&self.data)?)?;
        fs::rename(fresh, &self.path)
    }
}

fn is_stale(path: &Path) -> bool {
    let modified = fs::metadata(path).and_then(|file| file.modified());
    modified.is_ok_and(|time| time.elapsed().is_ok_and(|age| age > RESUMABLE))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("loaf-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder.join("loaf.json")
    }

    #[test]
    fn a_session_and_its_days_survive_a_restart() {
        let path = place("restart");
        let mut store = Store::open(path.clone()).unwrap();
        assert!(store.is_new);
        store.data.session = Some(Session::new("Maths".into(), 3_000_000, 600_000, 2));
        store.data.days.entry("2026-01-01".into()).or_default().focus_ms = 7;
        store.save().unwrap();
        store.save().unwrap();

        let again = Store::open(path).unwrap();
        assert_eq!(again.data.session.unwrap().subject, "Maths");
        assert_eq!(again.data.days["2026-01-01"].focus_ms, 7);
    }

    #[test]
    fn a_broken_file_is_put_aside_and_not_overwritten() {
        let path = place("broken");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ half a fi").unwrap();
        let store = Store::open(path.clone()).unwrap();
        store.save().unwrap();
        assert_eq!(fs::read_to_string(path.with_extension("broken.json")).unwrap(), "{ half a fi");
    }

    #[test]
    fn what_someone_types_becomes_a_program() {
        let settings = Settings {
            blocked_apps: ["Spotify", r#""C:\Games\Doom.EXE""#, "spotify.exe", "explorer", "  "]
                .map(String::from)
                .into(),
            blocked_sites: [" Pinterest ", "pinterest", "-", ""].map(String::from).into(),
            focus_minutes: 0,
            ..Settings::default()
        }
        .tidy();
        assert_eq!(settings.blocked_apps, ["spotify.exe", "doom.exe"]);
        assert_eq!(settings.blocked_sites, ["Pinterest"]);
        assert_eq!(settings.focus_minutes, 5);
    }
}
