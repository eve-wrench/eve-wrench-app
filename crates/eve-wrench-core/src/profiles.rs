//! Creating, duplicating, renaming and deleting profile folders, and putting
//! accounts and characters into them. The EVE launcher lists whichever
//! `settings_*` folders it finds, so the folders are the only state.

use std::fs;
use std::path::{Path, PathBuf};

use crate::backups::auto_backup;
use crate::model::{BackupEntry, ProfileData};
use crate::scan::parse_core_filename;

const PREFIX: &str = "settings_";
const BACKUPS_DIR: &str = "backups";
const MAX_NAME_LENGTH: usize = 64;

impl ProfileData {
    // The launcher falls back to this profile, so it has to stay in place.
    pub fn is_default(&self) -> bool {
        self.name.eq_ignore_ascii_case("default")
    }
}

impl BackupEntry {
    // Backups sit in their profile's own folder, which makes the file they
    // were taken from known even after it was removed.
    pub fn original_path(&self) -> Option<PathBuf> {
        let kind = crate::backups::kind_str(self.kind);
        Some(
            self.profile_dir()?
                .join(format!("core_{kind}_{}.dat", self.original_id)),
        )
    }

    pub fn profile_name(&self) -> Option<&str> {
        self.profile_dir()?
            .file_name()?
            .to_str()?
            .strip_prefix(PREFIX)
    }

    fn profile_dir(&self) -> Option<&Path> {
        Path::new(&self.path).parent()?.parent()
    }
}

fn validate_name(name: &str) -> Result<&str, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("The profile name is empty".into());
    }
    if name.chars().count() > MAX_NAME_LENGTH {
        return Err(format!(
            "The profile name is longer than {MAX_NAME_LENGTH} characters"
        ));
    }
    // Windows rejects these or drops them silently, on every platform the
    // folder ends up being read by the Windows client or its macOS sibling
    if name.ends_with('.')
        || name
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
    {
        return Err(r#"The profile name can't contain < > : " / \ | ? * or end with a dot"#.into());
    }
    Ok(name)
}

// Path for a new profile folder. Names are compared without case because
// Windows and macOS would treat them as the same folder. `current` is the
// folder being renamed, which may keep its name in a different case.
fn free_profile_path(
    server_path: &Path,
    name: &str,
    current: Option<&Path>,
) -> Result<PathBuf, String> {
    let name = validate_name(name)?;
    let folder = format!("{PREFIX}{name}");
    let taken = fs::read_dir(server_path)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|e| current != Some(e.path().as_path()))
        .any(|e| e.file_name().to_string_lossy().to_lowercase() == folder.to_lowercase());
    if taken {
        return Err(format!("A profile named \"{name}\" already exists"));
    }
    Ok(server_path.join(folder))
}

fn server_dir(profile: &Path) -> Result<&Path, String> {
    profile
        .parent()
        .ok_or_else(|| "Could not determine server directory".into())
}

fn require_removable(profile: &Path) -> Result<(), String> {
    let name = profile
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_prefix(PREFIX))
        .ok_or("Not a profile folder")?;
    if name.eq_ignore_ascii_case("default") {
        return Err("The default profile can't be renamed or deleted".into());
    }
    Ok(())
}

pub fn create(server_path: &Path, name: &str) -> Result<PathBuf, String> {
    let path = free_profile_path(server_path, name, None)?;
    fs::create_dir(&path).map_err(|e| e.to_string())?;
    Ok(path)
}

// Copies everything except the backups, which stay with the original.
pub fn duplicate(profile: &Path, name: &str) -> Result<PathBuf, String> {
    let dest = free_profile_path(server_dir(profile)?, name, None)?;
    if let Err(e) = copy_dir(profile, &dest, true) {
        let _ = fs::remove_dir_all(&dest);
        return Err(e.to_string());
    }
    Ok(dest)
}

fn copy_dir(source: &Path, dest: &Path, skip_backups: bool) -> std::io::Result<()> {
    fs::create_dir(dest)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if !(skip_backups && entry.file_name() == BACKUPS_DIR) {
                copy_dir(&path, &dest.join(entry.file_name()), false)?;
            }
        } else {
            fs::copy(&path, dest.join(entry.file_name()))?;
        }
    }
    Ok(())
}

