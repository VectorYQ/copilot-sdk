//! Typed, same-checkout calls for the CLI host.
//!
//! These accessors grant no authority. Only the native CLI host can provision its connection.
//!
//! Published SDK builds have no privileged startup helper, including with `local-runtime`:
//!
#![cfg_attr(
    not(copilot_cli_host),
    doc = "```compile_fail\nuse copilot_sdk::native_cli::start;\n```"
)]
#![cfg_attr(
    not(copilot_cli_host),
    doc = "```compile_fail\nuse copilot_sdk::diagnostics::ProcessDiagnostics;\n```"
)]

pub use crate::generated::cli_api_types::*;
use crate::rpc::SessionOpenOptions;
use crate::session::{PreparedSession, Session};
use crate::{Client, CreateSessionOptions, Error, ResumeSessionOptions, SessionCreationHandler};
use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;
use tokio::sync::oneshot;

/// Releases displaced SDK callbacks after the terminal adapter initializes.
/// Resume already established runtime ownership; this sends no host acknowledgment.
#[cfg(copilot_cli_host)]
pub fn finish_session_resume(client: &Client, session_id: &str, attachment_id: &str) -> bool {
    client.inner.router.complete_terminal_attachment(
        &crate::SessionId::from(session_id),
        attachment_id,
        true,
    )
}

#[derive(Default)]
pub(crate) struct PendingSendAdmissions(
    parking_lot::Mutex<HashMap<String, (crate::SessionId, oneshot::Sender<()>)>>,
);

struct SendAdmissionRegistration<'a> {
    pending: &'a PendingSendAdmissions,
    id: String,
}

impl Drop for SendAdmissionRegistration<'_> {
    fn drop(&mut self) {
        self.pending.0.lock().remove(&self.id);
    }
}

pub(crate) fn register_send_admission_handler(client: &Client) -> Result<(), Error> {
    client.register_request_handler("embedder.sendAdmission", |params, client| async move {
        let request: crate::generated::api_types::SessionSendAdmissionRequest =
            serde_json::from_value(params)?;
        let mut pending = client.inner.send_admissions.0.lock();
        if !pending
            .get(&request.admission_id)
            .is_some_and(|(session_id, _)| session_id == request.session_id)
        {
            return Err(Error::with_message(
                crate::ErrorKind::Rpc { code: -32602 },
                "Unknown or mismatched send admission callback",
            ));
        }
        let (_, sender) = pending
            .remove(&request.admission_id)
            .expect("the matching admission remains under the same lock");
        sender.send(()).map_err(|_| {
            Error::with_message(
                crate::ErrorKind::Rpc { code: -32602 },
                "The send admission invocation is no longer active",
            )
        })?;
        Ok(Value::Null)
    })
}

/// Send on the original CLI connection with separate admission and completion.
///
/// The callback runs once after this invocation enters the canonical queue.
/// `wait` retains its existing completion and event-tail semantics.
/// Dropping this future releases its callback registration.
pub async fn send_with_admission<F, Fut>(
    client: &Client,
    session_id: &crate::SessionId,
    params: Value,
    on_admission: F,
) -> Result<Value, Error>
where
    F: FnOnce() -> Fut + Send,
    Fut: Future<Output = Result<(), Error>> + Send,
{
    send_method_with_admission(client, session_id, "session.send", params, on_admission).await
}

/// Send a batch on the original CLI connection with separate admission and completion.
///
/// The callback runs once after this invocation enters the canonical queue.
/// `wait` retains its existing completion and event-tail semantics.
pub async fn send_messages_with_admission<F, Fut>(
    client: &Client,
    session_id: &crate::SessionId,
    params: Value,
    on_admission: F,
) -> Result<Value, Error>
where
    F: FnOnce() -> Fut + Send,
    Fut: Future<Output = Result<(), Error>> + Send,
{
    send_method_with_admission(
        client,
        session_id,
        "session.sendMessages",
        params,
        on_admission,
    )
    .await
}

async fn send_method_with_admission<F, Fut>(
    client: &Client,
    session_id: &crate::SessionId,
    method: &str,
    mut params: Value,
    on_admission: F,
) -> Result<Value, Error>
where
    F: FnOnce() -> Fut + Send,
    Fut: Future<Output = Result<(), Error>> + Send,
{
    let params_object = params.as_object_mut().ok_or_else(|| {
        Error::with_message(
            crate::ErrorKind::InvalidConfig,
            "Send parameters must be an object",
        )
    })?;
    let id = uuid::Uuid::new_v4().to_string();
    params_object.insert("sessionId".to_owned(), session_id.as_str().into());
    params_object.insert("sendAdmissionId".to_owned(), id.clone().into());
    let (sender, receiver) = oneshot::channel();
    let pending = &client.inner.send_admissions;
    pending
        .0
        .lock()
        .insert(id.clone(), (session_id.clone(), sender));
    let _registration = SendAdmissionRegistration { pending, id };
    wait_for_send_admission(
        receiver,
        client.call(method, Some(params)),
        client.inner.force_stop_requested.cancelled(),
        on_admission,
    )
    .await
}

