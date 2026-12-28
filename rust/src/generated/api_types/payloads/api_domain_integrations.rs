//! Auto-generated from api.schema.json — do not edit manually.

#![allow(clippy::large_enum_variant)]
#![allow(deprecated)]
#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(rustdoc::invalid_html_tags)]

use std::collections::HashMap;

use super::api_domain_shared::*;
use crate::types::{RequestId, SessionEvent, SessionId};
use serde::{Deserialize, Serialize};

experimental_wire! { wire_struct;
    /// Canvas action invocation parameters.
    pub struct CanvasActionInvokeRequest {
        /// Action name to invoke
        "actionName" => pub action_name: String,
        /// Action input
        "input" if is_none => pub input: Option<serde_json::Value>,
        /// Open canvas instance identifier
        "instanceId" => pub instance_id: String,
    }

    /// Canvas action invocation result.
    pub struct CanvasActionInvokeResult {
        /// Provider-supplied action result
        "result" if is_none => pub result: Option<serde_json::Value>,
    }

    /// Canvas close parameters.
    pub struct CanvasCloseRequest {
        /// Open canvas instance identifier
        "instanceId" => pub instance_id: String,
    }

    /// Host capabilities
    pub struct CanvasHostContextCapabilities {
        /// Whether canvas rendering is supported
        "canvases" if is_none => pub canvases: Option<bool>,
    }

    /// Host context supplied by the runtime.
    pub struct CanvasHostContext {
        /// Host capabilities
        "capabilities" if is_none => pub capabilities: Option<CanvasHostContextCapabilities>,
    }

    /// Declared canvases available in this session.
    pub struct CanvasList {
        /// Declared canvases available in this session
        "canvases" => pub canvases: Vec<DiscoveredCanvas>,
    }

    /// Live open-canvas snapshot.
    pub struct CanvasListOpenResult {
        /// Currently open canvas instances
        "openCanvases" => pub open_canvases: Vec<OpenCanvasInstance>,
    }

    /// Canvas open parameters.
    pub struct CanvasOpenRequest {
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Owning provider identifier. Optional when the canvasId is unique across providers; required to disambiguate when multiple providers register the same canvasId.
        "extensionId" if is_none => pub extension_id: Option<String>,
        /// Canvas open input
        "input" if is_none => pub input: Option<serde_json::Value>,
        /// Caller-supplied stable instance identifier
        "instanceId" => pub instance_id: String,
    }

    /// Session context supplied by the runtime.
    pub struct CanvasSessionContext {
        /// Active session working directory, when known.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Canvas close parameters sent to the provider.
    pub struct CanvasProviderCloseRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Canvas instance identifier
        "instanceId" => pub instance_id: String,
        /// Host context supplied by the runtime.
        "host" if is_none => pub host: Option<CanvasHostContext>,
        /// Session context supplied by the runtime.
        "session" if is_none => pub session: Option<CanvasSessionContext>,
    }

    /// Canvas action invocation parameters sent to the provider.
    pub struct CanvasProviderInvokeActionRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Canvas instance identifier
        "instanceId" => pub instance_id: String,
        /// Action name to invoke
        "actionName" => pub action_name: String,
        /// Action input
        "input" if is_none => pub input: Option<serde_json::Value>,
        /// Host context supplied by the runtime.
        "host" if is_none => pub host: Option<CanvasHostContext>,
        /// Session context supplied by the runtime.
        "session" if is_none => pub session: Option<CanvasSessionContext>,
    }

    /// Canvas open parameters sent to the provider.
    pub struct CanvasProviderOpenRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Stable caller-supplied canvas instance identifier
        "instanceId" => pub instance_id: String,
        /// Canvas open input
        "input" if is_none => pub input: Option<serde_json::Value>,
        /// Host context supplied by the runtime.
        "host" if is_none => pub host: Option<CanvasHostContext>,
        /// Session context supplied by the runtime.
        "session" if is_none => pub session: Option<CanvasSessionContext>,
    }

    /// Internal canvas provider registration parameters.
    pub struct CanvasProviderRegisterRequest {
        /// Canvas contributions supplied by the provider
        "canvases" => pub canvases: Vec<serde_json::Value>,
        /// Connection identifier for callback routing
        "connectionId" => pub connection_id: String,
        /// Provider metadata supplied by the host
        "info" => pub info: serde_json::Value,
    }

    /// Internal canvas provider unregistration parameters.
    pub struct CanvasProviderUnregisterRequest {
        /// Connection identifier to unregister
        "connectionId" => pub connection_id: String,
    }

    /// Closes a canvas through its original owned or attached session namespace.
    pub struct CanvasSourceCloseRequest {
        /// Exact authenticated local attachment identifier. Omit for the SDK connection's owned session.
        "attachId" if is_none => pub attach_id: Option<i64>,
        /// Open canvas instance identifier
        "instanceId" => pub instance_id: String,
    }

    /// A presented handle was not accepted. Handles are runtime-instance scoped, TTL-bound, and single-use, so each way of failing is reported distinctly.
    pub struct CatalogHandleRejectedError {
        /// Which kind of handle was presented.
        "handleType" => pub handle_type: CatalogHandleType,
        /// Discriminator: a handle was rejected
        "kind" => pub kind: CatalogHandleRejectedErrorKind,
        /// Human-readable explanation, safe to surface. Never contains the handle itself, nor a query, URL, or secret.
        "message" => pub message: String,
        /// Why the handle was rejected.
        "reason" => pub reason: CatalogHandleRejectionReason,
    }

    /// The candidate is discoverable but cannot be installed. `application/ai-skill` resolves here, because it stays searchable while remaining typed non-installable.
    pub struct CatalogNotInstallableError {
        /// Discriminator: the candidate cannot be installed
        "kind" => pub kind: CatalogNotInstallableErrorKind,
        /// Human-readable explanation, safe to surface. Never contains a query, URL, handle, or secret.
        "message" => pub message: String,
        /// Why the candidate cannot be installed.
        "reason" => pub reason: CatalogNotInstallableReason,
    }

    /// No transport this runtime can use is available for the requested server.
    pub struct CatalogUnavailableTransportError {
        /// Discriminator: no usable transport is available
        "kind" => pub kind: CatalogUnavailableTransportErrorKind,
        /// Human-readable explanation, safe to surface. Never contains a query, URL, handle, or secret.
        "message" => pub message: String,
        /// Why no transport could be offered.
        "reason" => pub reason: CatalogUnavailableTransportReason,
    }

    /// Concrete configuration file containing an MCP server declaration.
    pub struct McpSourceFile {
        /// RFC 6901 JSON Pointer to the server declaration, when known
        "jsonPointer" if is_none => pub json_pointer: Option<String>,
        /// Canonical file URI for the configuration document
        "uri" => pub uri: String,
    }

    /// Plugin identity associated with an MCP server declaration.
    pub struct McpSourcePlugin {
        /// Canonical plugin identity
        "id" => pub id: String,
        /// Human-readable plugin name, when available
        "name" if is_none => pub name: Option<String>,
        /// Plugin version, when available
        "version" if is_none => pub version: Option<String>,
    }

    /// Canonical identity and location of the effective MCP server declaration. The declaration is uniquely addressed by this source id together with the discovered server name.
    pub struct McpSourceRef {
        /// Open semantic editability identifier. Known values are editable and read-only.
        "editability" => pub editability: String,
        /// Configuration file location, when the declaration is file-backed.
        "file" if is_none => pub file: Option<McpSourceFile>,
        /// Opaque stable identity for the configuration source. Clients must not parse this value.
        "id" => pub id: String,
        /// Open source-kind identifier. Known values include user, workspace, invocation, plugin, builtin, and device-registry.
        "kind" => pub kind: String,
        /// Plugin identity, when the declaration is plugin-provided.
        "plugin" if is_none => pub plugin: Option<McpSourcePlugin>,
    }

    /// Slim input shape for extension_context attachments; identity fields are runtime-derived.
    pub struct ExtensionContextPushInput {
        /// Caller-supplied JSON payload (required, may be null but not undefined)
        "payload" => pub payload: serde_json::Value,
        /// Human-readable composer pill label
        "title" => pub title: String,
        /// Attachment type discriminator
        "type" => pub r#type: ExtensionContextPushInputType,
    }

    /// Opaque integrator-owned process launch profile for one extension entrypoint.
    pub struct ExtensionLaunchProfile {
        /// Opaque integrator-defined arguments passed to the executable. The runtime does not append the extension entrypoint.
        "args" => pub args: Vec<String>,
        /// Opaque integrator-defined environment variables. Runtime-owned COPILOT_SDK_PATH, SESSION_ID, and COPILOT_EXTENSION_PARENT_PID values take precedence.
        "env" => pub env: HashMap<String, String>,
        /// Executable used to launch the extension entrypoint.
        "executable" => pub executable: String,
    }

    /// A discovered extension entrypoint that the registered integrator may classify and resolve to an opaque launch profile.
    pub struct ExtensionLaunchProviderResolveRequest {
        /// Source-qualified extension identifier.
        "id" => pub id: String,
        /// Absolute path to the discovered extension entrypoint.
        "modulePath" => pub module_path: String,
        /// Human-readable extension name.
        "name" => pub name: String,
        /// Discovery source for the extension entrypoint.
        "source" => pub source: ExtensionSource,
    }

    /// The launch profile for a supported entrypoint. Omit launch when the provider does not support the entrypoint.
    pub struct ExtensionLaunchProviderResolveResult {
        /// Opaque launch profile, omitted when this provider does not support the entrypoint.
        "launch" if is_none => pub launch: Option<ExtensionLaunchProfile>,
    }

    /// Runtime support and session-context standalone executable extension policy.
    pub struct ExtensionManagedPolicy {
        /// Executable entries discovered from this session's runtime-verified eligible plugins. Under plugin_only, independently launched targets must match these entry paths; an external package, a caller-supplied plugin label, or a synthetic transport bootstrap does not establish eligibility. Empty while pending or when no extension controller is configured.
        "eligiblePluginEntries" => pub eligible_plugin_entries: Vec<EligiblePluginExtensionEntry>,
        /// Extension policy enforcement contract version. Version 1 includes standalone discovery, launch admission, and live-policy revocation.
        "enforcementVersion" => pub enforcement_version: i64,
        /// Source categories permitted by the effective managed extension policy. This report does not include user enablement, session source selection, plugin activation, discovered entries, or launch approval. Null means managed policy is unresolved. Omission means the runtime does not support this report.
        "managedAllowedSources" if is_none => pub managed_allowed_sources: Option<Vec<ManagedExtensionSource>>,
        /// Whether standalone extensions are allowed, prohibited by plugin-only policy, or pending unresolved managed policy.
        "standalone" => pub standalone: StandaloneExtensionAdmission,
    }

    /// Host-owned extension installation inputs. The runtime retains the service, process policy, and connection lifecycle.
    pub(crate) struct ExtensionsConfigureRequest {
        /// Environment names excluded from inherited child environments.
        "blockedEnv" => pub blocked_env: Vec<String>,
        /// Source-qualified extension identifiers disabled by the host.
        "disabledIds" => pub disabled_ids: Vec<String>,
        /// Whether disabled identifiers follow the persisted settings on subsequent reloads.
        "disabledIdsFromSettings" => pub disabled_ids_from_settings: bool,
        /// Whether this host offers the extension management tools to the model.
        "exposeManagementTools" if is_none => pub expose_management_tools: Option<bool>,
        /// Configuration home used for extension discovery and logs.
        "homeDirectory" => pub home_directory: String,
        /// Discovery sources allowed by workspace trust. Omit to permit every policy-eligible source.
        "includeSources" if is_none => pub include_sources: Option<Vec<String>>,
        /// Existing runtime startup barrier to settle with this installation.
        "initialStartupToken" if is_none => pub initial_startup_token: Option<String>,
        /// Whether installation starts extension processes.
        "launchProcesses" => pub launch_processes: bool,
        /// Whether extension management tools can change extension state.
        "managementToolsEnabled" => pub management_tools_enabled: bool,
        /// Project root used for extension discovery.
        "projectRoot" => pub project_root: String,
        /// Whether unchanged activations survive this installation.
        "retainProcessesIfUnchanged" => pub retain_processes_if_unchanged: bool,
        /// SDK module path supplied to extension children.
        "sdkPath" => pub sdk_path: String,
        /// Session state directory, when workspace storage is enabled.
        "sessionStatePath" if is_none => pub session_state_path: Option<String>,
        /// Settings file used to persist extension preferences.
        "settingsPath" if is_none => pub settings_path: Option<String>,
        /// Working directory used for extension discovery and child processes.
        "workingDirectory" => pub working_directory: String,
    }

    /// Source-qualified extension identifier to disable for the session.
    pub struct ExtensionsDisableRequest {
        /// Source-qualified extension ID to disable
        "id" => pub id: String,
    }

    /// Source-qualified extension identifier to enable for the session.
    pub struct ExtensionsEnableRequest {
        /// Source-qualified extension ID to enable
        "id" => pub id: String,
    }

    /// Canonical extension policy and readiness for an existing local session.
    pub(crate) struct ExtensionsHostState {
        /// Configuration directory from the canonical session settings, when set.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Extension configuration, session negotiation, or initial extension startup remains active.
        "initialStartupPending" => pub initial_startup_pending: bool,
        /// Retained extension outcome when the original application supplies readiness.
        "reconciliation" if is_none => pub reconciliation: Option<ExtensionsHostReconciliation>,
        /// An SDK create or resume explicitly disabled extensions for this session.
        "userOptedOut" => pub user_opted_out: bool,
    }

    /// Session-owned extension source overrides. These do not enable extensions or activate plugins.
    pub struct ExtensionSources {
        /// Permit extensions from otherwise-active plugins, including bundles. Defaults to true; other plugin contributions are unaffected.
        "plugins" if is_none => pub plugins: Option<bool>,
        /// Discover project extensions when true; exclude them when false. Omission preserves existing discovery and trust checks.
        "project" if is_none => pub project: Option<bool>,
        /// Permit session-owned extensions, including agent-authored extensions. Defaults to true; management and file authoring are unaffected.
        "session" if is_none => pub session: Option<bool>,
        /// Discover personal extensions when true; exclude them when false. Omission preserves existing discovery.
        "user" if is_none => pub user: Option<bool>,
    }

    /// Session-scoped extension identifiers to disable without modifying persisted user settings.
    pub struct ExtensionsSetDisabledRequest {
        /// Source-qualified extension IDs to disable for this session only (for example, `user:my-ext`). Replaces this session's prior per-session override list and composes restrictively (union) with persisted global disables and managed policy.
        "ids" => pub ids: Vec<String>,
    }

    /// The live extension management gate for the current session service.
    pub(crate) struct ExtensionsSetManagementToolsRequest {
        /// Whether extension management tools can change extension state.
        "enabled" => pub enabled: bool,
    }

    /// One Registry string-valued configuration entry for the selected transport.
    pub struct McpInstallationInput {
        /// Exact category declared by the selected choice.
        "category" => pub category: McpPlanValueCategory,
        /// Exact key declared by the selected choice.
        "key" => pub key: String,
        /// Explicit non-secret value. Secret placeholders use a separate input channel.
        "value" => pub value: String,
    }

    /// Applies exactly one previously prepared operation on its original connection.
    pub struct McpApplyInstallRequest {
        /// Capabilities required by the original prepared operation.
        "contract" => pub contract: CatalogClientContract,
        /// Runtime-issued ID already returned by prepareInstall, never reused or rebound.
        "operationId" => pub operation_id: String,
        /// Same existing attached or privately borrowed session as preparation.
        "policySessionId" => pub policy_session_id: String,
    }

    /// One-use application of the exact retained removal plan.
    pub struct McpApplyUninstallRequest {
        /// Required authenticated bound installation capabilities.
        "contract" => pub contract: CatalogClientContract,
        /// Opaque original removal plan, consumed once.
        "planHandle" => pub plan_handle: String,
        /// Same existing selected session as removal preparation.
        "policySessionId" => pub policy_session_id: String,
    }

    /// MCP server, tool name, and arguments to invoke from an MCP App view.
    pub struct McpAppsCallToolRequest {
        /// MCP tools/call request metadata, forwarded separately from tool arguments. Host-owned progress tokens and protocol metadata take precedence.
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Tool arguments
        "arguments" if is_none => pub arguments: Option<HashMap<String, serde_json::Value>>,
        /// **Required.** Server whose ui:// view issued the request. Per SEP-1865 ('callable by the app from this server only'), the call is rejected when this differs from `serverName`, and rejected outright when missing.
        "originServerName" => pub origin_server_name: String,
        /// MCP server hosting the tool
        "serverName" => pub server_name: String,
        /// MCP tool name
        "toolName" => pub tool_name: String,
    }

    /// MCP server to diagnose MCP Apps wiring for.
    pub struct McpAppsDiagnoseRequest {
        /// MCP server to probe
        "serverName" => pub server_name: String,
    }

    /// Diagnostic snapshot of MCP Apps wiring for the named server.
    pub struct McpAppsDiagnoseResult {
        /// Capability negotiation snapshot
        "capability" => pub capability: McpAppsDiagnoseCapability,
        /// What the server returned for this session
        "server" => pub server: McpAppsDiagnoseServer,
    }

    /// Current host context advertised to MCP App guests.
    pub struct McpAppsHostContext {
        /// Current host context
        "context" => pub context: McpAppsHostContextDetails,
    }

    /// MCP server to list app-callable tools for.
    pub struct McpAppsListToolsRequest {
        /// **Required.** Server whose ui:// view issued the request. Per SEP-1865 ('callable by the app from this server only'), the call is rejected when this differs from `serverName`, and rejected outright when missing.
        "originServerName" => pub origin_server_name: String,
        /// MCP server hosting the app
        "serverName" => pub server_name: String,
    }

    /// App-callable tools from the named MCP server.
    pub struct McpAppsListToolsResult {
        /// App-callable tools from the server
        "tools" => pub tools: Vec<HashMap<String, serde_json::Value>>,
    }

    /// MCP server and resource URI to fetch.
    pub struct McpAppsReadResourceRequest {
        /// Name of the MCP server hosting the resource
        "serverName" => pub server_name: String,
        /// Resource URI (typically ui://...)
        "uri" => pub uri: String,
    }

    /// Resource contents returned by the MCP server.
    pub struct McpAppsReadResourceResult {
        /// Resource contents returned by the server
        "contents" => pub contents: Vec<McpAppsResourceContent>,
    }

    /// Host context advertised to MCP App guests
    pub struct McpAppsSetHostContextDetails {
        /// Display modes the host supports
        "availableDisplayModes" if is_none => pub available_display_modes: Option<Vec<McpAppsSetHostContextDetailsAvailableDisplayMode>>,
        /// Current display mode (SEP-1865)
        "displayMode" if is_none => pub display_mode: Option<McpAppsSetHostContextDetailsDisplayMode>,
        /// BCP-47 locale, e.g. 'en-US'
        "locale" if is_none => pub locale: Option<String>,
        /// Platform type for responsive design
        "platform" if is_none => pub platform: Option<McpAppsSetHostContextDetailsPlatform>,
        /// UI theme preference per SEP-1865
        "theme" if is_none => pub theme: Option<McpAppsSetHostContextDetailsTheme>,
        /// IANA timezone, e.g. 'America/New_York'
        "timeZone" if is_none => pub time_zone: Option<String>,
        /// Host application identifier
        "userAgent" if is_none => pub user_agent: Option<String>,
    }

    /// Host context to advertise to MCP App guests.
    pub struct McpAppsSetHostContextRequest {
        /// Host context advertised to MCP App guests
        "context" => pub context: McpAppsSetHostContextDetails,
    }

    /// Invokes a tool on a session MCP server through the server's permission policy.
    pub struct McpCallToolRequest {
        /// MCP tool arguments.
        "arguments" => pub arguments: serde_json::Value,
        /// Registered MCP server name.
        "serverName" => pub server_name: String,
        /// Unprefixed MCP tool name.
        "toolName" => pub tool_name: String,
    }

    /// The requestId previously passed to executeSampling that should be cancelled.
    pub struct McpCancelSamplingExecutionParams {
        /// The requestId previously passed to executeSampling that should be cancelled
        "requestId" => pub request_id: RequestId,
    }

    /// Indicates whether an in-flight sampling execution with the given requestId was found and cancelled.
    pub struct McpCancelSamplingExecutionResult {
        /// True if an in-flight execution with the given requestId was found and signalled to cancel. False when no such execution is in flight (already completed, never started, or cancelled by another caller).
        "cancelled" => pub cancelled: bool,
    }

    /// Apply the host's Computer Use platform overlay without starting a server.
    pub(crate) struct McpComputerUseApplyConfigurationRequest {
        /// Disabled servers after invocation precedence.
        "disabledServers" => pub disabled_servers: Vec<String>,
        /// Explicitly enabled servers.
        "enabledServers" => pub enabled_servers: Vec<String>,
        /// Complete server map, including provenance and fields unknown to older clients.
        "servers" => pub servers: serde_json::Value,
    }

    /// Effective configuration after the existing platform overlay.
    pub(crate) struct McpComputerUseApplyConfigurationResult {
        /// Effective disabled server names.
        "disabledServers" => pub disabled_servers: Vec<String>,
        /// Server map with only the platform overlay's changes.
        "servers" => pub servers: serde_json::Value,
    }

    /// MCP server name and configuration to add to user configuration.
    pub struct McpConfigAddRequest {
        /// MCP server configuration (stdio process or remote HTTP/SSE)
        "config" => pub config: serde_json::Value,
        /// Unique name for the MCP server
        "name" => pub name: String,
    }

    /// Validates and combines additional MCP documents in source order.
    pub(crate) struct McpConfigComposeAdditionalRequest {
        /// Documents in low-to-high precedence order.
        "sources" => pub sources: Vec<McpAdditionalConfigSource>,
    }

    /// Validated additional MCP servers in source precedence order. Runtime-owned filtering remains outside the serialized document.
    pub struct McpConfigComposeAdditionalResult {
        /// Server names mapped to their validated document configuration.
        "mcpServers" => pub mcp_servers: HashMap<String, serde_json::Value>,
    }

    /// MCP server names to disable for new sessions.
    pub struct McpConfigDisableRequest {
        /// Names of MCP servers to disable. Each server is added to the persisted disabled list so new sessions skip it. Already-disabled names are ignored. Active sessions keep their current connections until they end.
        "names" => pub names: Vec<String>,
    }

    /// MCP server names to enable for new sessions.
    pub struct McpConfigEnableRequest {
        /// Names of MCP servers to enable. Each server is removed from the persisted disabled list so new sessions spawn it. Unknown or already-enabled names are ignored.
        "names" => pub names: Vec<String>,
    }

    /// One regular JSON file in the MCP configuration directory.
    pub(crate) struct McpConfigFile {
        /// Birth time in milliseconds since the Unix epoch, using the existing platform fallback when unavailable.
        "birthtimeMs" => pub birthtime_ms: f64,
        /// File name relative to the MCP configuration directory.
        "file" => pub file: String,
        /// Modification time in milliseconds since the Unix epoch.
        "mtimeMs" => pub mtime_ms: f64,
    }

    /// MCP configuration directory selection for metadata enumeration.
    pub(crate) struct McpConfigFilesRequest {
        /// Configuration root override. Omitted uses the host's root without changing its authentication owner.
        "configDir" if is_none => pub config_dir: Option<String>,
    }

    /// Regular JSON files in the MCP configuration directory, newest modification time first. Unreadable or absent directories return an empty list.
    pub(crate) struct McpConfigFilesResult {
        /// File metadata with stable ordering for equal whole-millisecond modification times.
        #[doc(hidden)]
        "files" => pub(crate) files: Vec<McpConfigFile>,
    }

    /// Selects an explicit user MCP configuration root without changing the connection owner.
    pub(crate) struct McpConfigForConfigDirRequest {
        /// Configuration root containing the user MCP document.
        "configDir" => pub config_dir: String,
    }

    /// Optional configuration root for user MCP servers. Omission retains the connection's root.
    pub struct McpConfigListRequest {
        /// Configuration root containing the user MCP document. Only trusted hosts or direct SDK callers can override it.
        "configDir" if is_none => pub config_dir: Option<String>,
    }

    /// Read-only MCP configuration composition from explicit source inventories. The result grants no execution authority.
    pub(crate) struct McpConfigMergeSourcesRequest {
        /// Additional MCP configuration, merged after the other sources.
        "additionalConfig" if is_none => pub additional_config: Option<serde_json::Value>,
        /// Host-bundled plugin records, below user and workspace configuration.
        "builtinPlugins" if is_none => pub builtin_plugins: Option<Vec<serde_json::Value>>,
        /// Configuration root for the user MCP document.
        "configDir" => pub config_dir: String,
        /// Include workspace files only where the runtime confirms folder trust.
        "includeWorkspaceSources" if is_none => pub include_workspace_sources: Option<bool>,
        /// Resolved installed, live, and explicit plugin records in precedence order.
        "installedPlugins" if is_none => pub installed_plugins: Option<Vec<serde_json::Value>>,
        /// Repository boundary for upward workspace discovery.
        "repoRoot" if is_none => pub repo_root: Option<String>,
        /// Folder-trust decision already resolved by an admitted in-process CLI host.
        /// Other clients must omit this field and use runtime folder-trust discovery.
        "resolvedWorkspaceTrust" if is_none => pub resolved_workspace_trust: Option<bool>,
        /// Working directory for workspace discovery and relative source references.
        "workingDirectory" => pub working_directory: String,
    }

    /// The composed MCP configuration and all omitted-source diagnostics.
    pub(crate) struct McpConfigMergeSourcesResult {
        /// The complete merged configuration, including source provenance.
        "config" => pub config: serde_json::Value,
        /// Registry servers disabled because their MSIX container is unavailable.
        "odrMsixDisabledServerNames" => pub odr_msix_disabled_server_names: Vec<String>,
        /// Server names discovered through the on-device registry.
        "odrServerNames" => pub odr_server_names: Vec<String>,
        /// Plugin MCP config files or server entries omitted as invalid, as the loader's messages; absent when none.
        "pluginConfigErrors" if is_none => pub plugin_config_errors: Option<Vec<String>>,
        /// Invalid user entries omitted while valid siblings remained.
        #[doc(hidden)]
        "userConfigErrors" => pub(crate) user_config_errors: Vec<McpConfigSourceDiagnostic>,
        /// Workspace files or entries that did not load.
        #[doc(hidden)]
        "workspaceErrors" => pub(crate) workspace_errors: Vec<McpConfigSourceDiagnostic>,
    }

    /// Persisted MCP document or fresh raw membership selection. Does not change the existing normalized list response.
    pub(crate) struct McpConfigReadRequest {
        /// Configuration root override. Omitted uses the host's root without changing its authentication owner.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Configuration name beneath mcp-config. Omitted or empty selects mcp-config.json, with the existing extensionless fallback.
        "subDir" if is_none => pub sub_dir: Option<String>,
        /// Result view. Omitted or document returns persisted JSON. Membership returns fresh raw user names without reading or clearing the validated cache.
        #[doc(hidden)]
        "view" if is_none => pub(crate) view: Option<McpConfigReadView>,
    }

    /// Persisted MCP document or raw user membership. Separate from the existing normalized list result to preserve public SDK construction patterns.
    pub(crate) struct McpConfigReadResult {
        /// Validated persisted JSON, including unknown document fields. Present only for the document view when the file exists. Installation-owned entries are visible only to the admitted host.
        "configJson" if is_none => pub config_json: Option<String>,
        /// Fresh raw user server names, including invalid entries and excluding installation-owned entries. Present only for the membership view.
        "names" if is_none => pub names: Option<Vec<String>>,
    }

    /// MCP server name to remove from user configuration.
    pub struct McpConfigRemoveRequest {
        /// OAuth Client ID Metadata Document URL whose persisted credentials should also be removed.
        "authClientIdMetadataUrl" if is_none => pub auth_client_id_metadata_url: Option<String>,
        /// Name of the MCP server to remove
        "name" => pub name: String,
    }

    /// The session's host-provided MCP configuration and its reload revision.
    pub(crate) struct McpConfigState {
        /// Whether a host-driven MCP load has completed for this session.
        "ensured" => pub ensured: bool,
        /// The built-in GitHub MCP tool configuration, when one is set.
        "githubMcpToolConfig" if is_none => pub github_mcp_tool_config: Option<serde_json::Value>,
        /// Whether the user widened the built-in GitHub MCP tool surface.
        "githubMcpUserOverride" => pub github_mcp_user_override: bool,
        /// The host-provided MCP server map, when one is set.
        "mcpServers" if is_none => pub mcp_servers: Option<serde_json::Value>,
        /// Whether this session owns its MCP host rather than borrowing a parent host.
        "ownsHost" => pub owns_host: bool,
        /// Opaque reload revision. With `awaitReload`, the revision of the admitted configuration. Without it, a readiness token that also changes while managed MCP policy input is pending.
        "reloadRevision" => pub reload_revision: String,
    }

    /// MCP server name and replacement configuration to write to user configuration.
    pub struct McpConfigUpdateRequest {
        /// MCP server configuration (stdio process or remote HTTP/SSE)
        "config" => pub config: serde_json::Value,
        /// Name of the MCP server to update
        "name" => pub name: String,
    }

    /// Effective MCP configuration with optional live observations from matching already materialized servers.
    pub struct McpConfiguredServerList {
        /// Effective configured MCP servers.
        "servers" => pub servers: Vec<McpConfiguredServer>,
    }

    /// Credential-free authentication identity used to configure GitHub MCP.
    pub(crate) struct McpConfigureGitHubRequest {
        /// Credential-free authentication identity for GitHub MCP configuration. The field retains its legacy opaque schema for compatibility.
        #[doc(hidden)]
        "authInfo" => pub(crate) auth_info: serde_json::Value,
    }

    /// Result of configuring GitHub MCP.
    pub struct McpConfigureGitHubResult {
        /// Whether GitHub MCP configuration changed.
        "changed" => pub changed: bool,
    }

    /// Atomic bulk MCP document write. Uses the same runtime-owned installation leases, validation, metadata preservation, and cache update as persisted configuration writes.
    pub(crate) struct McpConfigWriteRequest {
        /// Configuration root override. Omitted uses the host's root without changing its authentication owner.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Complete MCP configuration JSON document. Unknown top-level fields remain intact. Invalid server entries use the existing persistence validation rules.
        "configJson" => pub config_json: String,
        /// Configuration name beneath mcp-config. Omitted or empty selects mcp-config.json, with the existing extensionless fallback.
        "subDir" if is_none => pub sub_dir: Option<String>,
    }

    /// Name of the MCP server to disable for the session.
    pub struct McpDisableRequest {
        /// Required for an owned installation; omission preserves only manual-server behaviour.
        "expectedInstallationId" if is_none => pub expected_installation_id: Option<String>,
        /// Name of the MCP server to disable
        "serverName" => pub server_name: String,
    }

    /// Plugin-only MCP configuration preview, without ambient user or workspace servers.
    pub struct McpDiscoverPluginServersRequest {
        /// Names selected from the runtime's registered builtins, regardless of their enabled defaults.
        /// Preview does not activate plugins. Requests cannot attest builtin roots.
        "builtinPluginNames" if is_none => pub builtin_plugin_names: Option<Vec<String>>,
        /// Configuration directory override. Omission uses the server context.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Host home directory. Omission uses the runtime home directory.
        "homeDirectory" if is_none => pub home_directory: Option<String>,
        /// Explicit non-builtin plugin records to inspect.
        "installedPlugins" => pub installed_plugins: Vec<InstalledPlugin>,
    }

    /// Optional working directory used as context for MCP server discovery.
    pub struct McpDiscoverRequest {
        /// Whether to include canonical effectiveSource metadata for each discovered server. Callers must opt in so protocol-3 clients retain the legacy closed response shape.
        "includeEffectiveSource" if is_none => pub include_effective_source: Option<bool>,
        /// Working directory used as context for discovery (e.g., plugin resolution)
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// A nonfatal discovery problem. Paths and messages are untrusted display text and can contain private configuration data.
    pub struct McpDiscoveryDiagnostic {
        /// Problem detail for display. Clients must sanitize terminal control characters before printing it.
        "message" => pub message: String,
        /// Configuration path when the problem concerns a file.
        "path" if is_none => pub path: Option<String>,
        /// Machine-readable reason, such as invalid-server, malformed, unreadable, timeout, or unavailable.
        "reason" => pub reason: String,
        /// Source of the diagnostic, such as user, workspace, plugin, builtin, auth, or policy.
        "source" => pub source: String,
    }

    /// MCP servers discovered from user, workspace, plugin, and built-in sources.
    pub struct McpDiscoverResult {
        /// Discovery warnings, present only when includeConfiguration is true. Empty when discovery has no warnings.
        "diagnostics" if is_none => pub diagnostics: Option<Vec<McpDiscoveryDiagnostic>>,
        /// MCP servers discovered from all sources
        "servers" => pub servers: Vec<DiscoveredMcpServer>,
    }

    /// Discovered configuration for a registered in-process MCP bridge.
    pub struct McpDiscoveryMemoryConfig {
        /// Configuration warnings recorded while loading the server.
        "configWarnings" if is_none => pub config_warnings: Option<Vec<String>>,
        /// Controls whether tools can be loaded on demand.
        "deferTools" if is_none => pub defer_tools: Option<McpServerConfigDeferTools>,
        /// Whether secret masking is disabled for calls to this server.
        "disableSecretMasking" if is_none => pub disable_secret_masking: Option<bool>,
        /// Whether persisted tool snapshots are disabled.
        "disableToolCache" if is_none => pub disable_tool_cache: Option<bool>,
        /// Optional human-readable server name.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Event types this server receives as Copilot notifications.
        "events" if is_none => pub events: Option<Vec<String>>,
        /// Tool names excluded after the include filter is applied.
        "excludeTools" if is_none => pub exclude_tools: Option<Vec<String>>,
        /// Content filtering mode to apply to this server's tools.
        "filterMapping" if is_none => pub filter_mapping: Option<serde_json::Value>,
        /// Whether this server is a built-in fallback.
        "isDefaultServer" if is_none => pub is_default_server: Option<bool>,
        /// Copilot notification types this server may send to the host.
        "notifications" if is_none => pub notifications: Option<Vec<String>>,
        /// Set to `true` to use default OIDC settings.
        "oidc" if is_none => pub oidc: Option<serde_json::Value>,
        /// Telemetry-obfuscation policy for this server's tools.
        "safeForTelemetry" if is_none => pub safe_for_telemetry: Option<serde_json::Value>,
        /// Indicates a registered in-process MCP bridge, not a serializable server instance.
        "serverInstance" => pub server_instance: bool,
        /// Milliseconds this server may spend connecting before the CLI warns that it is taking longer than expected. Presentation only: it does not change how long the connection is allowed to take.
        "slowConnectionThresholdMs" if is_none => pub slow_connection_threshold_ms: Option<i64>,
        /// The origin of this server configuration.
        "source" if is_none => pub source: Option<McpServerSource>,
        /// Source file path recorded while loading the config.
        "sourcePath" if is_none => pub source_path: Option<String>,
        /// Plugin that provided this server.
        "sourcePlugin" if is_none => pub source_plugin: Option<String>,
        /// Whether the providing plugin uses the Open Plugin Spec.
        "sourcePluginSpec" if is_none => pub source_plugin_spec: Option<bool>,
        /// Version of the plugin that provided this server.
        "sourcePluginVersion" if is_none => pub source_plugin_version: Option<String>,
        /// Timeout in milliseconds for tool discovery and tool calls.
        "timeout" if is_none => pub timeout: Option<i64>,
        /// Tools to include. Defaults to all tools if not specified.
        "tools" if is_none => pub tools: Option<Vec<String>>,
        /// In-process MCP transport.
        "type" => pub r#type: McpDiscoveryMemoryConfigType,
    }

    /// Name of the MCP server to enable for the session.
    pub struct McpEnableRequest {
        /// Exact receipt identity for explicit owned activation in this session.
        "expectedInstallationId" if is_none => pub expected_installation_id: Option<String>,
        /// Name of the MCP server to enable
        "serverName" => pub server_name: String,
    }

    /// Identifiers and raw MCP CreateMessageRequest params used to run a sampling inference.
    pub struct McpExecuteSamplingParams {
        /// The original MCP JSON-RPC request ID (string or number). Used by the runtime to correlate the inference with the originating MCP request for telemetry; this is distinct from `requestId` (which is the schema-level cancellation handle).
        "mcpRequestId" => pub mcp_request_id: serde_json::Value,
        /// Raw MCP CreateMessageRequest params, as received in the `sampling.requested` event. Treated as opaque at the schema layer; the runtime converts the embedded MCP messages into the OpenAI chat-completion shape internally.
        "request" => pub request: McpExecuteSamplingRequest,
        /// Caller-provided unique identifier for this sampling execution. Use this same ID with cancelSamplingExecution to cancel the in-flight call. Must be unique within the session for the lifetime of the call.
        "requestId" => pub request_id: RequestId,
        /// Name of the MCP server that initiated the sampling request
        "serverName" => pub server_name: String,
    }

    /// Object envelope for one trusted live-client transport operation.
    pub struct McpExternalClientExchangeRequest {
        /// The operation and its serializable arguments.
        "request" => pub request: serde_json::Value,
    }

    /// Operation-specific reply or a complete live-client callback frame.
    pub struct McpExternalClientResult {
        /// Operation-specific reply or callback frame. A null next value closes the channel.
        /// Memory opens return bridgeId, completion returns registered, and next returns
        /// {"kind":"memory","frameJson":"..."} for each complete client-to-server packet.
        "value" => pub value: serde_json::Value,
    }

    /// A caller-owned client's serializable MCP advertisement.
    pub struct McpExternalClientSnapshot {
        /// Original server configuration for policy and tool selection.
        "config" if is_none => pub config: Option<serde_json::Value>,
        /// Initialize instructions from the caller-owned MCP server.
        "instructions" if is_none => pub instructions: Option<String>,
        /// Backing server capabilities, not client capabilities.
        "serverCapabilities" if is_none => pub server_capabilities: Option<serde_json::Value>,
        /// MCP server name.
        "serverName" => pub server_name: String,
        /// MCP server version.
        "serverVersion" => pub server_version: String,
        /// Complete MCP tool descriptors, without executable JavaScript.
        "tools" => pub tools: Vec<serde_json::Value>,
    }

    /// Selects whether the MCP configuration state read waits for an in-flight reload.
    pub(crate) struct McpGetConfigStateRequest {
        /// Wait until no reload holds the session's MCP reload lock, then read the admitted configuration and its reload revision. When omitted or false, read the current state without waiting.
        "awaitReload" if is_none => pub await_reload: Option<bool>,
    }

    /// One invocation's GitHub MCP tool overrides.
    pub(crate) struct McpGitHubInvocationToolOptions {
        /// Additional tools.
        "additionalTools" if is_none => pub additional_tools: Option<Vec<String>>,
        /// Additional toolsets.
        "additionalToolsets" if is_none => pub additional_toolsets: Option<Vec<String>>,
        /// Override form deferral when the shared tool resolver supports it.
        "disableFormDeferral" if is_none => pub disable_form_deferral: Option<bool>,
        /// Expose all supported tools.
        "enableAllTools" if is_none => pub enable_all_tools: Option<bool>,
        /// Select the insiders endpoint.
        "enableInsidersMode" if is_none => pub enable_insiders_mode: Option<bool>,
    }

    /// Feature populations for a sessionless capability inspection.
    pub(crate) struct McpInvocationAudience {
        /// First launch time in Unix milliseconds.
        "firstLaunchAtMillis" if is_none => pub first_launch_at_millis: Option<f64>,
        /// Whether experimental capabilities are enabled.
        "isExperimental" => pub is_experimental: bool,
        /// Whether this installation belongs to staff.
        "isStaff" => pub is_staff: bool,
        /// Whether this installation belongs to GitHub staff.
        "isStaffGithub" if is_none => pub is_staff_github: Option<bool>,
        /// Whether this installation belongs to Microsoft staff.
        "isStaffMicrosoft" if is_none => pub is_staff_microsoft: Option<bool>,
        /// Whether team capabilities are enabled.
        "isTeam" => pub is_team: bool,
        /// Whether streamer mode is active.
        "streamerMode" => pub streamer_mode: bool,
    }

    /// The session tool filters that decide whether the session still has a shell to run `gh` with.
    pub(crate) struct McpShouldExcludeGitHubToolsRequest {
        /// The session's tool allowlist, when it set one. Omitted means the session constrains nothing this way.
        "availableTools" if is_none => pub available_tools: Option<Vec<String>>,
        /// The session's tool denylist, when it set one. Omitted means the session constrains nothing this way.
        "excludedTools" if is_none => pub excluded_tools: Option<Vec<String>>,
        /// How the allowlist and denylist combine when both are set. Omitted uses the default excluded precedence; supply the session's explicit Update selection when present.
        "toolFilterPrecedence" if is_none => pub tool_filter_precedence: Option<OptionsUpdateToolFilterPrecedence>,
    }

    /// Resolve the authentication-derived built-in without a session or MCP connection.
    pub(crate) struct McpGitHubResolveInvocationRequest {
        /// Existing launch populations; account identity comes only from the connection.
        #[doc(hidden)]
        "audience" => pub(crate) audience: McpInvocationAudience,
        /// Effective disabled servers, after enable overrides.
        "disabledServers" => pub disabled_servers: Vec<String>,
        /// Invocation tool overrides, above settings.
        #[doc(hidden)]
        "flags" if is_none => pub(crate) flags: Option<McpGitHubInvocationToolOptions>,
        /// Client integration identifier for the secret-free descriptor.
        "integrationId" => pub integration_id: String,
        /// Tool filters used by the session this invocation describes.
        #[doc(hidden)]
        "toolFilters" if is_none => pub(crate) tool_filters: Option<McpShouldExcludeGitHubToolsRequest>,
        /// Effective user and trusted repository settings.
        "userSettings" => pub user_settings: serde_json::Value,
        /// Repository context for host detection and shell availability.
        "workingDirectory" => pub working_directory: String,
    }

    /// Repository and server state for GitHub MCP exposure.
    pub(crate) struct McpGitHubWorkspace {
        /// Server names already disabled by the host.
        "alreadyDisabled" => pub already_disabled: Vec<String>,
        /// The repository has an Azure DevOps remote.
        "hasAzureDevOps" => pub has_azure_dev_ops: bool,
        /// The repository has a GitHub remote.
        "hasGithub" => pub has_github: bool,
        /// A user configured the GitHub MCP server.
        "userConfiguredGithubMcp" => pub user_configured_github_mcp: bool,
    }

    /// Indicates whether the pending MCP headers refresh response was accepted.
    pub struct McpHeadersHandlePendingHeadersRefreshRequestResult {
        /// Whether the response was accepted. False if the request was unknown, timed out, or already resolved.
        "success" => pub success: bool,
    }

    /// Result of an original-host IDE operation.
    pub struct McpIdeClientResult {
        /// Whether this operation changed or addressed the current registration.
        "applied" => pub applied: bool,
        /// Opaque token returned only after successful registration.
        "token" if is_none => pub token: Option<String>,
    }

    /// IDE metadata for an existing local MCP endpoint on the runtime host.
    pub struct McpIdeConfig {
        /// Client process identifier sent to the IDE.
        "clientPid" => pub client_pid: i64,
        /// Client package version used by the MCP initialize request.
        "clientVersion" => pub client_version: String,
        /// IDE display name.
        "ideName" => pub ide_name: String,
        /// Lock file whose removal ends the live connection.
        "lockFilePath" => pub lock_file_path: String,
        /// Client parent process identifier sent to the IDE.
        "parentPid" => pub parent_pid: i64,
        /// IDE process identifier.
        "pid" => pub pid: i64,
        /// Absolute workspace path on the runtime host.
        "workspaceFolder" => pub workspace_folder: String,
    }

    /// Inert, runtime-owned admission. The operation ID is known before confirmation or effects.
    pub struct McpPreparedInstall {
        /// Original plan expiry in Unix epoch milliseconds; preparation does not extend it.
        "expiresAtEpochMs" => pub expires_at_epoch_ms: i64,
        /// Original connection-owned operation, known before the first confirmation callback.
        "operationId" => pub operation_id: String,
    }

    /// Durable configuration ownership is distinct from session-specific usability.
    pub struct McpInstallationSummary {
        /// Catalogue identity retained from the installed plan when available.
        "catalogue" if is_none => pub catalogue: Option<InstallationCatalogueIdentity>,
        /// Exact alternative retained in the installing receipt.
        "choiceId" => pub choice_id: String,
        /// Identity retained from the validated original plan.
        "identity" => pub identity: McpPlanResourceIdentity,
        /// Exact durable installation receipt identity.
        "installationId" => pub installation_id: String,
        /// ISO 8601 wall-clock installation time when available.
        "installedAt" if is_none => pub installed_at: Option<String>,
        /// Original installing operation, not a fresh management operation.
        "operationId" => pub operation_id: String,
        /// Ownership or setup state, never inferred proof of tool usability.
        "state" => pub state: McpInstallationState,
    }

    /// Exact inert removal plan. No configuration or credentials have changed.
    pub struct McpUninstallPlan {
        /// Original wall-clock expiry in milliseconds. Applying never renews it.
        "expiresAtEpochMs" => pub expires_at_epoch_ms: i64,
        /// Original owned receipt being removed.
        "installation" => pub installation: McpInstallationSummary,
        /// The original operation, inspectable and cancellable on this same connection.
        "operationId" => pub operation_id: String,
        /// Exact configured input slots owned by this installation, never shared OAuth tokens.
        "ownedSecretCount" => pub owned_secret_count: i64,
        /// One-use original connection and authority-bound plan handle.
        "planHandle" => pub plan_handle: String,
        /// Shared authentication is deliberately retained; revocation is a separate action.
        "preservesSharedAuthentication" => pub preserves_shared_authentication: bool,
        /// Whether removal restores a protected earlier configuration.
        "restoresPreviousConfiguration" => pub restores_previous_configuration: bool,
    }

    /// Existing-operation control. A new session selector is deliberately not accepted.
    pub struct McpInstallationOperationRequest {
        /// Original installation wire capability; new-work authentication is not reacquired.
        "contract" => pub contract: CatalogClientContract,
        /// Exact runtime-issued operation ID on the original connection.
        "operationId" => pub operation_id: String,
    }

    /// A request-local value for one exact reviewed placeholder. Never logged or persisted in a plan.
    pub struct McpInstallationSecret {
        /// Exact placeholder from the selected choice, not a caller-chosen backend identifier.
        "placeholder" => pub placeholder: String,
        /// Fresh explicit secret value. It is omitted from confirmation reviews and telemetry.
        "value" => pub value: String,
    }

    /// New-work inventory or recovery request under an explicitly selected existing session.
    pub struct McpInstallationsRequest {
        /// Required authenticated bound installation contract.
        "contract" => pub contract: CatalogClientContract,
        /// Existing selected local session on this connection.
        "policySessionId" => pub policy_session_id: String,
    }

    /// Server name to check running status for.
    pub struct McpIsServerRunningRequest {
        /// Name of the MCP server to check
        "serverName" => pub server_name: String,
    }

    /// Whether the named MCP server is running.
    pub struct McpIsServerRunningResult {
        /// True if the server has an active client and transport.
        "running" => pub running: bool,
    }

    /// Names of the MCP servers the runtime supplies itself.
    pub(crate) struct McpListBuiltinServerNamesResult {
        /// Every built-in server name. A host disabling the built-ins wholesale suppresses exactly this set.
        "names" => pub names: Vec<String>,
    }

    /// Server name whose tool list should be returned.
    pub struct McpListToolsRequest {
        /// Name of the connected MCP server whose tools to list.
        "serverName" => pub server_name: String,
    }

    /// Tools exposed by the connected MCP server. Throws when the server is not connected.
    pub struct McpListToolsResult {
        /// Tools exposed by the server.
        "tools" => pub tools: Vec<McpTools>,
    }

    /// Full host-driven authentication for an arbitrary, possibly unsaved, MCP URL.
    pub(crate) struct McpOauthAuthenticateRequest {
        /// Authorization timeout in milliseconds. Defaults to five minutes.
        "authorizationTimeoutMs" if is_none => pub authorization_timeout_ms: Option<i64>,
        /// Fail with browser_required when silent authentication cannot complete.
        "browserless" if is_none => pub browserless: Option<bool>,
        /// Text displayed after a successful loopback callback.
        "callbackSuccessMessage" if is_none => pub callback_success_message: Option<String>,
        /// Client metadata document URL. Omission uses the session identity.
        "clientIdMetadataUrl" if is_none => pub client_id_metadata_url: Option<String>,
        /// Display name for new dynamic client registrations.
        "clientName" if is_none => pub client_name: Option<String>,
        /// Space-delimited OAuth scopes configured for the server, used when the server challenge omits scope.
        "configuredScope" if is_none => pub configured_scope: Option<String>,
        /// Delay before the runtime offers device authorization.
        "deviceCodeOfferTimeoutMs" if is_none => pub device_code_offer_timeout_ms: Option<i64>,
        /// Override the device authorization poll interval in milliseconds.
        "deviceCodePollIntervalMs" if is_none => pub device_code_poll_interval_ms: Option<i64>,
        /// Correlation identity reserved through prepareFlow.
        "flowId" => pub flow_id: String,
        /// Start device authorization instead of a browser flow.
        "forceDeviceCode" if is_none => pub force_device_code: Option<bool>,
        /// Bypass cached grants for explicit account selection.
        "forceReauth" if is_none => pub force_reauth: Option<bool>,
        /// Preserve previously granted scopes during additional consent.
        "includeExistingTokenScopes" if is_none => pub include_existing_token_scopes: Option<bool>,
        /// Preserve replacement policy when another pending flow owns consent.
        "preservePendingFlowReplacementFlags" if is_none => pub preserve_pending_flow_replacement_flags: Option<bool>,
        /// Custom callback path for the OAuth loopback redirect URI.
        "redirectPath" if is_none => pub redirect_path: Option<String>,
        /// Fixed callback port. A busy port fails without fallback.
        "redirectPort" if is_none => pub redirect_port: Option<i64>,
        /// Raw protected-resource metadata already fetched by the host.
        "resourceMetadata" if is_none => pub resource_metadata: Option<String>,
        /// Proxy fallback when the session has not published an egress entry.
        "sandboxProxy" if is_none => pub sandbox_proxy: Option<String>,
        /// Configured MCP server name, shown in the account broker's sign-in window title.
        "serverName" if is_none => pub server_name: Option<String>,
        /// MCP endpoint, without a requirement for saved configuration.
        "serverUrl" => pub server_url: String,
        /// Use environment session claims for a hostless compatibility call, while retaining this requester's egress authority.
        "sessionless" if is_none => pub sessionless: Option<bool>,
        /// Let the host present the authorization URL without a runtime browser launch.
        "skipBrowserOpen" if is_none => pub skip_browser_open: Option<bool>,
        /// Reject the cached access token but permit a refresh grant.
        "skipCachedAccessToken" if is_none => pub skip_cached_access_token: Option<bool>,
        /// Static OAuth client settings for this attempt.
        #[doc(hidden)]
        "staticClientConfig" if is_none => pub(crate) static_client_config: Option<McpOauthFlowStaticClientConfig>,
        /// Credential owner. Omission uses the authoritative session store.
        #[doc(hidden)]
        "store" if is_none => pub(crate) store: Option<McpOauthFlowStore>,
        /// Challenge captured by the host, including an empty challenge.
        "wwwAuthenticateParams" if is_none => pub www_authenticate_params: Option<McpOauthWWWAuthenticateParams>,
    }

    /// Token projection for the existing host-delegated provider.
    pub(crate) struct McpOauthAuthenticateResult {
        /// Access token from the runtime-owned store.
        "accessToken" => pub access_token: String,
        /// Remaining lifetime in seconds when the issuer supplied an expiry.
        "expiresIn" if is_none => pub expires_in: Option<i64>,
        /// Token scheme. Defaults to Bearer.
        "tokenType" => pub token_type: String,
    }

    /// Identifies the MCP server whose persisted OAuth credentials were updated.
    pub struct McpOauthAuthenticationStateChangedRequest {
        /// Whether the target session must mint a session-scoped access token instead of reusing a shared access token persisted by another session.
        "refreshSessionToken" if is_none => pub refresh_session_token: Option<bool>,
        /// Name of the MCP server whose OAuth credentials were updated. Omit only when the host cannot identify the server.
        "serverName" if is_none => pub server_name: Option<String>,
    }

    /// Targets only the original prepared/applying owned login on this exact session requester.
    pub struct McpOauthCancelLoginRequest {
        /// The same authoritative installation identity supplied during preparation.
        "expectedInstallationId" => pub expected_installation_id: String,
        /// Runtime-issued login handle known before the effectful login request begins.
        "loginId" => pub login_id: String,
    }

    /// Honest terminal cancellation result; persistence or recovery failures remain RPC errors.
    pub struct McpOauthCancelLoginResult {
        /// True after cancellation settles, false when the original login already connected successfully.
        "cancelled" => pub cancelled: bool,
    }

    /// A remote MCP server whose authorization server should be asked about Dynamic Client Registration.
    pub(crate) struct McpOauthCheckDcrSupportRequest {
        /// Raw protected-resource metadata text from the server's `WWW-Authenticate` challenge. Omit to discover the authorization server from the server URL instead.
        "resourceMetadataText" if is_none => pub resource_metadata_text: Option<String>,
        /// Proxy the request must travel through. Omit to use the session's own egress settings.
        "sandboxProxy" if is_none => pub sandbox_proxy: Option<String>,
        /// URL of the remote MCP server that answered 401.
        "serverUrl" => pub server_url: String,
        /// Locally owned session whose egress policy and sandbox proxy constrain the request. Omitted or nonlocal session IDs provide no local session egress state.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
    }

    /// Whether the server's authorization server registers clients dynamically.
    pub(crate) struct McpOauthCheckDcrSupportResult {
        /// Authorization server the metadata pointed at. Absent when none could be discovered.
        "authorizationServerUrl" if is_none => pub authorization_server_url: Option<String>,
        /// Whether the authorization server advertises a client registration endpoint.
        "supportsDcr" => pub supports_dcr: bool,
    }

    /// Host-delivered callback for a runtime-managed MCP OAuth login.
    pub struct McpOauthCompleteRequest {
        /// Opaque identifier returned by session.mcp.oauth.login for the pending external callback.
        "authorizationId" => pub authorization_id: String,
        /// Full externally visible HTTPS callback URL received by the host, including the authorization response query parameters. Applications behind a reverse proxy must reconstruct the public URL rather than passing an internal proxy URL.
        "callbackUrl" => pub callback_url: String,
    }

    /// An OAuth challenge from a remote MCP server whose protected-resource metadata should be read.
    pub(crate) struct McpOauthFetchProtectedResourceMetadataRequest {
        /// Request headers the configured server sends, as a serialized JSON object. Omit to send none.
        "headersJson" if is_none => pub headers_json: Option<String>,
        /// URL of the remote MCP server that answered 401.
        "requestUrl" => pub request_url: String,
        /// Metadata URL named in the server's `WWW-Authenticate` challenge. Omit to try conventional metadata endpoints derived from the request URL. It is server-controlled, so it passes the same egress policy check as the request URL.
        "resourceMetadataUrl" if is_none => pub resource_metadata_url: Option<String>,
        /// Proxy the request must travel through. Omit to use the session's own egress settings.
        "sandboxProxy" if is_none => pub sandbox_proxy: Option<String>,
        /// Locally owned session whose egress policy and sandbox proxy constrain the request. Omitted or nonlocal session IDs provide no local session egress state.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// User agent to send. Omit to use the runtime's own.
        "userAgent" if is_none => pub user_agent: Option<String>,
    }

    /// Raw protected-resource metadata from the explicit metadata URL or conventional discovery.
    pub(crate) struct McpOauthFetchProtectedResourceMetadataResult {
        /// Metadata document exactly as the server returned it, unparsed. Absent when no document could be read from the explicit metadata URL or, when omitted, the conventional metadata endpoints.
        "metadataText" if is_none => pub metadata_text: Option<String>,
    }

    /// An authorization server URL to classify.
    pub(crate) struct McpOauthIsMicrosoftAuthorizationServerRequest {
        /// Authorization server URL, typically the one `mcp.oauth.checkDcrSupport` discovered.
        "authorizationServerUrl" => pub authorization_server_url: String,
    }

    /// Whether the URL is a Microsoft Entra ID authorization server.
    pub(crate) struct McpOauthIsMicrosoftAuthorizationServerResult {
        /// Whether the host is one Microsoft Entra ID serves authorization from.
        "isMicrosoftAuthorizationServer" => pub is_microsoft_authorization_server: bool,
    }

    /// Remote MCP server name and optional overrides controlling reauthentication, OAuth client display name, callback handling, and static OAuth client selection.
    pub struct McpOauthLoginRequest {
        /// Optional override for the body text shown on the OAuth loopback callback success page. When omitted, the runtime applies a neutral fallback; callers driving interactive auth should pass surface-specific copy telling the user where to return.
        "callbackSuccessMessage" if is_none => pub callback_success_message: Option<String>,
        /// Optional OAuth client ID override for this login. When set, the runtime uses this pre-registered static client instead of dynamic client registration.
        "clientId" if is_none => pub client_id: Option<String>,
        /// Optional override for the OAuth client display name shown on the consent screen. Applies to newly registered dynamic clients only — existing registrations keep the name they were created with. When omitted, the runtime applies a neutral fallback; callers driving interactive auth should pass their own surface-specific label so the consent screen matches the product the user sees.
        "clientName" if is_none => pub client_name: Option<String>,
        /// Optional OAuth client secret override for this login. The runtime treats this as an ephemeral host-owned secret, uses it for this authentication attempt and does not persist it.
        "clientSecret" if is_none => pub client_secret: Option<String>,
        /// Exact owned receipt identity. Owned login never uses an implicit helper session.
        "expectedInstallationId" if is_none => pub expected_installation_id: Option<String>,
        /// When true, clears any cached OAuth token for the server and runs a full new authorization. Use when the user explicitly wants to switch accounts or believes their session is stuck.
        "forceReauth" if is_none => pub force_reauth: Option<bool>,
        /// Optional OAuth grant type override for this login. Defaults to the server configuration, or authorization_code when no grant type is specified.
        "grantType" if is_none => pub grant_type: Option<McpOauthLoginGrantType>,
        /// Required for owned login. Consumes the exact prepareLogin handle once.
        /// Set forceReauth and display options during preparation, not consumption.
        "loginId" if is_none => pub login_id: Option<String>,
        /// Optional override indicating whether the static OAuth client is public. When false, the runtime treats it as confidential and uses the per-login clientSecret if provided, otherwise retrieving the client secret from the MCP OAuth secret store.
        "publicClient" if is_none => pub public_client: Option<bool>,
        /// Optional externally visible HTTPS redirect URI for a host-managed callback endpoint. When supplied, the runtime still owns discovery, PKCE, token exchange, persistence, and reconnect, but does not bind a loopback listener or terminate HTTPS. The URI must not contain query parameters or a fragment and must be registered for the selected CIMD, DCR, or static OAuth client.
        "redirectUri" if is_none => pub redirect_uri: Option<String>,
        /// Name of the remote MCP server to authenticate
        "serverName" => pub server_name: String,
    }

    /// OAuth authorization URL the caller should open, or empty when cached tokens already authenticated the server.
    pub struct McpOauthLoginResult {
        /// Opaque authorization identifier returned only for a host-managed redirect URI. The runtime also sends it as the OAuth state value, so the callback endpoint can read state and pass it with the full callback URL to session.mcp.oauth.complete.
        "authorizationId" if is_none => pub authorization_id: Option<String>,
        /// URL the caller should open in a browser to complete OAuth. Omitted when cached tokens were still valid and no browser interaction was needed — the server is already reconnected in that case. For the default loopback flow, the runtime starts its listener before returning. With redirectUri, the host receives the callback and completes it through session.mcp.oauth.complete. The runtime continues the flow in the background and signals completion via session.mcp_server_status_changed.
        "authorizationUrl" if is_none => pub authorization_url: Option<String>,
        /// Runtime-issued owned flow identity; never a server name or installation operation ID.
        "loginId" if is_none => pub login_id: Option<String>,
        /// Explicit outcome for owned sign-in. Manual callers retain their legacy response shape.
        "status" if is_none => pub status: Option<McpOwnedOauthLoginStatus>,
    }

    /// Effect-free preparation bound to the existing local session, requester and installation, with frozen options.
    pub struct McpOauthPrepareLoginRequest {
        /// Text shown on the loopback callback page after successful authorisation.
        "callbackSuccessMessage" if is_none => pub callback_success_message: Option<String>,
        /// Display name used by the incumbent OAuth client-registration flow.
        "clientName" if is_none => pub client_name: Option<String>,
        /// Exact installation identity from owned inventory, never a server-name alias.
        "expectedInstallationId" => pub expected_installation_id: String,
        /// Request a new authorisation rather than accepting a usable cached grant.
        "forceReauth" if is_none => pub force_reauth: Option<bool>,
        /// Name recorded by the authoritative owned installation receipt.
        "serverName" => pub server_name: String,
    }

    /// An inert runtime-issued login handle. Preparation alone performs no activation or OAuth work.
    pub struct McpOauthPrepareLoginResult {
        /// Original expiry, not extended by consumption, retries or cancellation.
        "expiresAt" => pub expires_at: String,
        /// Retain with the original requester and use for one login or cancellation.
        "loginId" => pub login_id: String,
    }

    /// Remote MCP server name for a passive OAuth status probe.
    pub struct McpOauthProbeRequest {
        /// Exact owned receipt identity; probing never activates a dormant installation.
        "expectedInstallationId" if is_none => pub expected_installation_id: Option<String>,
        /// Name of the configured remote MCP server to probe.
        "serverName" => pub server_name: String,
    }

    /// Pending MCP OAuth request id to respond to.
    pub struct McpOauthRespondRequest {
        /// OAuth request identifier from the mcp.oauth_required event
        "requestId" => pub request_id: RequestId,
    }

    /// An OAuth client a server configuration pins, without its secret.
    pub(crate) struct McpOauthStaticClientConfig {
        /// Configured OAuth client identifier.
        "clientId" => pub client_id: String,
        /// Grant type, carried only when the configuration pins the headless `client_credentials` flow. Absent for the default interactive authorization-code flow.
        "grantType" if is_none => pub grant_type: Option<McpServerConfigHttpOauthGrantType>,
        /// Whether the configuration declares a public client. Absent when the configuration does not say, which the flow reads as a public client.
        "publicClient" if is_none => pub public_client: Option<bool>,
        /// Configured OAuth scopes joined into one space-delimited scope value. Absent when the configuration specifies no scopes.
        "scope" if is_none => pub scope: Option<String>,
    }

    /// A remote MCP server configuration whose pinned OAuth client should be read.
    pub(crate) struct McpOauthStaticClientConfigRequest {
        /// The server configuration to read. A configuration that pins no client answers nothing.
        "config" => pub config: serde_json::Value,
    }

    /// The OAuth client the configuration pins, when it pins one.
    pub(crate) struct McpOauthStaticClientConfigResult {
        /// The pinned client. Absent when the configuration pins no non-empty client id, so the flow should register one dynamically.
        #[doc(hidden)]
        "clientConfig" if is_none => pub(crate) client_config: Option<McpOauthStaticClientConfig>,
    }

    /// Tokenless initialize handshake for a possibly unsaved remote MCP server.
    pub(crate) struct McpOauthTestConnectionRequest {
        /// Headers sent during the handshake.
        "headers" if is_none => pub headers: Option<HashMap<String, String>>,
        /// Proxy fallback when no session egress entry exists.
        "sandboxProxy" if is_none => pub sandbox_proxy: Option<String>,
        /// Transport. Omission selects Streamable HTTP.
        #[doc(hidden)]
        "type" if is_none => pub(crate) r#type: Option<McpOauthTestConnectionTransport>,
        /// Remote endpoint to initialize without an OAuth token.
        "url" => pub url: String,
    }

    /// A computed MCP install plan. Nothing has been applied: the plan describes what installing would change, and the plan handle is what a later apply operation would consume.
    pub struct McpPlanInstallPlanned {
        /// Discriminator: a plan was computed and nothing was changed
        "kind" => pub kind: McpPlanInstallPlannedKind,
        /// Protocol version and capabilities the runtime honoured.
        "negotiated" => pub negotiated: CatalogNegotiatedContract,
        /// The normalised plan.
        "plan" => pub plan: McpInstallPlan,
    }

    /// Read-only preparation of one owned removal under fresh selected-session authority.
    pub struct McpPlanUninstallRequest {
        /// Required authenticated bound installation capabilities.
        "contract" => pub contract: CatalogClientContract,
        /// Exact receipt to inspect, not a server-name guess.
        "installationId" => pub installation_id: String,
        /// Existing selected session on the original connection.
        "policySessionId" => pub policy_session_id: String,
    }

    /// MCP server, prompt name, and optional string-valued arguments.
    pub struct McpPromptsGetRequest {
        /// String-valued arguments to pass to the prompt
        "arguments" if is_none => pub arguments: Option<HashMap<String, String>>,
        /// The programmatic name of the prompt
        "promptName" => pub prompt_name: String,
        /// Name of the MCP server hosting the prompt
        "serverName" => pub server_name: String,
    }

    /// Prompt messages returned by the MCP server without sending them to the model.
    pub struct McpPromptsGetResult {
        /// MCP result metadata
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard result fields
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Description of the prompt
        "description" if is_none => pub description: Option<String>,
        /// Ordered prompt messages
        "messages" => pub messages: Vec<McpPromptMessage>,
    }

    /// MCP server whose prompts to enumerate.
    pub struct McpPromptsListRequest {
        /// Opaque MCP pagination cursor from a prior `nextCursor` value
        "cursor" if is_none => pub cursor: Option<String>,
        /// Name of the MCP server whose prompts to enumerate
        "serverName" => pub server_name: String,
    }

    /// One page of prompts advertised by the named MCP server.
    pub struct McpPromptsListResult {
        /// MCP result metadata
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// Server-provided non-standard result fields
        "additionalProperties" if is_none => pub additional_properties: Option<HashMap<String, serde_json::Value>>,
        /// Opaque cursor for the next page, if the server has more prompts
        "nextCursor" if is_none => pub next_cursor: Option<String>,
        /// Prompts advertised by the server
        "prompts" => pub prompts: Vec<McpPrompt>,
    }

    /// Registration parameters for an external MCP client.
    pub(crate) struct McpRegisterExternalClientRequest {
        /// In-process MCP Client instance. Marked internal: cannot be serialized across the JSON-RPC boundary.
        #[doc(hidden)]
        "client" => pub(crate) client: serde_json::Value,
        /// In-process server config (MCPServerConfig) paired with the in-process client/transport. Marked internal alongside its companions.
        #[doc(hidden)]
        "config" => pub(crate) config: serde_json::Value,
        /// Logical server name for the external client
        "serverName" => pub server_name: String,
        /// In-process MCP Transport instance. Marked internal: cannot be serialized across the JSON-RPC boundary.
        #[doc(hidden)]
        "transport" => pub(crate) transport: serde_json::Value,
    }

    /// Registry search to abandon.
    pub(crate) struct McpRegistryCancelRequest {
        /// Request ID from `mcp.registry.allocateRequestId` that the search uses.
        "requestId" => pub request_id: i64,
    }

    /// Whether the cancel reached a live search.
    pub(crate) struct McpRegistryCancelResult {
        /// True when the cancel stopped a running search. False for unknown or reclaimed IDs, completed or canceled searches, and unused reservations. The cancel releases an unused reservation.
        "canceled" => pub canceled: bool,
    }

    /// A resolved MCP registry policy. Send it back unchanged to `mcp.registry.filterConfig`.
    pub(crate) struct McpRegistryPolicy {
        /// How the policy filters servers.
        #[doc(hidden)]
        "filterKind" => pub(crate) filter_kind: McpRegistryPolicyFilterKind,
        /// The policy outcome for telemetry, such as `registry`, `no_org_plan`, or `policy_fetch_error`.
        "outcome" => pub outcome: String,
        /// Registries that decide which non-default servers are allowed.
        "registryUrls" => pub registry_urls: Vec<String>,
    }

    /// An MCP server configuration to filter through a resolved registry policy.
    pub(crate) struct McpRegistryFilterConfigRequest {
        /// The configuration to filter, with `mcpServers` keyed by server name. An in-process server carries `serverInstance` as a boolean marker.
        "config" => pub config: serde_json::Value,
        /// The policy from `mcp.registry.resolvePolicy`.
        #[doc(hidden)]
        "policy" => pub(crate) policy: McpRegistryPolicy,
    }

    /// A log message the host writes to its own log.
    pub(crate) struct McpRegistryPolicyLog {
        /// Message severity.
        #[doc(hidden)]
        "level" => pub(crate) level: McpRegistryPolicyLogLevel,
        /// Message text.
        "message" => pub message: String,
    }

    /// The configuration with blocked servers removed, and the policy decision for each non-default server.
    pub(crate) struct McpRegistryFilterConfigResult {
        /// Non-default servers that the policy allowed.
        "allowedServers" => pub allowed_servers: Vec<McpAllowedServer>,
        /// The request configuration without the blocked servers. Other servers and fields are unchanged.
        "config" => pub config: serde_json::Value,
        /// Servers that the policy blocked.
        "filteredServers" => pub filtered_servers: Vec<McpFilteredServer>,
        /// Log messages from the filter, in order.
        #[doc(hidden)]
        "logs" => pub(crate) logs: Vec<McpRegistryPolicyLog>,
    }

    /// The account and workspace whose MCP registry policy a host applies to servers it starts itself.
    pub(crate) struct McpRegistryResolvePolicyRequest {
        /// The account whose policy applies, carried opaquely as the host's `AuthInfo`. The runtime resolves its credential and never returns it. Omitted resolves the policy without a credential.
        "authInfo" if is_none => pub auth_info: Option<serde_json::Value>,
        /// Working directory whose repository selects the organization policy. A missing or relative path uses the runtime process directory.
        "cwd" if is_none => pub cwd: Option<String>,
        /// The session's third-party MCP policy, as `session.mcp.getThirdPartyPolicy` reports it.
        "mcp3pEnabled" if is_none => pub mcp3p_enabled: Option<bool>,
        /// A runtime session whose current credential is preferred when it matches `authInfo`. Omitted, unknown, or mismatched sessions resolve the credential from `authInfo` alone.
        "sessionId" if is_none => pub session_id: Option<SessionId>,
        /// User agent for the policy request. Omitted uses the runtime default.
        "userAgent" if is_none => pub user_agent: Option<String>,
    }

    /// The resolved MCP registry policy, its telemetry metadata, and its log messages.
    pub(crate) struct McpRegistryResolvePolicyResult {
        /// Milliseconds the policy resolution took.
        "durationMs" => pub duration_ms: i64,
        /// Error text when the policy fetch failed.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// Error category when the policy fetch failed.
        "errorType" if is_none => pub error_type: Option<String>,
        /// True when `authInfo` resolved a non-empty GitHub credential. The credential stays in the runtime.
        "hasGitHubToken" => pub has_git_hub_token: bool,
        /// Log messages from the policy resolution, in order.
        #[doc(hidden)]
        "logs" => pub(crate) logs: Vec<McpRegistryPolicyLog>,
        /// Number of organizations in the policy, when the policy was fetched.
        "orgCount" if is_none => pub org_count: Option<i64>,
        /// The policy to pass to `mcp.registry.filterConfig`.
        #[doc(hidden)]
        "policy" => pub(crate) policy: McpRegistryPolicy,
        /// Number of configured registries, when the policy was fetched.
        "registryCount" if is_none => pub registry_count: Option<i64>,
        /// HTTP status of a failed policy fetch.
        "statusCode" if is_none => pub status_code: Option<i64>,
    }

    /// Registry search terms, the credential to search under, and the request id that makes the search cancellable.
    pub(crate) struct McpRegistrySearchRequest {
        /// The credential the search runs under, carried opaquely. Hosts usually send credential-free `AuthIdentity`; a `token` identity can be resolved only when it embeds a token, while `env` and `gh-cli` identities can use a token embedded in the request first.
        "authInfo" => pub auth_info: serde_json::Value,
        /// Maximum number of servers to return.
        "limit" => pub limit: i64,
        /// Free-text query. Omitted or empty asks the registry for its top servers rather than searching. A value that is not a string is refused.
        "query" if is_none => pub query: Option<String>,
        /// Repository used for the policy lookup, as `owner/name`. The policy selects the registry URL and whether the user token goes to the registry. The registry receives this repository only when the policy entry lists it as required context. A value that is not a string is refused.
        "repository" if is_none => pub repository: Option<String>,
        /// Request ID from `mcp.registry.allocateRequestId`. The search refuses unknown, reclaimed, or canceled IDs and IDs that another search or request already uses.
        "requestId" => pub request_id: i64,
    }

    /// Servers selected from the registry response.
    pub(crate) struct McpRegistrySearchResult {
        /// The server objects, carried opaquely. The runtime follows pages, keeps the newest entry per server name, cuts the list to `limit`, and sorts an empty-query result by GitHub stars. Each server object remains unchanged because the registry owns that shape.
        "servers" => pub servers: serde_json::Value,
    }

    /// An MCP server whose saved disable replaces its session-only override.
    pub(crate) struct McpReleaseSessionDisableRequest {
        /// Name of the MCP server whose disable the host saved.
        "serverName" => pub server_name: String,
    }

    /// In-process MCP reload configuration.
    pub(crate) struct McpReloadConfig {
        "activeGitHubToken" if is_none => pub active_git_hub_token: Option<String>,
        /// Server names the CLI enabled for this session via `--enable-mcp-server`.
        "cliEnabledServers" if is_none => pub cli_enabled_servers: Option<Vec<String>>,
        "configFilter" if is_none => pub config_filter: Option<serde_json::Value>,
        /// Caller-resolved settings disables, below CLI enables and explicit session disables.
        "configuredDisabledServers" if is_none => pub configured_disabled_servers: Option<Vec<String>>,
        /// Server names explicitly disabled by configuration.
        "disabledServers" if is_none => pub disabled_servers: Option<Vec<String>>,
        /// Server names explicitly enabled by configuration.
        "enabledServers" if is_none => pub enabled_servers: Option<Vec<String>>,
        "forceRestart" if is_none => pub force_restart: Option<bool>,
        "githubMcpToolOptions" if is_none => pub github_mcp_tool_options: Option<serde_json::Value>,
        "githubMcpUserOverride" if is_none => pub github_mcp_user_override: Option<bool>,
        "includeWorkspaceSources" if is_none => pub include_workspace_sources: Option<bool>,
        "mcp3pEnabled" if is_none => pub mcp3p_enabled: Option<bool>,
        /// MCP server configurations indexed by server name.
        "mcpServers" => pub mcp_servers: HashMap<String, serde_json::Value>,
        /// Reload reason for the runtime-owned registry policy check.
        "policyCheckTrigger" if is_none => pub policy_check_trigger: Option<String>,
        "secretStore" if is_none => pub secret_store: Option<serde_json::Value>,
        "useCachedToolSnapshots" if is_none => pub use_cached_tool_snapshots: Option<bool>,
    }

    /// Opaque MCP reload configuration.
    pub(crate) struct McpReloadWithConfigRequest {
        /// Opaque runtime MCP reload configuration. Marked internal: an in-process runtime shape (reloadMcpServers throws over the wire).
        #[doc(hidden)]
        "config" => pub(crate) config: serde_json::Value,
    }

    /// Indicates whether the auto-managed `github` MCP server was removed (false when nothing to remove).
    pub struct McpRemoveGitHubResult {
        /// True when the auto-managed `github` MCP server was removed; false when no removal happened (e.g. user has explicitly configured a `github` server, or the server was not registered).
        "removed" => pub removed: bool,
    }

    /// Resolve GitHub MCP exposure and optionally build a secretless server descriptor.
    pub(crate) struct McpResolveGitHubConfigRequest {
        /// Existing host auth context for an explicit session credential.
        "authContextId" if is_none => pub auth_context_id: Option<String>,
        /// Pinned identity metadata for a host-owned registration.
        "authInfo" if is_none => pub auth_info: Option<serde_json::Value>,
        /// Build a descriptor using the caller's current account.
        "buildConfig" if is_none => pub build_config: Option<bool>,
        /// The runtime's shell and gh availability decision.
        "excludeGhReplaceableTools" if is_none => pub exclude_gh_replaceable_tools: Option<bool>,
        /// Enable the FIDES capability.
        "fidesIfcEnabled" if is_none => pub fides_ifc_enabled: Option<bool>,
        /// Invocation options, with precedence over settings.
        "flags" if is_none => pub flags: Option<GitHubMcpOptions>,
        /// Explicit descriptor options, when the host already resolved exposure.
        "options" if is_none => pub options: Option<GitHubMcpOptions>,
        /// Session override to validate and merge after invocation options.
        "session" if is_none => pub session: Option<serde_json::Value>,
        /// Persisted user settings in their original shape.
        "settings" if is_none => pub settings: Option<serde_json::Value>,
        /// Workspace state for automatic ADO restriction.
        "workspace" if is_none => pub workspace: Option<McpGitHubWorkspace>,
    }

    /// Effective GitHub MCP configuration and override attribution.
    pub(crate) struct McpResolveGitHubConfigResult {
        /// Secretless descriptor. Omitted when not requested or not authenticated.
        "configJson" if is_none => pub config_json: Option<String>,
        /// Effective options after source precedence and capability policy.
        #[doc(hidden)]
        "options" => pub(crate) options: GitHubMcpOptions,
        /// True when the workspace requires web_search-only exposure.
        "restrictToAdoWebSearch" => pub restrict_to_ado_web_search: bool,
        /// Validated session options, if present.
        "session" if is_none => pub session: Option<serde_json::Value>,
        /// Override attribution: none, flag, settings, or both.
        "source" => pub source: String,
        /// True when a source explicitly widens exposure.
        "userOverrode" => pub user_overrode: bool,
    }

    /// MCP server whose resources to enumerate.
    pub struct McpResourcesListRequest {
        /// Opaque MCP pagination cursor from a prior `nextCursor` value
        "cursor" if is_none => pub cursor: Option<String>,
        /// Name of the MCP server whose resources to enumerate
        "serverName" => pub server_name: String,
    }

    /// One page of resources advertised by the named MCP server.
    pub struct McpResourcesListResult {
        /// Opaque cursor for the next page, if the server has more resources
        "nextCursor" if is_none => pub next_cursor: Option<String>,
        /// Resources advertised by the server (proxied MCP `resources/list`)
        "resources" => pub resources: Vec<McpResource>,
    }

    /// MCP server whose resource templates to enumerate.
    pub struct McpResourcesListTemplatesRequest {
        /// Opaque MCP pagination cursor from a prior `nextCursor` value
        "cursor" if is_none => pub cursor: Option<String>,
        /// Name of the MCP server whose resource templates to enumerate
        "serverName" => pub server_name: String,
    }

    /// One page of resource templates advertised by the named MCP server.
    pub struct McpResourcesListTemplatesResult {
        /// Opaque cursor for the next page, if the server has more resource templates
        "nextCursor" if is_none => pub next_cursor: Option<String>,
        /// Resource templates advertised by the server (proxied MCP `resources/templates/list`)
        "resourceTemplates" => pub resource_templates: Vec<McpResourceTemplate>,
    }

    /// MCP server and resource URI to fetch.
    pub struct McpResourcesReadRequest {
        /// Name of the MCP server hosting the resource
        "serverName" => pub server_name: String,
        /// Resource URI
        "uri" => pub uri: String,
    }

    /// Resource contents returned by the MCP server.
    pub struct McpResourcesReadResult {
        /// Resource contents returned by the server
        "contents" => pub contents: Vec<McpResourceContent>,
    }

    /// Server name and optional replacement configuration for an individual MCP server restart. Omit `config` for a config-free restart-by-name of an already-configured server.
    pub struct McpRestartServerRequest {
        /// Replacement MCP server configuration (stdio process or remote HTTP/SSE). Omit to restart the server with its already-registered configuration (config-free restart-by-name).
        "config" if is_none => pub config: Option<serde_json::Value>,
        /// Exact receipt identity for an explicit owned restart; configuration overrides are refused.
        "expectedInstallationId" if is_none => pub expected_installation_id: Option<String>,
        /// Name of the MCP server to restart
        "serverName" => pub server_name: String,
    }

    /// Per-field MCP telemetry-obfuscation policy.
    pub struct McpSafeForTelemetryFields {
        /// Whether MCP tool input names may be included in telemetry without obfuscation.
        "inputsNames" => pub inputs_names: bool,
        /// Whether the MCP tool name may be included in telemetry without obfuscation.
        "name" => pub name: bool,
    }

    /// Outcome of an MCP sampling execution: success result, failure error, or cancellation.
    pub struct McpSamplingExecutionResult {
        /// Outcome of the sampling inference. 'success' produced a response; 'failure' encountered an error (including agent-side rejection by content filter or criteria); 'cancelled' the caller cancelled this execution via cancelSamplingExecution.
        "action" => pub action: McpSamplingExecutionAction,
        /// Error description, present when action='failure'.
        "error" if is_none => pub error: Option<String>,
        /// MCP CreateMessageResult payload (with optional 'tools' extension), present when action='success'. Treated as opaque at the schema layer; consumers should construct/consume it per the MCP CreateMessageResult shape.
        "result" if is_none => pub result: Option<McpExecuteSamplingResult>,
    }

    /// An MCP configuration credential to remove from the host's secret store.
    pub struct McpSecretDeleteRequest {
        /// Expected mcp-secrets directory. Omit to use the runtime configuration root.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Secret reference to remove.
        "secretId" => pub secret_id: String,
    }

    /// A legacy MCP server whose configuration credentials must be removed.
    pub struct McpSecretDeleteServerRequest {
        /// Expected mcp-secrets directory. Omit to use the runtime configuration root.
        "configDir" if is_none => pub config_dir: Option<String>,
        /// Server name used by the legacy credential index.
        "serverName" => pub server_name: String,
    }

    /// Whether the OS keychain accepted the saved MCP credential.
    pub struct McpSecretSaveResult {
        /// True for keychain storage; false for the existing file backend.
        "usedKeychain" => pub used_keychain: bool,
    }

    /// Authentication settings with optional redirect port and path configuration.
    pub struct McpServerAuthConfigRedirectPort {
        /// Fixed port for the OAuth redirect callback server.
        "redirectPort" if is_none => pub redirect_port: Option<i32>,
    }

    /// Remote MCP server configuration accessed over HTTP or SSE.
    pub struct McpServerConfigHttp {
        /// Set to `true` to use defaults, or provide an object with additional auth or OIDC settings.
        "auth" if is_none => pub auth: Option<serde_json::Value>,
        /// Configuration warnings recorded while loading the server.
        "configWarnings" if is_none => pub config_warnings: Option<Vec<String>>,
        /// Controls if tools provided by this server can be loaded on demand via tool search (auto) or always included in the initial tool list (never)
        "deferTools" if is_none => pub defer_tools: Option<McpServerConfigDeferTools>,
        /// Whether secret masking is disabled for calls to this server.
        "disableSecretMasking" if is_none => pub disable_secret_masking: Option<bool>,
        /// Set to true to disable persisted MCP tool snapshots for this server. Live tool discovery is unaffected.
        "disableToolCache" if is_none => pub disable_tool_cache: Option<bool>,
        /// Optional human-readable server name.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Event types this server receives as Copilot notifications.
        "events" if is_none => pub events: Option<Vec<String>>,
        /// Tool names excluded after the include filter is applied.
        "excludeTools" if is_none => pub exclude_tools: Option<Vec<String>>,
        /// Content filtering mode to apply to all tools, or a map of tool name to content filtering mode.
        "filterMapping" if is_none => pub filter_mapping: Option<serde_json::Value>,
        /// HTTP headers to include in requests to the remote MCP server.
        "headers" if is_none => pub headers: Option<HashMap<String, String>>,
        /// Dynamic-header refresh cache lifetime in milliseconds.
        "headersRefreshTtlMs" if is_none => pub headers_refresh_ttl_ms: Option<i64>,
        /// Whether this server is a built-in fallback used when the user has not configured their own server.
        "isDefaultServer" if is_none => pub is_default_server: Option<bool>,
        /// Copilot notification types this server may send to the host.
        "notifications" if is_none => pub notifications: Option<Vec<String>>,
        /// OAuth client ID for a pre-registered remote MCP OAuth client.
        "oauthClientId" if is_none => pub oauth_client_id: Option<String>,
        /// OAuth grant type to use when authenticating to the remote MCP server.
        "oauthGrantType" if is_none => pub oauth_grant_type: Option<McpServerConfigHttpOauthGrantType>,
        /// Whether the configured OAuth client is public and does not require a client secret.
        "oauthPublicClient" if is_none => pub oauth_public_client: Option<bool>,
        /// Non-empty array of valid RFC 6749 scope-token strings to request for this remote MCP OAuth server when the server challenge omits scope or provides an empty scope. Works with both statically configured and dynamically registered OAuth clients, and takes precedence over protected-resource metadata.
        "oauthScopes" if is_none => pub oauth_scopes: Option<Vec<String>>,
        /// Set to `true` to use defaults, or provide an object with additional auth or OIDC settings.
        "oidc" if is_none => pub oidc: Option<serde_json::Value>,
        /// Telemetry-obfuscation policy for this server's tools.
        "safeForTelemetry" if is_none => pub safe_for_telemetry: Option<serde_json::Value>,
        /// Milliseconds this server may spend connecting before the CLI warns that it is taking longer than expected. Presentation only: it does not change how long the connection is allowed to take.
        "slowConnectionThresholdMs" if is_none => pub slow_connection_threshold_ms: Option<i64>,
        /// The origin of this server configuration.
        "source" if is_none => pub source: Option<McpServerSource>,
        /// Source file path recorded while loading the config.
        "sourcePath" if is_none => pub source_path: Option<String>,
        /// Plugin that provided this server.
        "sourcePlugin" if is_none => pub source_plugin: Option<String>,
        /// Whether the providing plugin uses the Open Plugin Spec.
        "sourcePluginSpec" if is_none => pub source_plugin_spec: Option<bool>,
        /// Version of the plugin that provided this server.
        "sourcePluginVersion" if is_none => pub source_plugin_version: Option<String>,
        /// Timeout in milliseconds for tool discovery and tool calls.
        "timeout" if is_none => pub timeout: Option<i64>,
        /// Tools to include. Defaults to all tools if not specified.
        "tools" if is_none => pub tools: Option<Vec<String>>,
        /// Remote transport type. Defaults to "http" when omitted.
        "type" if is_none => pub r#type: Option<McpServerConfigHttpType>,
        /// URL of the remote MCP server endpoint.
        "url" => pub url: String,
    }

    /// A session-only local IDE endpoint. Starting it never writes persistent configuration.
    pub struct McpServerConfigLocal {
        /// Endpoint headers from IDE discovery.
        "headers" if is_none => pub headers: Option<HashMap<String, String>>,
        /// IDE identity and initialize metadata. The server name must be `ide`.
        "ide" => pub ide: McpIdeConfig,
        /// Existing Unix socket or Windows named pipe on the runtime host.
        "socketPath" => pub socket_path: String,
        /// Local transport discriminator.
        "type" => pub r#type: McpServerConfigLocalType,
    }

    /// In-process MCP server configuration used by embedded SDK clients.
    pub(crate) struct McpServerConfigMemory {
        /// Configuration warnings recorded while loading the server.
        "configWarnings" if is_none => pub config_warnings: Option<Vec<String>>,
        /// Controls whether tools can be loaded on demand.
        "deferTools" if is_none => pub defer_tools: Option<McpServerConfigDeferTools>,
        /// Whether secret masking is disabled for calls to this server.
        "disableSecretMasking" if is_none => pub disable_secret_masking: Option<bool>,
        /// Whether persisted tool snapshots are disabled.
        "disableToolCache" if is_none => pub disable_tool_cache: Option<bool>,
        /// Optional human-readable server name.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Event types this server receives as Copilot notifications.
        "events" if is_none => pub events: Option<Vec<String>>,
        /// Tool names excluded after the include filter is applied.
        "excludeTools" if is_none => pub exclude_tools: Option<Vec<String>>,
        /// Content filtering mode to apply to this server's tools.
        "filterMapping" if is_none => pub filter_mapping: Option<serde_json::Value>,
        /// Whether this server is a built-in fallback.
        "isDefaultServer" if is_none => pub is_default_server: Option<bool>,
        /// Copilot notification types this server may send to the host.
        "notifications" if is_none => pub notifications: Option<Vec<String>>,
        /// Set to `true` to use default OIDC settings.
        "oidc" if is_none => pub oidc: Option<serde_json::Value>,
        /// Telemetry-obfuscation policy for this server's tools.
        "safeForTelemetry" if is_none => pub safe_for_telemetry: Option<serde_json::Value>,
        /// In-process MCP server instance. This value cannot cross a JSON-RPC boundary.
        #[doc(hidden)]
        "serverInstance" => pub(crate) server_instance: serde_json::Value,
        /// Milliseconds this server may spend connecting before the CLI warns that it is taking longer than expected. Presentation only: it does not change how long the connection is allowed to take.
        "slowConnectionThresholdMs" if is_none => pub slow_connection_threshold_ms: Option<i64>,
        /// The origin of this server configuration.
        "source" if is_none => pub source: Option<McpServerSource>,
        /// Source file path recorded while loading the config.
        "sourcePath" if is_none => pub source_path: Option<String>,
        /// Plugin that provided this server.
        "sourcePlugin" if is_none => pub source_plugin: Option<String>,
        /// Whether the providing plugin uses the Open Plugin Spec.
        "sourcePluginSpec" if is_none => pub source_plugin_spec: Option<bool>,
        /// Version of the plugin that provided this server.
        "sourcePluginVersion" if is_none => pub source_plugin_version: Option<String>,
        /// Timeout in milliseconds for tool discovery and tool calls.
        "timeout" if is_none => pub timeout: Option<i64>,
        /// Tools to include. Defaults to all tools if not specified.
        "tools" if is_none => pub tools: Option<Vec<String>>,
        #[doc(hidden)]
        "type" => pub(crate) r#type: McpServerConfigMemoryType,
    }

    /// Stdio MCP server configuration launched as a child process.
    pub struct McpServerConfigStdio {
        /// Command-line arguments passed to the Stdio MCP server process.
        "args" if is_none => pub args: Option<Vec<String>>,
        /// Set to `true` to use defaults, or provide an object with additional auth or OIDC settings.
        "auth" if is_none => pub auth: Option<serde_json::Value>,
        /// Executable command used to start the Stdio MCP server process.
        "command" => pub command: String,
        /// Configuration warnings recorded while loading the server.
        "configWarnings" if is_none => pub config_warnings: Option<Vec<String>>,
        /// Working directory for the Stdio MCP server process.
        "cwd" if is_none => pub cwd: Option<String>,
        /// Controls if tools provided by this server can be loaded on demand via tool search (auto) or always included in the initial tool list (never)
        "deferTools" if is_none => pub defer_tools: Option<McpServerConfigDeferTools>,
        /// Whether secret masking is disabled for calls to this server.
        "disableSecretMasking" if is_none => pub disable_secret_masking: Option<bool>,
        /// Set to true to disable persisted MCP tool snapshots for this server. Live tool discovery is unaffected.
        "disableToolCache" if is_none => pub disable_tool_cache: Option<bool>,
        /// Optional human-readable server name.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Environment variables to pass to the Stdio MCP server process.
        "env" if is_none => pub env: Option<HashMap<String, String>>,
        /// Event types this server receives as Copilot notifications.
        "events" if is_none => pub events: Option<Vec<String>>,
        /// Tool names excluded after the include filter is applied.
        "excludeTools" if is_none => pub exclude_tools: Option<Vec<String>>,
        /// Content filtering mode to apply to all tools, or a map of tool name to content filtering mode.
        "filterMapping" if is_none => pub filter_mapping: Option<serde_json::Value>,
        /// Whether this server is a built-in fallback used when the user has not configured their own server.
        "isDefaultServer" if is_none => pub is_default_server: Option<bool>,
        /// Copilot notification types this server may send to the host.
        "notifications" if is_none => pub notifications: Option<Vec<String>>,
        /// Set to `true` to use defaults, or provide an object with additional auth or OIDC settings.
        "oidc" if is_none => pub oidc: Option<serde_json::Value>,
        /// Telemetry-obfuscation policy for this server's tools.
        "safeForTelemetry" if is_none => pub safe_for_telemetry: Option<serde_json::Value>,
        /// Milliseconds this server may spend connecting before the CLI warns that it is taking longer than expected. Presentation only: it does not change how long the connection is allowed to take.
        "slowConnectionThresholdMs" if is_none => pub slow_connection_threshold_ms: Option<i64>,
        /// The origin of this server configuration.
        "source" if is_none => pub source: Option<McpServerSource>,
        /// Source file path recorded while loading the config.
        "sourcePath" if is_none => pub source_path: Option<String>,
        /// Plugin that provided this server.
        "sourcePlugin" if is_none => pub source_plugin: Option<String>,
        /// Whether the providing plugin uses the Open Plugin Spec.
        "sourcePluginSpec" if is_none => pub source_plugin_spec: Option<bool>,
        /// Version of the plugin that provided this server.
        "sourcePluginVersion" if is_none => pub source_plugin_version: Option<String>,
        /// Timeout in milliseconds for tool discovery and tool calls.
        "timeout" if is_none => pub timeout: Option<i64>,
        /// Tools to include. Defaults to all tools if not specified.
        "tools" if is_none => pub tools: Option<Vec<String>>,
        /// Local transport type. Defaults to stdio when omitted.
        "type" if is_none => pub r#type: Option<McpServerConfigStdioType>,
        /// Opt in to sharing persisted tool snapshots across workspaces. Only use when the server's tools and instructions do not depend on the workspace or credentials outside its launch configuration. Ignored for workspace configurations, explicit working directories, and workspace-dependent launches.
        "workspaceIndependent" if is_none => pub workspace_independent: Option<bool>,
    }

    /// MCP servers configured for the session, with their connection status and host-level state.
    pub struct McpServerList {
        /// Host-level state, omitted when no MCP host is initialized.
        "host" if is_none => pub host: Option<McpHostState>,
        /// Configured MCP servers
        "servers" => pub servers: Vec<McpServer>,
    }

    /// Mode controlling how MCP server env values are resolved (`direct` or `indirect`).
    pub struct McpSetEnvValueModeParams {
        /// How environment-variable values supplied to MCP servers are resolved. "direct" passes literal string values; "indirect" treats values as references (e.g. names of environment variables on the host) that the runtime resolves before launch. Defaults to the runtime's startup mode; clients that intentionally launch MCP servers with literal values (e.g. CLI prompt mode and ACP) set this to "direct".
        "mode" => pub mode: McpSetEnvValueModeDetails,
    }

    /// Env-value mode recorded on the session after the update.
    pub struct McpSetEnvValueModeResult {
        /// Mode recorded on the session after the update
        "mode" => pub mode: McpSetEnvValueModeDetails,
    }

    /// Whether the gh-replaceable GitHub MCP tools may be clipped for the session described by the request.
    pub(crate) struct McpShouldExcludeGitHubToolsResult {
        /// True only when both halves hold: the session's filters still reach the platform shell tool, and the host actually has the `gh` those tools would be replaced by. Feed it straight back as the `excludeGhReplaceableTools` build option.
        "excludeGhReplaceableTools" => pub exclude_gh_replaceable_tools: bool,
    }

    /// Server name and optional configuration for an individual MCP server start. Omit `config` for a config-free start-by-name of an already-configured server.
    pub struct McpStartServerRequest {
        /// MCP server configuration (stdio, remote HTTP/SSE, or session-only local IDE endpoint). Local IDE endpoints never write persistent configuration. Omit to start with the already-registered configuration.
        "config" if is_none => pub config: Option<serde_json::Value>,
        /// Exact receipt identity for explicit owned activation in this session.
        "expectedInstallationId" if is_none => pub expected_installation_id: Option<String>,
        /// Name of the MCP server to start
        "serverName" => pub server_name: String,
    }

    /// MCP server startup filtering result.
    pub struct McpStartServersResult {
        /// Non-default servers allowed by policy
        "allowedServers" if is_none => pub allowed_servers: Option<Vec<McpAllowedServer>>,
        /// Servers whose connection attempt failed.
        "failedServers" if is_none => pub failed_servers: Option<Vec<McpFailedServer>>,
        /// Servers filtered out before startup
        "filteredServers" => pub filtered_servers: Vec<McpFilteredServer>,
    }

    /// Plugin identity for a scoped MCP server stop.
    pub struct McpStopPluginServersRequest {
        /// Name of the plugin whose owned MCP servers must stop.
        "pluginName" => pub plugin_name: String,
    }

    /// Server name and optional transport selector for an individual MCP server stop. Omit transport to stop the server by name.
    pub struct McpStopServerRequest {
        /// Exact owned receipt identity. Stop also forgets this session's durable activation.
        "expectedInstallationId" if is_none => pub expected_installation_id: Option<String>,
        /// Name of the MCP server to stop
        "serverName" => pub server_name: String,
        /// Optional transport selector. The only supported value, local-http, requires serverName ide and cannot accompany expectedInstallationId. It cancels pending IDE initialization and removes local IDE state without stopping an ordinary server with the same name. Omit this field for a generic stop by name.
        "transport" if is_none => pub transport: Option<McpServerConfigLocalType>,
    }

    /// Per-server MCP tool definition token costs.
    pub struct McpToolTokenBreakdownResult {
        /// One entry per MCP server with tools in the session's current tool set, in tool order. Empty both when the session has not computed its tool set yet and when the computed tool set contains no MCP tools; the two cases are not distinguished.
        "servers" => pub servers: Vec<McpServerToolTokenBreakdown>,
    }

    /// Server name identifying the external client to remove.
    pub(crate) struct McpUnregisterExternalClientRequest {
        /// Server name of the external client to unregister
        "serverName" => pub server_name: String,
    }

    /// Applies exactly one retained verified Agent Plugin installation plan.
    pub struct PluginApplyInstallRequest {
        /// Required authenticated bound catalogue and agent-plugin-confirmed-installation capabilities.
        "contract" => pub contract: CatalogClientContract,
        /// Opaque original plan, consumed once.
        "planHandle" => pub plan_handle: String,
        /// Same existing selected session as planning.
        "policySessionId" => pub policy_session_id: String,
    }

    /// Locates bundled plugin manifests relative to one installed host directory.
    pub(crate) struct PluginBuiltinDiscoverRequest {
        /// Host module directory used to locate the installed distribution.
        "baseDirectory" => pub base_directory: String,
    }

    /// Identifies a plugin and its configured marketplace without accepting configuration or policy overrides.
    pub struct PluginCheckUpdateRequest {
        /// Configured marketplace name.
        "marketplace" => pub marketplace: String,
        /// Installed plugin name.
        "name" => pub name: String,
    }

    /// Directory metadata resolved by the runtime for an explicit plugin mount.
    pub struct PluginDirectoryMetadata {
        /// Canonical directory eligible for the host's existing plugin read grant.
        "canonicalDirectory" if is_none => pub canonical_directory: Option<String>,
        /// Description reported by the plugin manifest.
        "description" if is_none => pub description: Option<String>,
        /// Plugin cache path identifying the corresponding installed-plugin record.
        "pluginPath" => pub plugin_path: String,
    }

    /// Inspects persisted and live plugins under an explicit effective configuration without changing the existing user-only plugins.list API.
    pub(crate) struct PluginInspectInventoryRequest {
        /// Trusted caller-composed read configuration, not persisted by inspection.
        "configOverride" => pub config_override: serde_json::Value,
        /// Includes pending managed plugins by default. False excludes uninstalled rows before source merging.
        "includeUninstalled" if is_none => pub include_uninstalled: Option<bool>,
        /// Effective policy for read-only inspection; mutation guards retain their own authority.
        "managedSettings" if is_none => pub managed_settings: Option<serde_json::Value>,
        /// Additional plugin directories in host precedence order.
        "pluginDirectories" if is_none => pub plugin_directories: Option<Vec<String>>,
        /// Seeds pre-migration enablement from installed records below explicit overrides.
        "seedEnabledPluginsFromInstalled" => pub seed_enabled_plugins_from_installed: bool,
        /// Working directory for repository overlay and live marketplace resolution.
        "workingDirectory" => pub working_directory: String,
    }

    /// A plugin registered from a verified materialisation.
    pub struct PluginInstallationSummary {
        /// Catalogue identity retained at install time.
        "catalogue" => pub catalogue: InstallationCatalogueIdentity,
        /// Whether the plugin is enabled for new sessions. Always false after installation.
        "enabled" => pub enabled: bool,
        /// ISO 8601 wall-clock installation time.
        "installedAt" => pub installed_at: String,
        /// Installed plugin name, as plugins.list, plugins.enable and plugins.uninstall identify it.
        "name" => pub name: String,
        /// Operation that installed the plugin.
        "operationId" => pub operation_id: String,
        /// Exact retained verified source identity.
        "source" => pub source: PluginInstallationSource,
        /// Install location without an absolute host path.
        "target" => pub target: PluginInstallationLocation,
    }

    /// Safe verified Agent Plugin review fields. No raw credential, candidate handle or plan handle.
    pub struct PluginInstallationReview {
        /// Exact reviewed Agent Plugin installation action.
        "action" => pub action: PluginInstallationReviewAction,
        /// Catalogue identity retained from the bound candidate, or verified data for a reference.
        "catalogue" => pub catalogue: InstallationCatalogueIdentity,
        /// Manifest description when present.
        "description" if is_none => pub description: Option<String>,
        /// Reviewed files and digests.
        "files" => pub files: Vec<PluginInstallationFileReview>,
        /// Installing never grants immediate use; the plugin is registered disabled.
        "installsDisabled" => pub installs_disabled: bool,
        /// Complete verified manifest content. Planning refuses with review-too-large
        /// when this exceeds 262144 UTF-8 bytes; it is never truncated.
        "manifestContent" => pub manifest_content: String,
        /// Relative path of the verified plugin manifest.
        "manifestPath" => pub manifest_path: String,
        /// MCP servers the verified files declare, exactly as an install of these files loads
        /// them. Omitted when the plugin declares none.
        "mcpServers" if is_none => pub mcp_servers: Option<Vec<PluginInstallationMcpServerReview>>,
        /// Installed plugin name, derived from the verified manifest exactly as a direct install derives it.
        "name" => pub name: String,
        /// Exact verified source identity.
        "source" => pub source: PluginInstallationSource,
        /// Exact install location without an absolute host path.
        "target" => pub target: PluginInstallationLocation,
        /// Total reviewed payload size in bytes.
        "totalBytes" => pub total_bytes: i64,
        /// Manifest version when present.
        "version" if is_none => pub version: Option<String>,
    }

    /// One plugin in a host invocation's complete merged inventory.
    pub(crate) struct PluginInvocationInventoryEntry {
        /// Whether an explicit host directory supplies this plugin.
        "external" => pub external: bool,
        /// Plugin metadata and effective activation.
        "plugin" => pub plugin: InstalledPluginInfo,
    }

    /// Plugins installed for the session, with their enabled state and version metadata.
    pub struct PluginList {
        /// Installed plugins
        "plugins" => pub plugins: Vec<Plugin>,
    }

    /// Identifies a marketplace to probe without refreshing its checkout.
    pub struct PluginMarketplaceCheckUpdateRequest {
        /// Configured marketplace name.
        "name" => pub name: String,
    }

    /// Searches all configured plugin marketplaces, not the Agent Finder catalog.
    pub struct PluginMarketplaceSearchRequest {
        /// Refreshes the configured marketplace checkouts before the search. Defaults to false.
        "forceRefresh" if is_none => pub force_refresh: Option<bool>,
        /// Case-insensitive substring matched against plugin names and descriptions.
        "query" => pub query: String,
    }

    /// Matching plugins across configured marketplaces, with partial failures.
    pub struct PluginMarketplaceSearchResult {
        /// Catalog or installation-inventory failures that did not prevent other results.
        "errors" => pub errors: Vec<PluginMarketplaceSearchError>,
        /// Matching catalog entries in configured marketplace order.
        "plugins" => pub plugins: Vec<PluginMarketplaceSearchEntry>,
    }

    /// Side-effect-free planning of one Agent Plugin search candidate through its Agent Finder materialisation.
    pub struct PluginPlanInstallRequest {
        /// Fresh single-use Agent Plugin candidate handle returned by a bound catalogue search.
        "candidateHandle" => pub candidate_handle: String,
        /// Required authenticated bound catalogue and agent-plugin-confirmed-installation capabilities.
        "contract" => pub contract: CatalogClientContract,
        /// Existing local session attached to this connection.
        "policySessionId" => pub policy_session_id: String,
    }

    /// Resolves plugin policy through the requesting connection's original credential owner.
    pub(crate) struct PluginPolicyResolveInvocationRequest {
        /// Optional active account identity; credentials still resolve through the original owner.
        "authInfo" if is_none => pub auth_info: Option<AuthIdentity>,
        /// Reads account and server policy from local caches without network access.
        "cacheOnly" => pub cache_only: bool,
        /// Host client identity supplied to the policy helper.
        "clientName" => pub client_name: String,
        /// Host home directory for policy and cache locations.
        "homeDirectory" => pub home_directory: String,
        /// Host platform in Node platform spelling.
        "platform" => pub platform: String,
        /// Whether a configured policy helper may run.
        "policyHelperEnabled" => pub policy_helper_enabled: bool,
        /// Retains authoritative source layers for subsequent guarded mutations.
        "retainPolicy" if is_none => pub retain_policy: Option<bool>,
        /// Stops on ingestion exceptions instead of reloading the device layer.
        "strict" => pub strict: bool,
        /// Host user agent supplied to policy retrieval.
        "userAgent" => pub user_agent: String,
        /// Working directory used by a directory-sensitive policy helper.
        "workingDirectory" => pub working_directory: String,
    }

    /// Built-in plugin to activate.
    pub struct PluginsActivateRequest {
        /// Name of a built-in plugin of this server, for example "browser-use".
        "name" => pub name: String,
    }

    /// The result of a built-in plugin activation.
    pub struct PluginsActivateResult {
        /// The hook error. Present only when status is failed.
        "message" if is_none => pub message: Option<String>,
        /// Whether the plugin's sessionStart hooks ran, or why they did not run.
        "status" => pub status: PluginActivationStatus,
    }

    /// Resolve managed Browser activation through the connection's original credential owner.
    pub(crate) struct PluginsBuiltinResolveActivationRequest {
        /// Existing launch populations for the policy-helper gate.
        #[doc(hidden)]
        "audience" => pub(crate) audience: McpInvocationAudience,
        /// Embedding client identity for the policy helper.
        "clientName" => pub client_name: String,
        /// Effective user and trusted repository settings.
        "userSettings" => pub user_settings: serde_json::Value,
        /// Working directory for the policy helper.
        "workingDirectory" => pub working_directory: String,
    }

    /// Browser activation after the managed-over-user whole-plugin policy.
    pub(crate) struct PluginsBuiltinResolveActivationResult {
        /// Whether the bundled Browser may contribute MCP servers.
        "browserEnabled" => pub browser_enabled: bool,
        /// Whether policy resolution exceeded the existing two-second budget.
        "timedOut" => pub timed_out: bool,
    }

    /// Trusted built-in plugin directories to use for this runtime process.
    pub struct PluginsBuiltinSetRequest {
        /// Complete replacement set of trusted built-in plugin directories. Every entry must be an absolute local filesystem path no longer than 4096 characters.
        "paths" => pub paths: Vec<String>,
    }

    /// Plugin names (or specs) to disable, plus the optional working directory the repository-controlled guard is evaluated against.
    pub struct PluginsDisableRequest {
        /// Plugin names, "plugin@marketplace" specs, or opaque directSourceId values from inventory to disable. Use directSourceId to distinguish same-named direct installations. Unknown targets and session-only plugin-directory mounts are ignored. Direct-install decisions persist on the installation record. Plugin-owned MCP servers are stopped in active sessions immediately; other plugin contributions remain available until each session reloads plugins.
        "names" => pub names: Vec<String>,
        /// Working directory whose repository `enabledPlugins` overlay decides whether this mutation is repository-controlled. Hosts that serve sessions across several repositories (the SDK server) should pass the session's directory; otherwise the guard is evaluated against the server process's own working directory, which may belong to a different repository. Defaults to the server's current working directory.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Plugin names (or specs) to enable, plus the optional working directory the repository-controlled guard is evaluated against.
    pub struct PluginsEnableRequest {
        /// Plugin names, "plugin@marketplace" specs, or opaque directSourceId values from inventory to enable. Use directSourceId to distinguish same-named direct installations. Unknown targets and session-only plugin-directory mounts are ignored. Direct-install decisions persist on the installation record; active sessions must reload plugins to load newly enabled contributions.
        "names" => pub names: Vec<String>,
        /// Working directory whose repository `enabledPlugins` overlay decides whether this mutation is repository-controlled. Hosts that serve sessions across several repositories (the SDK server) should pass the session's directory; otherwise the guard is evaluated against the server process's own working directory, which may belong to a different repository. Defaults to the server's current working directory.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Plugin source and optional working directory for relative-path resolution.
    pub struct PluginsInstallRequest {
        /// Plugin install spec. Accepts the same forms as the CLI: "plugin@marketplace" (marketplace install), "owner/repo" or "owner/repo:subpath" (GitHub direct), an http/https/ssh URL, or a local path. Direct (non-marketplace) installs are deprecated and will produce a deprecationWarning in the result.
        "source" => pub source: String,
        /// Working directory used to resolve relative local paths in `source`. Defaults to the server's current working directory.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Optional workspace settings for a plugin catalog or bulk update through the original caller's runtime. Omission retains the server's configuration.
    pub struct PluginsInvocationRequest {
        /// Effective user and repository settings for this invocation. Runtime-owned managed restrictions still apply.
        "configOverride" if is_none => pub config_override: Option<serde_json::Value>,
        /// Managed settings supplied by the host for canonical plugin policy evaluation. This value does not select a credential owner.
        "managedSettings" if is_none => pub managed_settings: Option<serde_json::Value>,
        /// Working directory whose repository settings and plugin sources apply to this invocation.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Optional read-only plugin discovery context. The runtime resolves account, policy, and workspace trust. This query does not change settings.
    pub struct PluginsListRequest {
        /// External plugin directories mounted for this query only. Relative paths resolve against workingDirectory. These directories do not become trusted built-ins.
        "pluginDirectories" if is_none => pub plugin_directories: Option<Vec<String>>,
        /// Working directory for repository overlays and live marketplaces. Defaults to the server working directory.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Marketplace source and optional working directory for relative-path resolution.
    pub struct PluginsMarketplacesAddRequest {
        /// Marketplace source. Accepts the same forms as the CLI: "owner/repo" or "owner/repo#ref" (GitHub), an http/https/ssh URL (optionally with #ref), a git scp-style URL (user@host:path), or a local path. The marketplace's own name (from its manifest) is used as the registration key.
        "source" => pub source: String,
        /// Working directory used to resolve relative local paths in `source`. Defaults to the server's current working directory.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Name of the marketplace whose plugin catalog to fetch.
    pub struct PluginsMarketplacesBrowseRequest {
        /// Marketplace name to browse
        "name" => pub name: String,
    }

    /// Optional marketplace name; omit to refresh all.
    pub struct PluginsMarketplacesRefreshRequest {
        /// Marketplace name to refresh. When omitted, every registered marketplace is refreshed.
        "name" if is_none => pub name: Option<String>,
    }

    /// Name of the marketplace to remove and an optional force flag.
    pub struct PluginsMarketplacesRemoveRequest {
        /// When true, also uninstall every plugin sourced from this marketplace. When false (default), removal is a no-op if any plugin from this marketplace is installed and the dependent plugin names are returned in the result.
        "force" if is_none => pub force: Option<bool>,
        /// Marketplace name to remove
        "name" => pub name: String,
    }

    /// Resolves active plugin sources with runtime-owned folder trust and managed policy.
    pub(crate) struct PluginSourcesResolveRequest {
        /// Configuration root for user settings and persisted installations.
        "configDir" => pub config_dir: String,
        /// Explicit plugin directories in host precedence order.
        "pluginDirectories" if is_none => pub plugin_directories: Option<Vec<String>>,
        /// Working directory for trusted repository overlays and live marketplaces.
        "workingDirectory" => pub working_directory: String,
    }

    /// Optional flags controlling which side effects the reload performs.
    pub struct PluginsReloadRequest {
        /// When true, skip repo-level hooks during the hook reload. Use before folder trust is confirmed; load them post-trust via `sessions.loadDeferredRepoHooks`.
        "deferRepoHooks" if is_none => pub defer_repo_hooks: Option<bool>,
        /// Re-run custom-agent discovery after refreshing plugins. Defaults to true.
        "reloadCustomAgents" if is_none => pub reload_custom_agents: Option<bool>,
        /// Re-discover and relaunch subprocess extensions (including plugin-shipped extensions) after refreshing plugins. Defaults to true. Has no effect when the session has no active extension controller (e.g. extensions were not requested for the session).
        "reloadExtensions" if is_none => pub reload_extensions: Option<bool>,
        /// Re-load user, plugin, and (subject to `deferRepoHooks`) repo hooks. Defaults to true. Has no effect when the host has not registered a hook reloader (e.g. remote sessions).
        "reloadHooks" if is_none => pub reload_hooks: Option<bool>,
        /// Reload MCP server connections after refreshing plugins. Defaults to true.
        "reloadMcp" if is_none => pub reload_mcp: Option<bool>,
    }

    /// Canonical activation after workspace consent and plugin policy reconciliation.
    pub struct PluginsResolveActivationResult {
        /// Current activation, or null before activation resolves.
        "snapshot" if is_none => pub snapshot: Option<UIPluginActivationSnapshot>,
        /// Whether the runtime trusts the workspace.
        "trusted" => pub trusted: bool,
        /// Current working directory of the session.
        "workingDirectory" => pub working_directory: String,
        /// Authoritative workspace root, when known.
        "workspaceRoot" if is_none => pub workspace_root: Option<String>,
    }

    /// Explicit directories to inspect without installing or activating their contents.
    pub struct PluginsScanDirectoriesRequest {
        /// Plugin directories in caller precedence order.
        "paths" => pub paths: Vec<String>,
        /// Base directory for relative paths. Empty retains launcher-relative resolution.
        "workingDirectory" => pub working_directory: String,
    }

    /// Recognized directory mounts and their manifest diagnostics.
    pub struct PluginsScanDirectoriesResult {
        /// Runtime-resolved directory metadata, in the same order as the plugin records.
        "directories" => pub directories: Vec<PluginDirectoryMetadata>,
        /// Synthetic installed-plugin records for valid directories.
        "plugins" => pub plugins: Vec<InstalledPlugin>,
        /// Report-and-ignore diagnostics for rejected directories or manifest fields.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Name (or spec) of the plugin to uninstall.
    pub struct PluginsUninstallRequest {
        /// Stable source identity for a direct (non-marketplace) install. Disambiguates uninstall when multiple installed plugins share the same name.
        "directSourceId" if is_none => pub direct_source_id: Option<String>,
        /// Plugin name or "plugin@marketplace" spec to uninstall. When ambiguous, prefer the fully-qualified spec.
        "name" => pub name: String,
    }

    /// Name (or spec) of the plugin to update.
    pub struct PluginsUpdateRequest {
        /// Plugin name or "plugin@marketplace" spec to update.
        "name" => pub name: String,
    }

    /// Per-plugin result from updating all plugins, with versions, skills installed, success flag, and optional error.
    pub struct PluginUpdateAllEntry {
        /// Whether the plugin's installed content or persisted metadata actually changed (success only). Absent on older runtimes.
        "changed" if is_none => pub changed: Option<bool>,
        /// Error message (failure only)
        "error" if is_none => pub error: Option<String>,
        /// Marketplace the plugin came from. Empty string ("") for direct installs.
        "marketplace" => pub marketplace: String,
        /// Plugin name that was updated
        "name" => pub name: String,
        /// Version after the update, when available
        "newVersion" if is_none => pub new_version: Option<String>,
        /// Previously installed version, when available
        "previousVersion" if is_none => pub previous_version: Option<String>,
        /// Number of skills installed after the update (success only)
        "skillsInstalled" if is_none => pub skills_installed: Option<i64>,
        /// Whether the update succeeded for this plugin
        "success" => pub success: bool,
        /// Warnings from the updated plugin's manifest, including ignored fields or the reason the loader rejects the plugin. Callers should surface these to end users. Absent when the manifest raised none.
        "warnings" if is_none => pub warnings: Option<Vec<String>>,
    }

    /// Update availability without installation or checkout mutation. An error means availability is unknown.
    pub struct PluginUpdateCheckResult {
        /// Explanation when availability cannot be established.
        "error" if is_none => pub error: Option<String>,
        /// Installed plugin version, when known.
        "installedVersion" if is_none => pub installed_version: Option<String>,
        /// Cached catalog version, when known.
        "latestVersion" if is_none => pub latest_version: Option<String>,
        /// True when a marketplace has no cached checkout yet.
        "notFetched" if is_none => pub not_fetched: Option<bool>,
        /// True only when the probe establishes an available update.
        "updateAvailable" => pub update_available: bool,
    }

    /// Applies exactly one retained verified Skill installation plan.
    pub struct SkillApplyInstallRequest {
        /// Required authenticated bound catalogue and Skill installation capabilities.
        "contract" => pub contract: CatalogClientContract,
        /// Opaque original plan, consumed once.
        "planHandle" => pub plan_handle: String,
        /// Same existing selected session as planning.
        "policySessionId" => pub policy_session_id: String,
    }

    /// One-use application of the exact retained Skill removal plan.
    pub struct SkillApplyUninstallRequest {
        /// Required authenticated bound installation contract.
        "contract" => pub contract: CatalogClientContract,
        /// Opaque original removal plan, consumed once.
        "planHandle" => pub plan_handle: String,
        /// Same existing selected session as removal preparation.
        "policySessionId" => pub policy_session_id: String,
    }

    /// Canonical directory where skills can be discovered or created, with scope, preference, and optional project path.
    pub struct SkillDiscoveryPath {
        /// Absolute path of the create/discovery target (may not exist on disk yet)
        "path" => pub path: String,
        /// Whether this is the canonical directory to create a new skill in its tier. At most one entry per tier is preferred; the `personal-agents` and `custom` scopes are never preferred.
        "preferredForCreation" => pub preferred_for_creation: bool,
        /// The input project path this directory was derived from (only for project scope)
        "projectPath" if is_none => pub project_path: Option<String>,
        /// Which tier this directory belongs to
        "scope" => pub scope: SkillDiscoveryScope,
    }

    /// Existing-operation control. A new session selector is deliberately not accepted.
    pub struct SkillInstallationOperationRequest {
        /// Required authenticated bound Skill installation capability.
        "contract" => pub contract: CatalogClientContract,
        /// Exact runtime-issued operation ID on the original connection.
        "operationId" => pub operation_id: String,
    }

    /// Inventory request under an explicitly selected existing session.
    pub struct SkillInstallationsRequest {
        /// Required authenticated bound installation contract.
        "contract" => pub contract: CatalogClientContract,
        /// Existing selected local session on this connection.
        "policySessionId" => pub policy_session_id: String,
    }

    /// Skills available to the session, with their enabled state.
    pub struct SkillList {
        /// Available skills
        "skills" => pub skills: Vec<Skill>,
    }

    /// Side-effect-free planning of one verified Agent Finder Skill candidate.
    pub struct SkillPlanInstallRequest {
        /// Fresh single-use AI skill candidate handle returned by a bound catalogue search.
        "candidateHandle" => pub candidate_handle: String,
        /// Required authenticated bound catalogue and Skill installation capabilities.
        "contract" => pub contract: CatalogClientContract,
        /// Existing local session attached to this connection.
        "policySessionId" => pub policy_session_id: String,
    }

    /// Read-only preparation of one owned Skill removal under fresh selected-session authority.
    pub struct SkillPlanUninstallRequest {
        /// Required authenticated bound installation contract.
        "contract" => pub contract: CatalogClientContract,
        /// Exact receipt to inspect.
        "installationId" => pub installation_id: String,
        /// Existing selected local session on this connection.
        "policySessionId" => pub policy_session_id: String,
    }

    /// Authoritative catalog metadata for one SDK-provided skill. The skill's SKILL.md text is fetched separately and lazily.
    pub struct SkillProviderDescriptor {
        /// Optional freeform argument hint used by slash-command catalogs.
        "argumentHint" if is_none => pub argument_hint: Option<String>,
        /// Description used in skill catalogs without fetching content.
        "description" => pub description: String,
        /// Absolute path to the folder that holds the skill's supporting files (scripts, references, templates, assets), in the session's path conventions: the host OS for local disk, or the registered SessionFs conventions. When the skill is activated the runtime lists the folder's files for the model through the session's filesystem, with the same rules as a file-based skill's folder; it never reads or copies them. On local disk the folder becomes a read-only skill root, like a configured skill directory. It is not shown in skill catalogs.
        "directory" if is_none => pub directory: Option<String>,
        /// Whether model invocation is disabled. Defaults to false.
        "disableModelInvocation" if is_none => pub disable_model_invocation: Option<bool>,
        /// Invocation and display name.
        "name" => pub name: String,
        /// Whether users may invoke the skill directly. Defaults to true.
        "userInvocable" if is_none => pub user_invocable: Option<bool>,
    }

    /// Catalog metadata returned by an SDK session's skill provider. Catalogs are limited to 1024 descriptors and 1 MiB of aggregate metadata.
    pub(crate) struct SkillProviderListResult {
        /// Skill descriptors in provider order. Invocation names must be unique under case-insensitive comparison.
        "skills" => pub skills: Vec<SkillProviderDescriptor>,
    }

    /// Identifies one SDK-provided skill by invocation name.
    pub(crate) struct SkillProviderReadRequest {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
        /// Invocation name of the skill to read.
        "name" => pub name: String,
    }

    /// SKILL.md content returned by an SDK session's skill provider. YAML frontmatter is optional: fields it omits come from the catalog descriptor, fields it declares must match the descriptor, and `allowed-tools` is read only from frontmatter. Supporting files come from the descriptor's `directory`.
    pub(crate) struct SkillProviderReadResult {
        /// SKILL.md text, with or without YAML frontmatter, or null when the provider has no skill with the requested name. The runtime enforces a 1 MiB UTF-8 byte limit.
        "markdown" => pub markdown: Option<String>,
    }

    /// One discovered local skill, without its content.
    pub struct SkillRemoveSourceEntry {
        /// Discovery directory that owns the skill file.
        "baseDir" => pub base_dir: String,
        /// Invocation name used to resolve a removal target.
        "name" => pub name: String,
        /// Original discovery source. Removal rejects unsupported or unowned sources.
        "source" => pub source: String,
    }

    /// Host-owned paths and environment for standalone skill management.
    pub(crate) struct SkillResourceContext {
        /// Settings paths and hook environment for the original host.
        "context" => pub context: UserSettingsHostContext,
        /// Workspace directory for repository sources and relative paths.
        "workingDirectory" => pub working_directory: String,
    }

    /// Loads full local skill records, including disabled records and command metadata.
    pub(crate) struct SkillResourceDiscoverRequest {
        /// Host paths and working directory.
        #[doc(hidden)]
        "host" => pub(crate) host: SkillResourceContext,
        /// Explicit plugin directories, appended after persisted and live plugin sources.
        "pluginDirectories" if is_none => pub plugin_directories: Option<Vec<String>>,
    }

    /// Registers a skill directory or installs a local or HTTPS skill definition.
    pub(crate) struct SkillResourceInstallRequest {
        /// Host paths and working directory.
        #[doc(hidden)]
        "host" => pub(crate) host: SkillResourceContext,
        /// Use the preferred project creation directory instead of personal storage.
        "project" if is_none => pub project: Option<bool>,
        /// Local file, directory, or HTTPS source.
        "source" => pub source: String,
        /// User agent for the existing runtime HTTPS fetcher.
        "userAgent" if is_none => pub user_agent: Option<String>,
    }

    /// Removes a personal or project skill, or unregisters a custom directory.
    pub(crate) struct SkillResourceRemoveRequest {
        /// Host paths and working directory.
        #[doc(hidden)]
        "host" => pub(crate) host: SkillResourceContext,
        /// Skill name or registered directory.
        "target" => pub target: String,
    }

    /// Atomically changes only one user's disabled skill entry under explicit host paths.
    pub(crate) struct SkillResourceSetEnabledRequest {
        /// Desired user-scope enablement.
        "enabled" => pub enabled: bool,
        /// Host paths and working directory.
        #[doc(hidden)]
        "host" => pub(crate) host: SkillResourceContext,
        /// Invocation name to enable or disable.
        "name" => pub name: String,
    }

    /// A skill or command directory supplied explicitly by a client.
    pub struct SkillScanSource {
        /// Absolute directory to scan.
        "path" => pub path: String,
        /// Stable source identifier for an owning plugin, when supplied.
        "pluginId" if is_none => pub plugin_id: Option<String>,
        /// Owning plugin's name, when applicable.
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Owning plugin's version, when applicable.
        "pluginVersion" if is_none => pub plugin_version: Option<String>,
        /// Discovery source, such as plugin, project, or custom.
        "source" => pub source: LocalSkillDefinitionSource,
        /// Source precedence tier, when explicitly supplied.
        "tier" if is_none => pub tier: Option<String>,
    }

    /// Explicit discovery inputs for clients that compose their own source set.
    pub struct SkillScanInputs {
        /// Explicit command directories and their source metadata.
        "commandSources" => pub command_sources: Vec<SkillScanSource>,
        /// Additional user-configured skill directories.
        "customDirectories" => pub custom_directories: Vec<String>,
        /// Repository boundary for project discovery. Omit it outside a repository.
        "projectRoot" if is_none => pub project_root: Option<String>,
        /// Explicit skill directories and their source metadata.
        "skillSources" => pub skill_sources: Vec<SkillScanSource>,
        /// Monorepo traversal start. Omission scans only the explicit repository boundary.
        "traversalDirectory" if is_none => pub traversal_directory: Option<String>,
    }

    /// Skill names to mark as disabled in global configuration, replacing any previous list.
    pub struct SkillsConfigSetDisabledSkillsRequest {
        /// List of skill names to disable
        "disabledSkills" => pub disabled_skills: Vec<String>,
    }

    /// Adds or removes a single skill from the global disabled list, leaving every other entry untouched.
    pub struct SkillsConfigSetSkillDisabledRequest {
        /// True to disable the skill, false to enable it
        "disabled" => pub disabled: bool,
        /// Name of the skill to add to or remove from the disabled list
        "name" => pub name: String,
    }

    /// Name of the skill to disable for the session.
    pub struct SkillsDisableRequest {
        /// Name of the skill to disable
        "name" => pub name: String,
    }

    /// Optional project paths and additional skill directories to include in discovery.
    pub struct SkillsDiscoverRequest {
        /// When true, omit skills from the host's global sources (personal, custom, plugin, and built-in), returning only project-scoped skills. For multitenant deployments.
        "excludeHostSkills" if is_none => pub exclude_host_skills: Option<bool>,
        /// Optional skill scan paths to exclude from discovery.
        "ignoredSkillsLocations" if is_none => pub ignored_skills_locations: Option<Vec<String>>,
        /// Optional list of project directory paths to scan for project-scoped skills
        "projectPaths" if is_none => pub project_paths: Option<Vec<String>>,
        /// Explicit discovery-only skill roots, not filesystem grants. Available without ambient discovery, subject to skill/managed disables. Relative paths resolve against the request's effective working directory when supplied. Null and omission are equivalent; an empty array contributes no explicit roots.
        "skillDirectories" if is_none => pub skill_directories: Option<Vec<String>>,
    }

    /// Name of the skill to enable for the session.
    pub struct SkillsEnableRequest {
        /// Name of the skill to enable
        "name" => pub name: String,
    }

    /// Persisted enablement update for one owned Skill installation.
    pub struct SkillSetEnabledRequest {
        /// Required authenticated bound Skill installation capability.
        "contract" => pub contract: CatalogClientContract,
        /// Persisted enablement value.
        "enabled" => pub enabled: bool,
        /// Exact receipt identity to update.
        "installationId" => pub installation_id: String,
        /// Existing selected local session to reconcile after persistence.
        "policySessionId" => pub policy_session_id: String,
    }

    /// Optional project paths to enumerate.
    pub struct SkillsGetDiscoveryPathsRequest {
        /// When true, omit the host's personal and custom skill directories, leaving only project directories. For multitenant deployments.
        "excludeHostSkills" if is_none => pub exclude_host_skills: Option<bool>,
        /// Optional skill scan paths to exclude from discovery.
        "ignoredSkillsLocations" if is_none => pub ignored_skills_locations: Option<Vec<String>>,
        /// Optional list of project directory paths. When omitted or empty, only personal and custom directories are returned.
        "projectPaths" if is_none => pub project_paths: Option<Vec<String>>,
        /// Explicit discovery-only skill roots to enumerate, including configured missing directories. Relative paths resolve against the request's effective working directory when supplied. These are not filesystem grants or preferred creation targets. Null and omission are equivalent.
        "skillDirectories" if is_none => pub skill_directories: Option<Vec<String>>,
    }

    /// Skills invoked during this session, ordered by invocation time (most recent last).
    pub struct SkillsGetInvokedResult {
        /// Skills invoked during this session, ordered by invocation time (most recent last)
        "skills" => pub skills: Vec<SkillsInvokedSkill>,
    }

    /// Installs a user-selected skill source without catalog plan semantics.
    pub struct SkillsInstallSourceRequest {
        /// Working directory for relative source paths.
        "cwd" => pub cwd: String,
        /// Personal destination for URL and file sources.
        "personalSkillsDir" => pub personal_skills_dir: String,
        /// Selects project scope. Directory registration requires personal scope.
        "project" => pub project: bool,
        /// Project destination for URL and file sources.
        "projectSkillsDir" => pub project_skills_dir: String,
        /// Current discovery directories. The result returns an updated copy.
        "skillDirectories" => pub skill_directories: Vec<String>,
        /// HTTPS URL, local skill file, or local discovery directory.
        "source" => pub source: String,
        /// User agent for runtime-owned HTTPS source requests.
        "userAgent" => pub user_agent: String,
    }

    /// Result of direct source installation. Catalog consent and defaults remain separate.
    pub struct SkillsInstallSourceResult {
        /// Source acquisition used by this operation.
        "kind" => pub kind: SkillInstallSourceKind,
        /// Skill name when a file was installed.
        "name" if is_none => pub name: Option<String>,
        /// Installed skill directory or registered discovery directory.
        "path" => pub path: String,
        /// File destination scope. Directory registration has no destination scope.
        "scope" if is_none => pub scope: Option<SkillInstallSourceScope>,
        /// Updated discovery directories for the caller to persist.
        "skillDirectories" => pub skill_directories: Vec<String>,
    }

    /// Diagnostics from reloading skill definitions, with warnings and errors as separate lists.
    pub struct SkillsLoadDiagnostics {
        /// Errors emitted while loading skills (e.g. skills that failed to load entirely)
        "errors" => pub errors: Vec<String>,
        /// Warnings emitted while loading skills (e.g. skills that loaded but had issues)
        "warnings" => pub warnings: Vec<String>,
    }

    /// Parsed definitions and source diagnostics from one canonical runtime load.
    pub struct SkillsLoadResult {
        /// Monotonic runtime cache invalidation generation.
        "cacheGeneration" => pub cache_generation: i64,
        /// Nonfatal configuration diagnostics from discovery, separate from definition warnings.
        "configurationWarnings" if is_none => pub configuration_warnings: Option<Vec<String>>,
        /// Working directory used for relative diagnostic paths.
        "displayCwd" => pub display_cwd: String,
        /// Diagnostics for definitions that could not load.
        "errors" => pub errors: Vec<String>,
        /// Definitions in canonical precedence order.
        "skills" => pub skills: Vec<LocalSkillDefinition>,
        /// Whether source observation requires a refresh.
        "sourcesChanged" => pub sources_changed: bool,
        /// Nonfatal diagnostics for loaded definitions.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Caller-owned inventory and storage roots for direct file removal.
    pub struct SkillsRemoveSourceInventory {
        /// Personal storage roots that the existing removal rules recognize.
        "personalSkillsDirs" => pub personal_skills_dirs: Vec<String>,
        /// Project storage root that the existing removal rules recognize.
        "projectSkillsDir" => pub project_skills_dir: String,
        /// Project and inherited discovery roots. When present, replaces projectSkillsDir.
        "projectSkillsDirs" if is_none => pub project_skills_dirs: Option<Vec<String>>,
        /// Local skills discovered before removal.
        "skills" => pub skills: Vec<SkillRemoveSourceEntry>,
    }

    /// Direct removal result. The caller persists discovery and disabled settings.
    pub struct SkillsRemoveSourceResult {
        /// Resource removed by this operation.
        "kind" => pub kind: SkillRemoveSourceKind,
        /// Skill name when a skill file was removed.
        "name" if is_none => pub name: Option<String>,
        /// Removed skill path or unregistered discovery directory.
        "path" => pub path: String,
        /// Updated discovery directories for the caller to persist.
        "skillDirectories" => pub skill_directories: Vec<String>,
    }

    /// Removes a user-selected source without changing verified catalog removal.
    pub struct SkillsRemoveSourceRequest {
        /// Working directory for relative removal paths.
        "cwd" => pub cwd: String,
        /// Required for file removal, but not for directory registration removal.
        "inventory" if is_none => pub inventory: Option<SkillsRemoveSourceInventory>,
        /// Current discovery directories. Removal returns an updated copy.
        "skillDirectories" => pub skill_directories: Vec<String>,
        /// Local skill name, file path, or registered discovery directory.
        "target" => pub target: String,
    }

    /// Explicit host approval for account-authenticated MCP endpoints.
    pub(crate) struct McpGitHubAuthPrepareRequest {
        /// Additional MCP configuration before approved servers leave ordinary configuration.
        "additionalConfigJson" => pub additional_config_json: String,
        /// Explicit server-name and exact-origin approvals from the host command line.
        "specifications" => pub specifications: Vec<String>,
    }

    /// All registered marketplaces, including built-in defaults.
    pub struct PluginsMarketplacesListResult {
        /// Registered marketplaces
        "marketplaces" => pub marketplaces: Vec<MarketplaceInfo>,
    }

    /// The retired marketplace migration result for the runtime's configured profile.
    pub struct PluginsMarketplacesMigrateRetiredDefaultResult {
        /// The marketplace registered by this call. Present only when status is migrated.
        "marketplace" if is_none => pub marketplace: Option<String>,
        /// Whether the migration changed the profile or why it left the profile unchanged.
        "status" => pub status: MarketplaceMigrationStatus,
    }

    /// Result of registering a new marketplace.
    pub struct PluginsMarketplacesAddResult {
        /// Final name of the marketplace as resolved from its manifest
        "name" => pub name: String,
    }

    /// Outcome of the remove attempt, including dependent-plugin info when applicable.
    pub struct PluginsMarketplacesRemoveResult {
        /// Names of installed plugins that prevented removal. Populated only when `removed=false`.
        "dependentPlugins" if is_none => pub dependent_plugins: Option<Vec<String>>,
        /// True when the marketplace was actually removed. False when removal was skipped because the marketplace has dependent plugins and `force` was not set.
        "removed" => pub removed: bool,
    }

    /// Plugins advertised by the marketplace.
    pub struct PluginsMarketplacesBrowseResult {
        /// Plugins advertised by the marketplace
        "plugins" => pub plugins: Vec<MarketplacePluginInfo>,
    }

    /// Result of refreshing one or more marketplace catalogs.
    pub struct PluginsMarketplacesRefreshResult {
        /// Per-marketplace refresh results in deterministic order.
        "results" => pub results: Vec<MarketplaceRefreshEntry>,
    }

    /// Skills discovered across global and project sources.
    pub struct SkillsDiscoverResult {
        /// Messages for skills that failed to load (e.g. malformed SKILL.md). Empty when host skills are excluded so host-local paths are not disclosed to multitenant callers.
        "errors" if is_none => pub errors: Option<Vec<String>>,
        /// All discovered skills across all sources
        "skills" => pub skills: Vec<ServerSkill>,
    }

    /// Extensions discovered from persisted Copilot home state and their effective loading mode. Launch-scoped additional plugins are not included.
    pub struct ExtensionsDiscoverResult {
        /// Discovered user and enabled installed-plugin extensions from persisted Copilot home state
        "extensions" => pub extensions: Vec<DiscoveredExtension>,
        /// Effective extension loading mode. Defaults to load_and_augment when unset.
        "mode" => pub mode: DiscoveredExtensionMode,
    }

    /// Identifies the target session.
    pub struct SkillProviderListParams {
        /// Target session identifier
        "sessionId" => pub session_id: SessionId,
    }
}

/// MCP server discovered by `mcp.discover`, with config source, optional plugin source, transport type, and enabled state.
#[doc = experimental_type_docs!()]
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredMcpServer {
    /// Effective serializable configuration, present only when includeConfiguration is true. Authentication remains owned by the runtime; callers must not log secret configuration values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration: Option<serde_json::Value>,
    /// Canonical identity and location of the effective server declaration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_source: Option<McpSourceRef>,
    /// Whether the server is enabled (not in the disabled list)
    pub enabled: bool,
    /// Server name (config key)
    pub name: String,
    /// Configuration source: user, workspace, plugin, or builtin
    pub source: McpServerSource,
    /// Plugin name that provided this server, when source is plugin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_plugin: Option<String>,
    /// Plugin version that provided this server, when source is plugin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_plugin_version: Option<String>,
    /// Server transport type: stdio, http, sse (deprecated), or memory
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<DiscoveredMcpServerType>,
}

impl std::fmt::Debug for DiscoveredMcpServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiscoveredMcpServer")
            .field(
                "configuration",
                &self.configuration.as_ref().map(|_| "<redacted>"),
            )
            .field("effective_source", &self.effective_source)
            .field("enabled", &self.enabled)
            .field("name", &self.name)
            .field("source", &self.source)
            .field("source_plugin", &self.source_plugin)
            .field("source_plugin_version", &self.source_plugin_version)
            .field("type", &self.r#type)
            .finish()
    }
}

wire_struct! {
    /// Discovered extension metadata, including source-qualified ID, name, discovery source, status, and optional process ID.
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `Extension` was published.
    #[doc = experimental_type_docs!()]
    #[non_exhaustive]
    pub struct ExtensionDetails {
        /// Source-qualified ID (e.g., 'project:my-ext', 'user:auth-helper', 'plugin:my-plugin:my-ext')
        "id" => pub id: String,
        /// Runtime-owned process log path, when available.
        "logPath" if is_none => pub log_path: Option<String>,
        /// Absolute executable module path discovered by the runtime.
        "modulePath" if is_none => pub module_path: Option<String>,
        /// Extension name (directory name)
        "name" => pub name: String,
        /// Process ID if the extension is running
        "pid" if is_none => pub pid: Option<i64>,
        /// Extension provenance: project, user, plugin, session, or explicit.
        "source" => pub source: ExtensionSource,
        /// Current status: running, dormant, disabled, failed, or starting
        "status" => pub status: ExtensionStatus,
    }

    /// Final remote configuration, not a template. The producer refuses external-value
    /// expansion before presenting this review. Receipt-owned secrets appear only as
    /// `${installation-secret:<id>}` references whose `<id>` matches a reviewed
    /// `${secret:<id>}` placeholder; values are never included.
    pub struct McpInstallationRemoteConfiguration {
        /// Configured headers, excluding separately authorised OAuth tokens. Values may
        /// contain owned secret references, never secret values.
        "headers" => pub headers: HashMap<String, String>,
        /// Configured tool selection, not permission to invoke those tools.
        "tools" => pub tools: Vec<String>,
        /// Transport in the effective persisted remote configuration.
        "transport" => pub transport: McpPlanRemoteTransport,
        /// Exact resolved endpoint, without templates or secret placeholders.
        "url" => pub url: String,
    }

    pub struct McpInstallationReviewUninstall {
        /// Exact reviewed installation action.
        "action" => pub action: McpInstallationReviewUninstallAction,
        /// Identity from the installed receipt.
        "identity" => pub identity: McpPlanResourceIdentity,
        /// Receipt-owned installation being removed.
        "installationId" => pub installation_id: String,
        /// Exact planner-owned secret slots to remove, excluding shared OAuth grants.
        "ownedSecretCount" => pub owned_secret_count: i64,
        /// Current removal policy, independent of permission to activate the server.
        "policy" => pub policy: McpPlanPolicyResult,
        /// Shared profile authentication is deliberately retained, not pending cleanup.
        "preservesSharedAuthentication" => pub preserves_shared_authentication: bool,
        /// Source identity and content commitment retained by the installed receipt.
        "provenance" => pub provenance: McpPlanProvenance,
        /// Whether uninstall restores a protected pre-install configuration.
        "restoresPreviousConfiguration" => pub restores_previous_configuration: bool,
        /// Exact destination, checked for intervening changes before mutation.
        "target" => pub target: McpPlanTarget,
    }

    /// Review for installing a verified Agent Plugin.
    pub struct InstallationReviewPluginReview {
        /// Exact reviewed Agent Plugin installation action.
        "action" => pub action: InstallationReviewPluginReviewAction,
        /// Catalogue identity retained from the bound candidate, or verified data for a reference.
        "catalogue" => pub catalogue: InstallationCatalogueIdentity,
        /// Manifest description when present.
        "description" if is_none => pub description: Option<String>,
        /// Reviewed files and digests.
        "files" => pub files: Vec<PluginInstallationFileReview>,
        /// Installing never grants immediate use; the plugin is registered disabled.
        "installsDisabled" => pub installs_disabled: bool,
        /// Complete verified manifest content. Planning refuses with review-too-large
        /// when this exceeds 262144 UTF-8 bytes; it is never truncated.
        "manifestContent" => pub manifest_content: String,
        /// Relative path of the verified plugin manifest.
        "manifestPath" => pub manifest_path: String,
        /// MCP servers the verified files declare, exactly as an install of these files loads
        /// them. Omitted when the plugin declares none.
        "mcpServers" if is_none => pub mcp_servers: Option<Vec<PluginInstallationMcpServerReview>>,
        /// Installed plugin name, derived from the verified manifest exactly as a direct install derives it.
        "name" => pub name: String,
        /// Exact verified source identity.
        "source" => pub source: PluginInstallationSource,
        /// Exact install location without an absolute host path.
        "target" => pub target: PluginInstallationLocation,
        /// Total reviewed payload size in bytes.
        "totalBytes" => pub total_bytes: i64,
        /// Manifest version when present.
        "version" if is_none => pub version: Option<String>,
    }

    pub struct InstallationReviewPlugin {
        /// Reviewed resource discriminator.
        "resource" => pub resource: InstallationReviewPluginResource,
        /// The exact verified Agent Plugin action and its reviewed files.
        "review" => pub review: InstallationReviewPluginReview,
    }

    /// A response is meaningful only on the connection and request that issued its challenge.
    pub struct InstallationConfirmationResponse {
        /// Exact challenge from the request.
        "confirmationId" => pub confirmation_id: String,
        /// Fresh explicit user decision. There is no default.
        "decision" => pub decision: InstallationDecision,
        /// Exact review commitment from the request.
        "reviewFingerprint" => pub review_fingerprint: String,
    }

    /// A JSON document to validate and compose.
    pub struct McpAdditionalConfigSourceJson {
        /// The source format: inline JSON or a host file.
        "kind" => pub kind: McpAdditionalConfigSourceJsonKind,
        /// Raw JSON text.
        "value" => pub value: String,
    }

    /// A document read from the host filesystem.
    pub struct McpAdditionalConfigSourceFile {
        /// The source format: inline JSON or a host file.
        "kind" => pub kind: McpAdditionalConfigSourceFileKind,
        /// Absolute path resolved by the caller.
        "path" => pub path: String,
    }

    pub struct McpHeadersHandlePendingHeadersRefreshRequestHeaders {
        /// Headers to overlay onto the MCP request. Dynamic headers override static config headers but do not replace SDK-managed request headers.
        "headers" => pub headers: HashMap<String, String>,
        /// Headers-refresh response variant discriminator.
        "kind" => pub kind: McpHeadersHandlePendingHeadersRefreshRequestHeadersKind,
        /// Optional lifetime in milliseconds for these returned headers. The runtime clamps its configured cache lifetime to this value.
        "ttlMs" if is_none => pub ttl_ms: Option<i64>,
    }

    pub struct McpHeadersHandlePendingHeadersRefreshRequestNone {
        /// Headers-refresh response variant discriminator.
        "kind" => pub kind: McpHeadersHandlePendingHeadersRefreshRequestNoneKind,
    }

    pub struct McpHeadersHandlePendingHeadersRefreshRequestError {
        /// Headers-refresh response variant discriminator.
        "kind" => pub kind: McpHeadersHandlePendingHeadersRefreshRequestErrorKind,
        /// Host credential broker failure, denial, or revocation reason.
        "message" => pub message: String,
    }

    /// One callback routed only to the engine's original observer.
    pub struct McpIdeClientCallback {
        /// Unique live-client identity, independent of server name and graph token.
        "callbackId" => pub callback_id: String,
        /// Tool, protocol, cancellation, or release operation as JSON.
        "requestJson" => pub request_json: String,
        /// Canonical session that owns this client.
        "sessionId" => pub session_id: SessionId,
    }

    /// Serialized response from the original host's live IDE client.
    pub struct McpIdeClientCallbackResult {
        /// The backing client's result as JSON.
        "resultJson" => pub result_json: String,
    }

    /// Already-confirmed durable work must be reconciled before new mutations or inventory.
    pub struct McpInstallationManagementOutcomeRecoveryRequired {
        /// Installation management outcome discriminator.
        "kind" => pub kind: McpInstallationManagementOutcomeRecoveryRequiredKind,
    }

    pub struct McpInstallationManagementOutcomeInstallPrepared {
        /// Installation management outcome discriminator.
        "kind" => pub kind: McpInstallationManagementOutcomeInstallPreparedKind,
        /// Known original operation identity, returned before callback or effects.
        "operation" => pub operation: McpPreparedInstall,
    }

    pub struct McpInstallationManagementOutcomeListed {
        /// Owned receipts visible to the selected account and host.
        "installations" => pub installations: Vec<McpInstallationSummary>,
        /// Installation management outcome discriminator.
        "kind" => pub kind: McpInstallationManagementOutcomeListedKind,
    }

    pub struct McpInstallationManagementOutcomeRecovered {
        /// Freshly inspected receipts after successful durable reconciliation.
        "installations" => pub installations: Vec<McpInstallationSummary>,
        /// Installation management outcome discriminator.
        "kind" => pub kind: McpInstallationManagementOutcomeRecoveredKind,
    }

    pub struct McpInstallationManagementOutcomeUninstallPlanned {
        /// Installation management outcome discriminator.
        "kind" => pub kind: McpInstallationManagementOutcomeUninstallPlannedKind,
        /// Original owned removal plan and operation.
        "plan" => pub plan: McpUninstallPlan,
    }

    pub struct McpInstallationOperationStatusPreparing {
        /// Whether cancellation has been requested, not proof that a write was undone.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        /// Original operation progress discriminator.
        "phase" => pub phase: McpInstallationOperationStatusPreparingPhase,
    }

    pub struct McpInstallationOperationStatusPrepared {
        /// Whether the inert prepared operation was asked to cancel.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        /// Original operation progress discriminator.
        "phase" => pub phase: McpInstallationOperationStatusPreparedPhase,
    }

    pub struct McpInstallationOperationStatusAwaitingConfirmation {
        /// Whether the pending human callback was asked to cancel.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        /// Original operation progress discriminator.
        "phase" => pub phase: McpInstallationOperationStatusAwaitingConfirmationPhase,
    }

    pub struct McpInstallationOperationStatusRevalidating {
        /// Whether source or authority revalidation was asked to cancel.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        /// Original operation progress discriminator.
        "phase" => pub phase: McpInstallationOperationStatusRevalidatingPhase,
    }

    pub struct McpInstallationOperationStatusApplying {
        /// Whether applying was asked to cancel; already-started effects retain their lease.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        /// Original operation progress discriminator.
        "phase" => pub phase: McpInstallationOperationStatusApplyingPhase,
    }

    pub struct McpInstallationOutcomeInstalled {
        /// Durable installation succeeded but final transaction cleanup remains.
        "cleanupPending" => pub cleanup_pending: bool,
        /// Receipt identity produced by the confirmed transaction.
        "installation" => pub installation: McpInstallationSummary,
        /// Terminal installation outcome discriminator.
        "kind" => pub kind: McpInstallationOutcomeInstalledKind,
    }

    pub struct McpInstallationOutcomeUninstalled {
        /// Durable removal succeeded but final cleanup remains.
        "cleanupPending" => pub cleanup_pending: bool,
        /// Exact removed receipt identity.
        "installationId" => pub installation_id: String,
        /// Terminal installation outcome discriminator.
        "kind" => pub kind: McpInstallationOutcomeUninstalledKind,
        /// Original removal operation.
        "operationId" => pub operation_id: String,
        /// Any grants in the incumbent shared OAuth store remain unowned and retained.
        "preservedSharedAuthentication" => pub preserved_shared_authentication: bool,
        /// Exact owned input slots removed, excluding shared OAuth credentials.
        "removedOwnedSecrets" => pub removed_owned_secrets: i64,
        /// Whether protected pre-install configuration was restored.
        "restoredPreviousConfiguration" => pub restored_previous_configuration: bool,
    }

    /// The durable transaction was aborted or fully compensated.
    pub struct McpInstallationOutcomeRolledBack {
        /// Terminal installation outcome discriminator.
        "kind" => pub kind: McpInstallationOutcomeRolledBackKind,
        /// Original connection-owned operation.
        "operationId" => pub operation_id: String,
        /// Cause of the fully aborted or compensated operation.
        "reason" => pub reason: McpInstallationFailureReason,
    }

    /// A write may have completed. Recover and inspect durable state before retrying.
    pub struct McpInstallationOutcomeRecoveryRequired {
        /// Terminal installation outcome discriminator.
        "kind" => pub kind: McpInstallationOutcomeRecoveryRequiredKind,
        /// Operation whose durable result must be recovered and inspected.
        "operationId" => pub operation_id: String,
    }

    pub struct McpInstallationOutcomeDeclined {
        /// Terminal installation outcome discriminator.
        "kind" => pub kind: McpInstallationOutcomeDeclinedKind,
        /// Original operation explicitly declined by the user.
        "operationId" => pub operation_id: String,
    }

    pub struct McpInstallationOutcomeCancelled {
        /// Terminal installation outcome discriminator.
        "kind" => pub kind: McpInstallationOutcomeCancelledKind,
        /// Original operation cancelled before a terminal application result.
        "operationId" => pub operation_id: String,
    }

    pub struct McpInstallationOutcomeRefused {
        /// Terminal installation outcome discriminator.
        "kind" => pub kind: McpInstallationOutcomeRefusedKind,
        /// Present once an operation has been allocated; never a plan handle.
        "operationId" if is_none => pub operation_id: Option<String>,
        /// Specific bounded refusal, never a success-shaped fallback.
        "reason" => pub reason: McpInstallationFailureReason,
    }

    pub struct McpInstallationManagementOutcomeRefused {
        /// Installation management outcome discriminator.
        "kind" => pub kind: McpInstallationManagementOutcomeRefusedKind,
        /// Specific bounded refusal.
        "reason" => pub reason: McpInstallationFailureReason,
    }

    /// Authorization URL presented by the original SDK requester.
    pub(crate) struct McpOauthAuthorizationUrlCallback {
        /// Authorization URL that the requester must present.
        "authorizationUrl" => pub authorization_url: String,
        /// Identity reserved by the original requester.
        "flowId" => pub flow_id: String,
        /// Session that owns the authentication attempt.
        "sessionId" => pub session_id: SessionId,
    }

    /// Dispose an explicit host store without altering the session authorizer's owner.
    pub(crate) struct McpOauthDisposeStoreRequest {
        /// Host-selected identity of the explicit store.
        "storeId" => pub store_id: String,
    }

    /// Correlation identity reserved before an effectful authentication request.
    pub(crate) struct McpOauthFlowIdentityRequest {
        /// Host-chosen identity, unique within this session requester.
        "flowId" => pub flow_id: String,
    }

    /// Progress from an OAuth attempt to its original SDK requester.
    pub(crate) struct McpOauthFlowStatusCallback {
        /// Identity reserved by the original requester.
        "flowId" => pub flow_id: String,
        /// Status detail for the host UI, or null when absent.
        "message" => pub message: Option<String>,
        /// Serialized device authorization details, or null when absent.
        "payloadJson" => pub payload_json: Option<String>,
        /// Session that owns the authentication attempt.
        "sessionId" => pub session_id: SessionId,
        /// Current OAuth flow status.
        "status" => pub status: String,
    }

    pub struct McpOauthPendingRequestResponseToken {
        /// Access token acquired by the SDK host
        "accessToken" => pub access_token: String,
        /// Token lifetime in seconds, if known.
        "expiresIn" if is_none => pub expires_in: Option<i64>,
        /// OAuth response variant discriminator.
        "kind" => pub kind: McpOauthPendingRequestResponseTokenKind,
        /// OAuth token type. Defaults to bearer when omitted.
        "tokenType" if is_none => pub token_type: Option<String>,
    }

    pub struct McpOauthPendingRequestResponseCancelled {
        /// OAuth response variant discriminator.
        "kind" => pub kind: McpOauthPendingRequestResponseCancelledKind,
    }

    /// Delegate noninteractive refresh to the original runtime authorization operation.
    /// Valid only for a Refresh request advertising runtimeRefreshSupported.
    pub struct McpOauthPendingRequestResponseRuntimeRefresh {
        /// OAuth response variant discriminator.
        "kind" => pub kind: McpOauthPendingRequestResponseRuntimeRefreshKind,
    }

    pub struct McpOauthProbeResultNoAuthRequired {
        /// HTTP response returned by the server.
        "httpResponse" => pub http_response: McpOauthHttpResponse,
        /// Probe outcome variant discriminator.
        "status" => pub status: McpOauthProbeResultNoAuthRequiredStatus,
    }

    pub struct McpOauthProbeResultAuthenticated {
        /// HTTP response returned by the server.
        "httpResponse" => pub http_response: McpOauthHttpResponse,
        /// Probe outcome variant discriminator.
        "status" => pub status: McpOauthProbeResultAuthenticatedStatus,
    }

    pub struct McpOauthProbeResultNeedsAuth {
        /// HTTP 401 or 403 response returned by the server.
        "httpResponse" => pub http_response: McpOauthHttpResponse,
        /// Why authentication is needed.
        "reason" => pub reason: McpOauthProbeNeedsAuthReason,
        /// Probe outcome variant discriminator.
        "status" => pub status: McpOauthProbeResultNeedsAuthStatus,
        /// Parsed WWW-Authenticate challenge parameters, when present and parseable.
        "wwwAuthenticateParams" if is_none => pub www_authenticate_params: Option<McpOauthWWWAuthenticateParams>,
    }

    pub struct McpOauthProbeResultFailed {
        /// Human-readable probe failure detail.
        "error" => pub error: String,
        /// HTTP response returned by the server, when the probe reached the server and captured the complete response.
        "httpResponse" if is_none => pub http_response: Option<McpOauthHttpResponse>,
        /// Probe outcome variant discriminator.
        "status" => pub status: McpOauthProbeResultFailedStatus,
    }

    /// Persist a confidential client's static secret without exposing token-store CRUD.
    pub(crate) struct McpOauthSaveStaticClientSecretRequest {
        /// Secret to persist in the selected credential owner.
        "secret" => pub secret: String,
        /// Preserve hostless credential and account selection.
        "sessionless" if is_none => pub sessionless: Option<bool>,
        /// Credential owner. Omission uses the authoritative session store.
        #[doc(hidden)]
        "store" if is_none => pub(crate) store: Option<McpOauthFlowStore>,
        /// Runtime OAuth credential key.
        "storeKey" => pub store_key: String,
    }

    /// A narrow token-validity query against the chosen credential owner.
    pub(crate) struct McpOauthStoredGrantRequest {
        /// Preserve hostless credential and account selection.
        "sessionless" if is_none => pub sessionless: Option<bool>,
        /// Static client identity required for refresh, when configured.
        #[doc(hidden)]
        "staticClientConfig" if is_none => pub(crate) static_client_config: Option<McpOauthFlowStaticClientConfig>,
        /// Credential owner. Omission uses the authoritative session store.
        #[doc(hidden)]
        "store" if is_none => pub(crate) store: Option<McpOauthFlowStore>,
        /// Runtime OAuth credential key.
        "storeKey" => pub store_key: String,
    }

    /// Derive a credential key through the selected account and store owner.
    pub(crate) struct McpOauthStoreKeyRequest {
        /// Static OAuth client identity, when configured.
        "clientId" if is_none => pub client_id: Option<String>,
        /// Metadata document identity when no static client is configured.
        "clientIdMetadataUrl" if is_none => pub client_id_metadata_url: Option<String>,
        /// MCP endpoint whose credentials the key identifies.
        "serverUrl" => pub server_url: String,
        /// Preserve hostless credential and account selection.
        "sessionless" if is_none => pub sessionless: Option<bool>,
        /// Credential owner. Omission uses the authoritative session store.
        #[doc(hidden)]
        "store" if is_none => pub(crate) store: Option<McpOauthFlowStore>,
    }

    /// The server accepted an unauthenticated initialize request.
    pub struct McpOauthTestConnectionResultConnected {
        "status" => pub status: McpOauthTestConnectionResultConnectedStatus,
    }

    /// The server refused the initialize request with an authentication challenge.
    pub struct McpOauthTestConnectionResultNeedsAuth {
        /// The transport's authentication error message.
        "error" => pub error: String,
        /// Exact refusing HTTP response, when the transport captured it.
        "httpResponse" if is_none => pub http_response: Option<McpOauthHttpResponse>,
        "status" => pub status: McpOauthTestConnectionResultNeedsAuthStatus,
        /// Raw WWW-Authenticate header, when the refusing response supplies one.
        "wwwAuthenticateHeader" if is_none => pub www_authenticate_header: Option<String>,
        /// Parsed challenge parameters from the refusing HTTP response.
        "wwwAuthenticateParams" if is_none => pub www_authenticate_params: Option<McpOauthWWWAuthenticateParams>,
    }

    /// The handshake failed for a reason other than authentication.
    pub struct McpOauthTestConnectionResultFailed {
        /// Transport or session policy failure detail.
        "error" => pub error: String,
        "status" => pub status: McpOauthTestConnectionResultFailedStatus,
    }

    /// A verified Agent Plugin installation plan was prepared.
    pub struct PluginInstallationManagementOutcomeInstallPlanned {
        /// Agent Plugin installation management outcome discriminator.
        "kind" => pub kind: PluginInstallationManagementOutcomeInstallPlannedKind,
        /// Prepared install plan.
        "plan" => pub plan: PluginInstallPlan,
    }

    /// The request was refused without preparing a plan.
    pub struct PluginInstallationManagementOutcomeRefused {
        /// Agent Plugin installation management outcome discriminator.
        "kind" => pub kind: PluginInstallationManagementOutcomeRefusedKind,
        /// Bounded refusal reason.
        "reason" => pub reason: PluginInstallationFailureReason,
        /// Whole seconds GitHub asked the caller to wait, present only with source-rate-limited.
        "retryAfterSeconds" if is_none => pub retry_after_seconds: Option<i64>,
    }

    /// The verified plugin was registered disabled.
    pub struct PluginInstallationOutcomeInstalled {
        /// Installed plugin summary.
        "installation" => pub installation: PluginInstallationSummary,
        /// Terminal Agent Plugin installation outcome discriminator.
        "kind" => pub kind: PluginInstallationOutcomeInstalledKind,
    }

    /// The user declined the confirmation request.
    pub struct PluginInstallationOutcomeDeclined {
        /// Terminal Agent Plugin installation outcome discriminator.
        "kind" => pub kind: PluginInstallationOutcomeDeclinedKind,
        /// Original operation identity.
        "operationId" => pub operation_id: String,
    }

    /// The confirmation was cancelled before any change.
    pub struct PluginInstallationOutcomeCancelled {
        /// Terminal Agent Plugin installation outcome discriminator.
        "kind" => pub kind: PluginInstallationOutcomeCancelledKind,
        /// Original operation identity.
        "operationId" => pub operation_id: String,
    }

    /// The operation was refused and nothing was installed.
    pub struct PluginInstallationOutcomeRefused {
        /// Terminal Agent Plugin installation outcome discriminator.
        "kind" => pub kind: PluginInstallationOutcomeRefusedKind,
        /// Present once an operation has been allocated.
        "operationId" if is_none => pub operation_id: Option<String>,
        /// Bounded refusal reason.
        "reason" => pub reason: PluginInstallationFailureReason,
        /// Whole seconds GitHub asked the caller to wait, present only with source-rate-limited.
        "retryAfterSeconds" if is_none => pub retry_after_seconds: Option<i64>,
    }

    /// Already-confirmed durable work must be reconciled before new mutations or inventory.
    pub struct SkillInstallationManagementOutcomeRecoveryRequired {
        /// Skill installation management outcome discriminator.
        "kind" => pub kind: SkillInstallationManagementOutcomeRecoveryRequiredKind,
    }

    /// Owned Skill installations were listed.
    pub struct SkillInstallationManagementOutcomeListed {
        /// Owned Skill installation summaries.
        "installations" => pub installations: Vec<SkillInstallationSummary>,
        /// Skill installation management outcome discriminator.
        "kind" => pub kind: SkillInstallationManagementOutcomeListedKind,
    }

    /// Recovery completed and inventory was inspected.
    pub struct SkillInstallationManagementOutcomeRecovered {
        /// Owned Skill installation summaries after recovery.
        "installations" => pub installations: Vec<SkillInstallationSummary>,
        /// Skill installation management outcome discriminator.
        "kind" => pub kind: SkillInstallationManagementOutcomeRecoveredKind,
    }

    /// Interrupted work was safely compensated and the pending marker was cleared.
    pub struct SkillInstallationManagementOutcomeRolledBack {
        /// Skill installation management outcome discriminator.
        "kind" => pub kind: SkillInstallationManagementOutcomeRolledBackKind,
        /// Original operation identity.
        "operation_id" => pub operation_id: String,
        /// Cause of the compensation.
        "reason" => pub reason: SkillInstallationFailureReason,
    }

    /// Original operation progress discriminator.
    pub struct SkillInstallationOperationStatusPreparing {
        /// Whether cancellation has been requested.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        "phase" => pub phase: SkillInstallationOperationStatusPreparingPhase,
    }

    /// Original operation progress discriminator.
    pub struct SkillInstallationOperationStatusPrepared {
        /// Whether cancellation has been requested.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        "phase" => pub phase: SkillInstallationOperationStatusPreparedPhase,
    }

    /// Original operation progress discriminator.
    pub struct SkillInstallationOperationStatusAwaitingConfirmation {
        /// Whether cancellation has been requested.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        "phase" => pub phase: SkillInstallationOperationStatusAwaitingConfirmationPhase,
    }

    /// Original operation progress discriminator.
    pub struct SkillInstallationOperationStatusRevalidating {
        /// Whether cancellation has been requested.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        "phase" => pub phase: SkillInstallationOperationStatusRevalidatingPhase,
    }

    /// Original operation progress discriminator.
    pub struct SkillInstallationOperationStatusApplying {
        /// Whether cancellation has been requested; already-started effects require recovery.
        "cancellationRequested" => pub cancellation_requested: bool,
        /// Original runtime-issued operation identity.
        "operationId" => pub operation_id: String,
        "phase" => pub phase: SkillInstallationOperationStatusApplyingPhase,
    }

    /// The verified Skill was installed disabled.
    pub struct SkillInstallationOutcomeInstalled {
        /// Durable installed Skill summary.
        "installation" => pub installation: SkillInstallationSummary,
        /// Terminal Skill installation outcome discriminator.
        "kind" => pub kind: SkillInstallationOutcomeInstalledKind,
    }

    /// The owned Skill was removed.
    pub struct SkillInstallationOutcomeUninstalled {
        /// Removed installation identity.
        "installationId" => pub installation_id: String,
        /// Terminal Skill installation outcome discriminator.
        "kind" => pub kind: SkillInstallationOutcomeUninstalledKind,
        /// Original removal operation identity.
        "operationId" => pub operation_id: String,
    }

    /// The durable transaction was aborted or fully compensated.
    pub struct SkillInstallationOutcomeRolledBack {
        /// Terminal Skill installation outcome discriminator.
        "kind" => pub kind: SkillInstallationOutcomeRolledBackKind,
        /// Original operation identity.
        "operationId" => pub operation_id: String,
        /// Cause of the fully aborted or compensated operation.
        "reason" => pub reason: SkillInstallationFailureReason,
    }

    /// A write may have completed. Recover and inspect durable state before retrying.
    pub struct SkillInstallationOutcomeRecoveryRequired {
        /// Terminal Skill installation outcome discriminator.
        "kind" => pub kind: SkillInstallationOutcomeRecoveryRequiredKind,
        /// Operation whose durable result must be recovered and inspected.
        "operationId" => pub operation_id: String,
    }

    /// The user declined the confirmation request.
    pub struct SkillInstallationOutcomeDeclined {
        /// Terminal Skill installation outcome discriminator.
        "kind" => pub kind: SkillInstallationOutcomeDeclinedKind,
        /// Original operation identity.
        "operationId" => pub operation_id: String,
    }

    /// The operation was cancelled before a terminal mutation.
    pub struct SkillInstallationOutcomeCancelled {
        /// Terminal Skill installation outcome discriminator.
        "kind" => pub kind: SkillInstallationOutcomeCancelledKind,
        /// Original operation identity.
        "operationId" => pub operation_id: String,
    }

    /// The operation was refused without applying changes.
    pub struct SkillInstallationOutcomeRefused {
        /// Terminal Skill installation outcome discriminator.
        "kind" => pub kind: SkillInstallationOutcomeRefusedKind,
        /// Present once an operation has been allocated.
        "operationId" if is_none => pub operation_id: Option<String>,
        /// Bounded refusal reason.
        "reason" => pub reason: SkillInstallationFailureReason,
        /// Whole seconds GitHub asked the caller to wait, present only with source-rate-limited.
        "retryAfterSeconds" if is_none => pub retry_after_seconds: Option<i64>,
    }

    /// Enablement changed and the selected session was reconciled.
    pub struct SkillInstallationManagementOutcomeEnabledChanged {
        /// Safe reload or reconciliation diagnostics.
        "diagnostics" => pub diagnostics: Vec<String>,
        /// Updated installation summary.
        "installation" => pub installation: SkillInstallationSummary,
        /// Skill installation management outcome discriminator.
        "kind" => pub kind: SkillInstallationManagementOutcomeEnabledChangedKind,
    }

    /// The management request was refused.
    pub struct SkillInstallationManagementOutcomeRefused {
        /// Skill installation management outcome discriminator.
        "kind" => pub kind: SkillInstallationManagementOutcomeRefusedKind,
        /// Bounded refusal reason.
        "reason" => pub reason: SkillInstallationFailureReason,
        /// Whole seconds GitHub asked the caller to wait, present only with source-rate-limited.
        "retryAfterSeconds" if is_none => pub retry_after_seconds: Option<i64>,
    }

    /// No directory registration matched. No files or settings changed.
    pub struct SkillsRemoveSourceOutcomeNeedsInventory {
        /// Direct source removal or an inventory request without mutation.
        "kind" => pub kind: SkillsRemoveSourceOutcomeNeedsInventoryKind,
    }

    /// The existing source removal rules resolved and removed the target.
    pub struct SkillsRemoveSourceOutcomeRemoved {
        /// Direct source removal or an inventory request without mutation.
        "kind" => pub kind: SkillsRemoveSourceOutcomeRemovedKind,
        /// Removal result and updated discovery directories.
        "result" => pub result: SkillsRemoveSourceResult,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpInstallationReviewInstall {
    /// Exact reviewed installation action.
    pub action: McpInstallationReviewInstallAction,
    /// Catalogue identity retained from the bound candidate when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalogue: Option<InstallationCatalogueIdentity>,
    /// Original catalogue trust metadata, not a verification claim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalogue_trust: Option<serde_json::Value>,
    /// The configuration change for the selected alternative only.
    pub configuration_change: McpPlanConfigurationChange,
    /// Complete effective remote configuration for final installation review.
    /// Earlier private selection reviews and package choices omit this field.
    /// The owned remote resource requires it before issuing confirmation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_configuration: Option<McpInstallationRemoteConfiguration>,
    /// Identity from the retained plan, not caller display text.
    pub identity: McpPlanResourceIdentity,
    /// Non-secret values supplied for this selected alternative.
    pub inputs: Vec<McpInstallationInput>,
    /// Policy decision bound to this plan.
    pub policy: McpPlanPolicyResult,
    /// Original source identity and content commitment.
    pub provenance: McpPlanProvenance,
    /// Explicit reviewed backend selection; no backend is accessed when no secrets are supplied.
    pub secret_storage: McpInstallationSecretStorage,
    /// Only the selected alternative is applied.
    pub selected_choice: McpPlanTransportChoice,
    /// Exact reviewed placeholders supplied separately. Never secret values.
    pub supplied_secrets: Vec<String>,
    /// Exact reviewed user-scope destination.
    pub target: McpPlanTarget,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationReviewMcp {
    /// Reviewed resource discriminator.
    pub resource: InstallationReviewMcpResource,
    /// The exact MCP action and its reviewed changes.
    pub review: McpInstallationReview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationReviewSkill {
    /// Reviewed resource discriminator.
    pub resource: InstallationReviewSkillResource,
    /// The exact verified Skill action and its reviewed files.
    pub review: SkillInstallationReview,
}

/// One connection-owned, expiring request for a trusted host's explicit user decision.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationConfirmationRequest {
    /// Opaque one-use challenge. Return unchanged; never log or persist.
    pub confirmation_id: String,
    /// Original plan expiry as an ISO 8601 timestamp. Confirmation never extends it.
    pub expires_at: String,
    /// Random identifier of this installation operation, not a plan handle.
    pub operation_id: String,
    /// Original engine-resolved selector for a bound operation, never a dispatch default.
    /// Bound MCP confirmation always includes it; correlate it with the original pending action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_session_id: Option<String>,
    /// Resource-specific review to present before collecting the user's decision.
    pub review: InstallationReview,
    /// Opaque commitment to the exact review and inputs. Return unchanged; never log.
    pub review_fingerprint: String,
}

/// Extensible [`McpConfigAddRequest`], including inputs added after it was published.
///
/// Required inputs are [`McpConfigAddOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConfigAddOptions {
    #[serde(flatten)]
    legacy: McpConfigAddRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    config_dir: Option<String>,
}

impl McpConfigAddOptions {
    /// Creates options with the required inputs.
    pub fn new(name: impl Into<String>, config: serde_json::Value) -> Self {
        Self {
            legacy: McpConfigAddRequest {
                name: name.into(),
                config,
            },
            config_dir: None,
        }
    }

    /// Configuration root override. Omitted uses the current host's configuration root. Does not change the host or its authentication owner.
    pub fn config_dir(mut self, value: impl Into<String>) -> Self {
        self.config_dir = Some(value.into());
        self
    }
}

/// Extensible [`McpConfigDisableRequest`], including inputs added after it was published.
///
/// Required inputs are [`McpConfigDisableOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConfigDisableOptions {
    #[serde(flatten)]
    legacy: McpConfigDisableRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    config_dir: Option<String>,
}

impl McpConfigDisableOptions {
    /// Creates options with the required inputs.
    pub fn new(names: Vec<String>) -> Self {
        Self {
            legacy: McpConfigDisableRequest { names },
            config_dir: None,
        }
    }

    /// Optional configuration root for user settings. Omission retains the connection's root; overrides require a trusted host or direct SDK caller.
    pub fn config_dir(mut self, value: impl Into<String>) -> Self {
        self.config_dir = Some(value.into());
        self
    }
}

/// Extensible [`McpConfigEnableRequest`], including inputs added after it was published.
///
/// Required inputs are [`McpConfigEnableOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConfigEnableOptions {
    #[serde(flatten)]
    legacy: McpConfigEnableRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    config_dir: Option<String>,
}

impl McpConfigEnableOptions {
    /// Creates options with the required inputs.
    pub fn new(names: Vec<String>) -> Self {
        Self {
            legacy: McpConfigEnableRequest { names },
            config_dir: None,
        }
    }

    /// Optional configuration root for user settings. Omission retains the connection's root; overrides require a trusted host or direct SDK caller.
    pub fn config_dir(mut self, value: impl Into<String>) -> Self {
        self.config_dir = Some(value.into());
        self
    }
}

/// Extensible [`McpConfigRemoveRequest`], including inputs added after it was published.
///
/// Required inputs are [`McpConfigRemoveOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConfigRemoveOptions {
    #[serde(flatten)]
    legacy: McpConfigRemoveRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    config_dir: Option<String>,
}

impl McpConfigRemoveOptions {
    /// Creates options with the required inputs.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            legacy: McpConfigRemoveRequest {
                name: name.into(),
                auth_client_id_metadata_url: None,
            },
            config_dir: None,
        }
    }

    /// OAuth Client ID Metadata Document URL whose persisted credentials should also be removed.
    pub fn auth_client_id_metadata_url(mut self, value: impl Into<String>) -> Self {
        self.legacy.auth_client_id_metadata_url = Some(value.into());
        self
    }

    /// Configuration root override. Omitted uses the current host's configuration root. Credential cleanup uses the same selected root without changing the authentication owner.
    pub fn config_dir(mut self, value: impl Into<String>) -> Self {
        self.config_dir = Some(value.into());
        self
    }
}

/// Read-only invocation options for effective MCP discovery. User and repository settings remain unchanged.
#[doc = experimental_type_docs!()]
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpDiscoveryOptions {
    /// Additional MCP configuration, as inline JSON or @file references, merged in order after the persisted and plugin sources. Relative file references resolve against workingDirectory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_config: Option<Vec<String>>,
    /// Invocation tool allowlist. Together with excludedTools, it controls whether shell-replaceable GitHub MCP tools remain necessary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_tools: Option<Vec<String>>,
    /// Disable the runtime's built-in MCP server names for this invocation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_builtin_servers: Option<bool>,
    /// Server names explicitly disabled for this invocation. These disables take precedence over enabledServers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled_servers: Option<Vec<String>>,
    /// Enable the full GitHub MCP tool surface for this invocation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_all_github_tools: Option<bool>,
    /// Server names explicitly enabled for this invocation, overriding persisted disabled names but not explicit invocation disables or runtime policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_servers: Option<Vec<String>>,
    /// Invocation tool exclusions. These exclusions take precedence over availableTools.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_tools: Option<Vec<String>>,
    /// Experimental feature opt-in for this invocation. Defaults to the effective user and trusted repository setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experimental: Option<bool>,
    /// Additional GitHub MCP tools selected for this invocation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github_tools: Option<Vec<String>>,
    /// Additional GitHub MCP toolsets selected for this invocation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github_toolsets: Option<Vec<String>>,
}

impl std::fmt::Debug for McpDiscoveryOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("McpDiscoveryOptions")
            .field(
                "additional_config",
                &self.additional_config.as_ref().map(|_| "<redacted>"),
            )
            .field("available_tools", &self.available_tools)
            .field("disable_builtin_servers", &self.disable_builtin_servers)
            .field("disabled_servers", &self.disabled_servers)
            .field("enable_all_github_tools", &self.enable_all_github_tools)
            .field("enabled_servers", &self.enabled_servers)
            .field("excluded_tools", &self.excluded_tools)
            .field("experimental", &self.experimental)
            .field("github_tools", &self.github_tools)
            .field("github_toolsets", &self.github_toolsets)
            .finish()
    }
}

/// Extensible [`McpDiscoverRequest`], including inputs added after it was published.
///
/// Required inputs are [`McpDiscoverOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpDiscoverOptions {
    #[serde(flatten)]
    legacy: McpDiscoverRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    include_configuration: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<McpDiscoveryOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    plugin_directories: Option<Vec<String>>,
}

