use std::fs;
use std::path::{Path, PathBuf};

use crate::marshal::unix_now;
use crate::model::{BackupEntry, SettingsKind};
use crate::scan::{parse_backup_file, parse_core_filename};

pub(crate) fn kind_str(kind: SettingsKind) -> &'static str {
    match kind {
        SettingsKind::User => "user",
        SettingsKind::Char => "char",
    }
}

// Copies a settings file into its profile's backups folder using the shared
// "{name}_{kind}_{id}_{timestamp}.bak" naming scheme, so every backup shows
// up in the app's backup list.
pub(crate) fn auto_backup(path: &Path, name: &str) -> Result<PathBuf, String> {
    let (kind, id) = parse_core_filename(path)?;
    let backup_dir = path
        .parent()
        .ok_or("Could not determine profile directory")?
        .join("backups");
    fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;

    let dest = backup_dir.join(format!(
        "{}_{}_{}_{}.bak",
        name,
        kind_str(kind),
        id,
        unix_now()
    ));
    fs::copy(path, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

pub fn create_backup(source: &Path, name: &str) -> Result<BackupEntry, String> {
    if !source.exists() {
        return Err("Source file does not exist".into());
    }
    let dest = auto_backup(source, name)?;
    parse_backup_file(&dest).ok_or_else(|| "Backup name could not be parsed".into())
}

// Missing files are skipped rather than failing the whole batch.
pub fn delete_backups(paths: &[String]) -> usize {
    paths
        .iter()
        .map(Path::new)
        .filter(|p| p.exists() && fs::remove_file(p).is_ok())
        .count()
}

// Deletes a settings file after saving the standard backup of it, so the
// removal can be undone from the backups list. This is how an account or
// character leaves a profile it does not belong to.
pub fn remove_settings(path: &str, name: &str) -> Result<BackupEntry, String> {
    let source = Path::new(path);
    let entry = create_backup(source, name)?;
    fs::remove_file(source).map_err(|e| e.to_string())?;
    Ok(entry)
}

// Whole-file copy, used for restoring and applying backups.
pub fn copy_settings(source: &Path, targets: &[String]) -> Result<usize, String> {
    if !source.exists() {
        return Err("Source file not found".into());
    }

    let now = fs::FileTimes::new().set_modified(std::time::SystemTime::now());
    Ok(targets
        .iter()
        .map(Path::new)
        .filter(|dest| *dest != source)
        .filter(|dest| {
            let copied = fs::copy(source, dest).is_ok();
            if copied {
                let _ = fs::set_times(dest, now);
            }
            copied
        })
        .count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removal_keeps_a_restorable_backup() {
        let root = std::env::temp_dir().join("eve-wrench-backup-remove-test");
        let _ = fs::remove_dir_all(&root);
        let profile = root.join("settings_Default");
        fs::create_dir_all(&profile).unwrap();
        let file = profile.join("core_char_42.dat");
        fs::write(&file, b"settings").unwrap();

        let entry = remove_settings(file.to_str().unwrap(), "mesa-01").unwrap();

        assert!(!file.exists());
        let backup = Path::new(&entry.path);
        assert!(backup.parent().unwrap().ends_with("backups"));
        assert!(backup.exists());
        assert_eq!(entry.name, "mesa-01");
        assert_eq!(entry.kind, SettingsKind::Char);
        assert_eq!(entry.original_id, "42");

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn removal_of_missing_file_fails() {
        let missing = std::env::temp_dir().join("eve-wrench-missing.dat");
        let _ = fs::remove_file(&missing);
        assert!(remove_settings(missing.to_str().unwrap(), "x").is_err());
    }
}