async fn wait_for_send_admission<F, Fut>(
    mut receiver: oneshot::Receiver<()>,
    completion: impl Future<Output = Result<Value, Error>>,
    stopped: impl Future<Output = ()>,
    on_admission: F,
) -> Result<Value, Error>
where
    F: FnOnce() -> Fut + Send,
    Fut: Future<Output = Result<(), Error>> + Send,
{
    tokio::pin!(completion);
    tokio::select! {
        biased;
        admitted = &mut receiver => {
            admitted.map_err(|_| Error::with_message(
                crate::ErrorKind::Protocol(crate::ProtocolErrorKind::RequestCancelled),
                "Send admission closed before acknowledgment",
            ))?;
            // The runtime owns an admitted send, so a failed callback must not drop it.
            let admitted = on_admission().await;
            let result = completion.await;
            admitted?;
            result
        }
        result = &mut completion => {
            // Admission can arrive after its poll but before completion becomes ready.
            if receiver.try_recv().is_ok() {
                on_admission().await?;
            }
            result
        },
        () = stopped => Err(Error::with_message(
            crate::ErrorKind::Protocol(crate::ProtocolErrorKind::RequestCancelled),
            "The SDK owner stopped before send admission",
        )),
    }
}

/// Typed internal calls on the CLI's existing connection. This grants no authority.
pub fn rpc(client: &Client) -> crate::generated::cli_rpc::ClientRpc<'_> {
    crate::generated::cli_rpc::ClientRpc { client }
}

/// Whether transport bootstrap needs a committed CLI extension launch provider.
pub fn host_transport_opens_managed_session(request: &Value) -> Result<bool, Error> {
    let request: CliHostTransportStartRequest = serde_json::from_value(request.clone())?;
    Ok(request
        .bootstrap
        .is_some_and(|bootstrap| bootstrap.managed_session.is_some()))
}

#[derive(serde::Deserialize)]
struct CliHostTransportStartRequest {
    #[serde(flatten)]
    _request: crate::rpc::HostTransportStartRequest,
    bootstrap: Option<crate::generated::api_types::HostJsonRpcBootstrapOptions>,
}

/// Start a CLI transport without exposing its bootstrap fields in the public SDK request.
pub async fn start_host_transport(
    client: &Client,
    request: Value,
    cancellation: tokio_util::sync::CancellationToken,
) -> Result<crate::rpc::HostTransportStartResult, Error> {
    let _: CliHostTransportStartRequest = serde_json::from_value(request.clone())?;
    client.start_host_transport(request, cancellation).await
}

/// Observe transport closure without acquiring control of the SDK connection.
///
/// The returned child token cannot cancel the underlying transport.
pub fn connection_closed_token(client: &Client) -> tokio_util::sync::CancellationToken {
    client.inner.rpc.connection_closed_token().child_token()
}

/// Stops this attachment's transport if an admitted request still owns it.
/// The returned handle does not keep the transport alive after detach.
#[cfg(copilot_cli_host)]
pub fn local_attachment_stop_handle(client: &Client) -> impl Fn() + Send + Sync + 'static + use<> {
    let weak = crate::WeakClientInner::downgrade(&client.inner);
    move || {
        if let Some(inner) = weak.upgrade() {
            Client::from_inner(inner).force_stop();
        }
    }
}

/// Connect to a terminal session owner on the same protocol version.
///
/// The returned catalog capability distinguishes older owners that omit it
/// from owners that explicitly do not support the attached catalog read.
#[cfg(copilot_cli_host)]
pub async fn connect_local_attachment(
    target: crate::TcpRuntimeOptions,
) -> Result<(Client, Option<bool>), Error> {
    let mut options = crate::ClientOptions::new(crate::ClientMode::CodingAgent)
        .with_runtime(crate::RuntimeConnection::Tcp(target))
        .into_startup()?;
    options.exact_attachment_protocol = true;
    let client = Client::start_with_options(options, None, None).await?;
    let catalog = client
        .inner
        .attachment_model_selection_catalog
        .get()
        .copied()
        .flatten();
    Ok((client, catalog))
}

#[cfg(copilot_cli_host)]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalAttachmentForeground {
    pub session_id: Option<crate::SessionId>,
    pub workspace_path: Option<String>,
}

#[cfg(copilot_cli_host)]
pub async fn local_attachment_foreground(
    client: &Client,
) -> Result<LocalAttachmentForeground, Error> {
    client
        .call_typed("session.getForeground", Some(serde_json::json!({})))
        .await
}