impl McpDiscoverOptions {
    /// Creates options with the required inputs.
    pub fn new() -> Self {
        Self {
            legacy: McpDiscoverRequest {
                working_directory: None,
                include_effective_source: None,
            },
            include_configuration: None,
            options: None,
            plugin_directories: None,
        }
    }

    /// Working directory used as context for discovery (e.g., plugin resolution)
    pub fn working_directory(mut self, value: impl Into<String>) -> Self {
        self.legacy.working_directory = Some(value.into());
        self
    }

    /// Whether to include canonical effectiveSource metadata for each discovered server. Callers must opt in so protocol-3 clients retain the legacy closed response shape.
    pub fn include_effective_source(mut self, value: bool) -> Self {
        self.legacy.include_effective_source = Some(value);
        self
    }

    /// Include each server's effective serializable configuration and structured diagnostics. Omitted or false preserves the existing response shape exactly.
    pub fn include_configuration(mut self, value: bool) -> Self {
        self.include_configuration = Some(value);
        self
    }

    /// Read-only invocation options layered over runtime-owned configuration. These options never assert account, workspace trust, or managed policy.
    pub fn options(mut self, value: McpDiscoveryOptions) -> Self {
        self.options = Some(value);
        self
    }

    /// External plugin directories mounted for this discovery only. Relative paths resolve against workingDirectory. The runtime resolves trust and policy; these directories do not become trusted built-ins or change settings.
    pub fn plugin_directories(mut self, value: Vec<String>) -> Self {
        self.plugin_directories = Some(value);
        self
    }
}