pub fn rename(profile: &Path, name: &str) -> Result<PathBuf, String> {
    require_removable(profile)?;
    let dest = free_profile_path(server_dir(profile)?, name, Some(profile))?;
    fs::rename(profile, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

// Goes to the system trash: the profile's backups live inside the folder, so
// nothing would be left to undo a permanent delete with.
pub fn delete(profile: &Path) -> Result<(), String> {
    require_removable(profile)?;
    trash::delete(profile).map_err(|e| e.to_string())
}

// Adds an account or character to another profile. Entries already in there
// are left alone, replacing them is what copying settings is for.
pub fn add_entry(source: &Path, profile: &Path) -> Result<PathBuf, String> {
    let dest = free_entry_path(source, profile)?;
    fs::copy(source, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

// Like `add_entry`, but the entry leaves its current profile. Its backups
// stay behind, they belong to the profile they were made in.
pub fn move_entry(source: &Path, profile: &Path) -> Result<PathBuf, String> {
    let dest = free_entry_path(source, profile)?;
    fs::rename(source, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

fn free_entry_path(source: &Path, profile: &Path) -> Result<PathBuf, String> {
    parse_core_filename(source)?;
    let dest = profile.join(source.file_name().ok_or("Invalid filename")?);
    if dest.exists() {
        return Err("The profile already has settings for this entry".into());
    }
    Ok(dest)
}

// Puts a backup back where it was taken from, also when that file is gone.
// `safety_name` names a backup of the file being replaced, if there is one.
pub fn restore_original(backup: &BackupEntry, safety_name: Option<&str>) -> Result<(), String> {
    let dest = backup
        .original_path()
        .ok_or("Could not determine profile directory")?;
    if let Some(name) = safety_name
        && dest.exists()
    {
        auto_backup(&dest, name)?;
    }
    fs::copy(&backup.path, &dest).map_err(|e| e.to_string())?;
    if let Ok(file) = fs::File::options().write(true).open(&dest) {
        let _ = file.set_modified(std::time::SystemTime::now());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backups::remove_settings;

    struct TestServer(PathBuf);

    impl TestServer {
        fn new(test: &str) -> Self {
            let root = std::env::temp_dir().join(format!("eve-wrench-profiles-{test}"));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("settings_Default/backups")).unwrap();
            fs::write(root.join("settings_Default/core_char_42.dat"), b"char").unwrap();
            fs::write(root.join("settings_Default/prefs.ini"), b"prefs").unwrap();
            fs::write(root.join("settings_Default/backups/a_char_42_1.bak"), b"b").unwrap();
            Self(root)
        }

        fn default_profile(&self) -> PathBuf {
            self.0.join("settings_Default")
        }
    }

    impl Drop for TestServer {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn names_must_be_valid_and_unique() {
        let server = TestServer::new("names");
        for name in ["", "  ", "a/b", "..", "a:b", "dot.", "default", "DEFAULT"] {
            assert!(create(&server.0, name).is_err(), "accepted {name:?}");
        }
        assert!(create(&server.0, &"x".repeat(MAX_NAME_LENGTH + 1)).is_err());
        let path = create(&server.0, " PvP main ").unwrap();
        assert_eq!(path, server.0.join("settings_PvP main"));
    }

    #[test]
    fn duplicate_leaves_backups_behind() {
        let server = TestServer::new("duplicate");
        let copy = duplicate(&server.default_profile(), "Copy").unwrap();
        assert_eq!(fs::read(copy.join("core_char_42.dat")).unwrap(), b"char");
        assert_eq!(fs::read(copy.join("prefs.ini")).unwrap(), b"prefs");
        assert!(!copy.join("backups").exists());
    }

    #[test]
    fn rename_allows_changing_case_but_not_the_default_profile() {
        let server = TestServer::new("rename");
        let path = create(&server.0, "main").unwrap();
        let path = rename(&path, "Main").unwrap();
        assert!(path.is_dir());
        assert!(rename(&path, "default").is_err());
        assert!(rename(&server.default_profile(), "Other").is_err());
        assert!(delete(&server.default_profile()).is_err());
        assert!(server.default_profile().is_dir());
    }

    #[test]
    fn adding_an_entry_never_overwrites() {
        let server = TestServer::new("add");
        let other = create(&server.0, "Other").unwrap();
        let source = server.default_profile().join("core_char_42.dat");
        let added = add_entry(&source, &other).unwrap();
        fs::write(&added, b"changed").unwrap();
        assert!(add_entry(&source, &other).is_err());
        assert_eq!(fs::read(&added).unwrap(), b"changed");
    }

    #[test]
    fn moving_an_entry_never_overwrites() {
        let server = TestServer::new("move");
        let other = create(&server.0, "Other").unwrap();
        let source = server.default_profile().join("core_char_42.dat");
        let moved = move_entry(&source, &other).unwrap();
        assert!(!source.exists());
        assert_eq!(fs::read(&moved).unwrap(), b"char");

        fs::write(&source, b"new").unwrap();
        assert!(move_entry(&source, &other).is_err());
        assert_eq!(fs::read(&source).unwrap(), b"new");
        assert_eq!(fs::read(&moved).unwrap(), b"char");
    }

    #[test]
    fn a_removed_entry_can_be_restored() {
        let server = TestServer::new("restore");
        let file = server.default_profile().join("core_char_42.dat");
        let backup = remove_settings(file.to_str().unwrap(), "mesa_01").unwrap();
        assert!(!file.exists());
        assert_eq!(backup.profile_name(), Some("Default"));
        assert_eq!(backup.original_path().as_deref(), Some(file.as_path()));

        restore_original(&backup, Some("safety")).unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"char");

        let backups = || fs::read_dir(server.default_profile().join("backups")).unwrap();
        let before = backups().count();
        restore_original(&backup, Some("safety")).unwrap();
        assert_eq!(backups().count(), before + 1);
    }
}
