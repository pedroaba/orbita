#[cfg(any(target_os = "macos", target_os = "linux"))]
use keyring::{Entry, Error};
use serde::{Deserialize, Serialize};

#[cfg(any(target_os = "macos", target_os = "linux"))]
use super::microsoft;

const STORAGE_ERROR: &str = "Não foi possível acessar o cofre de credenciais do sistema. Verifique se ele está desbloqueado e tente novamente.";

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Credential {
    pub account_name: String,
    pub refresh_token: String,
    #[serde(default)]
    pub drive_id: Option<String>,
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn entry() -> Result<Entry, String> {
    Entry::new("com.pedroaba.orbita.onedrive", &microsoft::client_id()?)
        .map_err(|_| STORAGE_ERROR.into())
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) async fn load() -> Result<Option<Credential>, String> {
    tokio::task::spawn_blocking(|| match entry()?.get_secret() {
        Ok(value) => serde_json::from_slice::<Credential>(&value)
            .map(Some)
            .map_err(|_| {
                "A conexão salva está inválida. Conecte a conta novamente para substituir a credencial salva.".into()
            }),
        Err(Error::NoEntry) => Ok(None),
        Err(_) => Err(STORAGE_ERROR.into()),
    })
    .await
    .map_err(|_| STORAGE_ERROR)?
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) async fn save(credential: Credential) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let value = serde_json::to_vec(&credential).map_err(|_| STORAGE_ERROR)?;
        entry()?
            .set_secret(&value)
            .map_err(|_| STORAGE_ERROR.into())
    })
    .await
    .map_err(|_| STORAGE_ERROR)?
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) async fn remove() -> Result<(), String> {
    tokio::task::spawn_blocking(|| match entry()?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(_) => Err(STORAGE_ERROR.into()),
    })
    .await
    .map_err(|_| STORAGE_ERROR)?
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) async fn load() -> Result<Option<Credential>, String> {
    Err(STORAGE_ERROR.into())
}
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) async fn save(_: Credential) -> Result<(), String> {
    Err(STORAGE_ERROR.into())
}
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) async fn remove() -> Result<(), String> {
    Err(STORAGE_ERROR.into())
}
