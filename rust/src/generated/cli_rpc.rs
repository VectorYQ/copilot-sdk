//! Auto-generated typed JSON-RPC namespace — do not edit manually.
//!
//! Generated from `api.schema.json` by `scripts/codegen/rust.ts`. The
//! [`ClientRpc`] and [`SessionRpc`] view structs let callers reach every
//! protocol method through a typed namespace tree, so wire method names
//! and request/response shapes live in exactly one place — this file.

#![allow(missing_docs)]
#![allow(clippy::too_many_arguments)]
#![allow(deprecated)]
#![allow(dead_code)]

use super::cli_api_types::*;
use super::rpc::{EmptyParams, call_client};
use crate::session::SessionRpcTarget;
use crate::{Client, Error};

/// Session method paths for in-process host adapters.
#[doc(hidden)]
pub const SESSION_METHOD_PATHS: &[(&str, &[&str])] = &[];

/// Typed view over the [`Client`]'s server-level RPC namespace.
#[derive(Clone, Copy)]
pub struct ClientRpc<'a> {
    pub(crate) client: &'a Client,
}

rpc_children! { ClientRpc<'a>, client: Client;
    pub fn acp(&self) -> ClientRpcAcp<'a> = "acp.*";
    pub fn agents(&self) -> ClientRpcAgents<'a> = "agents.*";
    pub fn ahp(&self) -> ClientRpcAhp<'a> = "ahp.*";
    pub fn cafe_metrics(&self) -> ClientRpcCafeMetrics<'a> = "cafeMetrics.*";
    pub fn catalog(&self) -> ClientRpcCatalog<'a> = "catalog.*";
    pub fn logging(&self) -> ClientRpcLogging<'a> = "logging.*";
    pub fn mcp_source(&self) -> ClientRpcMcpSource<'a> = "mcpSource.*";
    pub fn models(&self) -> ClientRpcModels<'a> = "models.*";
    pub fn providers(&self) -> ClientRpcProviders<'a> = "providers.*";
    pub fn remote(&self) -> ClientRpcRemote<'a> = "remote.*";
    pub fn session(&self) -> ClientRpcSession<'a> = "session.*";
}

