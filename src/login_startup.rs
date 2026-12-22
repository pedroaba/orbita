#[cfg(not(any(target_os = "macos", target_os = "linux")))]
use std::io;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoginStatus {
    Disabled,
    Enabled,
    RequiresApproval,
}

pub(crate) fn is_supported() -> bool {
    cfg!(any(target_os = "macos", target_os = "linux"))
}

#[cfg(target_os = "macos")]
mod macos {
    use std::{
        env, fs,
        io::{self, ErrorKind, Write},
        path::{Path, PathBuf},
    };

    use objc2::{
        msg_send,
        rc::Retained,
        runtime::{AnyClass, AnyObject},
    };
    use objc2_foundation::{NSError, NSString, NSURL};

    use super::LoginStatus;

    const LABEL: &str = "com.pedroaba.orbita.login";

    #[link(name = "ServiceManagement", kind = "framework")]
    unsafe extern "C" {}

    // Valores de SMAppServiceStatus (NSInteger no SDK do macOS).
    const NOT_REGISTERED: isize = 0;
    const ENABLED: isize = 1;
    const REQUIRES_APPROVAL: isize = 2;
    const NOT_FOUND: isize = 3;

    fn agent_path() -> io::Result<PathBuf> {
        let home = env::home_dir()
            .ok_or_else(|| io::Error::new(ErrorKind::NotFound, "diretório pessoal indisponível"))?;
        Ok(home
            .join("Library/LaunchAgents")
            .join(format!("{LABEL}.plist")))
    }

    fn main_app_service(executable: &Path) -> Option<Retained<AnyObject>> {
        let macos = executable.parent()?;
        let contents = macos.parent()?;
        let bundle = contents.parent()?;
        if macos.ends_with("MacOS")
            && contents.ends_with("Contents")
            && bundle
                .extension()
                .is_some_and(|extension| extension == "app")
            && contents.join("Info.plist").is_file()
        {
            let class = AnyClass::get(c"SMAppService")?;
            // O seletor pertence a SMAppService, que existe a partir do macOS 13.
            Some(unsafe { msg_send![class, mainAppService] })
        } else {
            None
        }
    }

    pub(crate) fn status() -> io::Result<LoginStatus> {
        let executable = env::current_exe()?;
        if let Some(service) = main_app_service(&executable) {
            match native_status(&service)? {
                LoginStatus::Disabled => {}
                status => return Ok(status),
            }
        }
        legacy_status(&agent_path()?)
    }

    fn native_status(service: &AnyObject) -> io::Result<LoginStatus> {
        // O objeto foi criado por +[SMAppService mainAppService].
        let status: isize = unsafe { msg_send![service, status] };
        match status {
            ENABLED => Ok(LoginStatus::Enabled),
            REQUIRES_APPROVAL => Ok(LoginStatus::RequiresApproval),
            NOT_REGISTERED | NOT_FOUND => Ok(LoginStatus::Disabled),
            status => Err(io::Error::other(format!(
                "estado de início de sessão desconhecido: {status:?}"
            ))),
        }
    }

    fn legacy_status(path: &Path) -> io::Result<LoginStatus> {
        if !path.try_exists()? {
            return Ok(LoginStatus::Disabled);
        }
        if let Some(class) = AnyClass::get(c"SMAppService") {
            let path = path.to_str().ok_or_else(|| {
                io::Error::new(ErrorKind::InvalidData, "caminho do LaunchAgent inválido")
            })?;
            let url = NSURL::fileURLWithPath(&NSString::from_str(path));
            // A URL identifica o plist legado do usuário, e a classe existe neste sistema.
            let status: isize = unsafe { msg_send![class, statusForLegacyURL: &*url] };
            if status == REQUIRES_APPROVAL {
                return Ok(LoginStatus::RequiresApproval);
            }
        }
        Ok(LoginStatus::Enabled)
    }

    pub(crate) fn set_enabled(enabled: bool) -> io::Result<LoginStatus> {
        let path = agent_path()?;
        let executable = env::current_exe()?;
        if let Some(service) = main_app_service(&executable) {
            let previous = native_status(&service)?;
            if enabled {
                let status = if previous == LoginStatus::Disabled {
                    // O serviço representa o aplicativo atual. Releia o estado mesmo se
                    // o registro pedir aprovação do usuário.
                    let result: Result<(), Retained<NSError>> =
                        unsafe { msg_send![&*service, registerAndReturnError: _] };
                    let status = native_status(&service)?;
                    if status == LoginStatus::Disabled {
                        result.map_err(|error| io::Error::other(error.to_string()))?;
                        return Err(io::Error::other("o macOS não registrou o item de início"));
                    }
                    status
                } else {
                    previous
                };
                if let Err(error) = uninstall(&path) {
                    if previous == LoginStatus::Disabled {
                        // Preserve a configuração anterior se o agente legado não puder ser removido.
                        let _ = unregister(&service);
                    }
                    return Err(error);
                }
                return Ok(status);
            }
            if previous != LoginStatus::Disabled {
                // Desregistrar o app principal só impede futuras aberturas.
                unregister(&service)?;
            }
        } else if enabled {
            install(&path, &executable)?;
            return legacy_status(&path);
        }
        uninstall(&path)?;
        Ok(LoginStatus::Disabled)
    }

