//! Which apps are allowed, remembered between launches. Nothing about your work is stored.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct AllowedApp {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Settings {
    pub allowed: Vec<AllowedApp>,
}

/// A missing or damaged file means nothing is allowed.
pub fn load(path: &Path) -> Settings {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let partial = path.with_extension("partial");
    fs::write(&partial, serde_json::to_vec_pretty(settings)?)?;
    fs::rename(partial, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_apps_and_forgets_when_damaged() {
        let folder = std::env::temp_dir().join(format!("backseat-test-{}", std::process::id()));
        let path = folder.join("settings.json");
        assert_eq!(load(&path), Settings::default());
        let settings = Settings {
            allowed: vec![AllowedApp {
                id: "com.a".into(),
                name: "A".into(),
            }],
        };
        save(&path, &settings).unwrap();
        assert_eq!(load(&path), settings);
        fs::write(&path, "{ nope").unwrap();
        assert_eq!(load(&path), Settings::default());
        fs::remove_dir_all(folder).unwrap();
    }
}