impl Default for McpDiscoverOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// Raw MCP CreateMessageRequest params, as received in the `sampling.requested` event. Treated as opaque at the schema layer; the runtime converts the embedded MCP messages into the OpenAI chat-completion shape internally.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpExecuteSamplingRequest {}

/// MCP headers refresh request id and the host response.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpHeadersHandlePendingHeadersRefreshRequestRequest {
    /// Headers refresh request identifier from mcp.headers_refresh_required
    pub request_id: RequestId,
    /// Host response: supply dynamic headers or decline this refresh.
    pub result: McpHeadersHandlePendingHeadersRefreshRequest,
}

/// Original-host request for a session-owned IDE bridge.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct McpIdeClientRequest {
    /// The operation to apply to the original host's IDE bridge.
    pub operation: McpIdeClientOperation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpInstallationOperationStatusCompleted {
    /// Whether cancellation was requested before the terminal result.
    pub cancellation_requested: bool,
    /// Original runtime-issued operation identity.
    pub operation_id: String,
    /// Immutable terminal receipt.
    pub outcome: McpInstallationOutcome,
    /// Original operation progress discriminator.
    pub phase: McpInstallationOperationStatusCompletedPhase,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpInstallationManagementOutcomeOperation {
    /// Installation management outcome discriminator.
    pub kind: McpInstallationManagementOutcomeOperationKind,
    /// Original-connection operation snapshot.
    pub operation: McpInstallationOperationStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpInstallationManagementResultOutcome {
    /// A handled management outcome with an honoured contract.
    pub kind: McpInstallationManagementResultOutcomeKind,
    /// Capabilities actually honoured for this request.
    pub negotiated: CatalogNegotiatedContract,
    /// Observed management outcome.
    pub outcome: McpInstallationManagementOutcome,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpInstallationResultOutcome {
    /// A handled operation outcome with an honoured contract.
    pub kind: McpInstallationResultOutcomeKind,
    /// Capabilities actually honoured for this request.
    pub negotiated: CatalogNegotiatedContract,
    /// Terminal result of the original operation.
    pub outcome: McpInstallationOutcome,
}

/// Pending MCP OAuth request ID and host token, cancellation, or advertised runtime refresh response.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpOauthHandlePendingRequest {
    /// OAuth request identifier from the mcp.oauth_required event
    pub request_id: RequestId,
    /// Host response to the pending OAuth request.
    pub result: McpOauthPendingRequestResponse,
}

/// Plan from a candidate returned by a previous catalog search.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPlanInstallSourceCandidate {
    /// Single-use candidate handle. Consumed by this call, so a replay of the same handle is rejected.
    pub candidate_handle: String,
    /// Discriminator: plan from a previously returned candidate
    #[serde(deserialize_with = "McpPlanInstallSourceCandidate::deserialize_kind")]
    pub kind: McpPlanInstallSourceCandidateKind,
    /// The runtime- or authority-minted `searchId` returned with the search that produced this candidate. Planning verifies the private correlation and atomically consumes a matching candidate before downstream work, including attempts that subsequently fail or report unavailable. A mismatched search does not consume the candidate. It identifies a search rather than a person and must never be joined with user identity to re-identify anyone.
    pub search_id: String,
}

impl McpPlanInstallSourceCandidate {
    fn deserialize_kind<'de, D>(
        deserializer: D,
    ) -> Result<McpPlanInstallSourceCandidateKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "candidate" {
            return Err(serde::de::Error::unknown_variant(&value, &["candidate"]));
        }
        <McpPlanInstallSourceCandidateKind>::deserialize(serde::de::value::StringDeserializer::<
            D::Error,
        >::new(value))
    }
}

