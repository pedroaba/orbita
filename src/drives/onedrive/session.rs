use std::time::{Duration, Instant};

use super::{
    credentials::{self, Credential},
    microsoft,
};

pub(super) const RECONNECT_ERROR: &str = "A conexão com a Microsoft expirou ou foi revogada. Conecte a conta novamente em Configurações.";

pub(super) struct Session {
    pub credential: Credential,
    access_token: Option<String>,
    expires_at: Instant,
}

impl Session {
    pub fn restored(credential: Credential) -> Self {
        Self {
            credential,
            access_token: None,
            expires_at: Instant::now(),
        }
    }

    pub fn authenticated(credential: Credential, access_token: String, expires_in: u64) -> Self {
        Self {
            credential,
            access_token: Some(access_token),
            expires_at: Instant::now()
                + Duration::from_secs(expires_in.min(86_400).saturating_sub(60)),
        }
    }

    pub async fn token(&mut self, force_refresh: bool) -> Result<String, microsoft::RefreshError> {
        if !force_refresh
            && Instant::now() < self.expires_at
            && let Some(token) = &self.access_token
        {
            return Ok(token.clone());
        }
        let refreshed = microsoft::refresh(&self.credential).await?;
        credentials::save(refreshed.credential.clone())
            .await
            .map_err(microsoft::RefreshError::Other)?;
        *self = refreshed;
        self.access_token
            .clone()
            .ok_or(microsoft::RefreshError::Reconnect)
    }
}
