//! Shared filesystem locations (home, Windows app-data, and XDG dirs).
use std::path::PathBuf;

fn non_empty_path(value: Option<String>) -> Option<PathBuf> {
    value.filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn home_from(mut var: impl FnMut(&str) -> Option<String>) -> PathBuf {
    non_empty_path(var("HOME"))
        .or_else(|| non_empty_path(var("USERPROFILE")))
        .or_else(|| {
            let drive = var("HOMEDRIVE")?;
            let path = var("HOMEPATH")?;
            (!drive.is_empty() && !path.is_empty())
                .then(|| PathBuf::from(format!("{drive}{path}")))
        })
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn home() -> PathBuf {
    home_from(|k| std::env::var(k).ok())
}

#[cfg(windows)]
fn roaming_appdata_from(mut var: impl FnMut(&str) -> Option<String>) -> PathBuf {
    non_empty_path(var("APPDATA"))
        .unwrap_or_else(|| home_from(var).join("AppData/Roaming"))
}

/// Windows roaming application-data directory.
#[cfg(windows)]
pub fn roaming_appdata() -> PathBuf {
    roaming_appdata_from(|k| std::env::var(k).ok())
}

pub fn xdg_data() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".local/share"))
}

pub fn xdg_config() -> PathBuf {
    std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".config"))
}

/// Both the entry cache (agent-cache.db) and the pricing cache live here.
pub fn xdg_cache() -> PathBuf {
    std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".cache"))
        .join("rsusage")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup<'a>(vars: &'a [(&'a str, &'a str)]) -> impl FnMut(&str) -> Option<String> + 'a {
        move |key| {
            vars.iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_string())
        }
    }

    #[test]
    fn home_prefers_home_then_windows_fallbacks() {
        assert_eq!(
            home_from(lookup(&[
                ("HOME", "/home/a"),
                ("USERPROFILE", "C:\\Users\\b"),
            ])),
            PathBuf::from("/home/a")
        );
        assert_eq!(
            home_from(lookup(&[("USERPROFILE", "C:\\Users\\b")])),
            PathBuf::from("C:\\Users\\b")
        );
        assert_eq!(
            home_from(lookup(&[("HOMEDRIVE", "C:"), ("HOMEPATH", "\\Users\\b")])),
            PathBuf::from("C:\\Users\\b")
        );
    }

    #[cfg(windows)]
    #[test]
    fn roaming_appdata_prefers_env_then_home_fallback() {
        assert_eq!(
            roaming_appdata_from(lookup(&[("APPDATA", "C:\\Users\\a\\AppData\\Roaming")])),
            PathBuf::from("C:\\Users\\a\\AppData\\Roaming")
        );
        assert_eq!(
            roaming_appdata_from(lookup(&[("USERPROFILE", "C:\\Users\\a")])),
            PathBuf::from("C:\\Users\\a\\AppData/Roaming")
        );
    }
}
