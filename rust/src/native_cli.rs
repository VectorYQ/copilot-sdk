//! Repository-private construction for the native CLI, not a published SDK mode.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};

use parking_lot::Mutex;
use serde_json::Value;
use tokio::sync::mpsc;

pub use crate::ffi::resolve_library_path;
use crate::generated::api_types::{
    SecretFilterFormat, SecretsFilterRequest, SecretsFilterResult, rpc_methods,
};
use crate::{Client, ClientOptions, Error, ErrorKind, RuntimeConnection};

/// A runtime notification from the CLI's existing SDK connection.
pub struct Notification {
    /// The exact wire method.
    pub method: String,
    /// The wire parameters, or null when the frame omits them.
    pub params: Value,
}

/// An ordered stream that releases its registration when dropped.
pub struct NotificationSubscription {
    receiver: mpsc::UnboundedReceiver<Notification>,
    registry: Weak<NotificationSubscriptions>,
    id: u64,
}

impl NotificationSubscription {
    /// Receive the next matching frame, or None after connection closure.
    ///
    /// Buffered frames drain before closure. Dropping this future does not
    /// consume a frame or remove the subscription.
    pub async fn next(&mut self) -> Option<Notification> {
        self.receiver.recv().await
    }

    /// The number of frames already queued, which `next` returns without waiting.
    pub fn queued_len(&self) -> usize {
        self.receiver.len()
    }
}

impl Drop for NotificationSubscription {
    fn drop(&mut self) {
        if let Some(registry) = self.registry.upgrade() {
            registry.state.lock().subscribers.remove(&self.id);
        }
    }
}

struct Subscriber {
    methods: HashSet<String>,
    sender: mpsc::UnboundedSender<Notification>,
}

#[derive(Default)]
struct SubscriptionState {
    next_id: u64,
    closed: bool,
    subscribers: HashMap<u64, Subscriber>,
}

#[derive(Default)]
pub(crate) struct NotificationSubscriptions {
    state: Mutex<SubscriptionState>,
}

impl NotificationSubscriptions {
    pub(crate) fn subscribe(
        self: &Arc<Self>,
        methods: &[&str],
    ) -> Result<NotificationSubscription, Error> {
        let mut state = self.state.lock();
        if state.closed {
            return Err(Error::with_message(
                ErrorKind::InvalidConfig,
                "Notification subscriptions require an open connection",
            ));
        }
        let id = state.next_id;
        state.next_id += 1;
        let (sender, receiver) = mpsc::unbounded_channel();
        state.subscribers.insert(
            id,
            Subscriber {
                methods: methods.iter().map(|method| (*method).to_owned()).collect(),
                sender,
            },
        );
        Ok(NotificationSubscription {
            receiver,
            registry: Arc::downgrade(self),
            id,
        })
    }

    pub(crate) fn dispatch(&self, notification: &crate::jsonrpc::JsonRpcNotification) {
        for subscriber in self.state.lock().subscribers.values() {
            if subscriber.methods.contains(&notification.method) {
                let _ = subscriber.sender.send(Notification {
                    method: notification.method.clone(),
                    params: notification.params.clone().unwrap_or(Value::Null),
                });
            }
        }
    }

    pub(crate) fn close(&self) {
        let mut state = self.state.lock();
        state.closed = true;
        state.subscribers.clear();
    }
}

/// Subscribe to exact wire methods in frame order without retaining the client.
///
/// Each subscription has its own unbounded queue. The read loop only enqueues
/// frames; it never runs subscriber work. A closed connection rejects registration.
///
/// ```no_run
/// # async fn example(client: &copilot_sdk::Client) -> Result<(), copilot_sdk::Error> {
/// use copilot_sdk::native_cli::subscribe_notifications;
/// let mut notifications = subscribe_notifications(
///     client,
///     &["remoteHosts.stateChanged", "remoteHosts.sessionChanged"],
/// )?;
/// while let Some(notification) = notifications.next().await {
///     println!("{}: {}", notification.method, notification.params);
/// }
/// # Ok(())
/// # }
/// ```
pub fn subscribe_notifications(
    client: &Client,
    methods: &[&str],
) -> Result<NotificationSubscription, Error> {
    client.inner.rpc.subscribe_notifications(methods)
}

