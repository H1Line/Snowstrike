//! Standalone client settings. Keep the existing game's profile and account
//! data intact. Captures and --volatile runs never access the preferences file.
use anyhow::Result;
use serde::{Deserialize, Serialize};
use snowstrike::training::Settings;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use crate::interface::equipment::Kit;
use crate::interface::{ACTIONS, BINDINGS, Button, Identity, Overlay, slider, values};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Profile {
    settings: Settings,
    bindings: [Button; ACTIONS.len()],
    #[serde(default)]
    identity: Identity,
    #[serde(default)]
    kit: Kit,
}

impl Profile {
    fn current(settings: &Settings, ui: &Overlay) -> Self {
        Self {
            settings: *settings,
            bindings: ui.bindings,
            identity: ui.identity.clone(),
            kit: ui.kit.clone(),
        }
    }

    fn read(path: &Path) -> Result<Self> {
        let mut profile: Self = serde_json::from_slice(&fs::read(path)?)?;
        profile.kit = Kit::new(&profile.kit.guns, &profile.kit.ammo, profile.kit.gadget);
        profile.identity.nick = profile
            .identity
            .nick
            .chars()
            .filter(|ch| !ch.is_control())
            .take(16)
            .collect();
        if profile.identity.nick.trim().is_empty() {
            profile.identity.nick = Identity::default().nick;
        }
        for (i, value) in values(&profile.settings).into_iter().enumerate() {
            slider(&mut profile.settings, i, value);
        }
        let keys = &mut profile.bindings;
        for i in 0..keys.len() {
            keys[i] = keys[i].physical();
            if keys[i].reserved() || keys[..i].contains(&keys[i]) {
                profile.bindings = BINDINGS;
                break;
            }
        }
        Ok(profile)
    }

    fn write(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, path)?;
        Ok(())
    }
}

fn path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "linux")]
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    Some(
        base.filter(|p| p.is_absolute())?
            .join("Snowstrike")
            .join("native.json"),
    )
}

pub struct Preferences {
    path: Option<PathBuf>,
    previous: Profile,
}

impl Preferences {
    pub fn open(settings: &mut Settings, ui: &mut Overlay, volatile: bool, windowed: bool) -> Self {
        let path = if volatile { None } else { path() };
        if let Some(file) = &path {
            match Profile::read(file) {
                Ok(profile) => {
                    *settings = profile.settings;
                    ui.bindings = profile.bindings;
                    ui.identity = profile.identity;
                    ui.kit = profile.kit;
                }
                Err(e)
                    if e.downcast_ref::<io::Error>()
                        .is_some_and(|e| e.kind() == io::ErrorKind::NotFound) => {}
                Err(e) => eprintln!("Не удалось прочитать настройки · {e}"),
            }
        }
        if windowed {
            settings.fullscreen = false;
        }
        Self {
            path,
            previous: Profile::current(settings, ui),
        }
    }

