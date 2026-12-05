use std::fs;
use std::path::Path;

pub fn resolve(in_main: bool, in_legacy: bool, from_source: bool) -> bool {
    if in_main == in_legacy {
        from_source
    } else {
        in_legacy
    }
}

fn is_desktop_ini(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("desktop.ini"))
}

pub fn remove_if_empty(legacy_dir: &Path) {
    let Ok(read_dir) = fs::read_dir(legacy_dir) else { return };
    let items: Vec<_> = read_dir.filter_map(Result::ok).map(|i| i.path()).collect();
    if !items.iter().all(|p| p.is_file() && is_desktop_ini(p)) {
        return;
    }
    for p in &items {
        let _ = fs::remove_file(p);
    }
    let _ = fs::remove_dir(legacy_dir);
}

pub fn move_out(
    legacy_dir: &Path,
    dir: &Path,
    mut prepare: impl FnMut(&str) -> bool,
    mut revert: impl FnMut(&str),
) -> usize {
    let Ok(read_dir) = fs::read_dir(legacy_dir) else { return 0 };
    let mut moved = 0;
    for item in read_dir.filter_map(Result::ok) {
        let path = item.path();
        if !path.is_file() || is_desktop_ini(&path) {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_string) else { continue };
        let target = dir.join(&name);
        if target.exists() || !prepare(&name) {
            continue;
        }
        if fs::rename(&path, &target).is_ok() {
            moved += 1;
        } else {
            revert(&name);
        }
    }
    remove_if_empty(legacy_dir);
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("zstartup-legacy-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Disabled")).unwrap();
        dir
    }

    #[test]
    fn moves_files_back_and_removes_empty_folder() {
        let dir = scratch("move");
        fs::write(dir.join("Disabled").join("AnyDesk.lnk"), b"x").unwrap();
        let mut prepared = Vec::new();
        let moved = move_out(
            &dir.join("Disabled"),
            &dir,
            |n| {
                prepared.push(n.to_string());
                true
            },
            |_| panic!("nothing to revert"),
        );
        assert_eq!(moved, 1);
        assert_eq!(prepared, vec!["AnyDesk.lnk".to_string()]);
        assert!(dir.join("AnyDesk.lnk").is_file());
        assert!(!dir.join("Disabled").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn keeps_file_when_name_is_taken() {
        let dir = scratch("taken");
        fs::write(dir.join("Disabled").join("A.lnk"), b"old").unwrap();
        fs::write(dir.join("A.lnk"), b"new").unwrap();
        let moved = move_out(&dir.join("Disabled"), &dir, |_| true, |_| {});
        assert_eq!(moved, 0);
        assert_eq!(fs::read(dir.join("A.lnk")).unwrap(), b"new");
        assert!(dir.join("Disabled").join("A.lnk").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn keeps_file_when_prepare_fails() {
        let dir = scratch("prep");
        fs::write(dir.join("Disabled").join("A.lnk"), b"x").unwrap();
        let moved = move_out(&dir.join("Disabled"), &dir, |_| false, |_| {});
        assert_eq!(moved, 0);
        assert!(dir.join("Disabled").join("A.lnk").is_file());
        assert!(!dir.join("A.lnk").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reverts_when_move_fails() {
        let dir = scratch("revert");
        fs::write(dir.join("Disabled").join("A.lnk"), b"x").unwrap();
        let mut reverted = Vec::new();
        let moved = move_out(
            &dir.join("Disabled"),
            &dir.join("missing"),
            |_| true,
            |n| reverted.push(n.to_string()),
        );
        assert_eq!(moved, 0);
        assert_eq!(reverted, vec!["A.lnk".to_string()]);
        assert!(dir.join("Disabled").join("A.lnk").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn removes_folder_left_with_only_desktop_ini() {
        let dir = scratch("ini");
        fs::write(dir.join("Disabled").join("desktop.ini"), b"[.ShellClassInfo]").unwrap();
        fs::write(dir.join("Disabled").join("A.lnk"), b"x").unwrap();
        let moved = move_out(&dir.join("Disabled"), &dir, |_| true, |_| {});
        assert_eq!(moved, 1);
        assert!(!dir.join("Disabled").exists());
        assert!(!dir.join("desktop.ini").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn keeps_folder_with_other_content() {
        let dir = scratch("other");
        fs::write(dir.join("Disabled").join("desktop.ini"), b"").unwrap();
        fs::create_dir_all(dir.join("Disabled").join("Sub")).unwrap();
        remove_if_empty(&dir.join("Disabled"));
        assert!(dir.join("Disabled").join("desktop.ini").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_folder_is_fine() {
        let dir = scratch("none");
        let _ = fs::remove_dir_all(dir.join("Disabled"));
        assert_eq!(move_out(&dir.join("Disabled"), &dir, |_| true, |_| {}), 0);
        remove_if_empty(&dir.join("Disabled"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_trusts_disk_over_stale_source() {
        assert!(resolve(false, true, false));
        assert!(!resolve(true, false, true));
        assert!(resolve(true, true, true));
        assert!(!resolve(true, true, false));
        assert!(resolve(false, false, true));
        assert!(!resolve(false, false, false));
    }
}
