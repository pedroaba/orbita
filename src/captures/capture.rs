//! Adaptador de captura nativa baseado no RSX. Consulte LICENSE-RSX.

use std::{
    fs::{self, File, OpenOptions},
    os::unix::{
        fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
        io::AsRawFd,
    },
    path::{Path, PathBuf},
    process::Command,
};

pub(super) struct Storage {
    pub(super) root: PathBuf,
    _lock: File,
}

impl Storage {
    pub(super) fn open() -> Result<Self, String> {
        // A private root plus an advisory lock prevents one instance deleting
        // another instance's captures. Never follow a substituted root symlink.
        let uid = unsafe { libc::getuid() };
        let root = std::env::temp_dir().join(format!("com.pedroaba.orbita.rsx-{uid}"));
        Self::open_at(root)
    }

    fn open_at(root: PathBuf) -> Result<Self, String> {
        let uid = unsafe { libc::getuid() };
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        match builder.create(&root) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("Não foi possível criar a pasta temporária: {e}")),
        }
        let metadata = fs::symlink_metadata(&root).map_err(|e| e.to_string())?;
        if !metadata.is_dir() || metadata.uid() != uid || metadata.mode() & 0o077 != 0 {
            return Err(
                "A pasta temporária do RSX não é privada ou tem proprietário incorreto.".into(),
            );
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(root.join("instance.lock"))
            .map_err(|e| e.to_string())?;
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err("Outra instância do Órbita já está usando o RSX. Use o outro ícone do RSX na barra de menus.".into());
        }
        for entry in fs::read_dir(&root).map_err(|e| e.to_string())?.flatten() {
            if entry.file_name().to_string_lossy().starts_with("session-")
                && entry.file_type().is_ok_and(|t| t.is_dir())
            {
                fs::remove_dir_all(entry.path())
                    .map_err(|e| format!("Falha ao limpar captura temporária anterior: {e}"))?;
            }
        }
        Ok(Self { root, _lock: lock })
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum CaptureMode {
    Screen,
    Region,
    Window,
}

pub(super) fn run(mode: CaptureMode, root: &Path) -> Result<Option<Vec<u8>>, String> {
    let directory = tempfile::Builder::new()
        .prefix("session-")
        .tempdir_in(root)
        .map_err(|error| format!("Não foi possível preparar a captura: {error}"))?;
    let path = directory.path().join("capture.png");
    let mut command = Command::new("/usr/sbin/screencapture");
    command.args(["-t", "png"]);
    match mode {
        CaptureMode::Screen => command.arg("-m"),
        CaptureMode::Region => command.arg("-i"),
        CaptureMode::Window => command.args(["-i", "-w"]),
    };
    let output = command
        .arg(&path)
        .output()
        .map_err(|error| error.to_string())?;
    if let Ok(bytes) = std::fs::read(&path)
        && bytes.starts_with(b"\x89PNG\r\n\x1a\n")
    {
        return Ok(Some(bytes));
    }

    let error = String::from_utf8_lossy(&output.stderr);
    let error = error.trim();
    if !matches!(mode, CaptureMode::Screen)
        && (error.is_empty()
            || error == "screencapture: no image captured"
            || error.to_ascii_lowercase().contains("cancel"))
    {
        return Ok(None);
    }
    Err(format!("O macOS não conseguiu capturar a tela. {error}"))
}

#[cfg(test)]
mod tests {
    use super::Storage;

    #[test]
    fn capture_storage_can_retry_after_the_other_instance_exits() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("captures");
        let owner = Storage::open_at(root.clone()).unwrap();
        assert!(Storage::open_at(root.clone()).is_err());
        drop(owner);
        assert!(Storage::open_at(root).is_ok());
    }
}