impl<'a> ClientRpcAcp<'a> {
    rpc_methods! { call_client(client);
        /// Serves ACP through the original trusted SDK host's engine until its transport ends. Closes ACP sessions before completion. Refuses other peers and unrelated engines.
        params "ACP transport configuration for an existing in-process SDK engine."
        experimental(rpc) pub async fn serve(&self, params: AcpServeRequest) -> Result<(), Error> => "acp.serve", discard serde::de::IgnoredAny;

        /// Stops the original trusted SDK host's ACP transport and waits for its sessions to close.
        experimental(rpc) pub async fn shutdown(&self) -> Result<(), Error> => "acp.shutdown", discard serde::de::IgnoredAny;

        /// Stops the original trusted SDK host's ACP listener and sessions without waiting for its telemetry callbacks. Allows a telemetry callback to request shutdown without waiting for itself. The acp.serve request still drains all callbacks.
        experimental(rpc) pub async fn request_shutdown(&self) -> Result<(), Error> => "acp.requestShutdown", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcAgents<'a> {
    rpc_methods! { call_client(client);
        /// Lists the agents this runtime ships, by name. A consumer separating shipped agents from ones the user or a plugin authored should compare against these names rather than against `AgentInfo.source`: an authored agent may carry the `builtin` source while not being one of these, and the runtime treats the two as separate questions. `disableableNames` is the subset a user may turn off, which a client needs to decide whether to offer a toggle. `yamlBasedNames` is the subset backed by a shipped YAML definition, which a client needs before asking the runtime to load one.
        returns "The agents this runtime ships, named so a consumer can tell them apart from authored ones."
        experimental(rpc) pub async fn get_builtins(&self) -> Result<AgentsGetBuiltinsResult, Error> => "agents.getBuiltins";

        /// Lists the shipped agents a client should offer right now, filtered by the feature flags it passes. `getBuiltins` names every agent the runtime knows about; some of those are gated, so a client rendering a picker wants this narrower list together with the description to show beside each name.
        params "The feature flags to evaluate shipped agents against."
        returns "The shipped agents available under the requested flags."
        experimental(rpc) pub async fn get_available_builtins(&self, params: AgentsGetAvailableBuiltinsRequest) -> Result<AgentsGetAvailableBuiltinsResult, Error> => "agents.getAvailableBuiltins";

        /// Loads one shipped agent's YAML definition, for a client that needs what the agent declares rather than only its name. `getBuiltins` reports which names have a definition to load: a name outside its `yamlBasedNames` is special-cased in code and has none. The definition crosses as its own JSON rather than as contract-typed fields, because the runtime parses it with the agent schema's tolerant shape and re-typing it here would drop the keys that shape accepts and this one does not. The projected `__nativeCustomAgent` view the runtime derives is included, so a caller reading the declared model and a caller rendering the agent see the same definition.
        params "The shipped agent whose definition to load."
        returns "One shipped agent's definition."
        experimental(rpc) pub async fn get_builtin_definition(&self, params: AgentsGetBuiltinDefinitionRequest) -> Result<AgentsGetBuiltinDefinitionResult, Error> => "agents.getBuiltinDefinition";

        /// Resolves the model a custom agent asks for against the models actually available, and answers both the model to switch to and the warning a user should see when the agent's preference cannot be met. A custom agent may name several acceptable models in preference order, so the decision is a match rather than a lookup, and an agent whose preference is unavailable is a normal outcome that produces a warning rather than an error. A host must call this rather than pick the first available name itself, because the preference order and the wording of the warning are what keep one installation's agent selection the same as another's.
        params "The models a custom agent asks for, and the models actually available."
        returns "The model to switch to, and the warning to show when the agent's preference could not be met."
        experimental(rpc) pub async fn custom_agent_initial_model_decision(&self, params: AgentsCustomAgentInitialModelDecisionParams) -> Result<AgentsCustomAgentInitialModelDecisionResult, Error> => "agents.customAgentInitialModelDecision";

    }
}

rpc_children! { ClientRpcAhp<'a>, client: Client;
    pub fn connection_logs(&self) -> ClientRpcAhpConnectionLogs<'a> = "ahp.connectionLogs.*";
    pub fn connections(&self) -> ClientRpcAhpConnections<'a> = "ahp.connections.*";
}

impl<'a> ClientRpcAhpConnectionLogs<'a> {
    rpc_methods! { call_client(client);
        /// Opens a redacted diagnostic log owned by this admitted SDK connection, before any relay authentication starts.
        params "Opens a diagnostic log before outgoing authentication starts."
        returns "Identifies a diagnostic log owned by the originating SDK connection."
        experimental(rpc) pub async fn open(&self, params: AhpConnectionLogOpenRequest) -> Result<AhpConnectionLogRequest, Error> => "ahp.connectionLogs.open";

        /// Appends diagnostic text through the runtime's live secret filter to an owned connection log.
        params "Appends a redacted diagnostic message to a connection log."
        experimental(rpc) pub async fn write(&self, params: AhpConnectionLogWriteRequest) -> Result<(), Error> => "ahp.connectionLogs.write", discard serde::de::IgnoredAny;

        /// Waits for an owned connection log's admitted writes to reach its file.
        params "Identifies a diagnostic log owned by the originating SDK connection."
        experimental(rpc) pub async fn flush(&self, params: AhpConnectionLogRequest) -> Result<(), Error> => "ahp.connectionLogs.flush", discard serde::de::IgnoredAny;

        /// Flushes and closes an owned connection log. The log lifetime is independent of relay authentication and retries.
        params "Identifies a diagnostic log owned by the originating SDK connection."
        experimental(rpc) pub async fn close(&self, params: AhpConnectionLogRequest) -> Result<(), Error> => "ahp.connectionLogs.close", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcAhpConnections<'a> {
    rpc_methods! { call_client(client);
        /// Creates a session at the remote AHP source and returns its refreshed catalog state. This does not create a local SDK attachment.
        params "Creates a session at the remote source, not a local SDK attachment."
        returns "A session created at the remote source and its refreshed connection snapshot."
        experimental(rpc) pub async fn create_session(&self, params: AhpConnectionCreateSessionRequest) -> Result<AhpConnectionCreateSessionResult, Error> => "ahp.connections.createSession";

        /// Selects a source catalog session without subscribing to its complete state. A null summary means no session matched.
        params "Selects a remote source session without opening a session subscription."
        returns "The selected source catalog row."
        experimental(rpc) pub async fn select_session(&self, params: AhpConnectionSelectSessionRequest) -> Result<AhpConnectionSelectSessionResult, Error> => "ahp.connections.selectSession";

        /// Disposes a session at the remote source for every attached client. This is not a local SDK detach.
        params "Disposes a remote source session for every attached client."
        experimental(rpc) pub async fn dispose_session(&self, params: AhpConnectionDisposeSessionRequest) -> Result<(), Error> => "ahp.connections.disposeSession", discard serde::de::IgnoredAny;

        /// Creates an inert outgoing AHP connection owned by this admitted SDK connection. Uses the account of the named session that this connection owns, else the connection's original auth owner or server auth context. Never accepts a setup bearer.
        params "Creates an inert outgoing connection under the named owned session's account, else the caller's original auth owner or server auth context."
        returns "The connection's current protocol snapshot and negotiated client identity."
        experimental(rpc) pub async fn create(&self, params: AhpConnectionCreateRequest) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.create";

        /// Creates an inert outgoing AHP connection owned by this admitted SDK connection. Uses the account of the named session that this connection owns, else the connection's original auth owner or server auth context. Never accepts a setup bearer.
        params "Creates an inert outgoing connection under the named owned session's account, else the caller's original auth owner or server auth context."
        returns "The connection's current protocol snapshot and negotiated client identity."
        notes {
            ///
            /// Accepts [`AhpConnectionCreateOptions`], including inputs added after [`AhpConnectionCreateRequest`].
        }
        experimental(rpc) pub async fn create_with_options(&self, params: AhpConnectionCreateOptions) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.create";

        /// Attaches a runtime-owned SDK session facade to a session on the caller's outgoing AHP connection. Session state, history, approvals, and turn lifetimes stay in the runtime.
        params "Attaches a runtime session facade to an existing AHP session."
        returns "A registered runtime session and its independent attachment lease.\nRead session.remote.readProjection before using host state.\nThe first read waits for subscription readiness and reports initialization errors.\nRelease the lease if initialization fails."
        experimental(rpc) pub async fn attach_session(&self, params: AhpSessionAttachRequest) -> Result<AhpSessionAttachResult, Error> => "ahp.connections.attachSession";

        /// Releases the caller's AHP session facade, settles pending requests, and releases its subscription without disposing the host session.
        params "Releases this caller's runtime facade without disposing the host's session."
        experimental(rpc) pub async fn detach_session(&self, params: AhpSessionDetachRequest) -> Result<(), Error> => "ahp.connections.detachSession", discard serde::de::IgnoredAny;

        /// Connects and initializes an owned outgoing AHP connection. Connection errors remain in the returned state.
        params "Selects an outgoing connection owned by this SDK connection."
        returns "The connection's current protocol snapshot and negotiated client identity."
        experimental(rpc) pub async fn connect(&self, params: AhpConnectionRequest) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.connect";

        /// Reconnects the same outgoing client and restores its active subscriptions.
        params "Selects an outgoing connection owned by this SDK connection."
        returns "The connection's current protocol snapshot and negotiated client identity."
        experimental(rpc) pub async fn reconnect(&self, params: AhpConnectionRequest) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.reconnect";

        /// Refreshes the outgoing connection's session catalog.
        params "Selects an outgoing connection owned by this SDK connection."
        returns "The connection's current protocol snapshot and negotiated client identity."
        experimental(rpc) pub async fn refresh(&self, params: AhpConnectionRequest) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.refresh";

        /// Authenticates pending protected resources with this connection's renewable account-bound credential. Reports failures per resource.
        params "Authenticates pending protected resources with the connection's renewable credential source."
        returns "Authentication outcome for each protected resource."
        experimental(rpc) pub async fn authenticate(&self, params: AhpConnectionAuthenticateRequest) -> Result<AhpConnectionsAuthenticateResult, Error> => "ahp.connections.authenticate";

        /// Waits for the next connection-owned event batch. Only one reader may wait at a time. Disposal releases the waiter.
        params "Selects an outgoing connection owned by this SDK connection."
        returns "Events admitted for this connection, in protocol order."
        experimental(rpc) pub async fn read_events(&self, params: AhpConnectionRequest) -> Result<AhpConnectionReadEventsResult, Error> => "ahp.connections.readEvents";

        /// Disposes an owned outgoing connection, cancels its protocol work, and releases its subscriptions.
        params "Selects an outgoing connection owned by this SDK connection."
        experimental(rpc) pub async fn dispose(&self, params: AhpConnectionRequest) -> Result<(), Error> => "ahp.connections.dispose", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcCafeMetrics<'a> {
    rpc_methods! { call_client(client);
        /// Starts anonymous CAFE metrics for this process. The runtime selects the endpoint from COPILOT_CAFE_METRICS_URL or this connection's original auth owner. Offline and unsupported platforms refuse startup. Release eligibility must resolve before samples are sent. Requires the private trusted CLI host capability.
        params "Versions and provider configuration for CAFE."
        returns "CAFE startup result."
        experimental(rpc) pub async fn start(&self, params: CafeMetricsStartRequest) -> Result<CafeMetricsStartResult, Error> => "cafeMetrics.start";

        /// Resolves release eligibility once from the immutable release lookup shared with auto-update. Requires the private trusted CLI host capability.
        params "Immutable release lookup result."
        returns "Admission result."
        experimental(rpc) pub async fn resolve_admission(&self, params: CafeMetricsResolveAdmissionRequest) -> Result<CafeMetricsResolveAdmissionResult, Error> => "cafeMetrics.resolveAdmission";

        /// Records only the first interactive CLI readiness observation in this process. Invalid durations produce no sample. Requires the private trusted CLI host capability.
        params "Existing initial interactive CLI readiness observation."
        experimental(rpc) pub async fn record_cli_ready(&self, params: CafeMetricsRecordCliReadyRequest) -> Result<(), Error> => "cafeMetrics.recordCliReady", discard serde::de::IgnoredAny;

        /// Records one terminal resume result. Does nothing before startup. Requires the private trusted CLI host capability.
        params "Terminal result of one resume attempt."
        experimental(rpc) pub async fn record_resume_result(&self, params: CafeMetricsRecordResumeResultRequest) -> Result<(), Error> => "cafeMetrics.recordResumeResult", discard serde::de::IgnoredAny;

        /// Stops recording and drains within one 1.5-second deadline. flushOnly sends at most one batch without stopping recording. Requires the private trusted CLI host capability.
        experimental(rpc) pub async fn shutdown(&self) -> Result<(), Error> => "cafeMetrics.shutdown", discard serde::de::IgnoredAny;

        /// Stops recording and drains within one 1.5-second deadline. flushOnly sends at most one batch without stopping recording. Requires the private trusted CLI host capability.
        params "Preliminary flush or final disposal."
        experimental(rpc) pub async fn shutdown_with_params(&self, params: CafeMetricsShutdownRequest) -> Result<(), Error> => "cafeMetrics.shutdown", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcCatalog<'a> {
    rpc_methods! { call_client(client);
        /// Discards a collection of unconsumed candidate or installation-plan handles in one operation. Returns one boolean per input in the same order: true only when that handle was removed; absent, consumed, foreign or wrong-kind handles return false. Repeated handles return true at most once. Does not install anything, cancel an installation, or release selection references. Server-scoped because catalog handles also exist before a session is created.
        params "Discards unconsumed catalog handles in one collection without installing anything."
        returns "Whether each matching unconsumed handle was removed, in request order."
        experimental(rpc) pub async fn release_handles(&self, params: CatalogReleaseHandlesRequest) -> Result<CatalogReleaseHandlesResult, Error> => "catalog.releaseHandles";

    }
}

rpc_children! { ClientRpcLogging<'a>, client: Client;
    pub fn runtime(&self) -> ClientRpcLoggingRuntime<'a> = "logging.runtime.*";
}

impl<'a> ClientRpcLoggingRuntime<'a> {
    rpc_methods! { call_client(client);
        /// Starts forwarding the runtime's own tracing records to the trusted CLI host as log host events, for a host that has no runtime-written process log. The first call sets the level; later calls do nothing. Marked internal because it exists to carry the CLI's runtime log sink off the napi boundary.
        params "Forwards the runtime's own `tracing` records to the calling host."
        experimental(rpc) pub async fn forward(&self, params: RuntimeLogForwardRequest) -> Result<(), Error> => "logging.runtime.forward", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcMcpSource<'a> {
    rpc_methods! { call_client(client);
        /// Validates explicit account-authenticated MCP approvals and retains opaque grants in the original engine before any session opens. Requires the private CLI host capability.
        params "Explicit host approval for account-authenticated MCP endpoints."
        returns "Configuration after the original engine retains approved account-authenticated servers."
        experimental(rpc) pub async fn prepare_git_hub_auth(&self, params: McpGitHubAuthPrepareRequest) -> Result<McpGitHubAuthPrepareResult, Error> => "mcpSource.prepareGitHubAuth";

    }
}

impl<'a> ClientRpcModels<'a> {
    rpc_methods! { call_client(client);
        /// Resolves a trusted host's captured selection using its local provider context without changing a session.
        params "Captured host inputs for resolving a session's selected model."
        returns "Selection facts without mutating the session."
        experimental(rpc) pub async fn resolve_selection(&self, params: ModelResolveSelectionRequest) -> Result<ModelResolveSelectionResult, Error> => "models.resolveSelection";

        /// Validates the model, reasoning effort, and plan-mode selection a trusted in-process CLI host gathered for a non-interactive session before its first turn. Reads the calling host's state for `sessionId`, claims an explicit command-line reasoning effort, and records the plan-mode Auto fallback.
        params "The model selection a non-interactive host validates before its first turn."
        returns "The validated model, reasoning effort, and plan-mode selection for a non-interactive first turn."
        experimental(rpc) pub async fn resolve_headless_configuration(&self, params: ModelsResolveHeadlessConfigurationRequest) -> Result<ModelsResolveHeadlessConfigurationResult, Error> => "models.resolveHeadlessConfiguration";

        /// Resolves the default model from the calling host's settings, without the managed model of any session.
        params "Host inputs for resolving the default model without retaining an agent's selection."
        returns "Default selection facts. Resolution does not change the session or persisted settings."
        experimental(rpc) pub async fn resolve_default(&self, params: ModelResolveDefaultRequest) -> Result<ModelResolveDefaultResult, Error> => "models.resolveDefault";

        /// Reads Auto picker availability from the controller's local session snapshot.
        params "Selects the controller's local session projection for an Auto picker read."
        returns "Whether Auto is available in the controller's model picker."
        experimental(rpc) pub async fn host_auto_availability(&self, params: ModelHostAutoAvailabilityRequest) -> Result<ModelsHostAutoAvailabilityResult, Error> => "models.hostAutoAvailability";

    }
}

impl<'a> ClientRpcProviders<'a> {
    rpc_methods! { call_client(client);
        /// Resolves the host provider context and its diagnostics before creating a session.
        params "Inputs for resolving a host provider context."
        returns "Provider context and diagnostics for the host."
        experimental(rpc) pub async fn resolve_context(&self, params: ProviderContextResolveRequest) -> Result<ProviderContextResolveResult, Error> => "providers.resolveContext";

    }
}

impl<'a> ClientRpcRemote<'a> {
    rpc_methods! { call_client(client);
        /// Reads the Mission Control task URL that this host registered for a session, or null without a registration.
        params "Reads the task link this host registered for a session it does not own."
        returns "The runtime-registered task link for this session. The URL is null when no Mission Control attachment exists."
        experimental(rpc) pub async fn get_registered_frontend_url(&self, params: RemoteGetRegisteredFrontendUrlRequest) -> Result<RemoteGetFrontendUrlResult, Error> => "remote.getRegisteredFrontendUrl";

    }
}

rpc_children! { ClientRpcSession<'a>, client: Client;
    pub fn cafe_metrics(&self) -> ClientRpcSessionCafeMetrics<'a> = "session.cafeMetrics.*";
    pub fn canvas_source(&self) -> ClientRpcSessionCanvasSource<'a> = "session.canvasSource.*";
    pub fn event_log(&self) -> ClientRpcSessionEventLog<'a> = "session.eventLog.*";
    pub fn mcp(&self) -> ClientRpcSessionMcp<'a> = "session.mcp.*";
    pub fn mcp_source(&self) -> ClientRpcSessionMcpSource<'a> = "session.mcpSource.*";
    pub fn remote(&self) -> ClientRpcSessionRemote<'a> = "session.remote.*";
    pub fn sandbox(&self) -> ClientRpcSessionSandbox<'a> = "session.sandbox.*";
    pub fn task_analytics(&self) -> ClientRpcSessionTaskAnalytics<'a> = "session.taskAnalytics.*";
}

impl<'a> ClientRpcSessionCafeMetrics<'a> {
    rpc_methods! { call_client(client);
        /// Records live model-call events, including subagents, and root compaction events. Replaces any earlier recorder. Requires the private trusted CLI host capability.
        params "Identifies the target session."
        experimental(rpc) pub async fn attach(&self, params: SessionCafeMetricsAttachParams) -> Result<(), Error> => "session.cafeMetrics.attach", discard serde::de::IgnoredAny;

        /// Stops recording this session. Does nothing if it has no recorder. Requires the private trusted CLI host capability.
        params "Identifies the target session."
        experimental(rpc) pub async fn detach(&self, params: SessionCafeMetricsDetachParams) -> Result<(), Error> => "session.cafeMetrics.detach", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcSessionCanvasSource<'a> {
    rpc_methods! { call_client(client);
        /// Closes a canvas through its original session source. Requires the privately admitted in-process CLI host.
        params "Closes a canvas through its original owned or attached session namespace."
        experimental(rpc) pub async fn close(&self, params: CanvasSourceCloseRequest) -> Result<(), Error> => "session.canvasSource.close", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcSessionEventLog<'a> {
    rpc_methods! { call_client(client);
        /// Publishes an existing event type for an admitted controller. The runtime validates, timestamps, orders, projects, and stores the event.
        params "Publishes a controller event through the runtime-owned session log."
        returns "Runtime acceptance of a controller event."
        experimental(rpc) pub async fn publish(&self, params: SessionEventLogPublishParams) -> Result<SessionEventPublishResult, Error> => "session.eventLog.publish";

    }
}

rpc_children! { ClientRpcSessionMcp<'a>, client: Client;
    pub fn external_client(&self) -> ClientRpcSessionMcpExternalClient<'a> = "mcp.externalClient.*";
    pub fn oauth(&self) -> ClientRpcSessionMcpOauth<'a> = "mcp.oauth.*";
}

impl<'a> ClientRpcSessionMcp<'a> {
    rpc_methods! { call_client(client);
        /// Configures the built-in GitHub MCP server for the session's current auth context.
        params "Credential-free authentication identity used to configure GitHub MCP."
        returns "Result of configuring GitHub MCP."
        experimental(rpc) pub async fn configure_git_hub(&self, params: McpConfigureGitHubRequest) -> Result<McpConfigureGitHubResult, Error> => "session.mcp.configureGitHub";

    }
}

impl<'a> ClientRpcSessionMcpExternalClient<'a> {
    rpc_methods! { call_client(client);
        /// Private trusted CLI transport for a caller-owned live MCP client. Exchanges serializable advertisements, correlated tool and protocol callbacks, progress, reverse requests, cancellation, and catalog notifications. The caller retains the client and transport.
        params "Object envelope for one trusted live-client transport operation."
        returns "Operation-specific reply or a complete live-client callback frame."
        experimental(rpc) pub async fn exchange(&self, params: SessionMcpExternalClientExchangeParams) -> Result<McpExternalClientResult, Error> => "session.mcp.externalClient.exchange";

    }
}

impl<'a> ClientRpcSessionMcpOauth<'a> {
    rpc_methods! { call_client(client);
        /// Reserves a host-driven OAuth flow identity before authentication or cancellation.
        params "Correlation identity reserved before an effectful authentication request."
        experimental(rpc) pub async fn prepare_flow(&self, params: SessionMcpOauthPrepareFlowParams) -> Result<(), Error> => "session.mcp.oauth.prepareFlow", discard serde::de::IgnoredAny;

        /// Cancels an exact host-driven OAuth flow on its original session requester.
        params "Correlation identity reserved before an effectful authentication request."
        experimental(rpc) pub async fn cancel_flow(&self, params: SessionMcpOauthCancelFlowParams) -> Result<(), Error> => "session.mcp.oauth.cancelFlow", discard serde::de::IgnoredAny;

        /// Authenticates an arbitrary MCP URL through the original session credential owner, with correlated host progress and authorization callbacks.
        params "Full host-driven authentication for an arbitrary, possibly unsaved, MCP URL."
        returns "Token projection for the existing host-delegated provider."
        experimental(rpc) pub async fn authenticate(&self, params: SessionMcpOauthAuthenticateParams) -> Result<McpOauthAuthenticateResult, Error> => "session.mcp.oauth.authenticate";

        /// Checks whether the selected MCP credential owner has a valid access token.
        params "A narrow token-validity query against the chosen credential owner."
        returns "Whether the credential operation succeeded."
        experimental(rpc) pub async fn has_valid_tokens(&self, params: SessionMcpOauthHasValidTokensParams) -> Result<SessionMcpOauthHasValidTokensResult, Error> => "session.mcp.oauth.hasValidTokens";

        /// Attempts silent MCP token refresh without opening a browser.
        params "A narrow token-validity query against the chosen credential owner."
        returns "Whether the credential operation succeeded."
        experimental(rpc) pub async fn try_refresh_tokens(&self, params: SessionMcpOauthTryRefreshTokensParams) -> Result<SessionMcpOauthTryRefreshTokensResult, Error> => "session.mcp.oauth.tryRefreshTokens";

        /// Stores a confidential MCP client's static secret in its selected credential owner.
        params "Persist a confidential client's static secret without exposing token-store CRUD."
        experimental(rpc) pub async fn save_static_client_secret(&self, params: SessionMcpOauthSaveStaticClientSecretParams) -> Result<(), Error> => "session.mcp.oauth.saveStaticClientSecret", discard serde::de::IgnoredAny;

        /// Releases an explicit host-owned MCP OAuth store on its original session requester.
        params "Dispose an explicit host store without altering the session authorizer's owner."
        experimental(rpc) pub async fn dispose_store(&self, params: SessionMcpOauthDisposeStoreParams) -> Result<(), Error> => "session.mcp.oauth.disposeStore", discard serde::de::IgnoredAny;

        /// Completes a tokenless initialize handshake for an unsaved remote MCP URL, preserving session egress and the refusing authentication challenge.
        params "Tokenless initialize handshake for a possibly unsaved remote MCP server."
        returns "Outcome of the tokenless handshake, with the original challenge when available."
        experimental(rpc) pub async fn test_connection(&self, params: SessionMcpOauthTestConnectionParams) -> Result<McpOauthTestConnectionResult, Error> => "session.mcp.oauth.testConnection";

        /// Derives an MCP credential key through the selected session account and store owner.
        params "Derive a credential key through the selected account and store owner."
        returns "The selected owner's OAuth credential key."
        experimental(rpc) pub async fn store_key(&self, params: SessionMcpOauthStoreKeyParams) -> Result<SessionMcpOauthStoreKeyResult, Error> => "session.mcp.oauth.storeKey";

    }
}

impl<'a> ClientRpcSessionMcpSource<'a> {
    rpc_methods! { call_client(client);
        /// Manages the original trusted CLI host's live IDE client on the canonical session graph. Requires the private host capability and original session ownership; remote peers cannot confer first-party trust.
        params "Original-host request for a session-owned IDE bridge."
        returns "Result of an original-host IDE operation."
        experimental(rpc) pub async fn ide_client(&self, params: SessionMcpSourceIdeClientParams) -> Result<McpIdeClientResult, Error> => "session.mcpSource.ideClient";

    }
}

impl<'a> ClientRpcSessionRemote<'a> {
    rpc_methods! { call_client(client);
        /// Replaces an owned session subscription in release and restore phases. Release returns a generation so the caller can check cancellation before restore. Restore requires the same lease and generation and waits for the authoritative snapshot to apply.
        params "Request for one phase of replacing an attached session's transport subscription."
        returns "Runtime generation that fences the two subscription replacement phases."
        experimental(rpc) pub async fn reattach(&self, params: SessionRemoteReattachParams) -> Result<AhpSessionLeaseResult, Error> => "session.remote.reattach";

        /// Reads this caller's read-only AHP collaboration and pending-request projection, waiting after an unchanged revision.
        params "Reads the host-owned collaboration and pending-request projection."
        returns "A read-only host projection for clients with synchronous render paths."
        experimental(rpc) pub async fn read_projection(&self, params: SessionRemoteReadProjectionParams) -> Result<AhpSessionProjectionResult, Error> => "session.remote.readProjection";

        /// Submits one message through its originating trusted CLI host's request-owned admission callback. The runtime owns preparation, routing, and the admitted write.
        params "One trusted CLI host's message and its invocation-local admission identity."
        returns "Result of sending a user message"
        experimental(rpc) pub async fn send_with_admission(&self, params: SessionRemoteSendWithAdmissionParams) -> Result<SendResult, Error> => "session.remote.sendWithAdmission";

        /// Publishes composer or view state through an owned AHP session. The runtime coalesces updates and owns retries.
        params "Publishes this client's collaboration state through the AHP host."
        experimental(rpc) pub async fn publish_state(&self, params: SessionRemotePublishStateParams) -> Result<(), Error> => "session.remote.publishState", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcSessionSandbox<'a> {
    rpc_methods! { call_client(client);
        /// Invokes a closed sandbox operation through the session's original authenticated attachment or AHP owner. Requires a trusted in-process host and a matching runtime-owned session binding. Never falls back to the local presentation session.
        params "Request for an admitted host to use its original remote sandbox owner."
        returns "Existing result of the sandbox operation on its original transport owner."
        experimental(rpc) pub async fn invoke_owned(&self, params: SessionSandboxInvokeOwnedParams) -> Result<SandboxInvokeOwnedResult, Error> => "session.sandbox.invokeOwned";

    }
}

impl<'a> ClientRpcSessionTaskAnalytics<'a> {
    rpc_methods! { call_client(client);
        /// Judges an offline eval run's final task analytics unit before the host starts its process shutdown, and records how long that held the exit. A no-op unless the process opted in to offline eval capture. Requires the trusted in-process CLI host.
        params "Identifies the target session."
        experimental(rpc) pub async fn flush_before_exit(&self, params: SessionTaskAnalyticsFlushBeforeExitParams) -> Result<(), Error> => "session.taskAnalytics.flushBeforeExit", discard serde::de::IgnoredAny;

    }
}

/// Typed view over a [`crate::session::Session`]'s RPC namespace.
#[derive(Clone, Copy)]
pub(crate) struct SessionRpc<'a> {
    pub(crate) session: &'a dyn SessionRpcTarget,
}
