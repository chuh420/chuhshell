use std::{
    io,
    path::{Path, PathBuf},
};

pub fn folder() -> PathBuf {
    config::paths().state_file("style")
}

fn data_home() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| config::paths().home.join(".local/share"))
}

fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, contents)?;
    std::fs::rename(&temporary, path)
}

pub fn write_into(dir: &Path, files: &[(&str, String)]) -> io::Result<bool> {
    std::fs::create_dir_all(dir)?;
    let mut changed = false;
    for (name, text) in files {
        let path = dir.join(name);
        if std::fs::read(&path).is_ok_and(|old| old == text.as_bytes()) {
            continue;
        }
        write_atomic(&path, text.as_bytes())?;
        changed = true;
    }
    Ok(changed)
}

pub fn write(files: &[(&str, String)]) -> io::Result<bool> {
    write_into(&folder(), files)
}

pub fn install_font(name: &str, bytes: &[u8]) -> io::Result<bool> {
    let dir = data_home().join("fonts").join(config::app());
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(name);
    if std::fs::read(&path).is_ok_and(|old| old == bytes) {
        return Ok(false);
    }
    write_atomic(&path, bytes)?;
    if crate::programs::exists("fc-cache") {
        let status = std::process::Command::new("fc-cache")
            .arg("-f")
            .arg(&dir)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if let Err(err) = status {
            log::warn!("fc-cache: {err}");
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_reports_changes_only() {
        let dir = std::env::temp_dir().join(format!("chuhshell-style-{}", std::process::id()));
        let files = [("a.lua", "return {}\n".to_string())];
        assert!(matches!(write_into(&dir, &files), Ok(true)));
        assert!(matches!(write_into(&dir, &files), Ok(false)));
        let other = [("a.lua", "return { rounding = 0 }\n".to_string())];
        assert!(matches!(write_into(&dir, &other), Ok(true)));
        assert_eq!(
            std::fs::read_to_string(dir.join("a.lua")).ok().as_deref(),
            Some("return { rounding = 0 }\n")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