/// Plan from a card supplied directly by the caller, without a preceding search.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPlanInstallSourceCard {
    /// The card to plan from: exactly one of a URL or embedded data.
    pub card: McpServerCardReference,
    /// Discriminator: plan from a caller-supplied card
    #[serde(deserialize_with = "McpPlanInstallSourceCard::deserialize_kind")]
    pub kind: McpPlanInstallSourceCardKind,
}

impl McpPlanInstallSourceCard {
    fn deserialize_kind<'de, D>(deserializer: D) -> Result<McpPlanInstallSourceCardKind, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value != "card" {
            return Err(serde::de::Error::unknown_variant(&value, &["card"]));
        }
        <McpPlanInstallSourceCardKind>::deserialize(
            serde::de::value::StringDeserializer::<D::Error>::new(value),
        )
    }
}

/// A side-effect-free request for an MCP install plan. Computing a plan never writes configuration, stores a secret, or reloads MCP servers.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPlanInstallRequest {
    /// Protocol version and capabilities the caller requires.
    pub contract: CatalogClientContract,
    /// The same existing attached session that owns the original catalogue candidate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_session_id: Option<String>,
    /// Configuration scope the plan targets. Defaults to user scope when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<McpPlanScope>,
    /// What to plan: either a candidate handle from a previous search, or a card supplied directly.
    pub source: McpPlanInstallSource,
}

