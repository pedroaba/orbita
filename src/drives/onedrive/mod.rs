//! Microsoft public-client authentication and read-only Graph access.
mod credentials;
mod http;
mod identity;
mod loopback;
mod microsoft;
mod oauth;
mod preview;
mod session;

use serde::Deserialize;
use session::Session;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use tokio::sync::{Mutex, watch};

const LOGIN_ERROR: &str = "A Microsoft não concluiu o login. Tente novamente.";
const TIMEOUT_ERROR: &str = "O tempo para concluir o login expirou. Tente novamente.";

#[derive(Clone, Deserialize)]
pub(super) struct RemoteItem {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub size: u64,
    pub folder: Option<serde_json::Value>,
    #[serde(rename = "lastModifiedDateTime", default)]
    pub modified: String,
    #[serde(rename = "webUrl")]
    pub web_url: Option<String>,
}
#[derive(Clone, Deserialize)]
pub(super) struct Page {
    pub value: Vec<RemoteItem>,
    #[serde(rename = "@odata.nextLink")]
    pub next: Option<String>,
}
#[derive(Deserialize)]
struct Drive {
    id: String,
}

pub(super) enum Request {
    Restore,
    Connect(async_channel::Sender<String>),
    Disconnect,
    List {
        parent: Option<String>,
        next: Option<String>,
    },
}
pub(super) enum Reply {
    Account(Option<String>),
    Page(Page),
}
pub(super) struct Failure {
    pub message: String,
    pub reconnect: bool,
}
impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self {
            message,
            reconnect: false,
        }
    }
}
#[derive(Default)]
struct State {
    restored: bool,
    session: Option<Session>,
    drive: Option<String>,
}
pub(super) struct Service {
    runtime: tokio::runtime::Handle,
    state: Mutex<State>,
    preview_slots: tokio::sync::Semaphore,
    generation: AtomicU64,
    cancellation: watch::Sender<u64>,
}
pub(super) struct CloudService {
    pub service: Arc<Service>,
    runtime: Option<tokio::runtime::Runtime>,
}
impl Drop for CloudService {
    fn drop(&mut self) {
        self.service.cancel_login();
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}
impl gpui_kit::Global for CloudService {}

impl Service {
    pub fn start() -> Result<CloudService, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|_| "Não foi possível iniciar a conexão com o OneDrive.")?;
        let (cancellation, _) = watch::channel(0);
        let service = Arc::new(Self {
            runtime: runtime.handle().clone(),
            state: Mutex::new(State::default()),
            preview_slots: tokio::sync::Semaphore::new(4),
            generation: AtomicU64::new(0),
            cancellation,
        });
        Ok(CloudService {
            service,
            runtime: Some(runtime),
        })
    }
    pub fn cancel_login(&self) {
        let revision = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        self.cancellation.send_replace(revision);
    }
    pub fn request(
        self: &Arc<Self>,
        request: Request,
    ) -> async_channel::Receiver<Result<Reply, Failure>> {
        let (sender, receiver) = async_channel::bounded(1);
        let service = self.clone();
        let revision = self.generation.load(Ordering::SeqCst);
        let mut cancellation = self.cancellation.subscribe();
        self.runtime.spawn(async move {
            let result = service.execute(request, revision, &mut cancellation).await;
            let _ = sender.send(result).await;
        });
        receiver
    }
    async fn execute(
        &self,
        request: Request,
        revision: u64,
        cancellation: &mut watch::Receiver<u64>,
    ) -> Result<Reply, Failure> {
        if !cfg!(any(target_os = "macos", target_os = "linux")) {
            return Err(
                "A conexão com o OneDrive está disponível no macOS e Linux nesta versão."
                    .to_owned()
                    .into(),
            );
        }
        let mut state = self.state.lock().await;
        match request {
            Request::Restore => {
                if !state.restored {
                    state.session = credentials::load().await?.map(Session::restored);
                    state.restored = true;
                }
                Ok(Reply::Account(
                    state
                        .session
                        .as_ref()
                        .map(|s| s.credential.account_name.clone()),
                ))
            }
            Request::Connect(browser) => {
                if revision != self.generation.load(Ordering::SeqCst) {
                    return Err("Login cancelado.".to_owned().into());
                }
                if state.session.is_none() {
                    let connected = tokio::select! {
                        biased;
                        _ = cancellation.changed() => return Err("Login cancelado.".to_owned().into()),
                        result = oauth::sign_in(|url| browser.try_send(url).is_ok()) => result?,
                    };
                    credentials::save(connected.credential.clone()).await?;
                    if revision != self.generation.load(Ordering::SeqCst) {
                        credentials::remove().await?;
                        return Err("Login cancelado.".to_owned().into());
                    }
                    state.session = Some(connected);
                    state.restored = true;
                }
                Ok(Reply::Account(
                    state
                        .session
                        .as_ref()
                        .map(|s| s.credential.account_name.clone()),
                ))
            }
            Request::Disconnect => {
                credentials::remove().await?;
                state.session = None;
                state.drive = None;
                state.restored = true;
                Ok(Reply::Account(None))
            }
            Request::List { parent, next } => {
                let client = http::client().map_err(graph_failure)?;
                let token = Self::token(&mut state, false).await?;
                if state.drive.is_none() {
                    let endpoint = format!("{}/me/drive?$select=id", http::GRAPH);
                    let drive: Drive = Self::get(&mut state, &client, &token, &endpoint).await?;
                    state.drive = Some(drive.id);
                }
                let endpoint = if let Some(next) = next {
                    next
                } else {
                    let mut endpoint =
                        url::Url::parse(http::GRAPH).map_err(|_| LOGIN_ERROR.to_owned())?;
                    let drive = state.drive.as_deref().ok_or(LOGIN_ERROR.to_owned())?;
                    {
                        let mut path = endpoint
                            .path_segments_mut()
                            .map_err(|_| LOGIN_ERROR.to_owned())?;
                        path.extend(["drives", drive]);
                        if let Some(parent) = &parent {
                            path.extend(["items", parent]);
                        } else {
                            path.push("root");
                        }
                        path.push("children");
                    }
                    endpoint
                        .query_pairs_mut()
                        .append_pair("$top", "200")
                        .append_pair("$select", "id,name,size,folder,lastModifiedDateTime,webUrl");
                    endpoint.into()
                };
                // Discovering the drive may have refreshed the token.
                let token = Self::token(&mut state, false).await?;
                let page: Page = Self::get(&mut state, &client, &token, &endpoint).await?;
                Ok(Reply::Page(page))
            }
        }
    }
    async fn token(state: &mut State, force: bool) -> Result<String, Failure> {
        let Some(session) = state.session.as_mut() else {
            return Err(Failure {
                message: session::RECONNECT_ERROR.into(),
                reconnect: true,
            });
        };
        match session.token(force).await {
            Ok(token) => Ok(token),
            Err(microsoft::RefreshError::Other(message)) => Err(message.into()),
            Err(microsoft::RefreshError::Reconnect) => {
                // Clear memory even if the keychain is temporarily unavailable.
                state.session = None;
                state.drive = None;
                let message = match credentials::remove().await {
                    Ok(()) => session::RECONNECT_ERROR.to_owned(),
                    Err(error) => format!("{} {error}", session::RECONNECT_ERROR),
                };
                Err(Failure {
                    message,
                    reconnect: true,
                })
            }
        }
    }
    async fn get<T: serde::de::DeserializeOwned>(
        state: &mut State,
        client: &reqwest::Client,
        token: &str,
        endpoint: &str,
    ) -> Result<T, Failure> {
        match http::get(client, token, endpoint).await {
            Err(http::GraphError::Unauthorized) => {
                let token = Self::token(state, true).await?;
                match http::get(client, &token, endpoint).await {
                    Err(http::GraphError::Unauthorized) => {
                        state.session = None;
                        state.drive = None;
                        let _ = credentials::remove().await;
                        Err(Failure {
                            message: session::RECONNECT_ERROR.into(),
                            reconnect: true,
                        })
                    }
                    result => result.map_err(graph_failure),
                }
            }
            result => result.map_err(graph_failure),
        }
    }
}
fn graph_failure(error: http::GraphError) -> Failure {
    match error {
        http::GraphError::Message(message) => message.into(),
        http::GraphError::ExpiredCursor => {
            "Esta página expirou. Clique em Atualizar para carregar a pasta novamente."
                .to_owned()
                .into()
        }
        http::GraphError::Unauthorized => Failure {
            message: session::RECONNECT_ERROR.into(),
            reconnect: true,
        },
    }
}
