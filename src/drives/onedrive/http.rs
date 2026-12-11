use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use url::Url;

pub(crate) const GRAPH: &str = "https://graph.microsoft.com/v1.0";

pub(crate) enum GraphError {
    Unauthorized,
    ExpiredCursor,
    Message(String),
}

pub(crate) fn client() -> Result<Client, GraphError> {
    Client::builder()
        .timeout(Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| GraphError::Message("Não foi possível conectar ao OneDrive.".into()))
}

pub(crate) async fn get<T: DeserializeOwned>(
    http: &Client,
    token: &str,
    endpoint: &str,
) -> Result<T, GraphError> {
    let url = validated_endpoint(endpoint)?;
    for attempt in 0..3 {
        let response = http
            .get(url.clone())
            .bearer_auth(token)
            .send()
            .await
            .map_err(|_| {
                GraphError::Message(
                    "Não foi possível listar os arquivos. Verifique sua conexão e tente novamente."
                        .into(),
                )
            })?;
        let status = response.status();
        if status == StatusCode::UNAUTHORIZED {
            return Err(GraphError::Unauthorized);
        }
        if status == StatusCode::GONE {
            return Err(GraphError::ExpiredCursor);
        }
        if matches!(
            status,
            StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE
        ) {
            let delay = response
                .headers()
                .get("retry-after")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or(2_u64.pow(attempt));
            if attempt < 2 && delay <= 10 {
                tokio::time::sleep(Duration::from_secs(delay)).await;
                continue;
            }
            return Err(GraphError::Message(
                "O OneDrive está ocupado. Aguarde um pouco e clique em Atualizar.".into(),
            ));
        }
        if !status.is_success() {
            return Err(GraphError::Message(match status {
                StatusCode::FORBIDDEN => "A Microsoft não permitiu ler os arquivos. Reconecte a conta e autorize a leitura do OneDrive.",
                StatusCode::NOT_FOUND => "O OneDrive desta conta não está disponível. Acesse o OneDrive pelo navegador para verificar a conta.",
                _ => "Não foi possível listar os arquivos do OneDrive. Tente novamente.",
            }.into()));
        }
        return response.json().await.map_err(|_| invalid_response());
    }
    Err(invalid_response())
}

pub(crate) fn invalid_response() -> GraphError {
    GraphError::Message(
        "O OneDrive retornou uma listagem inválida. Tente atualizar novamente.".into(),
    )
}

fn validated_endpoint(endpoint: &str) -> Result<Url, GraphError> {
    let url = Url::parse(endpoint).map_err(|_| invalid_response())?;
    // Only send credentials to the Graph origin, including pagination URLs.
    if url.scheme() != "https"
        || url.host_str() != Some("graph.microsoft.com")
        || url.port_or_known_default() != Some(443)
        || !url.username().is_empty()
        || url.password().is_some()
        || !url.path().starts_with("/v1.0/")
        || url.fragment().is_some()
    {
        return Err(invalid_response());
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_never_sends_tokens_to_another_origin() {
        for endpoint in [
            "http://graph.microsoft.com/v1.0/me/drive",
            "https://graph.microsoft.com.evil.invalid/v1.0/me/drive",
            "https://evil.invalid/v1.0/me/drive",
            "https://graph.microsoft.com:444/v1.0/me/drive",
            "https://user:password@graph.microsoft.com/v1.0/me/drive",
            "https://graph.microsoft.com/beta/me/drive",
            "https://graph.microsoft.com/v1.0/me/drive#fragment",
        ] {
            assert!(validated_endpoint(endpoint).is_err());
        }
        assert!(
            validated_endpoint(
                "https://graph.microsoft.com/v1.0/me/drive/root/children?$skiptoken=opaque"
            )
            .is_ok()
        );
    }
}