/// Side-effect-free preparation of one original bound remote MCP choice.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPrepareInstallRequest {
    /// Exact selected alternative from that plan.
    pub choice_id: String,
    /// Required bound catalogue and confirmed remote installation capabilities.
    pub contract: CatalogClientContract,
    /// Declared non-secret values. Non-empty only when the caller requires
    /// `mcp-configured-remote-installation`; omitted values use the card default.
    pub inputs: Vec<McpInstallationInput>,
    /// Original single-use bound plan, never a client-authored configuration.
    pub plan_handle: String,
    /// An existing local session attached to this connection, not permission to attach one.
    pub policy_session_id: String,
    /// One entry per declared secret placeholder of the selected choice. Non-empty
    /// only when the caller requires `mcp-configured-remote-installation`.
    pub secrets: Vec<McpInstallationSecret>,
    /// The trusted host presents this choice alongside the exact secret placeholders.
    pub secret_storage: McpInstallationSecretStorage,
    /// The exact original source, used transiently only after confirmation.
    pub source: McpServerCardReference,
}

/// A legacy MCP configuration credential to persist in the host's secret store.
#[doc = experimental_type_docs!()]
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpSecretSaveRequest {
    /// Expected mcp-secrets directory. Omit to use the runtime configuration root.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_dir: Option<String>,
    /// Secret reference used by an MCP server configuration.
    pub secret_id: String,
    /// Credential value to persist.
    pub value: String,
}