    fn unregister(service: &AnyObject) -> io::Result<()> {
        // O seletor do serviço retorna BOOL e preenche NSError em caso de falha.
        let result: Result<(), Retained<NSError>> =
            unsafe { msg_send![service, unregisterAndReturnError: _] };
        result.map_err(|error| io::Error::other(error.to_string()))
    }

    fn install(path: &Path, executable: &Path) -> io::Result<()> {
        let executable = executable.to_str().ok_or_else(|| {
            io::Error::new(ErrorKind::InvalidData, "caminho do executável inválido")
        })?;
        let executable = executable
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('\r', "&#13;");
        let directory = path.parent().expect("o LaunchAgent tem um diretório pai");
        fs::create_dir_all(directory)?;
        let mut file = tempfile::NamedTempFile::with_suffix_in(".tmp", directory)?;
        write!(
            file,
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{LABEL}</string>
  <key>ProgramArguments</key>
  <array><string>{executable}</string></array>
  <key>RunAtLoad</key>
  <true/>
  <key>LimitLoadToSessionType</key>
  <string>Aqua</string>
</dict>
</plist>
"#
        )?;
        // O launchd lê o agente no próximo login. Carregá-lo aqui abriria outra janela.
        file.persist(path).map_err(|error| error.error)?;
        Ok(())
    }

    fn uninstall(path: &Path) -> io::Result<()> {
        // O agente só executa no carregamento da sessão, então não é preciso encerrar o app.
        match fs::remove_file(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::process::Command;

        #[test]
        fn installs_and_removes_a_valid_login_agent() {
            let home = tempfile::tempdir().unwrap();
            let path = home.path().join("Library/LaunchAgents/orbita.plist");
            let executable = "/Applications/Órbita & Teste <local>/Contents/MacOS/orbita";

            install(&path, Path::new(executable)).unwrap();
            let result = Command::new("/usr/bin/plutil")
                .args(["-extract", "ProgramArguments.0", "raw", "-o", "-"])
                .arg(&path)
                .output()
                .unwrap();
            assert!(result.status.success());
            assert_eq!(
                String::from_utf8(result.stdout).unwrap().trim_end(),
                executable
            );

            uninstall(&path).unwrap();
            uninstall(&path).unwrap();
            assert!(!path.exists());
        }
    }
}

#[cfg(target_os = "macos")]
pub(crate) use macos::{set_enabled, status};

#[cfg(target_os = "linux")]
mod linux {
    use std::{
        fs,
        io::{self, Write},
        path::{Path, PathBuf},
    };

    use super::LoginStatus;

    fn entry_path() -> io::Result<PathBuf> {
        let directory = dirs::config_dir().ok_or(io::ErrorKind::NotFound)?;
        Ok(directory.join("autostart/com.pedroaba.orbita.desktop"))
    }

    pub(crate) fn status() -> io::Result<LoginStatus> {
        match fs::read_to_string(entry_path()?) {
            Ok(contents) if contents.lines().any(|line| line.trim() == "Hidden=true") => {
                Ok(LoginStatus::Disabled)
            }
            Ok(_) => Ok(LoginStatus::Enabled),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(LoginStatus::Disabled),
            Err(error) => Err(error),
        }
    }

    fn desktop_entry(executable: &Path) -> io::Result<String> {
        let executable = executable.to_str().ok_or(io::ErrorKind::InvalidData)?;
        if executable.contains(['\n', '\r', '\0']) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // Exec field codes are expanded even within quoted arguments. Backslashes
        // pass through both desktop-entry string escaping and Exec quoting.
        let executable = executable
            .replace('\\', "\\\\\\\\")
            .replace('"', "\\\\\"")
            .replace('`', "\\\\`")
            .replace('$', "\\\\$")
            .replace('%', "%%");
        Ok(format!(
            "[Desktop Entry]\nType=Application\nName=Órbita\nExec=\"{executable}\"\nTerminal=false\n"
        ))
    }

    pub(crate) fn set_enabled(enabled: bool) -> io::Result<LoginStatus> {
        let path = entry_path()?;
        if enabled {
            let directory = path.parent().ok_or(io::ErrorKind::NotFound)?;
            fs::create_dir_all(directory)?;
            let mut file = tempfile::NamedTempFile::new_in(directory)?;
            file.write_all(desktop_entry(&std::env::current_exe()?)?.as_bytes())?;
            file.persist(&path)?;
        } else {
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        status()
    }
}

#[cfg(target_os = "linux")]
pub(crate) use linux::{set_enabled, status};

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(crate) fn status() -> io::Result<LoginStatus> {
    Ok(LoginStatus::Disabled)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(crate) fn set_enabled(_: bool) -> io::Result<LoginStatus> {
    Err(io::ErrorKind::Unsupported.into())
}