mod session_events;
pub use session_events::{
    LocalAttachmentEvents, SessionEvents, subscribe_local_attachment, subscribe_session,
    subscribe_session_bounded,
};

/// Immutable inputs for an OTel attachment to the native CLI's original engine.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtelHostConfiguration<'a> {
    pub service_version: &'a str,
    pub local_telemetry: Option<&'a serde_json::Value>,
    pub environment: &'a [(String, String)],
}

/// Policy operations on the original engine's native telemetry owner.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(
    tag = "operation",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum OtelSessionAdmission {
    Fence {
        session_id: String,
    },
    Prepare {
        resume: bool,
        params: serde_json::Value,
    },
    Bind {
        preparation_id: Option<String>,
        session_id: String,
        traceparent: Option<String>,
        tracestate: Option<String>,
        owned: bool,
    },
    Commit {
        preparation_id: String,
    },
    Rollback {
        preparation_id: String,
        session_id: Option<String>,
    },
    ReloadLocal {
        settings: Option<serde_json::Value>,
    },
}

/// Prepare, bind, or settle policy without a TypeScript telemetry owner.
///
/// Dropping an unfinished preparation rolls back its reservation, including
/// when the native reply arrives before the SDK caller accepts it.
pub async fn admit_otel_session(
    client: &Client,
    admission: &OtelSessionAdmission,
) -> Result<serde_json::Value, Error> {
    let mut params = serde_json::to_value(admission)
        .map_err(|error| Error::with_message(ErrorKind::InvalidConfig, error.to_string()))?;
    let method = match admission {
        OtelSessionAdmission::Fence { .. } => "host.telemetry.fence",
        OtelSessionAdmission::Prepare { .. } => "host.telemetry.prepare",
        OtelSessionAdmission::Bind { .. } => "host.telemetry.bind",
        OtelSessionAdmission::Commit { .. } => "host.telemetry.commit",
        OtelSessionAdmission::Rollback { .. } => "host.telemetry.rollback",
        OtelSessionAdmission::ReloadLocal { .. } => "host.telemetry.reloadLocal",
    };
    params
        .as_object_mut()
        .expect("an admission is an object")
        .remove("operation");
    if matches!(admission, OtelSessionAdmission::Prepare { .. }) {
        let mut delivery = PreparationDelivery {
            client: Arc::downgrade(&client.inner),
            state: Arc::new(Mutex::new(PreparationDeliveryState::Waiting)),
            accepted: false,
        };
        let state = delivery.state.clone();
        let owner = delivery.client.clone();
        let result = client
            .call_with_inline_callback(
                method,
                Some(params),
                Some(Box::new(move |response| {
                    if let Some(id) = response
                        .result
                        .as_ref()
                        .and_then(|result| result.get("preparationId"))
                        .and_then(Value::as_str)
                    {
                        let abandoned = {
                            let mut state = state.lock();
                            if matches!(*state, PreparationDeliveryState::Abandoned) {
                                true
                            } else {
                                *state = PreparationDeliveryState::Prepared(id.to_owned());
                                false
                            }
                        };
                        if abandoned {
                            PreparationDelivery::rollback(&owner, id.to_owned());
                        }
                    }
                    Ok(())
                })),
            )
            .await;
        delivery.accepted = result.is_ok();
        return result;
    }
    client.call(method, Some(params)).await
}

enum PreparationDeliveryState {
    Waiting,
    Prepared(String),
    Abandoned,
}

struct PreparationDelivery {
    client: Weak<crate::ClientInner>,
    state: Arc<Mutex<PreparationDeliveryState>>,
    accepted: bool,
}