impl std::fmt::Debug for McpSecretSaveRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("McpSecretSaveRequest")
            .field("config_dir", &self.config_dir)
            .field("secret_id", &self.secret_id)
            .field("value", &"<redacted>")
            .finish()
    }
}

/// Acknowledges completion of the scoped plugin MCP server stop.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStopPluginServersResult {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInstallationManagementResultOutcome {
    /// Discriminator: handled management outcome.
    pub kind: PluginInstallationManagementResultOutcomeKind,
    /// Capabilities honoured for this request.
    pub negotiated: CatalogNegotiatedContract,
    /// Observed management outcome.
    pub outcome: PluginInstallationManagementOutcome,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInstallationResultOutcome {
    /// Discriminator: handled operation outcome.
    pub kind: PluginInstallationResultOutcomeKind,
    /// Capabilities honoured for this request.
    pub negotiated: CatalogNegotiatedContract,
    /// Terminal operation outcome.
    pub outcome: PluginInstallationOutcome,
}

/// Extensible [`PluginsBuiltinSetRequest`], including inputs added after it was published.
///
/// Required inputs are [`PluginsBuiltinSetOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginsBuiltinSetOptions {
    #[serde(flatten)]
    legacy: PluginsBuiltinSetRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    require_launch_approval: Option<bool>,
}

impl PluginsBuiltinSetOptions {
    /// Creates options with the required inputs.
    pub fn new(paths: Vec<String>) -> Self {
        Self {
            legacy: PluginsBuiltinSetRequest { paths },
            require_launch_approval: None,
        }
    }