/// Prepare a passive attachment without changing the owner session's options.
///
/// The controller may observe prompt events only for a sibling it owns. The
/// caller makes that decision before preparing the attachment.
#[cfg(copilot_cli_host)]
pub fn prepare_local_attachment(
    client: &Client,
    session_id: crate::SessionId,
    observe_prompt_events: bool,
) -> PreparedSession {
    client.prepare_local_attachment(session_id, observe_prompt_events)
}

/// Prepare an engine-owned CLI session with the SDK's callback registration.
///
/// `options` carries shared construction options. `callbacks` supplies
/// live SDK handlers, providers, and event-buffer configuration. CLI options take
/// precedence over overlapping serialized configuration, but cannot replace the
/// SDK's callback declarations or the registered session identity.
///
/// Subscribe to the returned handle before calling [`PreparedSession::start`].
/// This function does not create another engine or register a host facade.
/// The configured engine supplies server defaults; these options do not replace
/// its feature-flag audience, built-in plugins, or process configuration.
pub fn prepare_session(
    client: &Client,
    options: SessionOpenOptions,
    callbacks: CreateSessionOptions,
) -> Result<PreparedSession, Error> {
    client.prepare_cli_session(serde_json::to_value(options)?, callbacks, true)
}

/// Prepare a CLI resume on the original engine with SDK-owned callbacks.
///
/// The returned handle has the same subscription and cancellation semantics as
/// [`Client::prepare_resume_session`]. The runtime owns history replay,
/// persistence, locks, hooks, and teardown.
pub fn prepare_resume_session(
    client: &Client,
    options: SessionOpenOptions,
    callbacks: ResumeSessionOptions,
) -> Result<PreparedSession, Error> {
    client.prepare_cli_resume_session(serde_json::to_value(options)?, callbacks, true, false)
}

/// Prepare a CLI create with its explicit start-event policy.
///
/// Serialized host options retain fields outside the public SDK option subset.
pub fn prepare_session_open(
    client: &Client,
    options: impl serde::Serialize,
    callbacks: CreateSessionOptions,
    emit_start: bool,
) -> Result<PreparedSession, Error> {
    client.prepare_cli_session(serde_json::to_value(options)?, callbacks, emit_start)
}

/// A canonical handoff with SDK callbacks installed before destination startup.
pub struct PreparedHandoffSession {
    client: Client,
    session: PreparedSession,
    result: oneshot::Receiver<crate::rpc::SessionsOpenResult>,
}

impl PreparedHandoffSession {
    /// Subscribe before the runtime imports history or emits startup events.
    pub fn subscribe(&self) -> crate::subscription::EventSubscription {
        self.session.subscribe()
    }

    /// Create the destination once and retain the runtime's complete handoff result.
    pub async fn start(self) -> Result<(Session, crate::rpc::SessionsOpenResult), Error> {
        let session = self.session.start().await;
        // The RPC response can overtake both notification queues. Retain the
        // request callbacks until every earlier progress callback completes.
        let drained = self.client.drain_session_handoff_progress().await;
        let session = session?;
        drained?;
        let result = self.result.await.map_err(|_| {
            Error::with_message(
                crate::ErrorKind::Protocol(crate::ProtocolErrorKind::RequestCancelled),
                "The prepared handoff completed without its runtime result",
            )
        })?;
        Ok((session, result))
    }
}

/// Prepare `sessions.open(kind: "handoff")` on the original SDK connection.
///
/// The runtime owns remote authentication, history, Git, and destination creation.
/// The SDK installs the supplied handlers before it sends that single request.
pub fn prepare_handoff_open(
    client: &Client,
    request: impl serde::Serialize,
    callbacks: CreateSessionOptions,
    creation_handler: Option<Arc<dyn SessionCreationHandler>>,
) -> Result<PreparedHandoffSession, Error> {
    let request = serde_json::to_value(request)?;
    let _: crate::rpc::SessionsOpenHandoff = serde::Deserialize::deserialize(&request)?;
    let (result, receiver) = oneshot::channel();
    let session =
        client.prepare_cli_handoff_session(request, callbacks, creation_handler, result)?;
    Ok(PreparedHandoffSession {
        client: client.clone(),
        session,
        result: receiver,
    })
}

/// Prepare a CLI resume with its event and workspace-writeback policies.
///
/// Serialized host options retain fields outside the public SDK option subset.
pub fn prepare_resume_open(
    client: &Client,
    options: impl serde::Serialize,
    callbacks: ResumeSessionOptions,
    emit_resume: bool,
    suppress_workspace_metadata_writeback: bool,
) -> Result<PreparedSession, Error> {
    client.prepare_cli_resume_session(
        serde_json::to_value(options)?,
        callbacks,
        emit_resume,
        suppress_workspace_metadata_writeback,
    )
}

#[cfg(test)]
mod tests;