impl PreparationDelivery {
    fn rollback(owner: &Weak<crate::ClientInner>, preparation_id: String) {
        let Some(inner) = owner.upgrade() else {
            // Connection teardown rolls back reservations when no client remains.
            return;
        };
        let request = Client::from_inner(inner).begin_call(
            "host.telemetry.rollback",
            Some(serde_json::json!({ "preparationId": preparation_id })),
        );
        match request {
            Ok(request) => {
                tokio::spawn(async move {
                    if let Err(error) = request.await {
                        tracing::warn!(%error, "Failed to roll back abandoned telemetry preparation");
                    }
                });
            }
            Err(error) => {
                tracing::warn!(%error, "Failed to submit abandoned telemetry preparation rollback");
            }
        }
    }
}

impl Drop for PreparationDelivery {
    fn drop(&mut self) {
        if !self.accepted {
            let previous =
                std::mem::replace(&mut *self.state.lock(), PreparationDeliveryState::Abandoned);
            if let PreparationDeliveryState::Prepared(id) = previous {
                Self::rollback(&self.client, id);
            }
        }
    }
}

/// Attach native OTel policy and event tracking without starting another engine.
pub async fn initialize_otel(
    client: &Client,
    configuration: &OtelHostConfiguration<'_>,
) -> Result<bool, Error> {
    let configuration = serde_json::to_value(configuration)
        .map_err(|error| Error::with_message(ErrorKind::InvalidConfig, error.to_string()))?;
    client
        .call("host.telemetry.initialize", Some(configuration))
        .await?
        .as_bool()
        .ok_or_else(|| {
            Error::with_message(ErrorKind::InvalidConfig, "Invalid OTel attachment result")
        })
}

/// Join final OTel export before the original SDK connection closes.
pub async fn shutdown_otel(client: &Client) -> Result<(), Error> {
    client.call("host.telemetry.shutdown", None).await.map(drop)
}

/// The saved proxy settings the CLI applies to its own process at startup.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedProxySettings {
    /// The effective saved `proxyUrl`.
    pub proxy_url: Option<String>,
    /// The effective saved `proxyKerberosServicePrincipal`.
    pub proxy_kerberos_service_principal: Option<String>,
}

/// Resolve the saved user proxy settings, merged with device policy, before
/// any runtime host starts. `context` names the user settings file as the
/// runtime's settings reads do (`configDir`, `homeDirectory`, `environment`).
/// The process environment is not changed. This reads files and device
/// policy, so call it off async worker threads.
pub fn saved_proxy_settings(
    runtime_image: &Path,
    context: &Value,
) -> Result<SavedProxySettings, Error> {
    let context = serde_json::to_vec(context)
        .map_err(|error| Error::with_message(ErrorKind::InvalidConfig, error.to_string()))?;
    let result = crate::ffi::cli_saved_proxy_settings(runtime_image, &context)?;
    serde_json::from_slice(&result)
        .map_err(|error| Error::with_message(ErrorKind::InvalidConfig, error.to_string()))
}

/// Grant an attached CLI logger its process log and rotation sidecars.
pub fn admit_process_log(client: &Client, path: &Path) -> Result<(), Error> {
    let host = client.inner.ffi_host.lock().clone().ok_or_else(|| {
        Error::with_message(
            ErrorKind::InvalidConfig,
            "CLI process logging requires an active in-process connection",
        )
    })?;
    host.admit_cli_process_log(path)
}

/// Capture the notice's redaction state now. Encode and send its ordinary SDK
/// request on a worker, before the presentation queue consumes the result.
pub fn begin_prompt_notice_redaction(
    client: &Client,
    text: String,
) -> Result<impl Future<Output = Result<String, Error>> + Send + 'static + use<>, Error> {
    let method = client.request_method(rpc_methods::SECRETS_FILTERFORHOST)?;
    let host = client.inner.ffi_host.lock().clone().ok_or_else(|| {
        Error::with_message(
            ErrorKind::InvalidConfig,
            "CLI notice redaction requires an active in-process connection",
        )
    })?;
    let admission = host.prepare_cli_secret_filter()?;
    let client = client.clone();
    Ok(async move {
        let response = tokio::task::spawn_blocking(move || {
            let params = serde_json::to_value(SecretsFilterRequest {
                text,
                format: Some(SecretFilterFormat::Text),
            })?;
            client
                .inner
                .rpc
                .begin_cli_secret_filter(method, params, admission)
        })
        .await
        .map_err(|error| Error::with_message(ErrorKind::InvalidConfig, error.to_string()))??;
        let result = Client::call_result(
            response.await?,
            None,
            Client::preserve_rpc_error_text(method),
        )?;
        Ok(serde_json::from_value::<SecretsFilterResult>(result)?.value)
    })
}