    pub fn sync(&mut self, settings: &Settings, ui: &Overlay) {
        let Some(file) = &self.path else { return };
        if ui.dragging || ui.editing {
            return;
        }
        let mut current = Profile::current(settings, ui);
        if !ui.kit_edited {
            // Command-line overrides belong to this session until edited.
            current.kit.clone_from(&self.previous.kit);
        }
        if current == self.previous {
            return;
        }
        if let Err(e) = current.write(file) {
            eprintln!("Не удалось сохранить настройки · {e}");
        }
        self.previous = current;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_existing_native_profile_can_add_a_name_and_a_team() {
        let file = env::temp_dir().join(format!("snowstrike-practice-{}.json", std::process::id()));
        let settings = Settings::default();
        let mut ui = Overlay::default();
        let old_format = serde_json::json!({"settings": settings, "bindings": BINDINGS});
        fs::write(&file, old_format.to_string()).unwrap();
        let previous = Profile::read(&file).unwrap();
        assert_eq!(previous.identity, Identity::default());
        assert_eq!(previous.kit, Kit::default());
        let mut store = Preferences {
            path: Some(file.clone()),
            previous,
        };
        ui.editing = true;
        ui.identity.nick = "Метель".into();
        ui.identity.side = crate::interface::Side::Azure;
        store.sync(&settings, &ui);
        assert_eq!(Profile::read(&file).unwrap().identity, Identity::default());
        ui.editing = false;
        store.sync(&settings, &ui);
        let restored = Profile::read(&file).unwrap();
        fs::remove_file(file).unwrap();
        assert_eq!(restored.identity, ui.identity);
        assert_eq!(restored.settings, settings);
        assert_eq!(restored.bindings, BINDINGS);
    }

    #[test]
    fn kit_edits_persist_but_a_session_override_does_not_replace_a_saved_kit() {
        use snowstrike::{throws::Kind::*, weapons::Gun};
        let file = env::temp_dir().join(format!("snowstrike-kit-{}.json", std::process::id()));
        let mut settings = Settings::default();
        let mut ui = Overlay::default();
        let mut store = Preferences {
            path: Some(file.clone()),
            previous: Profile::current(&settings, &ui),
        };
        ui.kit = Kit::new(
            &[Gun::Guided, Gun::Polar],
            &[Bounce, Frag, Stone],
            Some(snowstrike::weapons::Gadget::Fort),
        );
        ui.kit_edited = true;
        store.sync(&settings, &ui);
        let saved = Profile::read(&file).unwrap();
        assert_eq!(saved.kit, ui.kit);
        assert_eq!(saved.kit.guns, [Gun::Polar, Gun::Guided]);
        ui.kit_edited = false;
        ui.kit = Kit::new(&[Gun::Avalanche], &[Smoke], None);
        settings.volume = 19;
        store.sync(&settings, &ui);
        let mut profile = Profile::read(&file).unwrap();
        assert_eq!(profile.kit, saved.kit);
        assert_eq!(profile.settings.volume, 19);
        profile.kit.guns.extend([Gun::Icicle, Gun::Frost]);
        profile
            .kit
            .ammo
            .extend([Healing, Shard, Stone, Snow, Frost, Lemon, Grenade]);
        profile.write(&file).unwrap();
        let repaired = Profile::read(&file).unwrap();
        fs::remove_file(file).unwrap();
        assert_eq!(repaired.kit.guns, saved.kit.guns);
        assert_eq!(repaired.kit.ammo, [Snow, Bounce, Frag, Stone, Frost, Lemon]);
    }

    #[test]
    fn saves_after_releasing_the_slider_and_round_trips_key_swaps() {
        let file = env::temp_dir().join(format!(
            "snowstrike-preferences-{}.json",
            std::process::id()
        ));
        let mut settings = Settings::default();
        let mut ui = Overlay::default();
        let mut store = Preferences {
            path: Some(file.clone()),
            previous: Profile::current(&settings, &ui),
        };
        ui.dragging = true;
        settings.volume = 32;
        store.sync(&settings, &ui);
        assert!(!file.exists());
        ui.dragging = false;
        ui.bindings.swap(12, 13);
        settings.bob = false;
        settings.fullscreen = false;
        store.sync(&settings, &ui);
        let restored = Profile::read(&file).unwrap();
        assert_eq!(restored, Profile::current(&settings, &ui));
        settings.fov = 1.;
        settings.volume = 150;
        ui.bindings[1] = ui.bindings[0];
        store.sync(&settings, &ui);
        let restored = Profile::read(&file).unwrap();
        fs::remove_file(file).unwrap();
        assert_eq!(restored.settings.volume, 100);
        assert_eq!(restored.settings.fov, 55.);
        assert_eq!(restored.bindings, BINDINGS);
    }

    #[test]
    fn volatile_sessions_do_not_use_the_settings_file() {
        let mut settings = Settings::default();
        let mut ui = Overlay::default();
        let store = Preferences::open(&mut settings, &mut ui, true, true);
        assert!(!settings.fullscreen);
        assert!(store.path.is_none());
    }
}
