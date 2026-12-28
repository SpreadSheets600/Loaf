use crate::store::Settings;

const BROWSERS: &[&str] = &[
    "arc.exe",
    "brave.exe",
    "chrome.exe",
    "chromium.exe",
    "comet.exe",
    "duckduckgo.exe",
    "firefox.exe",
    "floorp.exe",
    "helium.exe",
    "iexplore.exe",
    "librewolf.exe",
    "msedge.exe",
    "opera.exe",
    "opera_gx.exe",
    "thorium.exe",
    "tor.exe",
    "vivaldi.exe",
    "waterfox.exe",
    "zen.exe",
];

const SYSTEM: &[&str] = &[
    "applicationframehost.exe",
    "explorer.exe",
    "loaf.exe",
    "lockapp.exe",
    "logonui.exe",
    "searchhost.exe",
    "shellexperiencehost.exe",
    "shellhost.exe",
    "startmenuexperiencehost.exe",
    "systemsettings.exe",
    "textinputhost.exe",
];

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Fine,
    Minimise,
    Cover(String),
}

pub fn is_system(exe: &str) -> bool {
    SYSTEM.contains(&exe)
}

pub fn judge(settings: &Settings, exe: &str, title: &str, front: bool) -> Verdict {
    if is_system(exe) {
        return Verdict::Fine;
    }
    if settings.blocked_apps.iter().any(|app| app == exe) {
        return Verdict::Minimise;
    }
    if !BROWSERS.contains(&exe) {
        return Verdict::Fine;
    }
    match settings.blocked_sites.iter().find(|site| mentions(title, site)) {
        Some(site) if front => Verdict::Cover(site.trim_matches(|sign: char| !sign.is_alphanumeric()).to_owned()),
        Some(_) => Verdict::Minimise,
        None => Verdict::Fine,
    }
}

fn mentions(title: &str, site: &str) -> bool {
    let title = title.to_lowercase();
    let site = site.to_lowercase();
    let joins = |inside: Option<char>, outside: Option<char>| {
        inside.is_some_and(char::is_alphanumeric) && outside.is_some_and(char::is_alphanumeric)
    };
    title.match_indices(&site).any(|(start, found)| {
        let end = start + found.len();
        !joins(site.chars().next(), title[..start].chars().next_back())
            && !joins(site.chars().next_back(), title[end..].chars().next())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_site_is_found_as_a_whole_word_only() {
        assert!(mentions("(3) Lo-fi beats - YouTube - Google Chrome", "youtube"));
        assert!(mentions("Home / X - Google Chrome", "/ X"));
        assert!(!mentions("Redditch weather - Google Chrome", "Reddit"));
        assert!(!mentions("Solve for x - Google Chrome", "/ X"));
        assert!(mentions("Précis d’écologie | ÉCOLE", "école"));
    }

    #[test]
    fn apps_are_minimised_and_sites_covered_only_in_a_browser() {
        let settings = Settings::default();
        assert_eq!(judge(&settings, "discord.exe", "", false), Verdict::Minimise);
        assert_eq!(judge(&settings, "chrome.exe", "Cats - YouTube", true), Verdict::Cover("YouTube".into()));
        assert_eq!(judge(&settings, "chrome.exe", "Cats - YouTube", false), Verdict::Minimise);
        assert_eq!(judge(&settings, "winword.exe", "Netflix case study.docx", true), Verdict::Fine);
        assert_eq!(judge(&settings, "chrome.exe", "Thermodynamics", true), Verdict::Fine);
    }

    #[test]
    fn windows_itself_is_never_blocked() {
        let settings = Settings { blocked_apps: vec!["explorer.exe".into()], ..Settings::default() };
        assert_eq!(judge(&settings, "explorer.exe", "Downloads", true), Verdict::Fine);
    }
}