    /// When true, extensions from these plugins still request `extension-launch` permission from the host. By default the runtime approves verified built-in extension launches on the user's behalf. Must be set on the runtime's first built-in plugin registration; it is rejected once plugins were registered without it, as the client `builtinDirectories` option does.
    pub fn require_launch_approval(mut self, value: bool) -> Self {
        self.require_launch_approval = Some(value);
        self
    }
}

/// A verified Skill installation plan was prepared.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInstallationManagementOutcomeInstallPlanned {
    /// Skill installation management outcome discriminator.
    pub kind: SkillInstallationManagementOutcomeInstallPlannedKind,
    /// Prepared install plan.
    pub plan: SkillInstallPlan,
}

/// A computed Skill uninstall plan. Nothing has been removed.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillUninstallPlan {
    /// Original wall-clock expiry as an ISO 8601 timestamp.
    pub expires_at: String,
    /// Owned Skill installation being removed.
    pub installation: SkillInstallationSummary,
    /// Original removal operation identifier returned before confirmation.
    pub operation_id: String,
    /// One-use uninstall plan handle.
    pub plan_handle: String,
    /// Safe review to present before applying removal.
    pub review: SkillInstallationReview,
}

/// An owned Skill uninstall plan was prepared.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInstallationManagementOutcomeUninstallPlanned {
    /// Skill installation management outcome discriminator.
    pub kind: SkillInstallationManagementOutcomeUninstallPlannedKind,
    /// Prepared uninstall plan.
    pub plan: SkillUninstallPlan,
}

/// Original operation progress discriminator.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInstallationOperationStatusCompleted {
    /// Whether cancellation was requested before the terminal result.
    pub cancellation_requested: bool,
    /// Original runtime-issued operation identity.
    pub operation_id: String,
    /// Immutable terminal receipt.
    pub outcome: SkillInstallationOutcome,
    pub phase: SkillInstallationOperationStatusCompletedPhase,
}

/// Original-connection operation snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInstallationManagementOutcomeOperation {
    /// Skill installation management outcome discriminator.
    pub kind: SkillInstallationManagementOutcomeOperationKind,
    /// Operation status.
    pub operation: SkillInstallationOperationStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInstallationManagementResultOutcome {
    /// Discriminator: handled management outcome.
    pub kind: SkillInstallationManagementResultOutcomeKind,
    /// Capabilities honoured for this request.
    pub negotiated: CatalogNegotiatedContract,
    /// Observed management outcome.
    pub outcome: SkillInstallationManagementOutcome,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInstallationResultOutcome {
    /// Discriminator: handled operation outcome.
    pub kind: SkillInstallationResultOutcomeKind,
    /// Capabilities honoured for this request.
    pub negotiated: CatalogNegotiatedContract,
    /// Terminal operation outcome.
    pub outcome: SkillInstallationOutcome,
}

/// Extensible [`SkillsConfigSetSkillDisabledRequest`], including inputs added after it was published.
///
/// Required inputs are [`SkillsConfigSetSkillDisabledOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillsConfigSetSkillDisabledOptions {
    #[serde(flatten)]
    legacy: SkillsConfigSetSkillDisabledRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    config_dir: Option<String>,
}

impl SkillsConfigSetSkillDisabledOptions {
    /// Creates options with the required inputs.
    pub fn new(name: impl Into<String>, disabled: bool) -> Self {
        Self {
            legacy: SkillsConfigSetSkillDisabledRequest {
                name: name.into(),
                disabled,
            },
            config_dir: None,
        }
    }

    /// Configuration directory to update. Omit to use the server's configured directory.
    pub fn config_dir(mut self, value: impl Into<String>) -> Self {
        self.config_dir = Some(value.into());
        self
    }
}

/// Extensible [`SkillsDiscoverRequest`], including inputs added after it was published.
///
/// Required inputs are [`SkillsDiscoverOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillsDiscoverOptions {
    #[serde(flatten)]
    legacy: SkillsDiscoverRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    block_user_and_workspace_skills: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    builtin_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    config_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    config_override: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    home_directory: Option<String>,
}

impl SkillsDiscoverOptions {
    /// Creates options with the required inputs.
    pub fn new() -> Self {
        Self {
            legacy: SkillsDiscoverRequest {
                project_paths: None,
                skill_directories: None,
                ignored_skills_locations: None,
                exclude_host_skills: None,
            },
            block_user_and_workspace_skills: None,
            builtin_dir: None,
            config_dir: None,
            config_override: None,
            home_directory: None,
        }
    }

    /// Optional list of project directory paths to scan for project-scoped skills
    pub fn project_paths(mut self, value: Vec<String>) -> Self {
        self.legacy.project_paths = Some(value);
        self
    }

    /// Explicit discovery-only skill roots, not filesystem grants. Available without ambient discovery, subject to skill/managed disables. Relative paths resolve against the request's effective working directory when supplied. Null and omission are equivalent; an empty array contributes no explicit roots.
    pub fn skill_directories(mut self, value: Vec<String>) -> Self {
        self.legacy.skill_directories = Some(value);
        self
    }

    /// Optional skill scan paths to exclude from discovery.
    pub fn ignored_skills_locations(mut self, value: Vec<String>) -> Self {
        self.legacy.ignored_skills_locations = Some(value);
        self
    }

    /// When true, omit skills from the host's global sources (personal, custom, plugin, and built-in), returning only project-scoped skills. For multitenant deployments.
    pub fn exclude_host_skills(mut self, value: bool) -> Self {
        self.legacy.exclude_host_skills = Some(value);
        self
    }

    /// Excludes user and workspace sources for a policy-constrained preview.
    pub fn block_user_and_workspace_skills(mut self, value: bool) -> Self {
        self.block_user_and_workspace_skills = Some(value);
        self
    }

    /// Host-resolved directory for bundled skill definitions.
    pub fn builtin_dir(mut self, value: impl Into<String>) -> Self {
        self.builtin_dir = Some(value.into());
        self
    }

    /// Configuration directory override. Omission uses the server context.
    pub fn config_dir(mut self, value: impl Into<String>) -> Self {
        self.config_dir = Some(value.into());
        self
    }

    /// Complete settings object for an unsaved configuration preview.
    pub fn config_override(mut self, value: serde_json::Value) -> Self {
        self.config_override = Some(value);
        self
    }

    /// Host home directory for personal discovery roots.
    pub fn home_directory(mut self, value: impl Into<String>) -> Self {
        self.home_directory = Some(value.into());
        self
    }
}

impl Default for SkillsDiscoverOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// Extensible [`SkillsGetDiscoveryPathsRequest`], including inputs added after it was published.
///
/// Required inputs are [`SkillsGetDiscoveryPathsOptions::new`] arguments; optional inputs have fluent setters.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillsGetDiscoveryPathsOptions {
    #[serde(flatten)]
    legacy: SkillsGetDiscoveryPathsRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    config_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    home_directory: Option<String>,
}

impl SkillsGetDiscoveryPathsOptions {
    /// Creates options with the required inputs.
    pub fn new() -> Self {
        Self {
            legacy: SkillsGetDiscoveryPathsRequest {
                skill_directories: None,
                project_paths: None,
                ignored_skills_locations: None,
                exclude_host_skills: None,
            },
            config_dir: None,
            home_directory: None,
        }
    }

    /// Explicit discovery-only skill roots to enumerate, including configured missing directories. Relative paths resolve against the request's effective working directory when supplied. These are not filesystem grants or preferred creation targets. Null and omission are equivalent.
    pub fn skill_directories(mut self, value: Vec<String>) -> Self {
        self.legacy.skill_directories = Some(value);
        self
    }

    /// Optional list of project directory paths. When omitted or empty, only personal and custom directories are returned.
    pub fn project_paths(mut self, value: Vec<String>) -> Self {
        self.legacy.project_paths = Some(value);
        self
    }

    /// Optional skill scan paths to exclude from discovery.
    pub fn ignored_skills_locations(mut self, value: Vec<String>) -> Self {
        self.legacy.ignored_skills_locations = Some(value);
        self
    }

    /// When true, omit the host's personal and custom skill directories, leaving only project directories. For multitenant deployments.
    pub fn exclude_host_skills(mut self, value: bool) -> Self {
        self.legacy.exclude_host_skills = Some(value);
        self
    }

    /// Configuration directory override. Omission uses the server context.
    pub fn config_dir(mut self, value: impl Into<String>) -> Self {
        self.config_dir = Some(value.into());
        self
    }

    /// Host home directory for personal discovery roots.
    pub fn home_directory(mut self, value: impl Into<String>) -> Self {
        self.home_directory = Some(value.into());
        self
    }
}

impl Default for SkillsGetDiscoveryPathsOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// Local discovery options. The runtime owns configuration, parsing, and caches.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillsLoadRequest {
    /// Session-only plugins, such as directories mounted by the host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_plugins: Option<Vec<InstalledPlugin>>,
    /// Keeps only plugin and builtin sources during skills lockdown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_user_and_workspace_skills: Option<bool>,
    /// Directory that contains the host's bundled skills.
    /// Lockdown uses the runtime bundle instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builtin_directory: Option<String>,
    /// Checks sources without loading definitions or refreshing optional Team defaults.
    /// Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_only: Option<bool>,
    /// Checks source contents before reading cached definitions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_sources: Option<bool>,
    /// Configuration directory override. Omission uses the server context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_dir: Option<String>,
    /// Working directory for monorepo traversal and error display.
    pub cwd: String,
    /// Whether to include ambient configuration discovery. Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_config_discovery: Option<bool>,
    /// Live user and repository plugin enablement, when the client has a preview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_plugins: Option<HashMap<String, bool>>,
    /// Whether to scan skills. False returns no definitions. Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_skills: Option<bool>,
    /// Host skill-directory environment value. Empty disables environment roots.
    /// Omission reads COPILOT_SKILLS_DIRS from the runtime environment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment_skill_directories: Option<String>,
    /// Host home directory. Omission uses the runtime's home directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_directory: Option<String>,
    /// Explicit excluded locations. An empty list overrides configured exclusions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignored_skill_locations: Option<Vec<String>>,
    /// Explicit sources instead of runtime configuration and plugin resolution.
    /// Lockdown ignores caller source labels and resolves plugin sources itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inputs: Option<SkillScanInputs>,
    /// Supplied soft Team defaults avoid a separate Team lookup.
    /// Explicit settings and managed policy take precedence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_default_enabled_plugins: Option<HashMap<String, bool>>,
    /// Whether to reuse parsed definitions. Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_cache: Option<bool>,
}

/// A standard MCP tool result, or null when the IDE is disconnected.
#[doc = experimental_type_docs!()]
pub type McpCallToolResult = Option<McpToolResult>;

/// A runtime-assigned secret placeholder. The identifier is carried once, inside the placeholder, so it cannot contradict a separate secret-id field.
#[doc = experimental_type_docs!()]
pub type McpPlanSecretReference = String;

/// Whether the OS keychain accepted the saved MCP credential.
#[doc = experimental_type_docs!()]
pub type McpSecretsSaveResult = McpSecretSaveResult;

/// Number of extension hosts signaled across the process.
#[doc = experimental_type_docs!()]
pub(crate) type ExtensionsBeginProcessShutdownResult = i64;

experimental_wire! { closed_enum;
    /// Which kind of opaque handle was presented
    pub enum CatalogHandleType {
        /// A search candidate handle.
        Candidate => "candidate",
        /// An install plan handle.
        Plan => "plan",
        /// A model-safe reference to one retained search candidate.
        Selection => "selection",
    }

    /// Why a presented handle was rejected
    pub enum CatalogHandleRejectionReason {
        /// The handle is unparseable or unknown.
        Invalid => "invalid",
        /// The handle's time to live has elapsed.
        Stale => "stale",
        /// The handle has already been used, and handles are single-use.
        Replayed => "replayed",
        /// The handle was issued by a different runtime instance or session.
        Foreign => "foreign",
        /// The handle was issued for another catalog operation.
        WrongKind => "wrong-kind",
        /// The supplied search identifier does not match the retained candidate.
        SearchMismatch => "search-mismatch",
    }

    /// Why a discoverable candidate cannot be installed
    pub enum CatalogNotInstallableReason {
        /// This kind of resource is not installable through this surface.
        KindNotInstallable => "kind-not-installable",
        /// AI skills are discoverable but have no typed importer in this phase.
        AiSkillNotInstallable => "ai-skill-not-installable",
        /// Policy forbids installing this candidate.
        PolicyForbids => "policy-forbids",
    }

    /// Why no usable transport could be offered
    pub enum CatalogUnavailableTransportReason {
        /// The card advertises no transport this runtime can use.
        NoEligibleTransport => "no-eligible-transport",
        /// Every advertised transport is of a kind this runtime does not implement.
        TransportNotSupported => "transport-not-supported",
        /// Eligible remotes could not be enumerated, so no explicit choice can be offered.
        RemoteEnumerationUnavailable => "remote-enumeration-unavailable",
    }

    /// Server transport type: stdio, http, sse (deprecated), or memory
    pub enum DiscoveredMcpServerType {
        /// Server communicates over stdio with a local child process.
        Stdio => "stdio",
        /// Server communicates over streamable HTTP.
        Http => "http",
        /// Server communicates over Server-Sent Events (deprecated).
        Sse => "sse",
        /// Server is backed by an in-memory runtime implementation.
        Memory => "memory",
    }

    /// Explicit backend selection is part of the final review; failures never switch backends.
    pub enum McpInstallationSecretStorage {
        /// The selected operating-system keychain, without fallback to file storage.
        Keychain => "keychain",
        /// The explicitly selected private file backend.
        PrivateFile => "private-file",
    }

    /// Allowed values for the `McpAppsSetHostContextDetailsAvailableDisplayMode` enumeration.
    pub enum McpAppsSetHostContextDetailsAvailableDisplayMode {
        /// Rendered inline within the host conversation surface
        Inline => "inline",
        /// Rendered as a fullscreen overlay
        Fullscreen => "fullscreen",
        /// Rendered as a picture-in-picture floating panel
        Pip => "pip",
    }

    /// Current display mode (SEP-1865)
    pub enum McpAppsSetHostContextDetailsDisplayMode {
        /// Rendered inline within the host conversation surface
        Inline => "inline",
        /// Rendered as a fullscreen overlay
        Fullscreen => "fullscreen",
        /// Rendered as a picture-in-picture floating panel
        Pip => "pip",
    }

    /// Platform type for responsive design
    pub enum McpAppsSetHostContextDetailsPlatform {
        /// Host runs in a web browser
        Web => "web",
        /// Host runs as a desktop application
        Desktop => "desktop",
        /// Host runs on a mobile device
        Mobile => "mobile",
    }

    /// UI theme preference per SEP-1865
    pub enum McpAppsSetHostContextDetailsTheme {
        /// Light UI theme
        Light => "light",
        /// Dark UI theme
        Dark => "dark",
    }

    /// Persisted MCP configuration projection. The default document view returns persisted JSON.
    pub(crate) enum McpConfigReadView {
        /// Return the persisted MCP document.
        Document => "document",
        /// Return fresh raw user names without reading the validated cache.
        Membership => "membership",
    }

    /// Controls if tools provided by this server can be loaded on demand via tool search (auto) or always included in the initial tool list (never)
    pub enum McpServerConfigDeferTools {
        /// Tools may be deferred under certain conditions
        Auto => "auto",
        /// Tools are always included in the initial tool list, even when tool search is enabled.
        Never => "never",
    }

    /// Bounded refusal categories, without echoing handles, credentials or configuration.
    pub enum McpInstallationFailureReason {
        /// The selected choice or request is unsupported or malformed.
        InvalidRequest => "invalid-request",
        /// The bounded original-connection operation limit was reached.
        OperationLimit => "operation-limit",
        /// The original operation was cancelled.
        Cancelled => "cancelled",
        /// Required installation capabilities were omitted.
        CapabilityRequired => "capability-required",
        /// The original host cannot receive human confirmation.
        ConfirmationUnavailable => "confirmation-unavailable",
        /// The confirmation response is malformed or mismatched.
        ConfirmationInvalid => "confirmation-invalid",
        /// Existing authenticated session and host authority is unavailable.
        PolicyContextUnavailable => "policy-context-unavailable",
        /// The original authority or policy changed.
        PolicyChanged => "policy-changed",
        /// Current managed policy refuses the operation.
        PolicyDenied => "policy-denied",
        /// Configuration changed after the reviewed snapshot.
        ConfigurationChanged => "configuration-changed",
        /// Installed configuration no longer matches ownership evidence.
        ConfigurationModified => "configuration-modified",
        /// No matching owned resource or original operation exists.
        ResourceNotFound => "resource-not-found",
        /// The original plan deadline elapsed.
        PlanExpired => "plan-expired",
        /// The one-use plan or prepared operation was already consumed.
        PlanReplayed => "plan-replayed",
        /// The handle belongs to a different runtime, session or connection.
        ForeignRuntime => "foreign-runtime",
        /// Fresh bound planning is required.
        ReplanRequired => "replan-required",
        /// Exact original source revalidation is unsupported.
        SourceRevalidationUnavailable => "source-revalidation-unavailable",
        /// The source differs from the retained commitment.
        SourceChanged => "source-changed",
        /// The original source could not be retrieved safely.
        SourceUnavailable => "source-unavailable",
        /// Authoritative Registry interpretation is unavailable.
        RegistryUnavailable => "registry-unavailable",
        /// The selected secret backend is unavailable.
        SecretStoreUnavailable => "secret-store-unavailable",
        /// Required owned admission and lifecycle support is absent.
        LifecycleUnavailable => "lifecycle-unavailable",
        /// A storage operation failed; inspect any allocated operation before retrying.
        WriteFailed => "write-failed",
    }

    /// Configuration ownership and setup observations, distinct from tool permissions.
    pub enum McpInstallationState {
        /// Owned configuration exists; inventory alone does not grant activation.
        NeedsSetup => "needs-setup",
        /// The selected authorised session reports an active installation.
        Active => "active",
        /// The selected server requires explicit sign-in.
        AuthenticationRequired => "authentication-required",
        /// The selected server could not be activated.
        ActivationFailed => "activation-failed",
        /// Owned configuration no longer matches its receipt.
        ConfigurationModified => "configuration-modified",
        /// Confirmed durable work or unsafe evidence requires recovery.
        RecoveryRequired => "recovery-required",
    }

    /// Why a passive MCP OAuth probe determined authentication is needed.
    pub enum McpOauthProbeNeedsAuthReason {
        /// No token was sent and the server requires authentication.
        Initial => "initial",
        /// A cached token was sent and rejected.
        Refresh => "refresh",
        /// The server returned a 403 insufficient_scope challenge, indicating additional scopes or audience are needed.
        Upscope => "upscope",
    }

    /// OAuth grant type to use when authenticating to the remote MCP server.
    pub enum McpServerConfigHttpOauthGrantType {
        /// Interactive browser-based authorization code flow with PKCE.
        AuthorizationCode => "authorization_code",
        /// Headless client credentials flow using the configured OAuth client.
        ClientCredentials => "client_credentials",
    }

    /// Discriminator for a candidate-backed install-plan source
    pub enum McpPlanInstallSourceCandidateKind {
        /// Plan from a candidate returned by catalog search.
        Candidate => "candidate",
    }

    /// Discriminator for a caller-supplied-card install-plan source
    pub enum McpPlanInstallSourceCardKind {
        /// Plan directly from a caller-supplied card.
        Card => "card",
    }

    /// How a resolved MCP registry policy filters servers.
    pub(crate) enum McpRegistryPolicyFilterKind {
        /// The policy allows every server.
        Noop => "noop",
        /// The policy blocks every non-default server.
        BlockAll => "block_all",
        /// The policy allows only non-default servers that a configured registry lists.
        Registry => "registry",
    }

    /// Severity of an MCP registry policy log message.
    pub(crate) enum McpRegistryPolicyLogLevel {
        /// Diagnostic detail.
        Debug => "debug",
        /// A condition the user should see.
        Warning => "warning",
    }

    /// Remote transport type. Defaults to "http" when omitted.
    pub enum McpServerConfigHttpType {
        /// Streamable HTTP transport.
        Http => "http",
        /// Server-Sent Events transport.
        Sse => "sse",
    }

    /// Local transport for a session-owned IDE endpoint.
    pub enum McpServerConfigLocalType {
        /// Existing Unix socket or Windows named pipe.
        LocalHttp => "local-http",
    }

    /// In-process MCP transport type.
    pub(crate) enum McpServerConfigMemoryType {
        Memory => "memory",
    }

    /// Local MCP transport type.
    pub enum McpServerConfigStdioType {
        /// Legacy alias for the local stdio transport.
        Local => "local",
        /// Server communicates over stdio with a local child process.
        Stdio => "stdio",
    }

    /// The result of a built-in plugin activation.
    pub enum PluginActivationStatus {
        /// Every enabled sessionStart hook of the plugin completed.
        Activated => "activated",
        /// This server has no built-in plugin with the requested name.
        NotFound => "notFound",
        /// Settings or managed policy turn off the plugin or its hooks, or managed policy turns on the sandbox. No hook ran.
        Disabled => "disabled",
        /// The plugin has no enabled sessionStart hook.
        NoHooks => "noHooks",
        /// A hook failed. Later hooks did not run.
        Failed => "failed",
        /// A hook did not complete in its timeout. Later hooks did not run.
        TimedOut => "timedOut",
    }

    /// Bounded refusal categories for verified Agent Plugin installation.
    pub enum PluginInstallationFailureReason {
        /// The selected session does not have the Agent Finder plugin installation feature flag enabled.
        FeatureDisabled => "feature-disabled",
        /// The request is unsupported or malformed.
        InvalidRequest => "invalid-request",
        /// The original host cannot receive human confirmation.
        ConfirmationUnavailable => "confirmation-unavailable",
        /// The confirmation response is malformed or mismatched.
        ConfirmationInvalid => "confirmation-invalid",
        /// Existing authenticated session and host authority is unavailable.
        PolicyContextUnavailable => "policy-context-unavailable",
        /// The original authority or policy changed.
        PolicyChanged => "policy-changed",
        /// Managed policy only allows plugins from known marketplaces, which excludes direct installs.
        PolicyBlocked => "policy-blocked",
        /// The original plan deadline elapsed.
        PlanExpired => "plan-expired",
        /// The one-use plan was already consumed.
        PlanReplayed => "plan-replayed",
        /// The handle belongs to a different runtime, session or connection.
        ForeignRuntime => "foreign-runtime",
        /// The handle is not the expected handle kind.
        WrongKind => "wrong-kind",
        /// The handle was minted for a different search result or authority.
        SearchMismatch => "search-mismatch",
        /// The handle or operation expired.
        Expired => "expired",
        /// The candidate handle does not belong to an Agent Plugin with a complete materialisation reference.
        InvalidCandidate => "invalid-candidate",
        /// The materialisation descriptor could not be retrieved safely.
        DescriptorUnavailable => "descriptor-unavailable",
        /// Agent Finder has no materialisation for the referenced resource revision (HTTP 404).
        DescriptorNotFound => "descriptor-not-found",
        /// Agent Finder withdrew the referenced resource revision (HTTP 410).
        DescriptorWithdrawn => "descriptor-withdrawn",
        /// The materialisation descriptor failed validation.
        DescriptorInvalid => "descriptor-invalid",
        /// The retrieved descriptor does not match the referenced descriptor or bundle digest.
        DigestMismatch => "digest-mismatch",
        /// The candidate's materialisation is not an Agent Plugin.
        UnsupportedResource => "unsupported-resource",
        /// The plugin manifest could not be retrieved or verified.
        EntrypointUnavailable => "entrypoint-unavailable",
        /// The plugin manifest is not a valid plugin manifest, or the bundle has another manifest that would take precedence over the reviewed one.
        InvalidPlugin => "invalid-plugin",
        /// The plugin manifest exceeds the bounded complete review size.
        ReviewTooLarge => "review-too-large",
        /// The reviewed plugin files could not be acquired.
        PayloadUnavailable => "payload-unavailable",
        /// The acquired files no longer match the reviewed descriptor.
        PayloadMismatch => "payload-mismatch",
        /// GitHub rate limited retrieval from the pinned public source; nothing was installed. Retry after retryAfterSeconds when present.
        SourceRateLimited => "source-rate-limited",
        /// No GitHub sign-in or credential is available, so the caller must sign in.
        NoCredential => "no-credential",
        /// Agent Finder refused the GitHub credential (HTTP 401, or a 403 without rate-limit evidence); the caller must sign in again.
        CredentialRejected => "credential-rejected",
        /// Plugin installation storage or admission is busy.
        Busy => "busy",
        /// A plugin with the same name or install location already exists.
        AlreadyInstalled => "already-installed",
        /// A storage operation failed; nothing was registered.
        WriteFailed => "write-failed",
    }

    /// Which tier this directory belongs to
    pub enum SkillDiscoveryScope {
        /// A project's repository skill directory.
        Project => "project",
        /// The user's personal Copilot skill directory.
        PersonalCopilot => "personal-copilot",
        /// The user's personal agents skill directory.
        PersonalAgents => "personal-agents",
        /// A configured custom skill directory.
        Custom => "custom",
    }

    /// Bounded refusal categories for verified Skill installation management.
    pub enum SkillInstallationFailureReason {
        /// The selected session does not have the Agent Finder Skill installation feature flag enabled for acquisition.
        FeatureDisabled => "feature-disabled",
        /// The request is unsupported or malformed.
        InvalidRequest => "invalid-request",
        /// The bounded operation limit was reached.
        OperationLimit => "operation-limit",
        /// The original operation was cancelled.
        Cancelled => "cancelled",
        /// The original host cannot receive human confirmation.
        ConfirmationUnavailable => "confirmation-unavailable",
        /// The confirmation response is malformed or mismatched.
        ConfirmationInvalid => "confirmation-invalid",
        /// Existing authenticated session and host authority is unavailable.
        PolicyContextUnavailable => "policy-context-unavailable",
        /// The original authority or policy changed.
        PolicyChanged => "policy-changed",
        /// No matching owned resource or original operation exists.
        ResourceNotFound => "resource-not-found",
        /// The original plan deadline elapsed.
        PlanExpired => "plan-expired",
        /// The one-use plan was already consumed.
        PlanReplayed => "plan-replayed",
        /// The handle belongs to a different runtime, session or connection.
        ForeignRuntime => "foreign-runtime",
        /// The handle is not the expected Skill handle kind.
        WrongKind => "wrong-kind",
        /// The handle was minted for a different search result or authority.
        SearchMismatch => "search-mismatch",
        /// The handle or operation expired.
        Expired => "expired",
        /// The candidate handle is not a verified installable Skill candidate.
        InvalidCandidate => "invalid-candidate",
        /// The verified Skill descriptor could not be retrieved safely.
        DescriptorUnavailable => "descriptor-unavailable",
        /// The verified Skill descriptor failed validation.
        DescriptorInvalid => "descriptor-invalid",
        /// The Skill entrypoint could not be retrieved or verified.
        EntrypointUnavailable => "entrypoint-unavailable",
        /// The Skill entrypoint is not a valid Skill.
        InvalidSkill => "invalid-skill",
        /// The reviewed Skill payload could not be acquired.
        PayloadUnavailable => "payload-unavailable",
        /// The acquired payload no longer matches the reviewed descriptor.
        PayloadMismatch => "payload-mismatch",
        /// GitHub rate limited retrieval from the pinned public source; nothing was installed. Retry after retryAfterSeconds when present. Reported only to callers that require catalog-reference-installation; others receive payload-unavailable.
        SourceRateLimited => "source-rate-limited",
        /// No GitHub sign-in or credential is available, so the caller must sign in. Reported only to callers that require catalog-reference-installation; others receive policy-context-unavailable.
        NoCredential => "no-credential",
        /// Agent Finder refused the GitHub credential (HTTP 401, or a 403 without rate-limit evidence); the caller must sign in again. Reported only to callers that require catalog-reference-installation; others receive descriptor-unavailable.
        CredentialRejected => "credential-rejected",
        /// The retained Skill source changed after planning.
        SourceChanged => "source-changed",
        /// The selected runtime cannot inspect or control the requested lifecycle operation.
        LifecycleUnavailable => "lifecycle-unavailable",
        /// Durable Skill installation evidence requires recovery before mutation.
        RecoveryRequired => "recovery-required",
        /// The Skill entrypoint exceeds the bounded complete review size.
        ReviewTooLarge => "review-too-large",
        /// Skill installation storage or admission is busy.
        Busy => "busy",
        /// An owned Skill with the same identity or target already exists.
        AlreadyInstalled => "already-installed",
        /// Installed Skill files no longer match ownership evidence.
        ConfigurationModified => "configuration-modified",
        /// A storage operation failed; inspect durable state before retrying.
        WriteFailed => "write-failed",
    }

    /// Source acquisition used by a direct skill installation.
    pub enum SkillInstallSourceKind {
        /// A skill file retrieved through HTTPS.
        Url => "url",
        /// A local skill file copied into skill storage.
        File => "file",
        /// A discovery directory registered without copying its contents.
        Directory => "directory",
    }

    /// Destination scope for a directly installed skill file.
    pub enum SkillInstallSourceScope {
        /// Personal skill storage.
        Personal => "personal",
        /// Project skill storage.
        Project => "project",
    }

    /// Resource removed by a direct-source operation.
    pub enum SkillRemoveSourceKind {
        /// A discovery registration removed without deleting its contents.
        Directory => "directory",
        /// A personal skill file or directory.
        Personal => "personal",
        /// A project skill file or directory.
        Project => "project",
    }
}

