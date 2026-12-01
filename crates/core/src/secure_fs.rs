//! Owner-only files and directories for secrets (M-5).
//!
//! On Unix, new secret directories are created `0700` and secret files are
//! *created* `0600`, so a secret is never readable by other users, not even
//! between writing it and fixing its permissions.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

// ponytail: on Windows the files inherit the ACL of their directory, which is
// user-private under the default %APPDATA% profile. Add explicit ACLs if a
// custom path in a shared directory ever needs to hold secrets.

/// Create `dir` and any missing parents. Directories this call creates are
/// owner-only (`0700` on Unix); existing directories are left untouched, so a
/// custom path inside a shared directory keeps working.
pub fn create_private_dir(dir: &Path) -> io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir)
}

/// Atomically write `bytes` to `path` as an owner-only file (`0600` on Unix),
/// creating its parent directory with [`create_private_dir`] when missing.
pub fn write_private_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        create_private_dir(parent)?;
    }
    let tmp = tmp_path(path);
    // A temp file left by a crash may carry looser permissions; never reuse it.
    match std::fs::remove_file(&tmp) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_content_and_creates_missing_parents() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("a/b/secret.key");

        write_private_file(&path, b"one").unwrap();
        write_private_file(&path, b"two").unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), b"two");
        assert!(!tmp_path(&path).exists());
    }

    #[cfg(unix)]
    #[test]
    fn file_is_0600_new_dirs_are_0700_and_stale_tmp_is_not_reused() {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;

        let dir = tempfile::TempDir::new().unwrap();
        let secret_dir = dir.path().join("config");
        let path = secret_dir.join("secret.key");
        create_private_dir(&secret_dir).unwrap();
        std::fs::write(tmp_path(&path), b"stale").unwrap();
        std::fs::set_permissions(tmp_path(&path), std::fs::Permissions::from_mode(0o644)).unwrap();

        write_private_file(&path, b"secret").unwrap();

        assert_eq!(mode(&secret_dir), 0o700);
        assert_eq!(mode(&path), 0o600);
        assert_eq!(std::fs::read(&path).unwrap(), b"secret");
    }
}