/// Install an owner-scoped timing consumer during the native CLI's connection setup.
///
/// The consumer performs only in-memory initialization; release admission and endpoint
/// resolution remain asynchronous. Ordinary SDK builds do not compile this entry point.
pub fn initialize_session_timing(
    client: &Client,
    config: &serde_json::Value,
) -> Result<bool, Error> {
    let _span = tracing::debug_span!("session.timing.cli_timing_initialize").entered();
    let config = serde_json::to_vec(config)
        .map_err(|error| Error::with_message(ErrorKind::InvalidConfig, error.to_string()))?;
    let host = client.inner.ffi_host.lock();
    let host = host.as_ref().ok_or_else(|| {
        Error::with_message(
            ErrorKind::InvalidConfig,
            "CLI timing initialization requires an active in-process connection",
        )
    })?;
    host.initialize_session_timing(&config)
}

/// Start the native CLI's connection after normal SDK setup.
///
/// The caller checks image identity before the SDK captures CLI authority.
/// Ordinary SDK builds do not compile this entry point.
pub async fn start<E>(
    options: ClientOptions,
    validate_image: impl FnOnce(&Client) -> Result<(), E>,
) -> Result<Client, E>
where
    E: From<Error>,
{
    start_for_client(options, None, validate_image).await
}

/// Declare the native launch surface before an owned runtime creates its telemetry sinks.
pub async fn start_for_client<E>(
    options: ClientOptions,
    client_type: Option<&str>,
    validate_image: impl FnOnce(&Client) -> Result<(), E>,
) -> Result<Client, E>
where
    E: From<Error>,
{
    start_configured(
        options,
        None,
        client_type,
        StartupConfig::default(),
        validate_image,
    )
    .await
}

/// Start the native CLI with host defaults applied before connection admission.
///
/// The caller checks image identity before the SDK captures CLI authority.
/// Only an SDK-owned in-process host accepts startup configuration.
pub async fn start_with_host_configuration<E>(
    options: ClientOptions,
    configuration: Value,
    client_type: Option<&str>,
    validate_image: impl FnOnce(&Client) -> Result<(), E>,
) -> Result<Client, E>
where
    E: From<Error>,
{
    start_configured(
        options,
        Some(configuration),
        client_type,
        StartupConfig::default(),
        validate_image,
    )
    .await
}

/// Startup settings for the repository's CLI host.
#[derive(Default)]
pub struct StartupConfig {
    /// Apply CLI startup policy even when no live process auth owner is supplied.
    pub cli_host: bool,
    /// The host environment variable to read; never the credential itself.
    pub token_env_var: Option<String>,
    /// The host already found `token_env_var` unset or empty, so the runtime
    /// must not read the process value.
    pub token_env_unset: bool,
    /// Resolved CLI cache directory, independent of its state directory.
    pub cache_directory: Option<String>,
    /// Resolved directory of the CLI's account state when it differs from its
    /// state directory.
    pub auth_directory: Option<String>,
    /// Root of the CLI's bundled binaries and assets (process-wide).
    pub bundle_root: Option<PathBuf>,
    /// Opt the process into allocator release. Borrowed Linux/glibc roots opt in
    /// through admission on the original image, not server startup.
    pub allocator_release: bool,
    /// Host version in the process user agent, such as Node's `process.version`.
    pub process_version: Option<String>,
    /// Debug Entra broker URL for this process.
    pub debug_entra_broker_url: Option<String>,
}