constant_enum! {
    /// Discriminator: a handle was rejected
    pub enum CatalogHandleRejectedErrorKind { HandleRejected => "handle-rejected" }

    /// Discriminator: the candidate cannot be installed
    pub enum CatalogNotInstallableErrorKind { NotInstallable => "not-installable" }

    /// Discriminator: no usable transport is available
    pub enum CatalogUnavailableTransportErrorKind { UnavailableTransport => "unavailable-transport" }

    /// Attachment type discriminator
    pub enum ExtensionContextPushInputType { ExtensionContext => "extension_context" }

    /// Reviewed resource discriminator.
    pub enum InstallationReviewMcpResource { Mcp => "mcp" }

    /// Exact reviewed installation action.
    pub enum McpInstallationReviewInstallAction { Install => "install" }

    /// Exact reviewed installation action.
    pub enum McpInstallationReviewUninstallAction { Uninstall => "uninstall" }

    /// Reviewed resource discriminator.
    pub enum InstallationReviewSkillResource { Skill => "skill" }

    /// Reviewed resource discriminator.
    pub enum InstallationReviewPluginResource { Plugin => "plugin" }

    /// Exact reviewed Agent Plugin installation action.
    pub enum InstallationReviewPluginReviewAction { Install => "install" }

    /// The source format: inline JSON or a host file.
    pub enum McpAdditionalConfigSourceJsonKind { Json => "json" }

    /// The source format: inline JSON or a host file.
    pub enum McpAdditionalConfigSourceFileKind { File => "file" }

    /// In-process MCP transport.
    pub enum McpDiscoveryMemoryConfigType { Memory => "memory" }

    /// Headers-refresh response variant discriminator.
    pub enum McpHeadersHandlePendingHeadersRefreshRequestHeadersKind { Headers => "headers" }

    /// Headers-refresh response variant discriminator.
    pub enum McpHeadersHandlePendingHeadersRefreshRequestNoneKind { None => "none" }

    /// Headers-refresh response variant discriminator.
    pub enum McpHeadersHandlePendingHeadersRefreshRequestErrorKind { Error => "error" }

    /// Installation management outcome discriminator.
    pub enum McpInstallationManagementOutcomeRecoveryRequiredKind { RecoveryRequired => "recovery-required" }

    /// Installation management outcome discriminator.
    pub enum McpInstallationManagementOutcomeInstallPreparedKind { InstallPrepared => "install-prepared" }

    /// Installation management outcome discriminator.
    pub enum McpInstallationManagementOutcomeListedKind { Listed => "listed" }

    /// Installation management outcome discriminator.
    pub enum McpInstallationManagementOutcomeRecoveredKind { Recovered => "recovered" }

    /// Installation management outcome discriminator.
    pub enum McpInstallationManagementOutcomeUninstallPlannedKind { UninstallPlanned => "uninstall-planned" }

    /// Installation management outcome discriminator.
    pub enum McpInstallationManagementOutcomeOperationKind { Operation => "operation" }

    /// Original operation progress discriminator.
    pub enum McpInstallationOperationStatusPreparingPhase { Preparing => "preparing" }

    /// Original operation progress discriminator.
    pub enum McpInstallationOperationStatusPreparedPhase { Prepared => "prepared" }

    /// Original operation progress discriminator.
    pub enum McpInstallationOperationStatusAwaitingConfirmationPhase { AwaitingConfirmation => "awaiting-confirmation" }

    /// Original operation progress discriminator.
    pub enum McpInstallationOperationStatusRevalidatingPhase { Revalidating => "revalidating" }

    /// Original operation progress discriminator.
    pub enum McpInstallationOperationStatusApplyingPhase { Applying => "applying" }

    /// Terminal installation outcome discriminator.
    pub enum McpInstallationOutcomeInstalledKind { Installed => "installed" }

    /// Terminal installation outcome discriminator.
    pub enum McpInstallationOutcomeUninstalledKind { Uninstalled => "uninstalled" }

    /// Terminal installation outcome discriminator.
    pub enum McpInstallationOutcomeRolledBackKind { RolledBack => "rolled-back" }

    /// Terminal installation outcome discriminator.
    pub enum McpInstallationOutcomeRecoveryRequiredKind { RecoveryRequired => "recovery-required" }

    /// Terminal installation outcome discriminator.
    pub enum McpInstallationOutcomeDeclinedKind { Declined => "declined" }

    /// Terminal installation outcome discriminator.
    pub enum McpInstallationOutcomeCancelledKind { Cancelled => "cancelled" }

    /// Terminal installation outcome discriminator.
    pub enum McpInstallationOutcomeRefusedKind { Refused => "refused" }

    /// Original operation progress discriminator.
    pub enum McpInstallationOperationStatusCompletedPhase { Completed => "completed" }

    /// Installation management outcome discriminator.
    pub enum McpInstallationManagementOutcomeRefusedKind { Refused => "refused" }

    /// A handled management outcome with an honoured contract.
    pub enum McpInstallationManagementResultOutcomeKind { Outcome => "outcome" }

    /// A handled operation outcome with an honoured contract.
    pub enum McpInstallationResultOutcomeKind { Outcome => "outcome" }

    /// OAuth response variant discriminator.
    pub enum McpOauthPendingRequestResponseTokenKind { Token => "token" }

    /// OAuth response variant discriminator.
    pub enum McpOauthPendingRequestResponseCancelledKind { Cancelled => "cancelled" }

    /// OAuth response variant discriminator.
    pub enum McpOauthPendingRequestResponseRuntimeRefreshKind { RuntimeRefresh => "runtimeRefresh" }

    /// Probe outcome variant discriminator.
    pub enum McpOauthProbeResultNoAuthRequiredStatus { NoAuthRequired => "no-auth-required" }

    /// Probe outcome variant discriminator.
    pub enum McpOauthProbeResultAuthenticatedStatus { Authenticated => "authenticated" }

    /// Probe outcome variant discriminator.
    pub enum McpOauthProbeResultNeedsAuthStatus { NeedsAuth => "needs-auth" }

    /// Probe outcome variant discriminator.
    pub enum McpOauthProbeResultFailedStatus { Failed => "failed" }

    pub enum McpOauthTestConnectionResultConnectedStatus { Connected => "connected" }

    pub enum McpOauthTestConnectionResultNeedsAuthStatus { NeedsAuth => "needs-auth" }

    pub enum McpOauthTestConnectionResultFailedStatus { Failed => "failed" }

    /// Discriminator: a plan was computed and nothing was changed
    pub enum McpPlanInstallPlannedKind { Planned => "planned" }

    /// Agent Plugin installation management outcome discriminator.
    pub enum PluginInstallationManagementOutcomeInstallPlannedKind { InstallPlanned => "install-planned" }

    /// Agent Plugin installation management outcome discriminator.
    pub enum PluginInstallationManagementOutcomeRefusedKind { Refused => "refused" }

    /// Discriminator: handled management outcome.
    pub enum PluginInstallationManagementResultOutcomeKind { Outcome => "outcome" }

    /// Terminal Agent Plugin installation outcome discriminator.
    pub enum PluginInstallationOutcomeInstalledKind { Installed => "installed" }

    /// Terminal Agent Plugin installation outcome discriminator.
    pub enum PluginInstallationOutcomeDeclinedKind { Declined => "declined" }

    /// Terminal Agent Plugin installation outcome discriminator.
    pub enum PluginInstallationOutcomeCancelledKind { Cancelled => "cancelled" }

    /// Terminal Agent Plugin installation outcome discriminator.
    pub enum PluginInstallationOutcomeRefusedKind { Refused => "refused" }

    /// Discriminator: handled operation outcome.
    pub enum PluginInstallationResultOutcomeKind { Outcome => "outcome" }

    /// Exact reviewed Agent Plugin installation action.
    pub enum PluginInstallationReviewAction { Install => "install" }

    /// Skill installation management outcome discriminator.
    pub enum SkillInstallationManagementOutcomeRecoveryRequiredKind { RecoveryRequired => "recovery-required" }

    /// Skill installation management outcome discriminator.
    pub enum SkillInstallationManagementOutcomeInstallPlannedKind { InstallPlanned => "install-planned" }

    /// Skill installation management outcome discriminator.
    pub enum SkillInstallationManagementOutcomeListedKind { Listed => "listed" }

    /// Skill installation management outcome discriminator.
    pub enum SkillInstallationManagementOutcomeRecoveredKind { Recovered => "recovered" }

    /// Skill installation management outcome discriminator.
    pub enum SkillInstallationManagementOutcomeRolledBackKind { RolledBack => "rolled-back" }

    /// Skill installation management outcome discriminator.
    pub enum SkillInstallationManagementOutcomeUninstallPlannedKind { UninstallPlanned => "uninstall-planned" }

    /// Skill installation management outcome discriminator.
    pub enum SkillInstallationManagementOutcomeOperationKind { Operation => "operation" }

    pub enum SkillInstallationOperationStatusPreparingPhase { Preparing => "preparing" }

    pub enum SkillInstallationOperationStatusPreparedPhase { Prepared => "prepared" }

    pub enum SkillInstallationOperationStatusAwaitingConfirmationPhase { AwaitingConfirmation => "awaiting-confirmation" }

    pub enum SkillInstallationOperationStatusRevalidatingPhase { Revalidating => "revalidating" }

    pub enum SkillInstallationOperationStatusApplyingPhase { Applying => "applying" }

    /// Terminal Skill installation outcome discriminator.
    pub enum SkillInstallationOutcomeInstalledKind { Installed => "installed" }

    /// Terminal Skill installation outcome discriminator.
    pub enum SkillInstallationOutcomeUninstalledKind { Uninstalled => "uninstalled" }

    /// Terminal Skill installation outcome discriminator.
    pub enum SkillInstallationOutcomeRolledBackKind { RolledBack => "rolled-back" }

    /// Terminal Skill installation outcome discriminator.
    pub enum SkillInstallationOutcomeRecoveryRequiredKind { RecoveryRequired => "recovery-required" }

    /// Terminal Skill installation outcome discriminator.
    pub enum SkillInstallationOutcomeDeclinedKind { Declined => "declined" }

    /// Terminal Skill installation outcome discriminator.
    pub enum SkillInstallationOutcomeCancelledKind { Cancelled => "cancelled" }

    /// Terminal Skill installation outcome discriminator.
    pub enum SkillInstallationOutcomeRefusedKind { Refused => "refused" }

    pub enum SkillInstallationOperationStatusCompletedPhase { Completed => "completed" }

    /// Skill installation management outcome discriminator.
    pub enum SkillInstallationManagementOutcomeEnabledChangedKind { EnabledChanged => "enabled-changed" }

    /// Skill installation management outcome discriminator.
    pub enum SkillInstallationManagementOutcomeRefusedKind { Refused => "refused" }

    /// Discriminator: handled management outcome.
    pub enum SkillInstallationManagementResultOutcomeKind { Outcome => "outcome" }

    /// Discriminator: handled operation outcome.
    pub enum SkillInstallationResultOutcomeKind { Outcome => "outcome" }

    /// Direct source removal or an inventory request without mutation.
    pub enum SkillsRemoveSourceOutcomeNeedsInventoryKind { NeedsInventory => "needs-inventory" }

    /// Direct source removal or an inventory request without mutation.
    pub enum SkillsRemoveSourceOutcomeRemovedKind { Removed => "removed" }
}

/// Safe MCP review fields. No raw card, retrieval URL, plan handle or secret value.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpInstallationReview {
    Install(McpInstallationReviewInstall),
    Uninstall(McpInstallationReviewUninstall),
}

/// Only resource kinds with an implemented installation engine have a review variant.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InstallationReview {
    Mcp(InstallationReviewMcp),
    Skill(InstallationReviewSkill),
    Plugin(InstallationReviewPlugin),
}

closed_enum! {
    /// Explicit user decisions, never inferred from a permission grant or model response.
    pub enum InstallationDecision {
        /// The user explicitly approved the exact review on this request.
        Confirm => "confirm",
        /// The user declined the reviewed operation.
        Decline => "decline",
        /// The user cancelled the pending decision without granting consent.
        Cancel => "cancel",
    }
}

/// An additional MCP document supplied as JSON text or a host file.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpAdditionalConfigSource {
    Json(McpAdditionalConfigSourceJson),
    File(McpAdditionalConfigSourceFile),
}

/// Host response: supply dynamic headers or decline this refresh.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpHeadersHandlePendingHeadersRefreshRequest {
    Headers(McpHeadersHandlePendingHeadersRefreshRequestHeaders),
    None(McpHeadersHandlePendingHeadersRefreshRequestNone),
    Error(McpHeadersHandlePendingHeadersRefreshRequestError),
}

/// Terminal mutation result. Uncertainty is not approval, rollback or permission to replay.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpInstallationOutcome {
    Installed(McpInstallationOutcomeInstalled),
    Uninstalled(McpInstallationOutcomeUninstalled),
    RolledBack(McpInstallationOutcomeRolledBack),
    RecoveryRequired(McpInstallationOutcomeRecoveryRequired),
    Declined(McpInstallationOutcomeDeclined),
    Cancelled(McpInstallationOutcomeCancelled),
    Refused(McpInstallationOutcomeRefused),
}

/// Status snapshot from the original connection, independent of new-work account availability.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpInstallationOperationStatus {
    Preparing(McpInstallationOperationStatusPreparing),
    Prepared(McpInstallationOperationStatusPrepared),
    AwaitingConfirmation(McpInstallationOperationStatusAwaitingConfirmation),
    Revalidating(McpInstallationOperationStatusRevalidating),
    Applying(McpInstallationOperationStatusApplying),
    Completed(McpInstallationOperationStatusCompleted),
}

/// Read-only or recovery management result, never permission to activate or replay.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpInstallationManagementOutcome {
    RecoveryRequired(McpInstallationManagementOutcomeRecoveryRequired),
    InstallPrepared(McpInstallationManagementOutcomeInstallPrepared),
    Listed(McpInstallationManagementOutcomeListed),
    Recovered(McpInstallationManagementOutcomeRecovered),
    UninstallPlanned(McpInstallationManagementOutcomeUninstallPlanned),
    Operation(McpInstallationManagementOutcomeOperation),
    Refused(McpInstallationManagementOutcomeRefused),
}

/// Management result with contract receipt, or a typed request/negotiation refusal.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpInstallationManagementResult {
    Outcome(McpInstallationManagementResultOutcome),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
}

/// An installation result together with the exact honoured contract, or a negotiation refusal.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpInstallationResult {
    Outcome(McpInstallationResultOutcome),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
}

/// Host response to the pending OAuth request.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpOauthPendingRequestResponse {
    Token(McpOauthPendingRequestResponseToken),
    Cancelled(McpOauthPendingRequestResponseCancelled),
    RuntimeRefresh(McpOauthPendingRequestResponseRuntimeRefresh),
}

/// Passive MCP OAuth probe result. `authenticated` means the server accepted the probe request while an OAuth-origin access token was attached; it does not prove the server required or independently validated that token. The probe does not make a second unauthenticated request. Failed is an expected probe-domain outcome; JSON-RPC errors are reserved for API-call failures.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpOauthProbeResult {
    NoAuthRequired(McpOauthProbeResultNoAuthRequired),
    Authenticated(McpOauthProbeResultAuthenticated),
    NeedsAuth(McpOauthProbeResultNeedsAuth),
    Failed(McpOauthProbeResultFailed),
}

/// Outcome of the tokenless handshake, with the original challenge when available.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum McpOauthTestConnectionResult {
    Connected(McpOauthTestConnectionResultConnected),
    NeedsAuth(McpOauthTestConnectionResultNeedsAuth),
    Failed(McpOauthTestConnectionResultFailed),
}

/// What an install plan is computed from: a candidate handle from a previous search, or a card supplied directly.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpPlanInstallSource {
    Candidate(McpPlanInstallSourceCandidate),
    Card(McpPlanInstallSourceCard),
}

/// Outcome of an mcp.planInstall call: either a normalised plan, or one typed refusal. Nothing is written in either case.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpPlanInstallResult {
    Planned(McpPlanInstallPlanned),
    NegotiationRefused(CatalogNegotiationRefusedError),
    HandleRejected(CatalogHandleRejectedError),
    InvalidRequest(CatalogInvalidRequestError),
    AuthenticationRequired(CatalogAuthenticationRequiredError),
    PolicyRejected(CatalogPolicyRejectedError),
    NetworkFailure(CatalogNetworkFailureError),
    UnsafeRetrieval(CatalogUnsafeRetrievalError),
    MalformedCard(CatalogMalformedCardError),
    ContractViolation(CatalogContractViolationError),
    UnavailableTransport(CatalogUnavailableTransportError),
    NotInstallable(CatalogNotInstallableError),
    Unavailable(CatalogUnavailableError),
}

/// Management outcome for verified Agent Plugin installation planning.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PluginInstallationManagementOutcome {
    InstallPlanned(PluginInstallationManagementOutcomeInstallPlanned),
    Refused(PluginInstallationManagementOutcomeRefused),
}

/// Agent Plugin installation planning result with the honoured contract, or a typed refusal.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PluginInstallationManagementResult {
    Outcome(PluginInstallationManagementResultOutcome),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
    NetworkFailure(CatalogNetworkFailureError),
}

/// Terminal verified Agent Plugin installation result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PluginInstallationOutcome {
    Installed(PluginInstallationOutcomeInstalled),
    Declined(PluginInstallationOutcomeDeclined),
    Cancelled(PluginInstallationOutcomeCancelled),
    Refused(PluginInstallationOutcomeRefused),
}

/// Agent Plugin installation result with the honoured contract, or a typed request/negotiation refusal.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PluginInstallationResult {
    Outcome(PluginInstallationResultOutcome),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
    NetworkFailure(CatalogNetworkFailureError),
}

/// Terminal verified Skill mutation result.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SkillInstallationOutcome {
    Installed(SkillInstallationOutcomeInstalled),
    Uninstalled(SkillInstallationOutcomeUninstalled),
    RolledBack(SkillInstallationOutcomeRolledBack),
    RecoveryRequired(SkillInstallationOutcomeRecoveryRequired),
    Declined(SkillInstallationOutcomeDeclined),
    Cancelled(SkillInstallationOutcomeCancelled),
    Refused(SkillInstallationOutcomeRefused),
}

/// Status snapshot from the original connection, independent of new-work account availability.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SkillInstallationOperationStatus {
    Preparing(SkillInstallationOperationStatusPreparing),
    Prepared(SkillInstallationOperationStatusPrepared),
    AwaitingConfirmation(SkillInstallationOperationStatusAwaitingConfirmation),
    Revalidating(SkillInstallationOperationStatusRevalidating),
    Applying(SkillInstallationOperationStatusApplying),
    Completed(SkillInstallationOperationStatusCompleted),
}

/// Management outcome for verified Skill inventory, planning and removal.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SkillInstallationManagementOutcome {
    RecoveryRequired(SkillInstallationManagementOutcomeRecoveryRequired),
    InstallPlanned(SkillInstallationManagementOutcomeInstallPlanned),
    Listed(SkillInstallationManagementOutcomeListed),
    Recovered(SkillInstallationManagementOutcomeRecovered),
    RolledBack(SkillInstallationManagementOutcomeRolledBack),
    UninstallPlanned(SkillInstallationManagementOutcomeUninstallPlanned),
    Operation(SkillInstallationManagementOutcomeOperation),
    EnabledChanged(SkillInstallationManagementOutcomeEnabledChanged),
    Refused(SkillInstallationManagementOutcomeRefused),
}

/// Skill installation management result with the honoured contract, or a typed refusal.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SkillInstallationManagementResult {
    Outcome(SkillInstallationManagementResultOutcome),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
    NetworkFailure(CatalogNetworkFailureError),
}

/// Skill installation result with the honoured contract, or a typed request/negotiation refusal.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SkillInstallationResult {
    Outcome(SkillInstallationResultOutcome),
    NegotiationRefused(CatalogNegotiationRefusedError),
    InvalidRequest(CatalogInvalidRequestError),
    NetworkFailure(CatalogNetworkFailureError),
}

/// Direct removal or a request for the inventory needed to resolve a file.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SkillsRemoveSourceOutcome {
    NeedsInventory(SkillsRemoveSourceOutcomeNeedsInventory),
    Removed(SkillsRemoveSourceOutcomeRemoved),
}

/// Compatibility alias for the confirmation review wrapper.
pub type InstallationConfirmationRequestReview = InstallationReview;

/// Resource discriminator for installation confirmation reviews.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstallationReviewResource {
    #[serde(rename = "mcp")]
    #[default]
    Mcp,
    #[serde(rename = "skill")]
    Skill,
}

/// Compatibility alias for the confirmation review resource discriminator.
pub type InstallationConfirmationRequestReviewResource = InstallationReviewResource;

shared_wire_struct! {
    /// Canvas open result returned by the provider.
    #[doc = experimental_type_docs!()]
    pub struct CanvasProviderOpenResult,
    pub struct CanvasOpenResult {
        /// Provider-supplied status text
        "status" if is_none => pub status: Option<String>,
        /// Provider-supplied title
        "title" if is_none => pub title: Option<String>,
        /// URL for web-rendered canvases
        "url" if is_none => pub url: Option<String>,
    }

    /// User-configured MCP servers, keyed by server name.
    #[doc = experimental_type_docs!()]
    pub struct McpConfigList,
    pub struct McpConfigListResult {
        /// All MCP servers from user config, keyed by name
        "servers" => pub servers: HashMap<String, serde_json::Value>,
    }

    /// Fresh user MCP server names, including invalid entries but excluding installation-owned entries. This read does not change the validated configuration cache.
    #[doc = experimental_type_docs!()]
    pub(crate) struct McpConfigUserServerNamesResult,
    pub(crate) struct McpConfigUserServerNamesForConfigDirResult {
        /// User-owned persisted server names, including entries that validation skips.
        "names" => pub names: Vec<String>,
    }

    /// A secret-free GitHub descriptor, an ordinary signed-out result, or a bounded degraded result.
    #[doc = experimental_type_docs!()]
    pub(crate) struct McpGitHubResolveInvocationResult,
    pub(crate) struct McpGitHubResolveForInvocationResult {
        /// Built-in descriptor without authentication headers; absent when unavailable.
        "server" if is_none => pub server: Option<serde_json::Value>,
        /// Whether the existing two-second resolution budget expired.
        "timedOut" => pub timed_out: bool,
        /// Resolution failure detail, distinct from an ordinary signed-out result.
        "warning" if is_none => pub warning: Option<String>,
    }

    /// Indicates whether the pending MCP OAuth response was accepted.
    #[doc = experimental_type_docs!()]
    pub struct McpOauthHandlePendingResult,
    pub struct McpOauthRespondResult {
        /// Whether the response was accepted. False if the request was unknown, timed out, or already resolved.
        "success" => pub success: bool,
    }

    /// Request id naming a cancellable registry search.
    #[doc = experimental_type_docs!()]
    pub(crate) struct McpRegistryRequestIdResult,
    pub(crate) struct McpRegistryAllocateRequestIdResult {
        /// Request ID for `mcp.registry.search` and `mcp.registry.cancel`. It serves one search. Allocation can reclaim unused IDs at the 1,024-ID reservation limit.
        "requestId" => pub request_id: i64,
    }

    /// MCP server configurations keyed by server name.
    #[doc = experimental_type_docs!()]
    pub struct McpServersConfig,
    pub struct McpDiscoverPluginServersResult {
        /// Server names explicitly disabled by configuration.
        "disabledServers" if is_none => pub disabled_servers: Option<Vec<String>>,
        /// Server names explicitly enabled by configuration.
        "enabledServers" if is_none => pub enabled_servers: Option<Vec<String>>,
        /// MCP server configurations indexed by server name.
        "mcpServers" => pub mcp_servers: HashMap<String, serde_json::Value>,
    }

    /// Bundled plugin records and diagnostics from the original manifest scanner.
    #[doc = experimental_type_docs!()]
    pub struct PluginBuiltinDiscoverResult,
    pub struct PluginsBuiltinDiscoverResult {
        /// Scanned bundled records in host precedence order.
        "plugins" => pub plugins: Vec<serde_json::Value>,
        /// Manifest and filesystem diagnostics, including a missing required bundle.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Result of installing a plugin.
    #[doc = experimental_type_docs!()]
    pub struct PluginInstallResult,
    pub struct PluginsInstallResult {
        /// Set when the install path is deprecated (e.g. direct repo / URL / local installs). Callers should surface this to end users.
        "deprecationWarning" if is_none => pub deprecation_warning: Option<String>,
        /// The newly installed plugin's metadata
        "plugin" => pub plugin: InstalledPluginInfo,
        /// Optional post-install message provided by the plugin (e.g. setup instructions)
        "postInstallMessage" if is_none => pub post_install_message: Option<String>,
        /// Number of skills discovered and installed from the plugin
        "skillsInstalled" => pub skills_installed: i64,
        /// Where the completed plugin tree was staged before atomic promotion
        "stagingMode" if is_none => pub staging_mode: Option<PluginInstallStagingMode>,
        /// Warnings raised while reading the plugin's manifest: a field the manifest's schema does not define, which the loader ignores, or the reason the loader rejects the whole manifest. Callers should surface these to end users: a plugin whose skills sit behind an ignored field, or whose manifest is rejected, otherwise installs, lists, and contributes nothing, with no signal to its author. Absent when the manifest raised none.
        "warnings" if is_none => pub warnings: Option<Vec<String>>,
    }

    /// Persisted, live, built-in, and host-directory plugins with canonical shadowing and scan diagnostics.
    #[doc = experimental_type_docs!()]
    pub(crate) struct PluginInvocationInventoryResult,
    pub(crate) struct PluginsInspectInventoryResult {
        /// Merged inventory in canonical precedence order.
        #[doc(hidden)]
        "plugins" => pub(crate) plugins: Vec<PluginInvocationInventoryEntry>,
        /// Directory scan warnings in source order.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Plugins installed in user/global state.
    #[doc = experimental_type_docs!()]
    pub struct PluginListResult,
    pub struct PluginsListResult {
        /// Installed plugins
        "plugins" => pub plugins: Vec<InstalledPluginInfo>,
        /// Existing discovery warnings for an invocation-context query. Omitted on legacy calls without workingDirectory or pluginDirectories. Display text can contain untrusted paths and must be sanitized before terminal output.
        "warnings" if is_none => pub warnings: Option<Vec<String>>,
    }

    /// Resolved plugin policy and authoritative failure posture. Fresh successful resolutions retain the original policy layers for mutation guards; cache-only inspection never changes retained policy.
    #[doc = experimental_type_docs!()]
    pub(crate) struct PluginPolicyResolveInvocationResult,
    pub(crate) struct PluginsPolicyResolveForInvocationResult {
        /// Resolution diagnostics in source order.
        #[doc(hidden)]
        "diagnostics" => pub(crate) diagnostics: Vec<PluginPolicyDiagnostic>,
        /// Whether this host has a configured helper.
        "policyHelperConfigured" => pub policy_helper_configured: bool,
        /// Whether helper failure requires refusal.
        "policyHelperFailClosed" => pub policy_helper_fail_closed: bool,
        /// Whether the helper failed.
        "policyHelperLoadFailed" => pub policy_helper_load_failed: bool,
        /// Server resolution error, when present.
        "serverFetchError" if is_none => pub server_fetch_error: Option<String>,
        /// Whether the server policy could not be resolved.
        "serverFetchFailed" => pub server_fetch_failed: bool,
        /// Whether required fresh confirmation failed and the caller must refuse.
        "serverForcedRefreshFailure" => pub server_forced_refresh_failure: bool,
        /// Raw server policy for hosts that inspect the account layer alone.
        "serverResponse" if is_none => pub server_response: Option<serde_json::Value>,
        /// Whether no usable credential was available.
        "serverTokenUnavailable" => pub server_token_unavailable: bool,
        /// Effective device, server, and helper settings when available.
        "settings" if is_none => pub settings: Option<serde_json::Value>,
    }

    /// Active plugins and the separate persisted inventory, without persisting live directory records.
    #[doc = experimental_type_docs!()]
    pub(crate) struct PluginSourcesResolveResult,
    pub(crate) struct PluginsSourcesResolveResult {
        /// Registered builtins with activation from this configuration root and managed policy.
        "builtinPlugins" if is_none => pub builtin_plugins: Option<Vec<serde_json::Value>>,
        /// Live directory records, including inactive records that still own their names.
        "livePlugins" if is_none => pub live_plugins: Option<Vec<serde_json::Value>>,
        /// Whether this pass confirmed the live tier instead of using persisted fallback.
        "liveTierKnown" if is_none => pub live_tier_known: Option<bool>,
        /// Persisted ambient records, including disabled or shadowed installations.
        "persistedPlugins" => pub persisted_plugins: Vec<serde_json::Value>,
        /// Active records, including trusted live marketplaces and explicit directories.
        "plugins" => pub plugins: Vec<serde_json::Value>,
        /// Scanner and live-marketplace warnings for this exact source pass.
        "warnings" => pub warnings: Vec<String>,
    }

    /// Result of updating all installed plugins.
    #[doc = experimental_type_docs!()]
    pub struct PluginUpdateAllResult,
    pub struct PluginsUpdateAllResult {
        /// Per-plugin update results in deterministic order.
        "results" => pub results: Vec<PluginUpdateAllEntry>,
    }

    /// Result of updating a single plugin.
    #[doc = experimental_type_docs!()]
    pub struct PluginUpdateResult,
    pub struct PluginsUpdateResult {
        /// Whether the plugin's installed content or persisted metadata actually changed. Absent on older runtimes.
        "changed" if is_none => pub changed: Option<bool>,
        /// Version after the update, when reported by the plugin manifest
        "newVersion" if is_none => pub new_version: Option<String>,
        /// Version that was previously installed, when available
        "previousVersion" if is_none => pub previous_version: Option<String>,
        /// Number of skills discovered and installed after the update
        "skillsInstalled" => pub skills_installed: i64,
        /// Warnings from the updated plugin's manifest, including ignored fields or the reason the loader rejects the plugin. Callers should surface these to end users. Absent when the manifest raised none.
        "warnings" if is_none => pub warnings: Option<Vec<String>>,
    }

    /// Canonical locations where skills can be created so the runtime will recognize them.
    #[doc = experimental_type_docs!()]
    pub struct SkillDiscoveryPathList,
    pub struct SkillsGetDiscoveryPathsResult {
        /// Canonical skill create/discovery directories, in priority order
        "paths" => pub paths: Vec<SkillDiscoveryPath>,
    }

    /// Full local skill inventory and report-and-ignore source diagnostics.
    #[doc = experimental_type_docs!()]
    pub struct SkillResourceDiscoverResult,
    pub struct SkillsResourcesDiscoverResult {
        /// Sources that failed to load; the remaining inventory is incomplete.
        "errors" => pub errors: Vec<String>,
        /// Local skill records with invocation identity, content paths, and command metadata.
        "skills" => pub skills: Vec<serde_json::Value>,
        /// Explicit plugin scan warnings, separate from skill loader diagnostics.
        "sourceWarnings" => pub source_warnings: Vec<String>,
        /// Nonfatal loader and manifest warnings.
        "warnings" => pub warnings: Vec<String>,
    }

    /// The persisted result of a skill source installation.
    #[doc = experimental_type_docs!()]
    pub struct SkillResourceInstallResult,
    pub struct SkillsResourcesInstallResult {
        /// Source classification.
        "kind" => pub kind: SkillResourceInstallKind,
        /// Skill name, absent for a registered directory.
        "name" if is_none => pub name: Option<String>,
        /// Installed definition path or registered directory.
        "path" => pub path: String,
        /// Destination scope, absent for a registered directory.
        "scope" if is_none => pub scope: Option<SkillResourceInstallScope>,
    }

    /// The completed skill removal, with conservative disabled-state cleanup.
    #[doc = experimental_type_docs!()]
    pub struct SkillResourceRemoveResult,
    pub struct SkillsResourcesRemoveResult {
        /// Removed storage tier.
        "kind" => pub kind: SkillResourceRemoveKind,
        /// Removed skill name, absent for a registered directory.
        "name" if is_none => pub name: Option<String>,
        /// Removed definition path or unregistered directory.
        "path" => pub path: String,
    }

    /// Current runtime skill cache generation.
    #[doc = experimental_type_docs!()]
    pub struct SkillsCacheGeneration,
    pub struct SkillsInvalidateResult,
    pub struct SkillsGetCacheGenerationResult {
        /// Monotonic runtime cache invalidation generation.
        "generation" => pub generation: i64,
    }

    /// Configuration after the original engine retains approved account-authenticated servers.
    #[doc = experimental_type_docs!()]
    pub(crate) struct McpGitHubAuthPrepareResult,
    pub(crate) struct McpSourcePrepareGitHubAuthResult {
        /// Remaining ordinary MCP configuration. Approval grants never leave the engine.
        "additionalConfigJson" => pub additional_config_json: String,
    }
}