/// Start the native CLI with its host defaults and startup settings before admission.
pub async fn start_configured<E>(
    options: ClientOptions,
    configuration: Option<Value>,
    client_type: Option<&str>,
    startup: StartupConfig,
    validate_image: impl FnOnce(&Client) -> Result<(), E>,
) -> Result<Client, E>
where
    E: From<Error>,
{
    start_configured_with_cli_entrypoint(
        options,
        configuration,
        client_type,
        startup,
        None,
        validate_image,
    )
    .await
}

/// Start the native CLI with a caller-provided executable path.
///
/// This internal entry point avoids process-environment mutation when the
/// embedding host already knows its CLI executable.
#[doc(hidden)]
pub async fn start_configured_with_cli_entrypoint<E>(
    options: ClientOptions,
    configuration: Option<Value>,
    client_type: Option<&str>,
    startup: StartupConfig,
    cli_entrypoint: Option<&Path>,
    validate_image: impl FnOnce(&Client) -> Result<(), E>,
) -> Result<Client, E>
where
    E: From<Error>,
{
    if !matches!(
        &options.runtime,
        Some(RuntimeConnection::InProcess(_) | RuntimeConnection::AttachedInProcess(_))
    ) {
        return Err(Error::with_message(
            ErrorKind::InvalidConfig,
            "native CLI construction requires the in-process transport",
        )
        .into());
    }
    let integration_id = std::env::var("GITHUB_COPILOT_INTEGRATION_ID")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "copilot-developer-cli".to_owned());
    let admit_with_allocator_release = cfg!(all(target_os = "linux", target_env = "gnu"))
        && startup.allocator_release
        && matches!(
            &options.runtime,
            Some(RuntimeConnection::AttachedInProcess(_))
        );
    // Keep SDK startup out of the native host's nested initialization frames.
    let client = Box::pin(async move {
        let mut options = startup_options(options, configuration, startup)?;
        options.in_process_cli_entrypoint = cli_entrypoint.map(Path::to_path_buf);
        Client::start_with_options(options, Some(integration_id), client_type).await
    })
    .await
    .map_err(E::from)?;
    finish_start(client, admit_with_allocator_release, validate_image)
}

/// The SDK startup options of the native CLI's in-process runtime.
pub(crate) fn startup_options(
    options: ClientOptions,
    configuration: Option<Value>,
    startup: StartupConfig,
) -> Result<crate::StartupOptions, Error> {
    let mut options = options.into_startup()?;
    options.in_process_host_configuration = configuration;
    options.in_process_cli_host = startup.cli_host;
    options.in_process_auth_token_env_var = startup.token_env_var;
    options.in_process_auth_token_env_unset = startup.token_env_unset;
    options.in_process_cache_directory = startup.cache_directory;
    options.in_process_auth_directory = startup.auth_directory;
    options.in_process_cli_bundle_root = startup.bundle_root;
    options.in_process_cli_allocator_release = startup.allocator_release;
    options.in_process_cli_process_version = startup.process_version;
    options.in_process_cli_debug_entra_broker_url = startup.debug_entra_broker_url;
    // The runtime's own account uses the CLI's Entra app.
    options.in_process_startup_entra = true;
    // The CLI reads its token only from its own flags and variables.
    options.in_process_ignore_inherited_sdk_token = true;
    Ok(options)
}

fn finish_start<E>(
    client: Client,
    admit_with_allocator_release: bool,
    validate_image: impl FnOnce(&Client) -> Result<(), E>,
) -> Result<Client, E>
where
    E: From<Error>,
{
    let _span = tracing::debug_span!(
        "session.timing.cli_host_admission",
        allocator_release = admit_with_allocator_release
    )
    .entered();
    let admission = validate_image(&client).and_then(|()| {
        let host = client.inner.ffi_host.lock();
        let host = host.as_ref().ok_or_else(|| {
            E::from(Error::with_message(
                ErrorKind::InvalidConfig,
                "native CLI construction requires an active in-process connection",
            ))
        })?;
        host.admit_cli_host(admit_with_allocator_release)
            .map_err(E::from)
    });
    if let Err(error) = admission {
        client.force_stop();
        return Err(error);
    }
    Ok(client)
}

#[cfg(test)]
mod tests;
