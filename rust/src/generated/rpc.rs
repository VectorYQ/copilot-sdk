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

use super::api_types::*;
use super::session_events::{Quota, SessionMode, UsageGetMetricsResult};
use crate::session::SessionRpcTarget;
use crate::{Client, Error};

// Parameterless calls still send an object, never null or absent params.
#[derive(serde::Serialize)]
pub(super) struct EmptyParams {}

// Serialize before building either future so large requests do not occupy a second async frame.
pub(super) fn call_client<T: serde::de::DeserializeOwned>(
    client: &Client,
    method: &str,
    params: impl serde::Serialize,
) -> impl Future<Output = Result<T, Error>> {
    let wire_params = serde_json::to_value(params);
    async move { client.call_typed(method, Some(wire_params?)).await }
}

fn call_session<T: serde::de::DeserializeOwned>(
    session: &dyn SessionRpcTarget,
    method: &str,
    params: impl serde::Serialize,
) -> impl Future<Output = Result<T, Error>> {
    let wire_params = serde_json::to_value(params);
    async move {
        let mut wire_params = wire_params?;
        wire_params["sessionId"] = serde_json::Value::String(session.id().to_string());
        session.client().call_typed(method, Some(wire_params)).await
    }
}

/// Session method paths for in-process host adapters.
#[doc(hidden)]
pub const SESSION_METHOD_PATHS: &[(&str, &[&str])] = &[
    session_path!("persistence", "flush"),
    session_path!("extensions", "setManagementToolsEnabled"),
    session_path!("extensions", "configureHost"),
    session_path!("extensions", "inspectService"),
    session_path!("extensions", "configure"),
    session_path!("extensions", "getHostState"),
    session_path!("extensions", "setManagementTools"),
    session_path!("extensions", "shutdown"),
    session_path!("extensions", "getPolicy"),
    session_path!("extensions", "list"),
    session_path!("extensions", "enable"),
    session_path!("extensions", "disable"),
    session_path!("extensions", "setDisabled"),
    session_path!("extensions", "reload"),
    session_path!("extensions", "reconcile"),
    session_path!("extensions", "sendAttachmentsToMessage"),
    session_path!("plugins", "inspectExtensionContributions"),
    session_path!("plugins", "list"),
    session_path!("plugins", "install"),
    session_path!("plugins", "uninstall"),
    session_path!("plugins", "update"),
    session_path!("plugins", "enable"),
    session_path!("plugins", "disable"),
    session_path!("plugins", "marketplaces", "list"),
    session_path!("plugins", "marketplaces", "add"),
    session_path!("plugins", "marketplaces", "remove"),
    session_path!("plugins", "marketplaces", "browse"),
    session_path!("plugins", "marketplaces", "refresh"),
    session_path!("plugins", "marketplaces", "search"),
    session_path!("plugins", "marketplaces", "checkUpdate"),
    session_path!("plugins", "getDefaults"),
    session_path!("plugins", "checkUpdate"),
    session_path!("plugins", "reload"),
    session_path!("plugins", "resolveActivation"),
    session_path!("plugins", "retryManaged"),
    session_path!("plugins", "inspectInventory"),
    session_path!("name", "generate"),
    session_path!("name", "get"),
    session_path!("name", "set"),
    session_path!("name", "setAuto"),
    session_path!("model", "refinePrompt"),
    session_path!("model", "generateBranchSlug"),
    session_path!("model", "getCurrent"),
    session_path!("model", "resolveDefault"),
    session_path!("model", "resolveSelection"),
    session_path!("model", "startupAdmission"),
    session_path!("model", "isAutoAvailableForPicker"),
    session_path!("model", "describeLoadError"),
    session_path!("model", "switchTo"),
    session_path!("model", "switchAutoTier"),
    session_path!("model", "switchFusionTier"),
    session_path!("model", "applyStartupOverlay"),
    session_path!("model", "clearStartupSeed"),
    session_path!("model", "applyRequestedSessionLimits"),
    session_path!("model", "setAllowedModels"),
    session_path!("model", "setReasoningEffort"),
    session_path!("model", "getSelectionPolicy"),
    session_path!("model", "getSelectionCatalog"),
    session_path!("model", "getStatus"),
    session_path!("model", "initializeSelection"),
    session_path!("model", "setServiceTier"),
    session_path!("model", "getRepositoryPolicy"),
    session_path!("model", "getProviderReasoningDefault"),
    session_path!("model", "getReasoningSummaries"),
    session_path!("model", "initializeReasoningSummaries"),
    session_path!("model", "claimStartupDeprecationWarnings"),
    session_path!("model", "getComplementaryCritic"),
    session_path!("model", "describeClientCatalog"),
    session_path!("model", "listWatch", "open"),
    session_path!("model", "listWatch", "updateContext"),
    session_path!("model", "listWatch", "refresh"),
    session_path!("model", "listWatch", "nextOutcome"),
    session_path!("model", "listWatch", "startCopilotFreeActivation"),
    session_path!("model", "listWatch", "nextActivationStatus"),
    session_path!("model", "listWatch", "close"),
    session_path!("model", "enablePolicy"),
    session_path!("model", "list"),
    session_path!("mcp", "externalClient", "exchange"),
    session_path!("mcp", "ide", "state"),
    session_path!("mcp", "callTool"),
    session_path!("mcp", "setConnectedIdeInfo"),
    session_path!("mcp", "list"),
    session_path!("mcp", "listConfigured"),
    session_path!("mcp", "listTools"),
    session_path!("mcp", "enable"),
    session_path!("mcp", "disable"),
    session_path!("mcp", "releaseSessionDisable"),
    session_path!("mcp", "reload"),
    session_path!("mcp", "moveLoadingToBackground"),
    session_path!("mcp", "reloadWithConfig"),
    session_path!("mcp", "getConfigState"),
    session_path!("mcp", "executeSampling"),
    session_path!("mcp", "cancelSamplingExecution"),
    session_path!("mcp", "setEnvValueMode"),
    session_path!("mcp", "removeGitHub"),
    session_path!("mcp", "configureGitHub"),
    session_path!("mcp", "startServer"),
    session_path!("mcp", "restartServer"),
    session_path!("mcp", "stopServer"),
    session_path!("mcp", "stopPluginServers"),
    session_path!("mcp", "registerExternalClient"),
    session_path!("mcp", "unregisterExternalClient"),
    session_path!("mcp", "isServerRunning"),
    session_path!("mcp", "getToolTokenBreakdown"),
    session_path!("mcp", "oauth", "handlePendingRequest"),
    session_path!("mcp", "oauth", "authenticationStateChanged"),
    session_path!("mcp", "oauth", "prepareLogin"),
    session_path!("mcp", "oauth", "prepareFlow"),
    session_path!("mcp", "oauth", "cancelFlow"),
    session_path!("mcp", "oauth", "authenticate"),
    session_path!("mcp", "oauth", "hasValidTokens"),
    session_path!("mcp", "oauth", "tryRefreshTokens"),
    session_path!("mcp", "oauth", "saveStaticClientSecret"),
    session_path!("mcp", "oauth", "disposeStore"),
    session_path!("mcp", "oauth", "testConnection"),
    session_path!("mcp", "oauth", "storeKey"),
    session_path!("mcp", "oauth", "login"),
    session_path!("mcp", "oauth", "complete"),
    session_path!("mcp", "oauth", "probe"),
    session_path!("mcp", "oauth", "cancelLogin"),
    session_path!("mcp", "oauth", "respond"),
    session_path!("mcp", "headers", "handlePendingHeadersRefreshRequest"),
    session_path!("mcp", "apps", "readResource"),
    session_path!("mcp", "apps", "listTools"),
    session_path!("mcp", "apps", "callTool"),
    session_path!("mcp", "apps", "setHostContext"),
    session_path!("mcp", "apps", "getHostContext"),
    session_path!("mcp", "apps", "diagnose"),
    session_path!("mcp", "resources", "read"),
    session_path!("mcp", "resources", "list"),
    session_path!("mcp", "resources", "listTemplates"),
    session_path!("mcp", "prompts", "list"),
    session_path!("mcp", "prompts", "get"),
    session_path!("mcp", "inspectConfiguration"),
    session_path!("mcp", "getThirdPartyPolicy"),
    session_path!("eventLog", "publish"),
    session_path!("eventLog", "read"),
    session_path!("eventLog", "tail"),
    session_path!("eventLog", "evict"),
    session_path!("eventLog", "registerInterest"),
    session_path!("eventLog", "releaseInterest"),
    session_path!("remote", "reattach"),
    session_path!("remote", "readProjection"),
    session_path!("remote", "sendWithAdmission"),
    session_path!("remote", "publishState"),
    session_path!("remote", "attachMissionControl"),
    session_path!("remote", "waitForStart"),
    session_path!("remote", "getFrontendUrl"),
    session_path!("remote", "enable"),
    session_path!("remote", "disable"),
    session_path!("remote", "notifySteerableChanged"),
    session_path!("management", "configure"),
    session_path!("management", "list"),
    session_path!("management", "message"),
    session_path!("management", "create"),
    session_path!("management", "close"),
    session_path!("providers", "getCatalog"),
    session_path!("providers", "discover"),
    session_path!("providers", "getStatus"),
    session_path!("providers", "models", "list"),
    session_path!("providers", "models", "listDiscovered"),
    session_path!("providers", "models", "prepareConfiguration"),
    session_path!("providers", "models", "diagnose"),
    session_path!("suspend"),
    session_path!("retainView"),
    session_path!("releaseView"),
    session_path!("send"),
    session_path!("sendAndWait"),
    session_path!("sendMessages"),
    session_path!("sandbox", "getEnforcementStatus"),
    session_path!("sandbox", "getCachedEnforcementStatus"),
    session_path!("sandbox", "getState"),
    session_path!("sandbox", "registerProxySecrets"),
    session_path!("sandbox", "resetSessionChoices"),
    session_path!("sandbox", "invokeOwned"),
    session_path!("sandbox", "getCredentialSuggestions"),
    session_path!("sandbox", "disableForSession"),
    session_path!("sandbox", "grantPathForRequest"),
    session_path!("sandbox", "grantPathWithoutRerunForRequest"),
    session_path!("sandbox", "ensureEnforcementAvailable"),
    session_path!("sandbox", "getRemoteMcpEgress"),
    session_path!("sendSystemNotification"),
    session_path!("abort"),
    session_path!("escalate"),
    session_path!("interruptMainTurn"),
    session_path!("cancelAllBackgroundAgents"),
    session_path!("shutdown"),
    session_path!("gitHubAuth", "getStatus"),
    session_path!("gitHubAuth", "setCredentials"),
    session_path!("gitHubAuth", "getCurrentAuthInfo"),
    session_path!("gitHubAuth", "resolveCurrentAuthInfo"),
    session_path!("gitHubAuth", "resolveCurrentState"),
    session_path!("gitHubAuth", "applyCurrentState"),
    session_path!("gitHubAuth", "applySelection"),
    session_path!("gitHubAuth", "clearCredentials"),
    session_path!("gitHubAuth", "getAllAuthAvailable"),
    session_path!("gitHubAuth", "refreshCopilotUser"),
    session_path!("gitHubAuth", "login"),
    session_path!("gitHubAuth", "switchToAuth"),
    session_path!("gitHubAuth", "logoutUser"),
    session_path!("gitHubAuth", "waitForStaffModeActivation"),
    session_path!("account", "getActive"),
    session_path!("account", "lastErrors"),
    session_path!("account", "setActive"),
    session_path!("account", "logout"),
    session_path!("account", "getQuota"),
    session_path!("debug", "collectLogs"),
    session_path!("canvas", "list"),
    session_path!("canvas", "listOpen"),
    session_path!("canvas", "open"),
    session_path!("canvas", "close"),
    session_path!("canvas", "action", "invoke"),
    session_path!("canvas", "provider", "register"),
    session_path!("canvas", "provider", "unregister"),
    session_path!("canvasSource", "close"),
    session_path!("workflow", "run"),
    session_path!("workflow", "resume"),
    session_path!("workflow", "runFromTool"),
    session_path!("workflow", "resumeFromTool"),
    session_path!("workflow", "getRun"),
    session_path!("workflow", "listRuns"),
    session_path!("workflow", "getRunDetail"),
    session_path!("workflow", "getRunProgress"),
    session_path!("workflow", "cancel"),
    session_path!("workflow", "pause"),
    session_path!("workflow", "pauseAtCheckpoint"),
    session_path!("workflow", "log"),
    session_path!("workflow", "agent"),
    session_path!("workflow", "journal", "get"),
    session_path!("workflow", "journal", "put"),
    session_path!("featureFlags", "configure"),
    session_path!("featureFlags", "read"),
    session_path!("featureFlags", "update"),
    session_path!("dynamicContext", "getConfig"),
    session_path!("dynamicContext", "setConfig"),
    session_path!("mode", "get"),
    session_path!("mode", "set"),
    session_path!("plan", "read"),
    session_path!("plan", "update"),
    session_path!("plan", "delete"),
    session_path!("plan", "readSqlTodos"),
    session_path!("plan", "readSqlTodosWithDependencies"),
    session_path!("workspaces", "getWorkspace"),
    session_path!("workspaces", "updateMetadata"),
    session_path!("workspaces", "ensure"),
    session_path!("workspaces", "listFiles"),
    session_path!("workspaces", "readFile"),
    session_path!("workspaces", "createFile"),
    session_path!("workspaces", "statFile"),
    session_path!("workspaces", "createDirectory"),
    session_path!("workspaces", "removePath"),
    session_path!("workspaces", "renamePath"),
    session_path!("workspaces", "listCheckpoints"),
    session_path!("workspaces", "readCheckpoint"),
    session_path!("workspaces", "addSummary"),
    session_path!("workspaces", "truncateSummaries"),
    session_path!("workspaces", "readAutopilotObjective"),
    session_path!("workspaces", "writeAutopilotObjective"),
    session_path!("workspaces", "deleteAutopilotObjective"),
    session_path!("workspaces", "autopilotObjectiveExists"),
    session_path!("workspaces", "saveLargePaste"),
    session_path!("workspaces", "diff"),
    session_path!("autopilotObjective", "getState"),
    session_path!("autopilotObjective", "setStayInAutopilot"),
    session_path!("autopilot", "evaluateIdleContinuation"),
    session_path!("completions", "getTriggerCharacters"),
    session_path!("completions", "request"),
    session_path!("instructions", "getSources"),
    session_path!("instructions", "reload"),
    session_path!("customizations", "getPolicy"),
    session_path!("customizations", "reload"),
    session_path!("fleet", "start"),
    session_path!("agent", "list"),
    session_path!("agent", "getAvailableSnapshot"),
    session_path!("agent", "setPrompt"),
    session_path!("agent", "fetchRemotePrompt"),
    session_path!("agent", "getCurrent"),
    session_path!("agent", "select"),
    session_path!("agent", "deselect"),
    session_path!("agent", "reload"),
    session_path!("agent", "startMetadataGeneration"),
    session_path!("agent", "getMetadataGenerationResult"),
    session_path!("agent", "cancelMetadataGeneration"),
    session_path!("tasks", "startAgent"),
    session_path!("tasks", "list"),
    session_path!("tasks", "register"),
    session_path!("tasks", "update"),
    session_path!("tasks", "refresh"),
    session_path!("tasks", "waitForPending"),
    session_path!("tasks", "getProgress"),
    session_path!("tasks", "readOutput"),
    session_path!("tasks", "getCurrentPromotable"),
    session_path!("tasks", "promoteToBackground"),
    session_path!("tasks", "promoteCurrentToBackground"),
    session_path!("tasks", "cancel"),
    session_path!("tasks", "remove"),
    session_path!("tasks", "sendMessage"),
    session_path!("skills", "list"),
    session_path!("skills", "getDefinitions"),
    session_path!("skills", "getInvoked"),
    session_path!("skills", "enable"),
    session_path!("skills", "disable"),
    session_path!("skills", "reload"),
    session_path!("skills", "getDiagnostics"),
    session_path!("skills", "ensureLoaded"),
    session_path!("skills", "getLoadedSnapshot"),
    session_path!("skills", "inspectInventory"),
    session_path!("skills", "resources", "install"),
    session_path!("skills", "resources", "remove"),
    session_path!("diagnostics", "configure"),
    session_path!("diagnostics", "read"),
    session_path!("diagnostics", "lifecycle", "read"),
    session_path!("connectors", "getCapabilities"),
    session_path!("connectors", "getAccount"),
    session_path!("connectors", "getStatus"),
    session_path!("connectors", "list"),
    session_path!("connectors", "refresh"),
    session_path!("connectors", "connect"),
    session_path!("connectors", "reconnect"),
    session_path!("connectors", "continueConnection"),
    session_path!("connectors", "disconnect"),
    session_path!("connectors", "reconcile"),
    session_path!("connectors", "reconcileForStartup"),
    session_path!("connectors", "withdrawProjection"),
    session_path!("connectors", "gitHubCliAuthorization", "begin"),
    session_path!("connectors", "gitHubCliAuthorization", "readOutput"),
    session_path!("connectors", "gitHubCliAuthorization", "complete"),
    session_path!("connectors", "gitHubCliAuthorization", "apply"),
    session_path!("connectors", "gitHubCliAuthorization", "cancel"),
    session_path!("connectors", "gitHubCliAuthorization", "abandon"),
    session_path!("managedSettings", "getCurrentSnapshot"),
    session_path!("managedSettings", "emitResolvedSnapshot"),
    session_path!("managedSettings", "awaitApplied"),
    session_path!("managedSettings", "awaitPublished"),
    session_path!("managedSettings", "get"),
    session_path!("managedSettings", "refresh"),
    session_path!("managedSettings", "recheckPolicyHelper"),
    session_path!("provider", "getEndpoint"),
    session_path!("provider", "add"),
    session_path!("provider", "updateProvider"),
    session_path!("provider", "updateModel"),
    session_path!("provider", "sync"),
    session_path!("provider", "getStatus"),
    session_path!("provider", "getSelectedModelUsageStatus"),
    session_path!("provider", "withdraw"),
    session_path!("options", "update"),
    session_path!("host", "updateControls"),
    session_path!("host", "getCallbackFileSinks"),
    session_path!("host", "watchClose"),
    session_path!("lsp", "initialize"),
    session_path!("lsp", "list"),
    session_path!("lsp", "start"),
    session_path!("lsp", "stop"),
    session_path!("lsp", "diagnose"),
    session_path!("lsp", "set"),
    session_path!("tools", "execute"),
    session_path!("tools", "getBuiltinDescriptors"),
    session_path!("tools", "taskCompleteEventData"),
    session_path!("tools", "handlePendingToolCall"),
    session_path!("tools", "reportProgress"),
    session_path!("tools", "listPendingRequests"),
    session_path!("tools", "initializeAndValidate"),
    session_path!("tools", "getCurrentMetadata"),
    session_path!("tools", "set"),
    session_path!("tools", "getSubagentSettings"),
    session_path!("tools", "updateSubagentSettings"),
    session_path!("memory", "importRecord"),
    session_path!("index", "request"),
    session_path!("commands", "list"),
    session_path!("commands", "invoke"),
    session_path!("commands", "finalizeInvocationEffect"),
    session_path!("commands", "handlePendingCommand"),
    session_path!("commands", "execute"),
    session_path!("commands", "enqueue"),
    session_path!("commands", "respondToQueuedCommand"),
    session_path!("commands", "reportQueuedCommandWait"),
    session_path!("taskAnalytics", "flushBeforeExit"),
    session_path!("telemetry", "getEngagementId"),
    session_path!("telemetry", "reload"),
    session_path!("telemetry", "setFeatureOverrides"),
    session_path!("capabilities", "getLocal"),
    session_path!("ui", "snapshot"),
    session_path!("ui", "ephemeralQuery"),
    session_path!("ui", "elicitation"),
    session_path!("ui", "handlePendingElicitation"),
    session_path!("ui", "handlePendingFusionFeedback"),
    session_path!("ui", "submitFusionFeedbackDetail"),
    session_path!("ui", "handleHumanAskUser"),
    session_path!("ui", "handlePendingUserInput"),
    session_path!("ui", "handleHumanUserInput"),
    session_path!("ui", "handlePendingSampling"),
    session_path!("ui", "handlePendingAutoModeSwitch"),
    session_path!("ui", "handlePendingSessionLimitsExhausted"),
    session_path!("ui", "handlePendingExitPlanMode"),
    session_path!("ui", "handleHumanExitPlanMode"),
    session_path!("ui", "registerDirectAutoModeSwitchHandler"),
    session_path!("ui", "unregisterDirectAutoModeSwitchHandler"),
    session_path!("permissions", "configure"),
    session_path!("permissions", "handlePendingPermissionRequest"),
    session_path!("permissions", "pendingRequests"),
    session_path!("permissions", "setApproveAll"),
    session_path!("permissions", "setMode"),
    session_path!("permissions", "getMode"),
    session_path!("permissions", "getCapabilities"),
    session_path!("permissions", "modifyRules"),
    session_path!("permissions", "getAllowAll"),
    session_path!("permissions", "checkSamplingApproval"),
    session_path!("permissions", "managedReviewRequired"),
    session_path!("permissions", "evaluateManagedDenial"),
    session_path!("permissions", "recordPreServiceDecision"),
    session_path!("permissions", "setRuntimeOwnedCustomTools"),
    session_path!("permissions", "getRequired"),
    session_path!("permissions", "setRequired"),
    session_path!("permissions", "resetSessionApprovals"),
    session_path!("permissions", "clearResumeEscalation"),
    session_path!("permissions", "notifyPromptShown"),
    session_path!("permissions", "notifyPendingPromptShown"),
    session_path!("permissions", "additionalDirectories", "list"),
    session_path!("permissions", "paths", "list"),
    session_path!("permissions", "paths", "add"),
    session_path!("permissions", "paths", "updatePrimary"),
    session_path!("permissions", "paths", "isPathWithinAllowedDirectories"),
    session_path!("permissions", "paths", "isPathWithinWorkspace"),
    session_path!("permissions", "locations", "resolve"),
    session_path!("permissions", "locations", "apply"),
    session_path!("permissions", "locations", "checkSamplingApproval"),
    session_path!("permissions", "locations", "addToolApproval"),
    session_path!("permissions", "folderTrust", "isTrusted"),
    session_path!("permissions", "folderTrust", "addSessionTrusted"),
    session_path!("permissions", "folderTrust", "addTrusted"),
    session_path!("permissions", "urls", "setUnrestrictedMode"),
    session_path!("permissions", "repositoryDisabledNames"),
    session_path!("metadata", "getWorkingDirectoryContext"),
    session_path!("metadata", "snapshot"),
    session_path!("metadata", "getClientMetadata"),
    session_path!("metadata", "updateClientMetadata"),
    session_path!("metadata", "isProcessing"),
    session_path!("metadata", "getLiveMetadata"),
    session_path!("metadata", "activity"),
    session_path!("metadata", "contextInfo"),
    session_path!("metadata", "getContextAttribution"),
    session_path!("metadata", "getContextHeaviestMessages"),
    session_path!("metadata", "recordContextChange"),
    session_path!("metadata", "setWorkingDirectory"),
    session_path!("metadata", "recomputeContextTokens"),
    session_path!("log"),
    session_path!("settings", "snapshot"),
    session_path!("settings", "evaluatePredicate"),
    session_path!("contentExclusion", "checkPaths"),
    session_path!("shell", "exec"),
    session_path!("shell", "kill"),
    session_path!("shell", "executeUserRequested"),
    session_path!("shell", "cancelUserRequested"),
    session_path!("history", "importConversation"),
    session_path!("history", "compact"),
    session_path!("history", "truncate"),
    session_path!("history", "listRewindPoints"),
    session_path!("history", "wasFileChangeTrackingActive"),
    session_path!("history", "enableFileChangeTracking"),
    session_path!("history", "disableFileChangeTracking"),
    session_path!("history", "getChatMessages"),
    session_path!("history", "previewRewind"),
    session_path!("history", "rewind"),
    session_path!("history", "cancelBackgroundCompaction"),
    session_path!("history", "setCompactionConfig"),
    session_path!("history", "abortManualCompaction"),
    session_path!("history", "summarizeForHandoff"),
    session_path!("history", "clearContext"),
    session_path!("queue", "pendingItems"),
    session_path!("queue", "snapshot"),
    session_path!("queue", "moveItem"),
    session_path!("queue", "insertAt"),
    session_path!("queue", "removeAt"),
    session_path!("queue", "updateText"),
    session_path!("queue", "withdrawMessage"),
    session_path!("queue", "appendSteering"),
    session_path!("queue", "duplicateAt"),
    session_path!("queue", "setDrainPaused"),
    session_path!("queue", "sendNow"),
    session_path!("queue", "hasPending"),
    session_path!("queue", "beginDeferredIdleDrain"),
    session_path!("queue", "finishDeferredIdleDrain"),
    session_path!("queue", "deferSessionIdle"),
    session_path!("queue", "removeMostRecent"),
    session_path!("queue", "clear"),
    session_path!("queue", "consumeSystemNotifications"),
    session_path!("queue", "enqueueResumePending"),
    session_path!("queue", "process"),
    session_path!("usage", "getMetrics"),
    session_path!("usage", "setCodeChanges"),
    session_path!("limitPrediction", "predict"),
    session_path!("nextActionPrediction", "reportInteraction"),
    session_path!("nextActionPrediction", "updateInput"),
    session_path!("nextActionPrediction", "suggest"),
    session_path!("nextActionPrediction", "reportSessions"),
    session_path!("visibility", "get"),
    session_path!("visibility", "set"),
    session_path!("schedule", "list"),
    session_path!("schedule", "hydrate"),
    session_path!("schedule", "hasSelfPaced"),
    session_path!("schedule", "add"),
    session_path!("schedule", "addCron"),
    session_path!("schedule", "addAt"),
    session_path!("schedule", "addSelfPaced"),
    session_path!("schedule", "rearmSelfPaced"),
    session_path!("schedule", "stop"),
    session_path!("prAuto", "start"),
    session_path!("prAuto", "status"),
    session_path!("prAuto", "stop"),
    session_path!("cafeMetrics", "attach"),
    session_path!("cafeMetrics", "detach"),
    session_path!("mcpSource", "ideClient"),
    session_path!("research", "listReports"),
    session_path!("github", "createSecretGist"),
];

/// Typed view over the [`Client`]'s server-level RPC namespace.
#[derive(Clone, Copy)]
pub struct ClientRpc<'a> {
    pub(crate) client: &'a Client,
}

rpc_children! { ClientRpc<'a>, client: Client;
    pub fn account(&self) -> ClientRpcAccount<'a> = "account.*";
    pub(crate) fn acp(&self) -> ClientRpcAcp<'a> = "acp.*";
    pub fn agent_registry(&self) -> ClientRpcAgentRegistry<'a> = "agentRegistry.*";
    pub fn agents(&self) -> ClientRpcAgents<'a> = "agents.*";
    pub(crate) fn ahp(&self) -> ClientRpcAhp<'a> = "ahp.*";
    pub fn azure_ml(&self) -> ClientRpcAzureMl<'a> = "azureMl.*";
    pub(crate) fn cafe_metrics(&self) -> ClientRpcCafeMetrics<'a> = "cafeMetrics.*";
    pub fn catalog(&self) -> ClientRpcCatalog<'a> = "catalog.*";
    pub(crate) fn cloud_tasks(&self) -> ClientRpcCloudTasks<'a> = "cloudTasks.*";
    pub fn commands(&self) -> ClientRpcCommands<'a> = "commands.*";
    pub fn connectors(&self) -> ClientRpcConnectors<'a> = "connectors.*";
    pub fn content_exclusion(&self) -> ClientRpcContentExclusion<'a> = "contentExclusion.*";
    pub fn context_board(&self) -> ClientRpcContextBoard<'a> = "contextBoard.*";
    pub(crate) fn debug(&self) -> ClientRpcDebug<'a> = "debug.*";
    pub fn decisions(&self) -> ClientRpcDecisions<'a> = "decisions.*";
    pub fn environments(&self) -> ClientRpcEnvironments<'a> = "environments.*";
    pub fn extensions(&self) -> ClientRpcExtensions<'a> = "extensions.*";
    pub(crate) fn feature_flags(&self) -> ClientRpcFeatureFlags<'a> = "featureFlags.*";
    pub(crate) fn feedback(&self) -> ClientRpcFeedback<'a> = "feedback.*";
    pub fn fetch(&self) -> ClientRpcFetch<'a> = "fetch.*";
    pub(crate) fn git(&self) -> ClientRpcGit<'a> = "git.*";
    pub(crate) fn git_hub_fetch(&self) -> ClientRpcGitHubFetch<'a> = "gitHubFetch.*";
    pub(crate) fn git_hub_owners(&self) -> ClientRpcGitHubOwners<'a> = "gitHubOwners.*";
    pub(crate) fn git_hub_release(&self) -> ClientRpcGitHubRelease<'a> = "gitHubRelease.*";
    pub(crate) fn git_hub_repository(&self) -> ClientRpcGitHubRepository<'a> = "gitHubRepository.*";
    pub(crate) fn global_state(&self) -> ClientRpcGlobalState<'a> = "globalState.*";
    pub fn hooks(&self) -> ClientRpcHooks<'a> = "hooks.*";
    pub fn host(&self) -> ClientRpcHost<'a> = "host.*";
    pub fn instructions(&self) -> ClientRpcInstructions<'a> = "instructions.*";
    pub fn llm_inference(&self) -> ClientRpcLlmInference<'a> = "llmInference.*";
    pub fn local_models(&self) -> ClientRpcLocalModels<'a> = "localModels.*";
    pub fn logging(&self) -> ClientRpcLogging<'a> = "logging.*";
    pub fn lsp(&self) -> ClientRpcLsp<'a> = "lsp.*";
    pub fn managed_settings(&self) -> ClientRpcManagedSettings<'a> = "managedSettings.*";
    pub fn mcp(&self) -> ClientRpcMcp<'a> = "mcp.*";
    pub(crate) fn mcp_source(&self) -> ClientRpcMcpSource<'a> = "mcpSource.*";
    pub fn memories(&self) -> ClientRpcMemories<'a> = "memories.*";
    pub fn models(&self) -> ClientRpcModels<'a> = "models.*";
    pub fn network(&self) -> ClientRpcNetwork<'a> = "network.*";
    pub fn permissions(&self) -> ClientRpcPermissions<'a> = "permissions.*";
    pub(crate) fn persistence(&self) -> ClientRpcPersistence<'a> = "persistence.*";
    pub fn plugins(&self) -> ClientRpcPlugins<'a> = "plugins.*";
    pub fn providers(&self) -> ClientRpcProviders<'a> = "providers.*";
    pub(crate) fn remote(&self) -> ClientRpcRemote<'a> = "remote.*";
    pub(crate) fn remote_hosts(&self) -> ClientRpcRemoteHosts<'a> = "remoteHosts.*";
    pub(crate) fn repo(&self) -> ClientRpcRepo<'a> = "repo.*";
    pub fn runtime(&self) -> ClientRpcRuntime<'a> = "runtime.*";
    pub fn sandbox(&self) -> ClientRpcSandbox<'a> = "sandbox.*";
    pub fn secrets(&self) -> ClientRpcSecrets<'a> = "secrets.*";
    pub fn session_fs(&self) -> ClientRpcSessionFs<'a> = "sessionFs.*";
    pub fn sessions(&self) -> ClientRpcSessions<'a> = "sessions.*";
    pub(crate) fn settings(&self) -> ClientRpcSettings<'a> = "settings.*";
    pub fn shell(&self) -> ClientRpcShell<'a> = "shell.*";
    pub fn skills(&self) -> ClientRpcSkills<'a> = "skills.*";
    pub fn task_analytics(&self) -> ClientRpcTaskAnalytics<'a> = "taskAnalytics.*";
    pub(crate) fn telemetry(&self) -> ClientRpcTelemetry<'a> = "telemetry.*";
    pub fn tools(&self) -> ClientRpcTools<'a> = "tools.*";
    pub fn user(&self) -> ClientRpcUser<'a> = "user.*";
}

impl<'a> ClientRpc<'a> {
    rpc_methods! { call_client(client);
        /// Checks server responsiveness and returns protocol information.
        params "Optional message to echo back to the caller."
        returns "Server liveness response, including the echoed message, current server timestamp, and protocol version."
        experimental(rpc) pub async fn ping(&self, params: PingRequest) -> Result<PingResult, Error> => "ping";

        /// Performs the SDK server connection handshake and validates the optional connection token. Marked internal because this is JSON-RPC transport plumbing invoked automatically by an SDK client's own `connect()` wrapper, not a user-facing method. Stays internal as long as the SDK client owns the handshake; would only become public if the SDK ever exposed the raw schema surface to consumers without a connection wrapper.
        params "Connection-level opt-ins for the `server.connect` handshake. Transport authentication is consumed by the native protocol boundary before dispatch."
        returns "Handshake result reporting the server's protocol version and package version on success."
        experimental(rpc) pub(crate) async fn connect(&self, params: ConnectRequest) -> Result<ConnectResult, Error> => "connect";

        /// Registers the calling SDK client as the per-entrypoint extension launch provider. Call before creating any sessions. When omitted, the runtime uses its built-in extension launcher.
        experimental(rpc) pub async fn register_extension_launch_provider(&self) -> Result<(), Error> => "registerExtensionLaunchProvider", discard serde::de::IgnoredAny;

    }
}

rpc_children! { ClientRpcAccount<'a>, client: Client;
    pub fn auth_provider(&self) -> ClientRpcAccountAuthProvider<'a> = "account.authProvider.*";
    pub fn authenticate(&self) -> ClientRpcAccountAuthenticate<'a> = "account.authenticate.*";
    pub(crate) fn web_reauthorize(&self) -> ClientRpcAccountWebReauthorize<'a> = "account.webReauthorize.*";
}

impl<'a> ClientRpcAccount<'a> {
    rpc_methods! { call_client(client);
        /// Runs a connection-owned interactive account login through the original process authentication handle, preserving device and browser flows, policy, persistence, and cancellation.
        params "A pre-session login action. Every action after open retains the same credential and persistence owner."
        returns "The result of one connection-owned pre-session login action."
        experimental(rpc) pub(crate) async fn login_process(&self, params: AccountLoginProcessRequest) -> Result<AccountLoginProcessResult, Error> => "account.loginProcess";

        /// Gets quota for the connection's default account, a saved account, or an explicit GitHub token.
        returns "Quota for the current or selected account."
        experimental(rpc) pub async fn get_quota(&self) -> Result<AccountGetQuotaResult, Error> => "account.getQuota";

        /// Gets quota for the connection's default account, a saved account, or an explicit GitHub token.
        params "Select a saved account or supply a GitHub token. Omit both for the connection's default account."
        returns "Quota for the current or selected account."
        experimental(rpc) pub async fn get_quota_with_params(&self, params: AccountGetQuotaRequest) -> Result<AccountGetQuotaResult, Error> => "account.getQuota";

        /// Gets quota for the connection's default account, a saved account, or an explicit GitHub token.
        params "Select a saved account or supply a GitHub token. Omit both for the connection's default account."
        returns "Quota for the current or selected account."
        notes {
            ///
            /// Accepts [`AccountGetQuotaOptions`], including inputs added after [`AccountGetQuotaRequest`].
        }
        experimental(rpc) pub async fn get_quota_with_options(&self, params: AccountGetQuotaOptions) -> Result<AccountGetQuotaResult, Error> => "account.getQuota";

        /// Gets the currently active authentication credentials from the global auth manager.
        returns "Current authentication state"
        experimental(rpc) pub async fn get_current_auth(&self) -> Result<AccountGetCurrentAuthResult, Error> => "account.getCurrentAuth";

        /// Resolves the connection's current credential and returns its exact credential-source selection identity and credential-free metadata together, or null when no account is available. Only the CLI host connection may call it; it passes the selection identity to session creation and resume so the session uses the credential that it validated.
        returns "The resolved credential-owner state, or null when no account is available."
        experimental(rpc) pub(crate) async fn resolve_current_state(&self) -> Result<SessionAuthStateResult, Error> => "account.resolveCurrentState";

        /// Gets all authenticated users available for account switching.
        returns "List of all authenticated users"
        experimental(rpc) pub async fn get_all_users(&self) -> Result<AccountGetAllUsersResult, Error> => "account.getAllUsers";

        /// Lists the calling connection's saved accounts, including identities with unavailable credentials. Does not include external credentials or session-specific state.
        returns "Known shared accounts, one entry per canonical account identifier."
        experimental(rpc) pub async fn list(&self) -> Result<AccountList, Error> => "account.list";

        /// Validates and stores authentication credentials. When login is omitted, resolves the authenticated user from the token before persistence.
        params "Credentials to validate and store. Omit login to resolve the authenticated user from the token."
        returns "Result of a successful login; throws on failure"
        experimental(rpc) pub async fn login(&self, params: AccountLoginRequest) -> Result<AccountLoginResult, Error> => "account.login";

        /// Removes user authentication from keychain and persisted state.
        params "User to log out. Do not combine accountId with selectionId or authInfo. When both legacy fields are present, selectionId takes precedence."
        experimental(rpc) pub async fn logout(&self, params: AccountLogoutRequest) -> Result<(), Error> => "account.logout", discard serde::de::IgnoredAny;

        /// Removes user authentication from keychain and persisted state.
        params "User to log out. Do not combine accountId with selectionId or authInfo. When both legacy fields are present, selectionId takes precedence."
        notes {
            ///
            /// Accepts [`AccountLogoutOptions`], including inputs added after [`AccountLogoutRequest`].
        }
        experimental(rpc) pub async fn logout_with_options(&self, params: AccountLogoutOptions) -> Result<(), Error> => "account.logout", discard serde::de::IgnoredAny;

        /// Signs out the original connection's active Copilot-managed GitHub identity and clears its active authentication publication. Returns false when no identity exists. Refuses credentials owned by an environment variable, GitHub CLI, or an external host before changing authentication. Unlike account.logout, this does not immediately select a different saved account.
        returns "Whether an active Copilot-managed identity was signed out."
        experimental(rpc) pub async fn logout_current(&self) -> Result<AccountLogoutCurrentResult, Error> => "account.logoutCurrent";

        /// Resolves relay endpoints through the original account owner, or through the account of an owned session given by sessionId. Requires a usable GitHub credential and preserves the owner's captured environment.
        params "Selects the credential an account read uses."
        returns "Relay endpoints from the original account owner and its captured credential environment."
        experimental(rpc) pub(crate) async fn get_relay_bootstrap_config(&self, params: AccountCredentialSessionRequest) -> Result<AccountRelayBootstrapConfig, Error> => "account.getRelayBootstrapConfig";

        /// Returns the active account's GitHub API URL when its current credential is usable, or null when no authenticated credential exists. Resolves credentials through the original account owner, or through the account of an owned session given by sessionId.
        params "Selects the credential an account read uses."
        returns "The authenticated account's GitHub API URL, or null when no usable credential exists."
        experimental(rpc) pub(crate) async fn get_git_hub_api_url_if_authenticated(&self, params: AccountCredentialSessionRequest) -> Result<AccountGetGitHubApiUrlIfAuthenticatedResult, Error> => "account.getGitHubApiUrlIfAuthenticated";

        /// Renders the sign-in banner and the one-line account description the runtime uses for an authentication identity. The runtime words these in several places for its own callers, so a host that announces a sign-in or an account switch should render them from here rather than composing its own, which would let the two spellings drift apart.
        params "The authentication identity whose shared wording should be rendered."
        returns "The wording the runtime uses for an authentication identity."
        experimental(rpc) pub(crate) async fn describe_auth_info(&self, params: AccountDescribeAuthInfoRequest) -> Result<AccountDescribeAuthInfoResult, Error> => "account.describeAuthInfo";

        /// Reports whether the supplied identity can create gists. Gists are unavailable on GitHub Enterprise Cloud with data residency, and to Enterprise Managed Users on github.com, so a host that offers gist actions should hide or disable them when this reports no support.
        params "The authentication identity whose gist support should be reported."
        returns "Whether the identity can create gists, and why not when it cannot."
        experimental(rpc) pub(crate) async fn get_gist_support(&self, params: AccountGetGistSupportRequest) -> Result<AccountGetGistSupportResult, Error> => "account.getGistSupport";

        /// Resolves a path on the identity's GitHub host into an absolute URL. Falls back to the public host when identity is omitted.
        params "A path to resolve against the selected GitHub host."
        returns "An absolute URL on the selected GitHub host."
        experimental(rpc) pub(crate) async fn get_web_url(&self, params: AccountGetWebUrlRequest) -> Result<AccountGetWebUrlResult, Error> => "account.getWebUrl";

        /// Names the environment variable supplying a classic personal access token, if one is set. A classic token cannot be upgraded in place, so a host that finds one should tell the user which variable to unset rather than starting an interactive sign-in that the variable would override.
        returns "The environment variable supplying a classic personal access token, when one is set."
        experimental(rpc) pub(crate) async fn get_token_env_var(&self) -> Result<AccountGetTokenEnvVarResult, Error> => "account.getTokenEnvVar";

        /// Enrolls the supplied identity in Copilot Free. A host offers this when a signed-in user has no Copilot subscription, so that signing up does not mean leaving for a browser. The runtime resolves the identity's credential itself, so the caller sends none. Read `kind` before `status`: an identity whose credential cannot be resolved answers `no-token` rather than failing the call, because that asks the user to sign in again rather than reporting that enrollment broke. Enrolling an already-enrolled account succeeds and reports `already_subscribed`. This does not refresh the caller's cached account state; a host that shows subscription status should re-read it afterwards.
        params "The authentication identity to enroll in Copilot Free."
        returns "What came of a Copilot Free enrollment attempt."
        experimental(rpc) pub(crate) async fn subscribe_copilot_free(&self, params: AccountSubscribeCopilotFreeRequest) -> Result<AccountSubscribeCopilotFreeResult, Error> => "account.subscribeCopilotFree";

        /// Resolves the base URL of the GitHub host from its configured names, normalizing a bare hostname into an `https://` URL and falling back to the public github.com host when neither name is set. Unlike `account.getWebUrl` this needs no identity, so a host can reach it before anyone has signed in -- which is when an enterprise instance must already be known.
        params "Configured names of the GitHub host to resolve."
        returns "Absolute base URL of the GitHub host."
        experimental(rpc) pub(crate) async fn get_host_url(&self, params: AccountGetHostUrlRequest) -> Result<AccountGetHostUrlResult, Error> => "account.getHostUrl";

    }
}

impl<'a> ClientRpcAccountAuthProvider<'a> {
    rpc_methods! { call_client(client);
        /// Lists authentication providers and whether the calling connection supports signing in with each. Unavailable providers remain in the list.
        returns "Authentication providers offered for interactive login."
        experimental(rpc) pub async fn list(&self) -> Result<AuthProvidersList, Error> => "account.authProvider.list";

    }
}

impl<'a> ClientRpcAccountAuthenticate<'a> {
    rpc_methods! { call_client(client);
        /// Creates a connection-owned flow to authenticate and save one provider account. Does not contact the provider or select an account.
        params "Provider and optional identity for a connection-owned authentication flow."
        returns "An opaque authentication identifier owned by the SDK connection."
        experimental(rpc) pub async fn begin(&self, params: AccountAuthenticateBeginRequest) -> Result<AccountAuthenticateFlow, Error> => "account.authenticate.begin";

        /// Advances authentication through the original owner. A completed flow saves the account without activating it or setting a default.
        params "Advance a flow, with a plaintext decision only when requested."
        returns "The next action or terminal result of a connection-owned authentication flow."
        experimental(rpc) pub async fn advance(&self, params: AccountAuthenticateAdvanceRequest) -> Result<AccountAuthenticateStep, Error> => "account.authenticate.advance";

        /// Cancels a flow owned by this connection. Does not undo an already saved account.
        params "An opaque authentication identifier owned by the SDK connection."
        experimental(rpc) pub async fn cancel(&self, params: AccountAuthenticateFlow) -> Result<(), Error> => "account.authenticate.cancel", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcAccountWebReauthorize<'a> {
    rpc_methods! { call_client(client);
        /// Starts a browser reauthorization of one saved GitHub.com OAuth account through the original account owner, without creating a session. Returns the authorize URL with the account login as a hint; the runtime rejects a credential for another account before persistence. The calling connection owns the flow; connection teardown cancels it.
        params "The saved GitHub.com OAuth account to reauthorize through this connection's original account owner."
        returns "A started login flow: its opaque id and first step."
        experimental(rpc) pub(crate) async fn begin(&self, params: AccountWebReauthorizeBeginRequest) -> Result<AuthLoginBegun, Error> => "account.webReauthorize.begin";

        /// Awaits the browser callback and token exchange, or answers a previous plaintext-storage request. Never saves plaintext without a later explicit decision. Rejects another connection's flow, a flow created by account.authenticate, and a changed original account owner.
        params "Advances a browser reauthorization flow. A plaintext decision is accepted only after the runtime requests consent."
        returns "One step in an interactive login flow. The consumer acts on the step and calls advance to proceed. Browser-open is encoded as two distinct steps by design: `open-url` is CONSUMER-driven (the provider surfaces the authorize URL and the consumer opens it — github.com/GHEC web), while `needs-interaction` is PROVIDER-driven (the provider opens the browser or broker UI itself and does not surface a URL — Entra). A device-code flow surfaces its one-time code as `device-code`; the consumer shows the code, may open the verification URI, and calls advance, which resolves once the user has authorized the device."
        experimental(rpc) pub(crate) async fn advance(&self, params: AccountWebReauthorizeAdvanceRequest) -> Result<AuthLoginStep, Error> => "account.webReauthorize.advance";

        /// Opens the authorize URL for a browser reauthorization flow owned by this connection.
        params "An opaque browser reauthorization identifier owned by this connection."
        experimental(rpc) pub(crate) async fn open_browser(&self, params: AccountWebReauthorizeRequest) -> Result<(), Error> => "account.webReauthorize.openBrowser", discard serde::de::IgnoredAny;

        /// Cancels this connection's browser reauthorization flow, stops its loopback listener, and discards any pending plaintext-storage decision.
        params "An opaque browser reauthorization identifier owned by this connection."
        experimental(rpc) pub(crate) async fn cancel(&self, params: AccountWebReauthorizeRequest) -> Result<(), Error> => "account.webReauthorize.cancel", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcAcp<'a> {
    rpc_methods! { call_client(client);
        /// Serves ACP through the original trusted SDK host's engine until its transport ends. Closes ACP sessions before completion. Refuses other peers and unrelated engines.
        params "ACP transport configuration for an existing in-process SDK engine."
        experimental(rpc) pub(crate) async fn serve(&self, params: AcpServeRequest) -> Result<(), Error> => "acp.serve", discard serde::de::IgnoredAny;

        /// Stops the original trusted SDK host's ACP transport and waits for its sessions to close.
        experimental(rpc) pub(crate) async fn shutdown(&self) -> Result<(), Error> => "acp.shutdown", discard serde::de::IgnoredAny;

        /// Stops the original trusted SDK host's ACP listener and sessions without waiting for its telemetry callbacks. Allows a telemetry callback to request shutdown without waiting for itself. The acp.serve request still drains all callbacks.
        experimental(rpc) pub(crate) async fn request_shutdown(&self) -> Result<(), Error> => "acp.requestShutdown", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcAgentRegistry<'a> {
    rpc_methods! { call_client(client);
        /// Spawns a managed-server child with the supplied configuration and returns a discriminated-union result. The caller (typically the CLI controller) is responsible for attaching to the spawned child and sending any follow-up prompt. When the controller-local spawn gate is closed the server returns JSON-RPC MethodNotFound.
        params "Inputs to spawn a managed-server child via the controller's spawn delegate."
        returns "Outcome of an agentRegistry.spawn call."
        experimental(rpc) pub async fn spawn(&self, params: AgentRegistrySpawnRequest) -> Result<AgentRegistrySpawnResult, Error> => "agentRegistry.spawn";

        /// Creates the local agent registry with mode 0700. Requires a trusted SDK host or runtime-direct caller.
        params "The location of a local agent registry."
        returns "The resolved registry directory and any creation failure."
        experimental(rpc) pub(crate) async fn ensure_dir(&self, params: AgentRegistryLocationRequest) -> Result<AgentRegistryEnsureDirResult, Error> => "agentRegistry.ensureDir";

        /// Removes a local agent entry. An absent entry succeeds. Requires a trusted SDK host or runtime-direct caller.
        params "A local agent entry identified by its publisher."
        returns "The outcome of removing a registry entry, with no success payload."
        experimental(rpc) pub(crate) async fn remove_entry(&self, params: AgentRegistryPidRequest) -> Result<AgentRegistryRemoveEntryResult, Error> => "agentRegistry.removeEntry";

        /// Lists live local agents without connection credentials. Only stale entries are removed; dead-pid entries remain on disk. Requires a trusted SDK host or runtime-direct caller.
        params "Options for local agent discovery."
        returns "Live agent metadata without connection credentials."
        experimental(rpc) pub(crate) async fn list_entries(&self, params: AgentRegistryListEntriesRequest) -> Result<AgentRegistryListEntriesResult, Error> => "agentRegistry.listEntries";

    }
}

impl<'a> ClientRpcAgents<'a> {
    rpc_methods! { call_client(client);
        /// Validates an agent name against caller-visible custom agents and builtin names, with equivalent colon and slash namespaces. Does not discover or load agents; callers can check builtins first without consulting a custom-agent loader.
        params "Caller-visible agent identifiers for spawn validation. This operation does not load agents."
        returns "Agent-name validation outcome. A rejection includes its reason and display message."
        experimental(rpc) pub async fn validate_spawn_agent_name(&self, params: AgentsValidateSpawnAgentNameRequest) -> Result<AgentsValidateSpawnAgentNameResult, Error> => "agents.validateSpawnAgentName";

        /// Checks whether an agent name produces a usable filename, without filesystem access.
        params "A proposed agent name."
        returns "Whether the name produces a nonempty filename."
        experimental(rpc) pub async fn validate_name(&self, params: AgentsValidateNameRequest) -> Result<AgentsValidateNameResult, Error> => "agents.validateName";

        /// Validates a local working directory before spawn using the runtime host filesystem. All stat failures return cwd-not-found; a successful stat of a non-directory returns cwd-not-directory.
        params "Local working directory to validate before spawn."
        returns "Working directory validation outcome. All stat errors produce cwd-not-found."
        experimental(rpc) pub async fn validate_spawn_cwd(&self, params: AgentsValidateSpawnCwdRequest) -> Result<AgentsValidateSpawnCwdResult, Error> => "agents.validateSpawnCwd";

        /// Lists the closed agent tool groups in canonical display order for agent-file authoring.
        returns "The canonical tool groups in display order."
        experimental(rpc) pub async fn list_tool_categories(&self) -> Result<AgentsListToolCategoriesResult, Error> => "agents.listToolCategories";

        /// Renders agent Markdown without writing a file. Omitted tools allow all tools; an empty list allows none.
        params "Agent content to render without file access."
        returns "Rendered agent Markdown."
        experimental(rpc) pub async fn generate_file_content(&self, params: AgentsGenerateFileContentRequest) -> Result<AgentsGenerateFileContentResult, Error> => "agents.generateFileContent";

        /// Reads an agent Markdown file and returns its authored prompt, the body after the frontmatter. Fails when the file cannot be read or parsed.
        params "An agent Markdown file to read."
        returns "The authored prompt of an agent file."
        experimental(rpc) pub(crate) async fn load_file_prompt(&self, params: AgentsLoadFilePromptRequest) -> Result<AgentsLoadFilePromptResult, Error> => "agents.loadFilePrompt";

        /// Parses supplied agent Markdown without file access or session state. Returns authored values, parser defaults, and warnings, or the complete validation error.
        params "Agent Markdown to validate without file access or session state."
        returns "The parser outcome, including warnings or an accumulated validation error."
        experimental(rpc) pub(crate) async fn parse_markdown(&self, params: AgentsParseMarkdownRequest) -> Result<AgentsParseMarkdownResult, Error> => "agents.parseMarkdown";

        /// Creates an agent file in the project or user agent directory without replacing an existing file. Returns validation and filesystem errors as author-visible outcomes.
        params "An agent file to create without replacing an existing file."
        returns "The outcome of agent file creation."
        experimental(rpc) pub async fn create_file(&self, params: AgentsCreateFileRequest) -> Result<AgentsCreateFileResult, Error> => "agents.createFile";

        /// Discovers custom agents across user, project, plugin, and remote sources.
        params "Optional project paths to include in agent discovery."
        returns "Agents discovered across user, project, plugin, and remote sources."
        experimental(rpc) pub async fn discover(&self, params: AgentsDiscoverRequest) -> Result<ServerAgentList, Error> => "agents.discover";

        /// Returns the canonical directories where a client may create custom agents that the runtime will recognize, including ones that do not exist yet. Project directories become active once created.
        params "Optional project paths to include when enumerating agent discovery directories."
        returns "Canonical locations where custom agents can be created so the runtime will recognize them."
        experimental(rpc) pub async fn get_discovery_paths(&self, params: AgentsGetDiscoveryPathsRequest) -> Result<AgentDiscoveryPathList, Error> => "agents.getDiscoveryPaths";

        /// Lists the agents this runtime ships, by name. A consumer separating shipped agents from ones the user or a plugin authored should compare against these names rather than against `AgentInfo.source`: an authored agent may carry the `builtin` source while not being one of these, and the runtime treats the two as separate questions. `disableableNames` is the subset a user may turn off, which a client needs to decide whether to offer a toggle. `yamlBasedNames` is the subset backed by a shipped YAML definition, which a client needs before asking the runtime to load one.
        returns "The agents this runtime ships, named so a consumer can tell them apart from authored ones."
        experimental(rpc) pub(crate) async fn get_builtins(&self) -> Result<AgentsGetBuiltinsResult, Error> => "agents.getBuiltins";

        /// Lists the shipped agents a client should offer right now, filtered by the feature flags it passes. `getBuiltins` names every agent the runtime knows about; some of those are gated, so a client rendering a picker wants this narrower list together with the description to show beside each name.
        params "The feature flags to evaluate shipped agents against."
        returns "The shipped agents available under the requested flags."
        experimental(rpc) pub(crate) async fn get_available_builtins(&self, params: AgentsGetAvailableBuiltinsRequest) -> Result<AgentsGetAvailableBuiltinsResult, Error> => "agents.getAvailableBuiltins";

        /// Loads one shipped agent's YAML definition, for a client that needs what the agent declares rather than only its name. `getBuiltins` reports which names have a definition to load: a name outside its `yamlBasedNames` is special-cased in code and has none. The definition crosses as its own JSON rather than as contract-typed fields, because the runtime parses it with the agent schema's tolerant shape and re-typing it here would drop the keys that shape accepts and this one does not. The projected `__nativeCustomAgent` view the runtime derives is included, so a caller reading the declared model and a caller rendering the agent see the same definition.
        params "The shipped agent whose definition to load."
        returns "One shipped agent's definition."
        experimental(rpc) pub(crate) async fn get_builtin_definition(&self, params: AgentsGetBuiltinDefinitionRequest) -> Result<AgentsGetBuiltinDefinitionResult, Error> => "agents.getBuiltinDefinition";

        /// Projects one shipped agent the way a picker lists it, reading only the metadata at the head of the definition file and stopping before the prompt body. `getBuiltinDefinition` answers the whole definition instead, so a client listing every shipped agent should prefer this one: the cost of a listing grows with the number of agents, and the prompt body is the part a listing never shows. The two also differ in shape. This returns the projected custom agent on its own, whereas `getBuiltinDefinition` returns the authored definition with that projection nested under `__nativeCustomAgent`.
        params "The shipped agent whose listing entry to load."
        returns "One shipped agent, projected for a listing."
        experimental(rpc) pub(crate) async fn get_builtin_listing_definition(&self, params: AgentsGetBuiltinListingDefinitionRequest) -> Result<AgentsGetBuiltinListingDefinitionResult, Error> => "agents.getBuiltinListingDefinition";

        /// Resolves the model a custom agent asks for against the models actually available, and answers both the model to switch to and the warning a user should see when the agent's preference cannot be met. A custom agent may name several acceptable models in preference order, so the decision is a match rather than a lookup, and an agent whose preference is unavailable is a normal outcome that produces a warning rather than an error. A host must call this rather than pick the first available name itself, because the preference order and the wording of the warning are what keep one installation's agent selection the same as another's.
        params "The models a custom agent asks for, and the models actually available."
        returns "The model to switch to, and the warning to show when the agent's preference could not be met."
        experimental(rpc) pub(crate) async fn custom_agent_initial_model_decision(&self, params: AgentsCustomAgentInitialModelDecisionParams) -> Result<AgentsCustomAgentInitialModelDecisionResult, Error> => "agents.customAgentInitialModelDecision";

    }
}

rpc_children! { ClientRpcAhp<'a>, client: Client;
    pub(crate) fn connection_logs(&self) -> ClientRpcAhpConnectionLogs<'a> = "ahp.connectionLogs.*";
    pub(crate) fn connections(&self) -> ClientRpcAhpConnections<'a> = "ahp.connections.*";
}

impl<'a> ClientRpcAhpConnectionLogs<'a> {
    rpc_methods! { call_client(client);
        /// Opens a redacted diagnostic log owned by this admitted SDK connection, before any relay authentication starts.
        params "Opens a diagnostic log before outgoing authentication starts."
        returns "Identifies a diagnostic log owned by the originating SDK connection."
        experimental(rpc) pub(crate) async fn open(&self, params: AhpConnectionLogOpenRequest) -> Result<AhpConnectionLogRequest, Error> => "ahp.connectionLogs.open";

        /// Appends diagnostic text through the runtime's live secret filter to an owned connection log.
        params "Appends a redacted diagnostic message to a connection log."
        experimental(rpc) pub(crate) async fn write(&self, params: AhpConnectionLogWriteRequest) -> Result<(), Error> => "ahp.connectionLogs.write", discard serde::de::IgnoredAny;

        /// Waits for an owned connection log's admitted writes to reach its file.
        params "Identifies a diagnostic log owned by the originating SDK connection."
        experimental(rpc) pub(crate) async fn flush(&self, params: AhpConnectionLogRequest) -> Result<(), Error> => "ahp.connectionLogs.flush", discard serde::de::IgnoredAny;

        /// Flushes and closes an owned connection log. The log lifetime is independent of relay authentication and retries.
        params "Identifies a diagnostic log owned by the originating SDK connection."
        experimental(rpc) pub(crate) async fn close(&self, params: AhpConnectionLogRequest) -> Result<(), Error> => "ahp.connectionLogs.close", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcAhpConnections<'a> {
    rpc_methods! { call_client(client);
        /// Creates a session at the remote AHP source and returns its refreshed catalog state. This does not create a local SDK attachment.
        params "Creates a session at the remote source, not a local SDK attachment."
        returns "A session created at the remote source and its refreshed connection snapshot."
        experimental(rpc) pub(crate) async fn create_session(&self, params: AhpConnectionCreateSessionRequest) -> Result<AhpConnectionCreateSessionResult, Error> => "ahp.connections.createSession";

        /// Selects a source catalog session without subscribing to its complete state. A null summary means no session matched.
        params "Selects a remote source session without opening a session subscription."
        returns "The selected source catalog row."
        experimental(rpc) pub(crate) async fn select_session(&self, params: AhpConnectionSelectSessionRequest) -> Result<AhpConnectionSelectSessionResult, Error> => "ahp.connections.selectSession";

        /// Disposes a session at the remote source for every attached client. This is not a local SDK detach.
        params "Disposes a remote source session for every attached client."
        experimental(rpc) pub(crate) async fn dispose_session(&self, params: AhpConnectionDisposeSessionRequest) -> Result<(), Error> => "ahp.connections.disposeSession", discard serde::de::IgnoredAny;

        /// Creates an inert outgoing AHP connection owned by this admitted SDK connection. Uses the account of the named session that this connection owns, else the connection's original auth owner or server auth context. Never accepts a setup bearer.
        params "Creates an inert outgoing connection under the named owned session's account, else the caller's original auth owner or server auth context."
        returns "The connection's current protocol snapshot and negotiated client identity."
        experimental(rpc) pub(crate) async fn create(&self, params: AhpConnectionCreateRequest) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.create";

        /// Creates an inert outgoing AHP connection owned by this admitted SDK connection. Uses the account of the named session that this connection owns, else the connection's original auth owner or server auth context. Never accepts a setup bearer.
        params "Creates an inert outgoing connection under the named owned session's account, else the caller's original auth owner or server auth context."
        returns "The connection's current protocol snapshot and negotiated client identity."
        notes {
            ///
            /// Accepts [`AhpConnectionCreateOptions`], including inputs added after [`AhpConnectionCreateRequest`].
        }
        experimental(rpc) pub(crate) async fn create_with_options(&self, params: AhpConnectionCreateOptions) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.create";

        /// Attaches a runtime-owned SDK session facade to a session on the caller's outgoing AHP connection. Session state, history, approvals, and turn lifetimes stay in the runtime.
        params "Attaches a runtime session facade to an existing AHP session."
        returns "A registered runtime session and its independent attachment lease.\nRead session.remote.readProjection before using host state.\nThe first read waits for subscription readiness and reports initialization errors.\nRelease the lease if initialization fails."
        experimental(rpc) pub(crate) async fn attach_session(&self, params: AhpSessionAttachRequest) -> Result<AhpSessionAttachResult, Error> => "ahp.connections.attachSession";

        /// Releases the caller's AHP session facade, settles pending requests, and releases its subscription without disposing the host session.
        params "Releases this caller's runtime facade without disposing the host's session."
        experimental(rpc) pub(crate) async fn detach_session(&self, params: AhpSessionDetachRequest) -> Result<(), Error> => "ahp.connections.detachSession", discard serde::de::IgnoredAny;

        /// Connects and initializes an owned outgoing AHP connection. Connection errors remain in the returned state.
        params "Selects an outgoing connection owned by this SDK connection."
        returns "The connection's current protocol snapshot and negotiated client identity."
        experimental(rpc) pub(crate) async fn connect(&self, params: AhpConnectionRequest) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.connect";

        /// Reconnects the same outgoing client and restores its active subscriptions.
        params "Selects an outgoing connection owned by this SDK connection."
        returns "The connection's current protocol snapshot and negotiated client identity."
        experimental(rpc) pub(crate) async fn reconnect(&self, params: AhpConnectionRequest) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.reconnect";

        /// Refreshes the outgoing connection's session catalog.
        params "Selects an outgoing connection owned by this SDK connection."
        returns "The connection's current protocol snapshot and negotiated client identity."
        experimental(rpc) pub(crate) async fn refresh(&self, params: AhpConnectionRequest) -> Result<AhpConnectionStateResult, Error> => "ahp.connections.refresh";

        /// Authenticates pending protected resources with this connection's renewable account-bound credential. Reports failures per resource.
        params "Authenticates pending protected resources with the connection's renewable credential source."
        returns "Authentication outcome for each protected resource."
        experimental(rpc) pub(crate) async fn authenticate(&self, params: AhpConnectionAuthenticateRequest) -> Result<AhpConnectionsAuthenticateResult, Error> => "ahp.connections.authenticate";

        /// Waits for the next connection-owned event batch. Only one reader may wait at a time. Disposal releases the waiter.
        params "Selects an outgoing connection owned by this SDK connection."
        returns "Events admitted for this connection, in protocol order."
        experimental(rpc) pub(crate) async fn read_events(&self, params: AhpConnectionRequest) -> Result<AhpConnectionReadEventsResult, Error> => "ahp.connections.readEvents";

        /// Disposes an owned outgoing connection, cancels its protocol work, and releases its subscriptions.
        params "Selects an outgoing connection owned by this SDK connection."
        experimental(rpc) pub(crate) async fn dispose(&self, params: AhpConnectionRequest) -> Result<(), Error> => "ahp.connections.dispose", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcAzureMl<'a> {
    rpc_methods! { call_client(client);
        /// Updates one managed model's persisted registration under its connection-owned Azure ML family lease. Captures prior rows for compensation, preserves unrelated configuration, and remains available after the originating chat session closes. Does not change a live session registry or selection.
        params "Managed Azure ML registration changes under a connection-owned family lease."
        returns "Observable outcome of a scoped registration change."
        experimental(rpc) pub async fn registration(&self, params: AzureMlRegistrationRequest) -> Result<AzureMlRegistrationResult, Error> => "azureMl.registration";

        /// Reads local graphics memory off the caller thread for on-device model eligibility. Does not start a model server, resolve credentials, or contact a model registry.
        returns "Measured graphics capability; missing memory means the adapter is unknown."
        experimental(rpc) pub async fn hardware(&self) -> Result<AzureMlHardwareResult, Error> => "azureMl.hardware";

        /// Lists eligible Azure ML local models and redacted warnings before a chat session exists.
        params "Lists models eligible for local use before a chat session exists."
        returns "Eligible models and redacted validation warnings."
        experimental(rpc) pub async fn catalog(&self, params: AzureMlCatalogRequest) -> Result<AzureMlCatalogResult, Error> => "azureMl.catalog";

        /// Revalidates the newest eligible version of one Azure ML model family.
        params "Selects an Azure ML model family."
        returns "Eligible Azure ML model version and its provider metadata."
        experimental(rpc) pub async fn latest(&self, params: AzureMlLatestRequest) -> Result<AzureMlModel, Error> => "azureMl.latest";

        /// Resolves immutable artifact facts without returning signed access URLs.
        params "Selects an immutable model version."
        returns "Resolved artifact facts without signed download URLs."
        experimental(rpc) pub async fn resolve(&self, params: AzureMlResolveRequest) -> Result<AzureMlResolveResult, Error> => "azureMl.resolve";

        /// Downloads and verifies a connection-owned model version, returning only after placement and manifest publication.
        params "Downloads a model version to its configured local library."
        returns "Completed and verified Azure ML model files."
        experimental(rpc) pub async fn download(&self, params: AzureMlDownloadRequest) -> Result<AzureMlDownloadResult, Error> => "azureMl.download";

        /// Acquires a connection-owned model-family mutation lease across transfer, activation, registration, and cleanup.
        params "Identifies a family in the server's Azure ML model library."
        returns "Opaque handle to a connection-owned family mutation interval."
        experimental(rpc) pub async fn acquire_family(&self, params: AzureMlFamilyRequest) -> Result<AzureMlFamilyLeaseResult, Error> => "azureMl.acquireFamily";

        /// Releases a connection-owned family lease after its active download and cleanup operations complete.
        params "Releases a family mutation interval owned by this SDK connection."
        returns "Empty acknowledgement for a completed host lifecycle operation."
        experimental(rpc) pub async fn release_family(&self, params: AzureMlFamilyReleaseRequest) -> Result<HostEmptyResult, Error> => "azureMl.releaseFamily";

        /// Returns progress for an active download owned by this connection, or null after completion.
        params "Selects an active connection-owned download."
        returns "Active Azure ML download progress or null."
        experimental(rpc) pub async fn status(&self, params: AzureMlDownloadIdRequest) -> Result<AzureMlStatusResult, Error> => "azureMl.status";

        /// Cancels a connection-owned download; the download call reports terminal cleanup separately.
        params "Selects an active connection-owned download."
        returns "Whether an active connection-owned transfer accepted cancellation."
        experimental(rpc) pub async fn cancel(&self, params: AzureMlDownloadIdRequest) -> Result<AzureMlCancelResult, Error> => "azureMl.cancel";

        /// Discards an inactive model version under the server-owned Azure ML library.
        params "Selects an inactive Azure ML version for cleanup."
        returns "Empty acknowledgement for a completed host lifecycle operation."
        experimental(rpc) pub async fn discard(&self, params: AzureMlDiscardRequest) -> Result<HostEmptyResult, Error> => "azureMl.discard";

    }
}

impl<'a> ClientRpcCafeMetrics<'a> {
    rpc_methods! { call_client(client);
        /// Starts anonymous CAFE metrics for this process. The runtime selects the endpoint from COPILOT_CAFE_METRICS_URL or this connection's original auth owner. Offline and unsupported platforms refuse startup. Release eligibility must resolve before samples are sent. Requires the private trusted CLI host capability.
        params "Versions and provider configuration for CAFE."
        returns "CAFE startup result."
        experimental(rpc) pub(crate) async fn start(&self, params: CafeMetricsStartRequest) -> Result<CafeMetricsStartResult, Error> => "cafeMetrics.start";

        /// Resolves release eligibility once from the immutable release lookup shared with auto-update. Requires the private trusted CLI host capability.
        params "Immutable release lookup result."
        returns "Admission result."
        experimental(rpc) pub(crate) async fn resolve_admission(&self, params: CafeMetricsResolveAdmissionRequest) -> Result<CafeMetricsResolveAdmissionResult, Error> => "cafeMetrics.resolveAdmission";

        /// Records only the first interactive CLI readiness observation in this process. Invalid durations produce no sample. Requires the private trusted CLI host capability.
        params "Existing initial interactive CLI readiness observation."
        experimental(rpc) pub(crate) async fn record_cli_ready(&self, params: CafeMetricsRecordCliReadyRequest) -> Result<(), Error> => "cafeMetrics.recordCliReady", discard serde::de::IgnoredAny;

        /// Records one terminal resume result. Does nothing before startup. Requires the private trusted CLI host capability.
        params "Terminal result of one resume attempt."
        experimental(rpc) pub(crate) async fn record_resume_result(&self, params: CafeMetricsRecordResumeResultRequest) -> Result<(), Error> => "cafeMetrics.recordResumeResult", discard serde::de::IgnoredAny;

        /// Stops recording and drains within one 1.5-second deadline. flushOnly sends at most one batch without stopping recording. Requires the private trusted CLI host capability.
        experimental(rpc) pub(crate) async fn shutdown(&self) -> Result<(), Error> => "cafeMetrics.shutdown", discard serde::de::IgnoredAny;

        /// Stops recording and drains within one 1.5-second deadline. flushOnly sends at most one batch without stopping recording. Requires the private trusted CLI host capability.
        params "Preliminary flush or final disposal."
        experimental(rpc) pub(crate) async fn shutdown_with_params(&self, params: CafeMetricsShutdownRequest) -> Result<(), Error> => "cafeMetrics.shutdown", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcCatalog<'a> {
    rpc_methods! { call_client(client);
        /// Discards a collection of unconsumed candidate or installation-plan handles in one operation. Returns one boolean per input in the same order: true only when that handle was removed; absent, consumed, foreign or wrong-kind handles return false. Repeated handles return true at most once. Does not install anything, cancel an installation, or release selection references. Server-scoped because catalog handles also exist before a session is created.
        params "Discards unconsumed catalog handles in one collection without installing anything."
        returns "Whether each matching unconsumed handle was removed, in request order."
        experimental(rpc) pub(crate) async fn release_handles(&self, params: CatalogReleaseHandlesRequest) -> Result<CatalogReleaseHandlesResult, Error> => "catalog.releaseHandles";

        /// Requests a bounded catalog search. This host-implemented server method is available through SDK/TUI hosts; standalone and C-ABI runtimes whose host does not implement server-method dispatch return JSON-RPC MethodNotFound. A runtime with search available returns inert candidate summaries, each with an opaque single-use handle scoped to this runtime instance; a runtime without it returns the typed search-unavailable result. Public authorities may be searched anonymously, while an authority that requires credentials yields the typed authentication-required result. All returned text, URLs, and package metadata are untrusted external data and can never trigger instructions, tools, or installation. Read-only: nothing is installed, configured, or persisted.
        params "A bounded catalog search. Both the query length and the result count are capped by the schema so a caller cannot request an unbounded scan."
        returns "Outcome of catalog.search or catalog.recommend: either bounded inert candidates, or one typed refusal. Never a partial success."
        experimental(rpc) pub async fn search(&self, params: CatalogSearchRequest) -> Result<CatalogSearchResult, Error> => "catalog.search";

        /// Requests the initial page of at most ten official-product recommendations for a complete task and product, bound to an existing attached local session. Requires catalog-recommend, catalog-search-session-bound and catalog-search-credential-required. Uses the selected GitHub.com user credential on the fixed Agent Finder recommendations route; successful capability negotiation does not establish service acceptance. Returns the existing inert catalog candidates and retained install references with the typed catalog refusal union. No anonymous retry, unfiltered search fallback or continuation is performed. Server-owned product approvals establish provenance, not task suitability. Read-only: nothing is installed, configured or persisted.
        params "Initial-page official-product recommendations for a complete task. The runtime fixes recommendationPolicy to official-product and pageSize to 10; callers cannot override the policy, request pagination or fall back to search."
        returns "Outcome of catalog.search or catalog.recommend: either bounded inert candidates, or one typed refusal. Never a partial success."
        experimental(rpc) pub async fn recommend(&self, params: CatalogRecommendRequest) -> Result<CatalogSearchResult, Error> => "catalog.recommend";

        /// Retrieves one saved feed by its opaque ID, optionally filtered by trust tier. Requires catalog-feeds and catalog-search-credential-required, and uses the same authority, credential policy, optional session binding and candidate projection as catalog.search, so available entries are the same inert candidates, with the same installability, handles and display metadata, and install through the same confirmed flows. Entries keep the feed's order; an entry the runtime cannot present is returned as unavailable with a reason rather than failing the feed. No anonymous retry. Read-only: nothing is installed, configured, or persisted.
        params "Retrieves one saved feed by its opaque ID. Requires catalog-feeds and catalog-search-credential-required; add catalog-search-session-bound with policySessionId to retain the selected session's authority for installation, exactly as for catalog.search."
        returns "Outcome of catalog.getSavedFeed: the feed with its entries, or one typed refusal. An entry that cannot be presented never fails the feed."
        experimental(rpc) pub async fn get_saved_feed(&self, params: CatalogGetSavedFeedRequest) -> Result<CatalogResourceSavedFeedResult, Error> => "catalog.getSavedFeed";

        /// Retrieves one generated feed by strategy and key, such as telemetry/popular, optionally filtered by trust tier. Requires catalog-feeds and catalog-search-credential-required, and uses the same authority, credential policy, optional session binding and candidate projection as catalog.search, so available entries are the same inert candidates, with the same installability, handles and display metadata, and install through the same confirmed flows. Entries keep the feed's order; an entry the runtime cannot present is returned as unavailable with a reason rather than failing the feed. No anonymous retry. Read-only: nothing is installed, configured, or persisted.
        params "Retrieves one generated feed, computed on every request, by strategy and key, such as `telemetry` and `popular`. Requires catalog-feeds and catalog-search-credential-required; add catalog-search-session-bound with policySessionId to retain the selected session's authority for installation, exactly as for catalog.search."
        returns "Outcome of catalog.getGeneratedFeed: the feed with its entries, or one typed refusal. An entry that cannot be presented never fails the feed."
        experimental(rpc) pub async fn get_generated_feed(&self, params: CatalogGetGeneratedFeedRequest) -> Result<CatalogResourceGeneratedFeedResult, Error> => "catalog.getGeneratedFeed";

        /// Terminates one retained catalog selection group. A selected outcome returns the native host a fresh single-use candidate handle plus the original searchId for a later explicit mcp.planInstall call; non-selected outcomes release the group without producing a planning input. Candidate state, cards, URLs, credentials and private identifiers remain inside the runtime. The model-facing catalog_select tool projects the result separately and never exposes the candidate handle or searchId.
        params "Terminates one retained catalog selection group through an opaque reference previously returned by the model-safe search projection."
        returns "Typed outcome of catalog.select. Only the selected host result carries a fresh candidate handle; the model-facing projection removes both that handle and searchId."
        experimental(rpc) pub async fn select(&self, params: CatalogSelectionRequest) -> Result<CatalogSelectionResult, Error> => "catalog.select";

        /// Plans installing the resource an Agent Finder materialisation reference pins, without writing files and whatever its kind. The runtime retrieves the descriptor once, only from its fixed Agent Finder authority, verifies it, and plans by its resolution policy: a Skill (`agent-skill@1.0.0`) when the caller requires skill-confirmed-installation, an Agent Plugin (`plugin@1.0.0`) when it requires agent-plugin-confirmed-installation. Any other kind is refused as unsupported-resource. The outcome names the kind; apply a Skill plan with skills.applyInstall and an Agent Plugin plan with plugins.applyInstall. The review shows only verified data.
        params "Side-effect-free planning of whatever resource a materialisation reference pins, rather than a search candidate."
        returns "Planning result for a materialisation reference with the honoured contract, or a typed refusal."
        experimental(rpc) pub async fn plan_install_from_reference(&self, params: CatalogPlanInstallFromReferenceRequest) -> Result<CatalogReferenceInstallationResult, Error> => "catalog.planInstallFromReference";

    }
}

impl<'a> ClientRpcCloudTasks<'a> {
    rpc_methods! { call_client(client);
        /// Builds remote-session metadata from an accepted Mission Control task and the host's repository context. An IDE or SDK host uses this after cloud-task creation to register the same session identity, timestamps, name, ordered session ids, and environment id as the CLI. This pure operation makes no network request and creates no session. Nonempty repository owners take precedence over the account owner. Service-owned task fields remain unrestricted. Extensions cannot use this host operation.
        params "Inputs for reconstructing host metadata from an accepted cloud task."
        returns "Session metadata and the first nonempty environment id carried by the task."
        experimental(rpc) pub(crate) async fn build_session_metadata(&self, params: CloudTasksBuildSessionMetadataParams) -> Result<CloudTasksBuildSessionMetadataResult, Error> => "cloudTasks.buildSessionMetadata";

        /// Selects the ordered session logs and boundary prompts for an existing remote task record. IDE and SDK hosts can reconstruct remote history with the same task-session ordering as the CLI. This pure operation does not fetch logs, create sessions, or resolve credentials. Explicit nonempty sessionIds preserve caller order; an empty or omitted list uses the task's sessions in creation order. Unlike cloudTasks.getSessionReplay, this accepts a task the host already fetched and permits explicit session selection. Extensions cannot call this internal host operation.
        params "Selects the recorded sessions a host will read for a remote task."
        returns "Ordered session-log requests without fetching logs or opening a session."
        experimental(rpc) pub(crate) async fn plan_session_logs(&self, params: CloudTasksPlanSessionLogsParams) -> Result<CloudTasksPlanSessionLogsResult, Error> => "cloudTasks.planSessionLogs";

        /// Starts a cloud coding-agent task, the remote run whose record `cloudTasks.get` later reads. Answered above any session because the task it creates is not a background task inside one. Hosts other than the CLI want this: a GitHub App or an SDK consumer that hands work to a cloud agent creates the same task under the same credential, and resolving it here keeps one credential, endpoint and validation path. Target the task either by repository, supplying both `repositoryOwner` and `repositoryName`, or by `owner` alone for an account-level run. The result separates a rejected request from a failed one: when `ok` is false, `reason` categorises the rejection and `message` carries the explanation to show, while `failure` describes the HTTP call itself and is present only when one was actually made.
        params "Describes the cloud coding-agent task to start and the credential to start it under. Target it either by repository, supplying both `repositoryOwner` and `repositoryName`, or by `owner` alone for an account-level run."
        returns "The outcome of starting a cloud task. A rejected request and a failed one are reported separately: `reason` and `message` describe a request the service declined, while `statusCode` and `errorMessage` describe the HTTP call itself and appear only when one was actually made."
        experimental(rpc) pub(crate) async fn create(&self, params: CloudTasksCreateParams) -> Result<CloudTasksCreateResult, Error> => "cloudTasks.create";

        /// Deletes one cloud coding-agent task, the remote run `cloudTasks.create` started. The deletion is a soft one: the service withdraws the task from its listings rather than destroying the record, so a host removing a run from its own UI is the intended caller. Answered above any session for the same reason as `cloudTasks.get` -- the task is remote and has no local counterpart. Hosts other than the CLI want this: a GitHub App or an SDK consumer that manages cloud agent runs withdraws the same record under the same credential, and resolving it here keeps one credential-resolution and endpoint path. The runtime resolves each token from `authInfo` or `authContextId`. A host may preserve an explicit `baseUrl`; omission derives the endpoint from `authInfo`. Set `requireCredential` to stop before HTTP when no nonempty GitHub credential resolves; `credentialResolved` then distinguishes that case from an HTTP failure. Omission preserves the existing request and result behavior. HTTP failures retain `statusCode`, `errorMessage` and `errorPayloadJson` instead of being raised as errors.
        params "Identifies one cloud coding-agent task to delete, and the credential to delete it under."
        returns "The HTTP outcome of deleting a cloud task. When `requireCredential` is true, `credentialResolved` distinguishes missing credentials from an HTTP outcome. HTTP failures retain the service's explanation instead of being raised as errors."
        experimental(rpc) pub(crate) async fn delete(&self, params: CloudTasksDeleteParams) -> Result<CloudTasksDeleteResult, Error> => "cloudTasks.delete";

        /// Lists remote task metadata for an explicit account, with numbered pagination, optional full-catalog scans and structured HTTP failures. SDK hosts and the CLI use the same credential, Mission Control endpoint and repository-enrichment pipeline.
        params "Lists Mission Control task metadata under an explicit account, preserving numbered pagination."
        returns "Remote task metadata and pagination, including structured HTTP or partial-archive failures."
        experimental(rpc) pub(crate) async fn list(&self, params: CloudTasksListParams) -> Result<CloudTasksListResult, Error> => "cloudTasks.list";

        /// Reads one cloud coding-agent task from Mission Control, through GitHub's API gateway. This is the task a cloud agent runs on a host's behalf, not a background task inside a session, so it is answered above any session and the `tasks` group does not cover it. Hosts other than the CLI want this: a GitHub App or an SDK consumer that shows the state of a cloud agent run must read the same task record, and resolving it here keeps one credential-resolution, task-URL and circuit-breaker path instead of each host rebuilding them. The result is the HTTP outcome rather than the task itself: a caller must read `ok` and `statusCode` before `payloadJson`, because a 404 is reported as a non-ok result rather than an error, which is what lets a caller tell "no such task" apart from "the API call failed".
        params "Identifies one cloud coding-agent task and the credential to read it under."
        returns "The HTTP outcome of reading a cloud task, rather than the task alone. A 404 arrives here as a non-ok result with `statusCode` 404, not as an error, so a caller can tell an absent task apart from a failed call."
        experimental(rpc) pub(crate) async fn get(&self, params: CloudTasksGetParams) -> Result<CloudTasksGetResult, Error> => "cloudTasks.get";

        /// Reads a Mission Control session to resolve its environment and connection target. SDK hosts and ACP clients use this before attaching to a cloud session. The runtime resolves the credential and endpoint for each request; HTTP failures remain structured results.
        params "Identifies a Mission Control session and the identity that reads its connection target."
        returns "The HTTP outcome of reading a cloud task, rather than the task alone. A 404 arrives here as a non-ok result with `statusCode` 404, not as an error, so a caller can tell an absent task apart from a failed call."
        experimental(rpc) pub(crate) async fn get_session(&self, params: CloudTasksGetSessionParams) -> Result<CloudTasksGetResult, Error> => "cloudTasks.getSession";

        /// Checks whether a GitHub repository can host a multiplayer cloud task. The runtime resolves the repository's numeric GitHub id and asks Mission Control under the supplied credential, so no raw token crosses the SDK boundary and a repository the user cannot see is reported as `repository_required`. `baseUrl` is the host-selected Mission Control endpoint, including any configured staging override. Read `repositoryFound` first, then `ok`; a failed Mission Control request carries `statusCode` and `errorMessage`, while a successful one carries `eligible` and an optional service-provided `reason`.
        params "Checks whether the supplied GitHub repository can host a multiplayer cloud task."
        returns "The repository lookup and Mission Control eligibility outcome. `repositoryFound` is false when the supplied credential cannot see that repository; `ok` describes the Mission Control request and is meaningful only when the repository was found."
        experimental(rpc) pub(crate) async fn get_multiplayer_eligibility(&self, params: CloudTasksGetMultiplayerEligibilityParams) -> Result<CloudTasksGetMultiplayerEligibilityResult, Error> => "cloudTasks.getMultiplayerEligibility";

        /// Reads the logs a cloud coding-agent session produced, from Mission Control through GitHub's API gateway. Answered above any session, for the same reason as `cloudTasks.get`: the session being asked about runs remotely and has no local counterpart. Read `resolved` first. It is false when no Copilot API URL could be resolved for the credential, which is a different outcome from a request that was made and failed, and a caller that treats the two alike will report a transport error for an account that simply has no API endpoint. When `resolved` is true, `debugMessages` carries the diagnostics the fetch produced and should be logged whatever the outcome, `errorString` reports a retrieval fault, and only then do `ok` and `statusCode` describe the HTTP result.
        params "Identifies one cloud coding-agent session whose logs are to be read, and the credential to read them under."
        returns "The outcome of reading a cloud session's logs. `resolved` distinguishes \"this credential has no Copilot API endpoint\" from \"the request was made and failed\"; every other field describes a request that was actually attempted."
        experimental(rpc) pub(crate) async fn get_session_logs(&self, params: CloudTasksGetSessionLogsParams) -> Result<CloudTasksGetSessionLogsResult, Error> => "cloudTasks.getSessionLogs";

        /// Assembles a task's event timeline from recorded Mission Control session logs in caller order. SDK hosts with cached logs or a selected subset use this without another network request. Empty log arrays contribute nothing; prompts precede their session's converted events, and only the first session.start remains. This operation creates no local session and needs no credentials.
        params "Recorded remote sessions in the order their events must appear."
        returns "The event timeline assembled from recorded remote sessions."
        experimental(rpc) pub(crate) async fn assemble_session_events(&self, params: CloudTasksAssembleSessionEventsParams) -> Result<CloudTasksAssembleSessionEventsResult, Error> => "cloudTasks.assembleSessionEvents";

        /// Replays a cloud task's recorded event timeline and returns the event log a session resumed from it would hold. The runtime resumes the timeline into a temporary session that no host owns, reads its whole log through the same filtering and externalization as `session.eventLog.read`, and removes the session before it answers. Replay can compact history and remove transient events, so the result can differ from the input. An empty timeline is a task that has not started and returns no events. Use this to inspect or export a remote task's history without a session handle. This operation makes no network request and needs no credentials.
        params "A cloud task's recorded event timeline to replay."
        returns "The event log a session resumed from the timeline holds."
        experimental(rpc) pub(crate) async fn replay_session_events(&self, params: CloudTasksReplaySessionEventsParams) -> Result<CloudTasksReplaySessionEventsResult, Error> => "cloudTasks.replaySessionEvents";

        /// Reconstructs the session a cloud coding-agent task recorded, by reading that task's events and ordering them for replay. Answered above any session, for the same reason as `cloudTasks.get`: the session being rebuilt ran remotely and has no local counterpart. Hosts other than the CLI want this: an SDK consumer attaching to a run in progress, an ACP client resuming one, or a GitHub App rendering a task's transcript all rebuild the same history from the same events, and resolving it here keeps one credential, endpoint, ordering and anchor-detection path. A newly created task has no events yet, so this polls for them and fails once they do not arrive. Read `preStart` before either list: when it is true the session has not started, `replayEventsJson` is deliberately empty because there is no history to reconstruct, and only `observedEventsJson` is meaningful.
        params "Identifies one cloud coding-agent task whose recorded session is to be replayed, and the credential to read it under."
        returns "A cloud task's recorded events, ordered for replay. Read `preStart` first: it selects which of the two event lists a caller should use, and they differ deliberately."
        experimental(rpc) pub(crate) async fn get_session_replay(&self, params: CloudTasksGetSessionReplayParams) -> Result<CloudTasksGetSessionReplayResult, Error> => "cloudTasks.getSessionReplay";

        /// Reads whether one cloud coding-agent task is shared, from the Mission Control service. Answered above any session, for the same reason as `cloudTasks.get`: the task is a remote record with no local counterpart. Hosts other than the CLI want this: an SDK consumer or a GitHub App that offers a "share this run" affordance must read the same flag from the same service, and resolving it here keeps one credential-resolution and endpoint path. The credential is resolved from `authInfo` inside the runtime rather than being carried across the door, so no caller handles a raw token. Read `credentialResolved` first: it is false when the account has no usable credential, in which case no request was made at all, which a caller must not report as a failed request.
        params "Identifies one cloud coding-agent task whose sharing status is to be read, and the credential to read it under."
        returns "The sharing status a cloud task carries after the call. Read `credentialResolved` first: when it is false no request was attempted at all, which is a different outcome from a request the service declined."
        experimental(rpc) pub(crate) async fn get_sharing_status(&self, params: CloudTasksGetSharingStatusParams) -> Result<CloudTasksSharingStatusResult, Error> => "cloudTasks.getSharingStatus";

        /// Changes whether one cloud coding-agent task is shared, through the Mission Control service, and reports the status the task carries afterwards. The companion to `cloudTasks.getSharingStatus` and answered above any session for the same reason. The status is sent verbatim and is not narrowed to a closed set, because the service owns these values. The credential is resolved from `authInfo` inside the runtime rather than being carried across the door. Read `credentialResolved` first: it is false when the account has no usable credential, in which case nothing was changed and no request was made.
        params "Identifies one cloud coding-agent task whose sharing status is to be changed, the status to set, and the credential to change it under."
        returns "The sharing status a cloud task carries after the call. Read `credentialResolved` first: when it is false no request was attempted at all, which is a different outcome from a request the service declined."
        experimental(rpc) pub(crate) async fn set_sharing_status(&self, params: CloudTasksSetSharingStatusParams) -> Result<CloudTasksSharingStatusResult, Error> => "cloudTasks.setSharingStatus";

        /// Finds a cloud task identifier from a cloud history session UUID. IDEs and SDK hosts use this lookup before opening a cloud task link. Multiple task mappings remain ambiguous, and history without a task mapping remains cloud-only. The runtime resolves current account credentials for each request and does not open or take ownership of the remote session.
        params "Looks up the cloud task recorded for a cloud history session, without opening or transferring the remote session."
        returns "Cloud history lookup outcome. This result never opens the mapped task."
        experimental(rpc) pub(crate) async fn lookup_cloud_history_id(&self, params: CloudTasksLookupCloudHistoryIdParams) -> Result<CloudTasksLookupCloudHistoryIdResult, Error> => "cloudTasks.lookupCloudHistoryId";

        /// Finds the session a caller should open for one cloud coding-agent task. A task identifier alone does not say what to open: the run may already exist locally, it may exist only in the cloud, or it may be a task that cannot be resumed at all. Resolving that needs a local session scan and a Mission Control lookup that agree on identity, which is why it is answered here rather than left to each host. Hosts other than the CLI want it: an IDE or a GitHub App that opens a run from a task link faces the same three outcomes. Read `kind` before any other field. `local-session` carries `sessionId`, `remote-session` carries `metadataJson`, `unresumable-task` means the task exists but cannot be continued, and `none` means no session matched. A failed service call is reported as `error` rather than raised, so a caller can surface the service's own message. Pass every local session identifier already rejected in `ignoredLocalSessionIds` and call again to get the next candidate; that is how a host skips a local session it could not load.
        params "Identifies one cloud coding-agent task to resolve to an openable session, the credential to resolve it under, and the local candidates the caller has already rejected."
        returns "What a caller should open for the task. The four outcomes are distinct and carry different payloads, so read `kind` before any other field."
        experimental(rpc) pub(crate) async fn resolve_task_id(&self, params: CloudTasksResolveTaskIdParams) -> Result<CloudTasksResolveTaskIdResult, Error> => "cloudTasks.resolveTaskId";

        /// Resolves one resume value to the session a host should open. The value can be a local session identifier or prefix, or a cloud task identifier. The runtime checks persisted local sessions first, then, when `authInfo` is present, the Mission Control task and its sessions, and decides whether a remote session can be hosted in the working directory. Hosts other than the CLI want this: an IDE or SDK host that resumes by identifier faces the same local, hosted, handoff and repository-mismatch outcomes. The runtime resolves the current credential for each request. A failed service call is reported in the error fields rather than raised. Read `kind` before any other field. When the caller cannot load a returned local candidate, it calls again with the matching skip flag or with the identifier in `ignoredLocalSessionIds`.
        params "Identifies one resume value to resolve to an openable session, the credential for its Mission Control steps, and the candidates the caller has already rejected."
        returns "One step of resume-target resolution. Read `kind` before any other field. A caller that rejects a `session` candidate calls again with the matching skip flag or ignored identifier."
        experimental(rpc) pub(crate) async fn resolve_resume_target(&self, params: CloudTasksResolveResumeTargetParams) -> Result<CloudTasksResolveResumeTargetResult, Error> => "cloudTasks.resolveResumeTarget";

        /// Resolves task type, expiration timestamp, and state before a host reconstructs a remote session. IDE and SDK hosts need the same collaborator classification and explicit-override rules as the CLI. This operation reads the supplied Mission Control record without network requests or session creation. The service owns the task record's shape; unknown fields do not affect resolution. Explicit taskType and state values take precedence, including empty strings. The host applies any Date override after this call.
        params "Resolves task-derived metadata before a host reconstructs a remote session."
        returns "Metadata for a reconstructed remote session, after explicit overrides apply."
        experimental(rpc) pub(crate) async fn resolve_session_facets(&self, params: CloudTasksResolveSessionFacetsParams) -> Result<CloudTasksResolveSessionFacetsResult, Error> => "cloudTasks.resolveSessionFacets";

    }
}

impl<'a> ClientRpcCommands<'a> {
    rpc_methods! { call_client(client);
        /// Lists well-known built-in slash commands without an active session. By default, commands that need session state, authentication, or a synced session are omitted. Editors and terminal hosts can request the complete catalog and its argument grammar with includeUnavailable. Presentation flags never grant execution permissions.
        returns "Slash commands available in the session, after applying any include/exclude filters."
        notes {
            ///
            /// Returns complete presentation metadata without changing the published command DTO.
        }
        experimental(rpc) pub async fn list_with_metadata(&self) -> Result<CommandListWithMetadata, Error> => "commands.list";

        /// Lists well-known built-in slash commands without an active session. By default, commands that need session state, authentication, or a synced session are omitted. Editors and terminal hosts can request the complete catalog and its argument grammar with includeUnavailable. Presentation flags never grant execution permissions.
        returns "Slash commands available in the session, after applying any include/exclude filters."
        experimental(rpc) pub async fn list(&self) -> Result<CommandList, Error> => "commands.list";

        /// Lists well-known built-in slash commands without an active session. By default, commands that need session state, authentication, or a synced session are omitted. Editors and terminal hosts can request the complete catalog and its argument grammar with includeUnavailable. Presentation flags never grant execution permissions.
        params "Presentation flags for the complete built-in command catalog."
        returns "Slash commands available in the session, after applying any include/exclude filters."
        experimental(rpc) pub async fn list_with_params(&self, params: RuntimeCommandCatalogRequest) -> Result<CommandListWithMetadata, Error> => "commands.list";

    }
}

impl<'a> ClientRpcConnectors<'a> {
    rpc_methods! { call_client(client);
        /// Returns feature availability.
        returns "Feature availability."
        experimental(rpc) pub async fn get_capabilities(&self) -> Result<ConnectorDiscoveryCapabilities, Error> => "connectors.getCapabilities";

        /// Returns eligible accounts.
        returns "Eligible accounts."
        experimental(rpc) pub async fn get_accounts(&self) -> Result<ConnectorDiscoveryAccountList, Error> => "connectors.getAccounts";

        /// Lists entries for the selected account.
        params "Selected account."
        returns "Entries for the selected account."
        experimental(rpc) pub async fn list(&self, params: ConnectorDiscoveryAccountRequest) -> Result<ConnectorDiscoveryCatalogResult, Error> => "connectors.list";

        /// Refreshes entries for the selected account.
        params "Selected account."
        returns "Entries for the selected account."
        experimental(rpc) pub async fn refresh(&self, params: ConnectorDiscoveryAccountRequest) -> Result<ConnectorDiscoveryCatalogResult, Error> => "connectors.refresh";

    }
}

impl<'a> ClientRpcContentExclusion<'a> {
    rpc_methods! { call_client(client);
        /// Validates candidate content-exclusion policies and returns them normalized, without starting a session. This runs the same parser the runtime's own policy enforcement uses, so a host cannot accept a policy set the runtime would later reject, nor reject one it would have honored. Call it when policies arrive from outside the runtime — a command-line flag, a configuration file, a host's own settings — and must be checked before a session exists to apply them to. A malformed document fails with a message prefixed `Invalid JSON: `; a well-formed document that violates the policy schema fails with the offending field paths.
        params "Candidate content-exclusion policies to validate, as the raw JSON text a host received. The text is supplied unparsed so that a syntax error and a schema violation are both reported by the runtime's own validator rather than by the caller's JSON parser."
        returns "The accepted policies, parsed and normalized. A rejected input is reported as an error rather than in this result."
        experimental(rpc) pub async fn validate_policies(&self, params: ContentExclusionValidatePoliciesRequest) -> Result<ContentExclusionValidatePoliciesResult, Error> => "contentExclusion.validatePolicies";

    }
}

impl<'a> ClientRpcContextBoard<'a> {
    rpc_methods! { call_client(client);
        /// Returns the runtime-owned instructions for a rem-agent that consolidates a session context board. Hosts that launch a consolidation agent use this prompt rather than copy runtime instructions.
        returns "The runtime-owned prompt for a context-board consolidation agent."
        experimental(rpc) pub async fn get_consolidation_prompt(&self) -> Result<ContextBoardConsolidationPromptResult, Error> => "contextBoard.getConsolidationPrompt";

    }
}

impl<'a> ClientRpcDebug<'a> {
    rpc_methods! { call_client(client);
        /// Collects explicitly selected host diagnostics without a live session. Session identity is archive metadata only. Redacts against live process registrations and sensitive values selected from caller and child environment snapshots for this collection only. Extensions cannot call this method. IDE and SDK hosts can archive pre-collected diagnostics before session startup.
        params "Collects host diagnostics without creating or looking up a live session."
        returns "Result of collecting a session debug bundle."
        experimental(rpc) pub(crate) async fn collect_logs_for_host(&self, params: DebugCollectLogsForHostRequest) -> Result<DebugCollectLogsResult, Error> => "debug.collectLogsForHost";

    }
}

impl<'a> ClientRpcDecisions<'a> {
    rpc_methods! { call_client(client);
        /// Asks a decision model yes/no, pick-one, or rating questions about shared context and returns normalized probabilities. Sessionless, so a host can classify or route a request before any session exists. Requires the `DECISIONS_API` feature flag. A failed request is a JSON-RPC error whose `data` is a `DecisionErrorData`.
        params "One request to a decision model: shared context plus the questions to answer about it."
        returns "The decision model's answers."
        experimental(rpc) pub async fn ask(&self, params: DecisionsAskRequest) -> Result<DecisionsAskResult, Error> => "decisions.ask";

    }
}

impl<'a> ClientRpcEnvironments<'a> {
    rpc_methods! { call_client(client);
        /// Lists GitHub Mission Control environments visible to the authenticated identity. Does not require a running host and excludes host relay credentials.
        params "Optional discovery filters supported by GitHub Mission Control."
        returns "Environments visible to the authenticated caller and matching the supplied filters."
        experimental(rpc) pub async fn list(&self, params: EnvironmentsListRequest) -> Result<EnvironmentsListResult, Error> => "environments.list";

        /// Lists GitHub Mission Control environments visible to the authenticated identity. Does not require a running host and excludes host relay credentials.
        params "Optional discovery filters supported by GitHub Mission Control."
        returns "Environments visible to the authenticated caller and matching the supplied filters."
        notes {
            ///
            /// Accepts [`EnvironmentsListOptions`], including inputs added after [`EnvironmentsListRequest`].
        }
        experimental(rpc) pub async fn list_with_options(&self, params: EnvironmentsListOptions) -> Result<EnvironmentsListResult, Error> => "environments.list";

        /// Gets safe discovery information for a GitHub Mission Control environment without requiring a running host.
        params "Identify a Mission Control environment to retrieve."
        returns "Safe discovery information for the requested environment."
        experimental(rpc) pub async fn get(&self, params: EnvironmentsGetRequest) -> Result<EnvironmentsGetResult, Error> => "environments.get";

        /// Deletes a user-managed GitHub Mission Control environment. GitHub-managed environments cannot be deleted. Does not stop a running host, which may register again.
        params "Identify a user-managed Mission Control environment to delete."
        returns "Acknowledgement that the requested environment was deleted."
        experimental(rpc) pub async fn delete(&self, params: EnvironmentsDeleteRequest) -> Result<EnvironmentsDeleteResult, Error> => "environments.delete";

    }
}

impl<'a> ClientRpcExtensions<'a> {
    rpc_methods! { call_client(client);
        /// Signals extension children across every session and engine before process exit. Requires a trusted in-process CLI host. Latches shutdown so concurrent hosts inherit the signal, without closing sessions or their protocol peers. Each host retains its normal ordered teardown. Returns the number of signaled hosts; registry failures are logged.
        returns "Number of extension hosts signaled across the process."
        experimental(rpc) pub(crate) async fn begin_process_shutdown(&self) -> Result<ExtensionsBeginProcessShutdownResult, Error> => "extensions.beginProcessShutdown";

        /// Discovers user and enabled installed-plugin extensions from persisted Copilot home state, including enablement preferences. Launch-scoped additional plugins are not included.
        returns "Extensions discovered from persisted Copilot home state and their effective loading mode. Launch-scoped additional plugins are not included."
        experimental(rpc) pub async fn discover(&self) -> Result<DiscoveredExtensions, Error> => "extensions.discover";

        /// Persistently enables extension IDs for future sessions. Active sessions are unchanged; use session.extensions.enable to update them.
        params "Source-qualified extension identifiers to persistently enable for future sessions."
        experimental(rpc) pub async fn enable(&self, params: DiscoveredExtensionsEnableRequest) -> Result<(), Error> => "extensions.enable", discard serde::de::IgnoredAny;

        /// Persistently disables extension IDs for future sessions. Active sessions are unchanged; use session.extensions.disable to update them.
        params "Source-qualified extension identifiers to persistently disable for future sessions."
        experimental(rpc) pub async fn disable(&self, params: DiscoveredExtensionsDisableRequest) -> Result<(), Error> => "extensions.disable", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcFeatureFlags<'a> {
    rpc_methods! { call_client(client);
        /// Resolves named gates against this installation's cached online-experiment assignment, for the account the runtime is already authenticated as. Unlike `featureFlags.resolve`, which layers static availability with the populations supplied, this reads the experiment assignment the runtime cached for its own current authentication, so a launch can honor a rollout before any session exists. The account is never taken from the request: naming one would read another account's cached assignments. The cached assignment answers immediately and any network refresh happens behind it, so this call does not wait on the network. Not available to an extension, which cannot carry the user's consent to read their assignment.
        params "Caller population and startup inputs to resolve named online-experiment gates for. Carries no account: the runtime resolves the assignment for the authentication it already holds."
        returns "The resolved gates, keyed by flag name."
        experimental(rpc) pub(crate) async fn resolve_startup_gates(&self, params: FeatureFlagsResolveStartupGatesRequest) -> Result<FeatureFlagsResolveStartupGatesResult, Error> => "featureFlags.resolveStartupGates";

        /// Lists every feature flag this runtime declares, with the population each one is declared for, its experimental description, and the online-experiment flag it maps to. This is the static catalog: it describes how each flag is defined, not whether it is on for anyone. Use `featureFlags.resolve` for static values with caller overrides, not active runtime values or experiment assignments.
        returns "Every feature flag this runtime declares, with the shape each one was declared with."
        experimental(rpc) pub(crate) async fn list_metadata(&self) -> Result<FeatureFlagsMetadataResult, Error> => "featureFlags.listMetadata";

        /// Computes static feature flags from the supplied population and overrides without changing runtime state or verifying audience membership. Starts from declared availability, then applies direct feature-flag environment values, user settings, and explicit `flagOverrides`. It does not apply `COPILOT_EXP_*` experiment assignments, authenticated startup gates, or active runtime state. Settings include `enabledFeatureFlags`, the legacy `feature_flags.enabled` list, and supported convenience settings. Supply `baseFlags` to use an existing flag set instead of declared availability. Omit `isStaffGitHub` or `isStaffMicrosoft` when membership was never recorded: a legacy staff account then counts as both populations.
        params "Caller population and overrides for static feature-flag resolution, independent of experiment assignments and active runtime state."
        returns "The resolved feature flags, keyed by flag name."
        experimental(rpc) pub(crate) async fn resolve(&self, params: FeatureFlagsResolveRequest) -> Result<FeatureFlagsResolveResult, Error> => "featureFlags.resolve";

    }
}

rpc_children! { ClientRpcFeedback<'a>, client: Client;
    pub(crate) fn upload(&self) -> ClientRpcFeedbackUpload<'a> = "feedback.upload.*";
}

impl<'a> ClientRpcFeedbackUpload<'a> {
    rpc_methods! { call_client(client);
        /// Starts the single saved desktop archive upload authorized at native host launch after fresh affirmative consent. Only its launch-bound owner may call this method; no file path, token, or destination is accepted over RPC.
        params "Fresh consent to upload the one archive and account authorized at host launch."
        returns "Connection-owned upload state. A launch-bound upload is retained until host shutdown; an account upload until its connection closes."
        experimental(rpc) pub(crate) async fn start(&self, params: FeedbackUploadStartRequest) -> Result<FeedbackUploadSnapshot, Error> => "feedback.upload.start";

        /// Resolves the feedback upload destination from this connection's credential environment without a network request. Returns the validated service origin, or fixed safe text when the configured destination is invalid.
        returns "Feedback upload destination resolved from the connection's credential environment. Exactly one field is present."
        experimental(rpc) pub(crate) async fn get_configuration(&self) -> Result<FeedbackUploadConfigurationResult, Error> => "feedback.upload.getConfiguration";

        /// Starts uploading one saved CLI feedback archive after fresh affirmative consent. Resolves the selected GitHub.com account through this connection's original account owner once, before the first request; the token never crosses the wire. The calling connection owns the upload; connection teardown cancels it. Read and cancel it with feedback.upload.read and feedback.upload.cancel.
        params "Fresh consent to upload one saved CLI feedback archive with one saved GitHub.com account of this connection's original account owner."
        returns "Connection-owned upload state. A launch-bound upload is retained until host shutdown; an account upload until its connection closes."
        experimental(rpc) pub(crate) async fn start_for_account(&self, params: FeedbackUploadStartForAccountRequest) -> Result<FeedbackUploadSnapshot, Error> => "feedback.upload.startForAccount";

        /// Reads local progress of a launch-bound or account upload owned by this connection, optionally waiting for a changed revision. Terminal outcomes return immediately. Canceling a read does not cancel the upload.
        params "Read local progress, optionally waiting for a changed revision or terminal outcome. Does not poll the service."
        returns "Connection-owned upload state. A launch-bound upload is retained until host shutdown; an account upload until its connection closes."
        experimental(rpc) pub(crate) async fn read(&self, params: FeedbackUploadReadRequest) -> Result<FeedbackUploadSnapshot, Error> => "feedback.upload.read";

        /// Requests cancellation of a launch-bound or account upload owned by this connection. Local archive remains available; remote cancellation is best effort, not erasure.
        params "Identifies the upload owned by this connection."
        returns "Acknowledges a local cancellation request, not remote erasure."
        experimental(rpc) pub(crate) async fn cancel(&self, params: FeedbackUploadOperationRequest) -> Result<FeedbackUploadCancelResult, Error> => "feedback.upload.cancel";

    }
}

impl<'a> ClientRpcFetch<'a> {
    rpc_methods! { call_client(client);
        /// Allocates a connection-owned HTTP request handle without network work. SDK clients and extensions can use this API without CLI admission. Cancel abandoned handles; disconnect disposes all handles.
        returns "The connection-owned HTTP request handle allocated by fetch.create."
        experimental(rpc) pub async fn create(&self) -> Result<FetchCreateResult, Error> => "fetch.create";

        /// Sends a connection-owned handle once, with a required responseMode. Available to all SDK clients and extensions. Stream returns headers immediately; fetch.read returns body chunks over JSON-RPC, or fetch.cancel closes the body without reading it. Text consumes the complete body as WHATWG UTF-8 text with a default decoded limit of 1048576 bytes. File writes directly to a required destinationPath on the runtime host, with atomic no-overwrite creation; incomplete files are removed on failure or cancellation, and completed files belong to the caller and survive disconnect. Stream and file have no default body limit. Explicit bodyLimitBytes, including zero, fails without truncation. HTTP error statuses remain responses. Cancel can interrupt header waits and body consumption. Optional credential contexts resolve fresh credentials; omission adds no service authentication. Revocation applies through redirects under the original authority. Credential failures use -32004; transport failures preserve -32603 and FetchTransportErrorData; filesystem failures use -32603 and FetchFileErrorData. No shared circuit breaker is selected. Retries remain caller-owned.
        params "An HTTP request through the shared network transport."
        returns "HTTP response metadata and the selected body representation. HTTP error statuses remain successful transport outcomes."
        experimental(rpc) pub async fn send(&self, params: FetchSendParams) -> Result<FetchSendResult, Error> => "fetch.send";

        /// Reads one connection-owned response byte range or EOF. Response chunks cross JSON-RPC as base64; prefer fetch.send with file mode for large bodies. Call only after fetch.send returns in stream mode, with at most one read outstanding. The runtime reads the next chunk on demand. EOF, failure, cancellation, and disconnect dispose the handle. Active credential failures use JSON-RPC code -32004 and CredentialContextErrorData in error.data. Body transport failures preserve code -32603 and the legacy message, with FetchTransportErrorData containing unchanged engine classifications. Already disposed handles remain closed-handle errors, never credential_unavailable.
        params "A fetch handle owned by the SDK connection that created it."
        returns "A response byte range, or EOF. EOF and transport failures dispose the handle."
        experimental(rpc) pub async fn read(&self, params: FetchRequestId) -> Result<FetchReadResult, Error> => "fetch.read";

        /// Disposes an owned handle and cancels any pending send or read. Safe before send and after disposal. Unknown and foreign handles are unchanged. Closes an unread stream without draining its body. Incomplete files are removed after pending file I/O settles; completed caller-owned files remain.
        params "A fetch handle owned by the SDK connection that created it."
        returns "Result of disposing a fetch handle."
        experimental(rpc) pub async fn cancel(&self, params: FetchRequestId) -> Result<FetchCancelResult, Error> => "fetch.cancel";

        /// Reports the proxy routes fetch.send would use for a URL with the runtime's ambient proxy settings (process environment, the connection's resolveProxy callback, then OS static proxy, PAC, or WPAD). Available to all SDK clients and extensions. May download a PAC script; never contacts the target. Reports routes only, not proxy authentication: the runtime keeps proxy credentials, the connection's authenticateBasic and authenticateNegotiate callbacks, and native Negotiate credentials, so a client that connects through a returned proxy must authenticate by its own means.
        params "A target URL whose proxy route the shared fetch engine should report."
        returns "The proxy routes the shared fetch engine would use for the target, without network work to the target."
        experimental(rpc) pub async fn resolve_proxy(&self, params: FetchResolveProxyRequest) -> Result<FetchResolveProxyResult, Error> => "fetch.resolveProxy";

    }
}

impl<'a> ClientRpcGit<'a> {
    rpc_methods! { call_client(client);
        /// Reads the checked-out branch name, returning an empty string on detached HEAD.
        params "Working-tree path a git query applies to."
        returns "A textual result of a Git operation."
        experimental(rpc) pub(crate) async fn branch_name(&self, params: GitCwdRequest) -> Result<GitStringResult, Error> => "git.branchName";

        /// Lists configured remote names.
        params "Working-tree path a git query applies to."
        returns "The remote names configured in a checkout."
        experimental(rpc) pub(crate) async fn remotes(&self, params: GitCwdRequest) -> Result<GitRemotesResult, Error> => "git.remotes";

        /// Reads a named remote's URL, defaulting to origin.
        params "Repository and optional remote whose default branch to resolve."
        returns "A textual result of a Git operation."
        experimental(rpc) pub(crate) async fn remote_url(&self, params: GitDefaultBranchRequest) -> Result<GitStringResult, Error> => "git.remoteUrl";

        /// Counts staged, unstaged, and untracked changes without submodule changes.
        params "Working-tree path a git query applies to."
        returns "Counts of index, checkout, and untracked changes."
        experimental(rpc) pub(crate) async fn change_counts(&self, params: GitCwdRequest) -> Result<GitChangeCountsResult, Error> => "git.changeCounts";

        /// Checks whether a local branch exists.
        params "A branch in a local repository."
        returns "The answer to a repository predicate."
        experimental(rpc) pub(crate) async fn branch_exists(&self, params: GitBranchRequest) -> Result<GitBooleanResult, Error> => "git.branchExists";

        /// Stages all checkout changes and creates a commit, with normal Git hooks enabled.
        params "Stage and commit all changes in a checkout."
        returns "The created commit."
        experimental(rpc) pub(crate) async fn commit_all(&self, params: GitCommitAllRequest) -> Result<GitCommitAllResult, Error> => "git.commitAll";

        /// Reads file content from HEAD with a five-megabyte output limit.
        params "Read a file from the HEAD tree, without changing the checkout."
        returns "A textual result of a Git operation."
        experimental(rpc) pub(crate) async fn read_head_file(&self, params: GitReadHeadFileRequest) -> Result<GitStringResult, Error> => "git.readHeadFile";

        /// Creates or reuses a named worktree without changing the source checkout.
        params "A named worktree to create, reuse, or check for collisions."
        returns "A created or reused worktree."
        experimental(rpc) pub(crate) async fn create_worktree(&self, params: GitNamedWorktreeRequest) -> Result<GitPreparedWorktree, Error> => "git.createWorktree";

        /// Checks both branch and target-directory collisions using the worktree path template.
        params "A named worktree to create, reuse, or check for collisions."
        returns "The answer to a repository predicate."
        experimental(rpc) pub(crate) async fn worktree_name_available(&self, params: GitNamedWorktreeRequest) -> Result<GitBooleanResult, Error> => "git.worktreeNameAvailable";

        /// Discovers a repository root, optionally resolving linked worktrees to the main checkout.
        params "The directory and root-resolution policy for repository discovery."
        returns "Repository discovery, including the explicit not-found result."
        experimental(rpc) pub(crate) async fn find_root(&self, params: GitFindRootRequest) -> Result<GitRootResult, Error> => "git.findRoot";

        /// Discovers a root without masking Git access or policy errors; a non-repository returns null.
        params "Working-tree path a git query applies to."
        returns "A Git value, or null when the requested identity does not exist."
        experimental(rpc) pub(crate) async fn find_root_checked(&self, params: GitCwdRequest) -> Result<GitOptionalStringResult, Error> => "git.findRootChecked";

        /// Reads the branch identity, including detached@ followed by the short commit hash on detached HEAD.
        params "Working-tree path a git query applies to."
        returns "A Git value, or null when the requested identity does not exist."
        experimental(rpc) pub(crate) async fn current_branch(&self, params: GitCwdRequest) -> Result<GitOptionalStringResult, Error> => "git.currentBranch";

        /// Resolves the default branch of a repository remote.
        params "Repository and optional remote whose default branch to resolve."
        returns "A textual result of a Git operation."
        experimental(rpc) pub(crate) async fn default_branch(&self, params: GitDefaultBranchRequest) -> Result<GitStringResult, Error> => "git.defaultBranch";

        /// Classifies repository remotes as GitHub or Azure DevOps, with an explicit no-root fallback.
        params "Directory or already-discovered root whose remotes to classify."
        returns "Known forge hosts reachable through repository remotes."
        experimental(rpc) pub(crate) async fn detect_remote_hosts(&self, params: GitDetectRemoteHostsRequest) -> Result<GitRemoteHostDetection, Error> => "git.detectRemoteHosts";

        /// Reads the repository identifier and forge host for a checkout.
        params "Working-tree path a git query applies to."
        returns "Repository identity, or null when no supported forge is configured."
        experimental(rpc) pub(crate) async fn repository_identifier(&self, params: GitCwdRequest) -> Result<GitRepoIdentifierResult, Error> => "git.repositoryIdentifier";

        /// Reads checkout status, preserving failures unless clean fallback is explicitly requested.
        params "Working-tree status and explicit failure policy."
        returns "Tracked and untracked changes in a checkout."
        experimental(rpc) pub(crate) async fn working_tree_status(&self, params: GitWorkingTreeStatusRequest) -> Result<GitWorkingTreeStatus, Error> => "git.workingTreeStatus";

        /// Summarizes checkout changes with a caller-selected file limit.
        params "Checkout changes to summarize."
        returns "A textual result of a Git operation."
        experimental(rpc) pub(crate) async fn worktree_change_summary(&self, params: GitWorktreeSummaryRequest) -> Result<GitStringResult, Error> => "git.worktreeChangeSummary";

        /// Checks whether Git accepts a branch name.
        params "A branch in a local repository."
        returns "The answer to a repository predicate."
        experimental(rpc) pub(crate) async fn is_valid_branch_name(&self, params: GitBranchRequest) -> Result<GitBooleanResult, Error> => "git.isValidBranchName";

        /// Creates a worktree and moves local changes, preserving stash recovery and submodule diagnostics.
        params "A worktree to receive checkout changes from the current HEAD."
        returns "A completed move or an actionable recovery message."
        experimental(rpc) pub(crate) async fn move_worktree_changes(&self, params: GitMoveWorktreeRequest) -> Result<GitMoveWorktreeResult, Error> => "git.moveWorktreeChanges";

        /// Creates a worktree with collision suffixes and default-branch fallback when requested.
        params "A worktree to create from a selected base."
        returns "A new worktree and the base ref actually used."
        experimental(rpc) pub(crate) async fn create_worktree_from_base(&self, params: GitWorktreeRequest) -> Result<GitCreatedWorktree, Error> => "git.createWorktreeFromBase";

        /// Creates or reuses a pull request worktree after fetching its ref.
        params "A worktree for an issue or pull request."
        returns "A created or reused worktree."
        experimental(rpc) pub(crate) async fn create_pull_request_worktree(&self, params: GitResourceWorktreeRequest) -> Result<GitPreparedWorktree, Error> => "git.createPullRequestWorktree";

        /// Creates or reuses an issue worktree.
        params "A worktree for an issue or pull request."
        returns "A created or reused worktree."
        experimental(rpc) pub(crate) async fn create_issue_worktree(&self, params: GitResourceWorktreeRequest) -> Result<GitPreparedWorktree, Error> => "git.createIssueWorktree";

        /// Collects bounded checkout diffs, optionally ignoring whitespace-only edits.
        params "Working-tree changes to collect."
        returns "Changed files in a checkout."
        experimental(rpc) pub(crate) async fn diff_changes(&self, params: GitDiffChangesRequest) -> Result<GitDiffChangesResult, Error> => "git.diffChanges";

        /// Carries persisted trust from a main repository root to a worktree. A trusted subdirectory never grants trust for the full repository.
        params "Carry persisted trust from a repository root to a new worktree, without granting trust from a narrower subdirectory."
        experimental(rpc) pub(crate) async fn inherit_worktree_trust(&self, params: GitInheritTrustRequest) -> Result<(), Error> => "git.inheritWorktreeTrust", discard serde::de::IgnoredAny;

        /// Switches the checkout to an existing local branch.
        params "A branch in a local repository."
        experimental(rpc) pub(crate) async fn switch_branch(&self, params: GitBranchRequest) -> Result<(), Error> => "git.switchBranch", discard serde::de::IgnoredAny;

        /// Creates a branch at HEAD and pushes it with upstream tracking to the selected remote.
        params "Create a branch at HEAD and push it with upstream tracking."
        experimental(rpc) pub(crate) async fn create_and_push_branch(&self, params: GitCreateAndPushBranchRequest) -> Result<(), Error> => "git.createAndPushBranch", discard serde::de::IgnoredAny;

        /// Reads the remote that the branch checked out in a working tree tracks, as `branch.<name>.remote` configures it. Reports `origin` rather than failing whenever there is no tracking configuration to read — on a detached HEAD, on a branch with no upstream, or when git itself fails — because a caller asking which remote to talk to needs an answer it can act on, not an error. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on.
        params "Working-tree path a git query applies to."
        returns "The remote the checked-out branch tracks."
        experimental(rpc) pub(crate) async fn current_branch_remote(&self, params: GitCwdRequest) -> Result<GitCurrentBranchRemoteResult, Error> => "git.currentBranchRemote";

        /// Computes the unstaged diff of the entire Git working tree containing cwd, including untracked files. Uses the runtime's existing Git diff implementation without requiring a live model session. Repository-review SDK hosts and CLI frontends use this operation independently of the foreground session.
        params "Parameters for an unstaged repository diff without a live model session."
        returns "Workspace diff result for the requested mode."
        experimental(rpc) pub(crate) async fn diff(&self, params: GitDiffRequest) -> Result<WorkspaceDiffResult, Error> => "git.diff";

        /// Collects the repository context of a working directory in one call: working tree root, repository identifier and host, current branch, and the HEAD and base commits. Every repository field is omitted when the path is not inside a git working tree, and the requested path is echoed back as `cwd`. The answer is the same `SessionWorkingDirectoryContext` that `session.metadata.recordContextChange` accepts, so a caller polling for a context change can forward the result unchanged. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on. It can become public once an SDK consumer needs to derive session context from a directory itself.
        params "Directory context with optional expensive branch and base probes."
        returns "Session host's working directory and optional repository context."
        experimental(rpc) pub(crate) async fn working_directory_context(&self, params: GitContextRequest) -> Result<MetadataGetWorkingDirectoryContextResult, Error> => "git.workingDirectoryContext";

        /// Lists the GitHub repositories a working tree's remotes point at, one entry per distinct repository, so a caller can resolve a base and head repository without parsing remote URLs itself. When several remotes name the same repository, only the first is listed, and the entry keeps that remote name. Remotes pointing at no GitHub host are left out, so an empty list means the tree reaches GitHub through no remote. Failing to read the remotes is reported as an error rather than as an empty list, because the two mean different things to a caller. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on.
        params "Git working tree whose GitHub remotes should be listed."
        returns "The GitHub repositories a working tree's remotes point at."
        experimental(rpc) pub(crate) async fn repos_from_remotes(&self, params: GitReposFromRemotesRequest) -> Result<GitReposFromRemotesResult, Error> => "git.reposFromRemotes";

    }
}

impl<'a> ClientRpcGitHubFetch<'a> {
    rpc_methods! { call_client(client);
        /// Registers one authenticated GitHub API request before it starts, so cancellation can name the operation. Each request claims its id once. Refused for extensions.
        returns "One registered GitHub request, shared by execution and cancellation."
        experimental(rpc) pub(crate) async fn allocate_request_id(&self) -> Result<GitHubFetchRequestId, Error> => "gitHubFetch.allocateRequestId";

        /// Calls the GitHub API with session credentials, or process credentials when sessionId is absent. The URL must match that identity's API origin or the runtime's explicit debug API origin. Retries and eligible redirects resolve the current credential again. Explicit caller Authorization remains unchanged; cross-origin redirects discard credentials without restoring them on later hops. Release asset bodies require gitHubRelease.downloadAsset. JSON asset metadata and other response bodies remain supported. The runtime supplies a default User-Agent and records request diagnostics. Extensions cannot use this method.
        params "A GitHub API request without caller-supplied auth identity or credential fields."
        returns "The HTTP response or a classified request failure."
        experimental(rpc) pub(crate) async fn request(&self, params: GitHubFetchRequest) -> Result<GitHubFetchResult, Error> => "gitHubFetch.request";

        /// Executes a named GitHub or Copilot job operation. The runtime derives its URL, headers, retry policy, and credential. sessionId selects session auth; omission selects process auth. Retries and eligible redirects resolve the current credential again. Cross-origin redirects discard credentials without restoring them on later hops. Non-success HTTP responses include the formatted error for the host. Extensions cannot use this method.
        params "Arguments for a named authenticated operation."
        returns "The HTTP response or a classified request failure."
        experimental(rpc) pub(crate) async fn execute_operation(&self, params: GitHubFetchOperationRequest) -> Result<GitHubFetchResult, Error> => "gitHubFetch.executeOperation";

        /// Cancels a registered GitHub request. False means the id is no longer registered. Uses the same runtime request registry as request and executeOperation. Refused for extensions.
        params "One registered GitHub request, shared by execution and cancellation."
        returns "Whether cancellation reached a registered GitHub request."
        experimental(rpc) pub(crate) async fn cancel(&self, params: GitHubFetchRequestId) -> Result<GitHubFetchCancelResult, Error> => "gitHubFetch.cancel";

    }
}

impl<'a> ClientRpcGitHubOwners<'a> {
    rpc_methods! { call_client(client);
        /// Registers a cancellable owner listing and returns its request id. Separate from `gitHubOwners.list` so the id exists before the listing starts: a caller that abandons the listing the moment it begins would otherwise have nothing to name in `gitHubOwners.cancel`. The id serves one listing only. Long-abandoned unused ids can be released by later allocations.
        returns "A freshly registered request id. Registering it before the listing starts is what lets a cancel that races the request still find the owner listing slot. The id serves one listing only. Long-abandoned unused ids can be released by later allocations."
        experimental(rpc) pub(crate) async fn next_request_id(&self) -> Result<GitHubOwnersRequestIdResult, Error> => "gitHubOwners.nextRequestId";

        /// Lists the logins the authenticated user may act as — their own account first, then the organizations they belong to — by asking the GitHub API under the supplied credential. No credential travels in the request: `authInfo` selects one the runtime already holds, and the runtime resolves the token and the GitHub host from it. A failure the caller should render arrives as `message`; one it should raise arrives as `throwError`.
        params "Credential to list owners under, and the request id that makes the listing cancellable."
        returns "Outcome of an owner listing. Exactly one of `owners` and `message` is present, except that `throwError` reports a failure the caller is expected to raise rather than render."
        experimental(rpc) pub(crate) async fn list(&self, params: GitHubOwnersListRequest) -> Result<GitHubOwnersListResult, Error> => "gitHubOwners.list";

        /// Abandons an owner listing started with the given request id. Answers `canceled: true` while a listing with that id is running. Answers `canceled: false` when the id was never registered, was registered but not used, was released after being abandoned, or its listing has ended. Canceling an unused id releases it, and a later `list` with that id is refused. The cancel acts only on owner listings and never reaches another request of the host.
        params "The owner listing to abandon."
        returns "Whether the id named a running owner listing."
        experimental(rpc) pub(crate) async fn cancel(&self, params: GitHubOwnersCancelRequest) -> Result<GitHubOwnersCancelResult, Error> => "gitHubOwners.cancel";

    }
}

impl<'a> ClientRpcGitHubRelease<'a> {
    rpc_methods! { call_client(client);
        /// Allocates a connection-owned request id before a release lookup, snapshot, or asset download starts. Use the id to cancel that operation. A snapshot retains its allocation until disposal or connection close.
        returns "A freshly registered request id. Registering it before the work starts is what lets a cancel that races the request still find something to cancel."
        experimental(rpc) pub(crate) async fn allocate_request_id(&self) -> Result<GitHubReleaseRequestIdResult, Error> => "gitHubRelease.allocateRequestId";

        /// Retires an unused allocation that this caller will never dispatch. Only an unclaimed id on this connection with no active guard is eligible. Active, foreign, unknown and previously retired ids return abandoned: false. Ordinary cancellation still preserves the first canceled claim. This cleanup remains available during shutdown and is refused for extensions.
        params "An unused release allocation that this caller will never dispatch. This is separate from cancellation before a request arrives."
        returns "Whether the runtime retired an unused allocation without affecting active work."
        experimental(rpc) pub(crate) async fn abandon_request(&self, params: GitHubReleaseAbandonRequestParams) -> Result<GitHubReleaseAbandonRequestResult, Error> => "gitHubRelease.abandonRequest";

        /// Looks up a published release or release list. A bound host connection uses its original auth source. connectionAccount selects the connection's selected account. Other SDK callers keep the existing authInfo path. The runtime resolves credentials for each request and redirect. Public releases also permit anonymous access. The kind field distinguishes a result, a missing tag, no release, a rate limit, and failure. This raw lookup does not return a shared snapshot.
        params "Which release to look up, the credential to look it up under, and the request id that makes the lookup cancellable."
        returns "Outcome of a release lookup. `releaseJson` is present only for `found`, and `message` only for the kinds that carry an explanation."
        experimental(rpc) pub(crate) async fn lookup(&self, params: GitHubReleaseLookupRequest) -> Result<GitHubReleaseLookupResult, Error> => "gitHubRelease.lookup";

        /// Loads one immutable release snapshot for an update client or SDK host. The runtime retains the original credential source and resolves it for each request. Calls with the same allocated request id and options share one lookup and result. A dropped waiter does not cancel that lookup. Use gitHubRelease.cancel to dispose the operation. The runtime admits one failure report before it publishes a failed result. Extensions cannot use this method.
        params "Immutable options for one connection-owned release snapshot."
        returns "The shared release result with its original lookup duration. Runtime worker faults remain RPC errors."
        experimental(rpc) pub(crate) async fn get_snapshot(&self, params: GitHubReleaseSnapshotRequest) -> Result<GitHubReleaseSnapshotResult, Error> => "gitHubRelease.getSnapshot";

        /// Cancels an allocated operation on this connection. For a snapshot, disposal also waits for its owned lookup and retires its credential authority. It does not delete completed caller-owned downloads. An unknown or foreign id returns canceled: false. A completed download still returns its owned file, which the caller must dispose.
        params "The release lookup or asset download to abandon."
        returns "Whether the cancel reached live work."
        experimental(rpc) pub(crate) async fn cancel(&self, params: GitHubReleaseCancelRequest) -> Result<GitHubReleaseCancelResult, Error> => "gitHubRelease.cancel";

        /// Streams a published Copilot release asset to a private file and computes its SHA-256. The URL must name an HTTPS release download in a supported repository. A snapshotRequestId retains that snapshot's original credential source, and connectionAccount selects the connection's selected account. Otherwise, a bound host uses its original owner, and other SDK callers keep the authInfo path. Each request and redirect resolves credentials again. Revocation after the credential is captured fails without an auth fallback. Ordinary credential rejection and transport fallback keep their existing behavior. A digest mismatch removes the file. The result contains file metadata, not archive bytes. The caller must dispose the completed file after use. The download's own requestId controls progress and cancellation. Extensions cannot use this method.
        params "Which release asset to download, the credential to download it under, and the request id that makes the download cancellable."
        returns "Outcome of an asset download. Each field is present only for the kinds its description names."
        experimental(rpc) pub(crate) async fn download_asset(&self, params: GitHubReleaseDownloadAssetRequest) -> Result<GitHubReleaseDownloadAssetResult, Error> => "gitHubRelease.downloadAsset";

        /// Reports how many bytes a running `gitHubRelease.downloadAsset` has written, for a progress display. The runtime sends no progress notification for a download, so a host polls this while the download runs. An id with no running download reports zero bytes and no total, which is the normal answer before the body starts and after the download ends.
        params "The download whose progress to report."
        returns "Byte progress of a running download."
        experimental(rpc) pub(crate) async fn get_download_progress(&self, params: GitHubReleaseDownloadProgressRequest) -> Result<GitHubReleaseDownloadProgressResult, Error> => "gitHubRelease.getDownloadProgress";

    }
}

impl<'a> ClientRpcGitHubRepository<'a> {
    rpc_methods! { call_client(client);
        /// Resolves the GitHub repository that owns a working-tree path by reading the selected git remote configured for it, preferring `origin`. Returns a null `repository` when the path is inside a git working tree but that selected remote does not resolve to a GitHub host. Fails when the path is not inside a git working tree at all, so a caller can tell 'not a repository' apart from 'a repository with no GitHub remote'.
        params "Working-tree path whose owning GitHub repository should be resolved."
        returns "The GitHub repository that owns the requested path, when the selected remote (`origin`, else the first) is on a GitHub host."
        experimental(rpc) pub(crate) async fn at_path(&self, params: GitHubRepositoryAtPathRequest) -> Result<GitHubRepositoryAtPathResult, Error> => "gitHubRepository.atPath";

        /// Resolves the owner and name of a GitHub repository from its numeric repository id, by asking the GitHub API under the supplied credential. Returns a null `repository` when the id names nothing the credential can see, which the API reports as a 404, so a caller can tell 'no such visible repository' apart from a request that failed. The host queried is derived from `authInfo` rather than supplied separately, so the lookup always runs against the account's own GitHub host.
        params "Selects a GitHub repository by its numeric repository id, and the credential to look it up under."
        returns "The repository the requested id names, when the credential can see one."
        experimental(rpc) pub(crate) async fn get_by_id(&self, params: GitHubRepositoryByIdRequest) -> Result<GitHubRepositoryByIdResult, Error> => "gitHubRepository.getById";

        /// Finds the pull request a branch is open against, searching every repository in `baseRepositories` so a fork's branch finds the pull request it opened upstream. A candidate is discarded unless `headOwner` owns its head branch, because a branch name alone is ambiguous across forks. `status` separates 'not authenticated', 'no such pull request' and 'the search failed', so a caller can tell a conclusive absence apart from an unknown one. The host queried is derived from `authInfo` rather than supplied separately, so the lookup always runs against the account's own GitHub host.
        params "Selects the pull request a branch is open against, and the credential to look it up under. The branch is searched across every repository in `baseRepositories`, which lets a fork's branch find the pull request it opened against upstream."
        returns "Outcome of a branch pull-request lookup. `status` carries why, because 'not authenticated', 'no pull request' and 'the search failed' are three different answers and only the first two are conclusive."
        experimental(rpc) pub(crate) async fn lookup_branch_pull_request(&self, params: GitHubBranchPullRequestLookupRequest) -> Result<GitHubBranchPullRequestLookupResult, Error> => "gitHubRepository.lookupBranchPullRequest";

    }
}

impl<'a> ClientRpcGlobalState<'a> {
    rpc_methods! { call_client(client);
        /// Reads the host's machine-wide state: which plugins are installed and the one-off flags and timestamps that record what the user has already been shown or migrated. This is the state that outlives a single session and a single workspace, so a host reads it to decide whether to run a first-launch step, offer an onboarding prompt, or skip one it has already completed. The stored credentials are deliberately not part of this result; a caller that needs an authenticated identity asks the account methods for it instead. Reading is non-destructive and every field is optional, because a fresh install has recorded nothing yet.
        returns "The host's machine-wide state. Every field is optional because a fresh install has recorded nothing yet, so a reader must treat an absent field as `not yet`, never as a negative answer. Stored credentials are deliberately absent from this shape."
        experimental(rpc) pub(crate) async fn load(&self) -> Result<GlobalStateLoadResult, Error> => "globalState.load";

        /// Reads the host's machine-wide state exactly as `globalState.load` does, but from a caller-supplied configuration directory instead of the one the server resolved for itself. Use this when a consumer scopes a session to its own Copilot home — the SDK's per-session `configDir` override — so the state read matches the directory that session actually uses. An absent or empty `configDir` resolves the server's own home, making this identical to `globalState.load`. The stored credentials are omitted here for the same reason they are omitted from `globalState.load`: a caller that needs an authenticated identity asks the account methods instead, so pointing this at another directory cannot be used to read the credentials kept in it.
        params "Selects the configuration directory whose machine-wide state to read."
        returns "The host's machine-wide state. Every field is optional because a fresh install has recorded nothing yet, so a reader must treat an absent field as `not yet`, never as a negative answer. Stored credentials are deliberately absent from this shape."
        experimental(rpc) pub(crate) async fn load_for_config_dir(&self, params: GlobalStateLoadForConfigDirRequest) -> Result<GlobalStateLoadResult, Error> => "globalState.loadForConfigDir";

        /// Records one top-level key in the host's machine-wide state, the counterpart to `globalState.load`. A host calls this to remember that it has shown an onboarding step, asked a one-off question, or completed a migration, so the next run can skip it. Only the named key is replaced and the rest of the document is preserved, which lets two writers record different flags without overwriting each other; passing no value removes the key instead. Only the keys a host records itself are writable: `appTipShown`, `askedSetupTerminals`, `autoFeedbackLastPromptedAt`, `feedbackNudgeLastShownAt`, `firstLaunchAt`, `recentModelIds`, `sandboxCredentialProxyCaDeclined` and `sandboxOnboardingShown`. Every other key is refused, including `installedPlugins`, the stored credentials, `trustedFolders`, the staff flags and the signed-in accounts. Plugin enablement must use the plugin APIs, which apply repository and managed-policy checks.
        params "A single top-level key to record in the host's machine-wide state. The write replaces only that key and leaves the rest of the document untouched, so two writers recording different one-off flags do not overwrite each other. The stored credential keys cannot be written through this method."
        experimental(rpc) pub(crate) async fn write_key(&self, params: GlobalStateWriteKeyRequest) -> Result<(), Error> => "globalState.writeKey", discard serde::de::IgnoredAny;

        /// Reports whether the normalized state contains any keys and identifies a state file that JSONC recovery cannot read. Credential values and excluded fields never cross this boundary. Hosts use this to report a damaged profile or distinguish an existing profile from a fresh installation, even when every stored field is excluded from globalState.load. An absent or empty configDir uses the server's configured home.
        params "Selects the configuration directory whose machine-wide state to read."
        returns "Read-only state health for hosts that report recovery problems or first-launch status."
        experimental(rpc) pub(crate) async fn get_diagnostics(&self, params: GlobalStateLoadForConfigDirRequest) -> Result<GlobalStateDiagnosticsResult, Error> => "globalState.getDiagnostics";

    }
}

impl<'a> ClientRpcHooks<'a> {
    rpc_methods! { call_client(client);
        /// Discovers hook actions enabled under server-side discovery settings from user, repository, plugin, and managed-policy sources.
        params "Optional project paths and host-exclusion behavior for server-scoped hook discovery."
        returns "Server-discovered hook actions and partial-load diagnostics from user, repository, plugin, and managed-policy sources. Concrete sessions may include additional session-specific hook sources."
        experimental(rpc) pub async fn discover(&self, params: HooksDiscoverRequest) -> Result<HooksDiscoverResult, Error> => "hooks.discover";

        /// Lists user and managed-policy hook actions from the server's configuration, including disabled user actions with their disable keys.
        params "Working directory and optional configuration directory for listing user and managed-policy hook resources."
        returns "User and managed-policy hook actions from the server's configuration, including disabled user actions."
        experimental(rpc) pub(crate) async fn list_resources(&self, params: HooksListResourcesRequest) -> Result<HooksListResourcesResult, Error> => "hooks.listResources";

    }
}

rpc_children! { ClientRpcHost<'a>, client: Client;
    pub fn callbacks(&self) -> ClientRpcHostCallbacks<'a> = "host.callbacks.*";
    pub(crate) fn events(&self) -> ClientRpcHostEvents<'a> = "host.events.*";
    pub fn transports(&self) -> ClientRpcHostTransports<'a> = "host.transports.*";
}

impl<'a> ClientRpcHost<'a> {
    rpc_methods! { call_client(client);
        /// Reads or atomically creates the stable compute UUID used by hosted environments in the selected canonical settings document. Preserves concurrent edits and refuses malformed files or identities.
        params "Select the canonical settings document without normalizing its contents."
        returns "Stable compute identity stored atomically in the canonical settings document."
        experimental(rpc) pub(crate) async fn get_or_create_compute_id(&self, params: UserSettingsDocumentRequest) -> Result<HostComputeIdentityResult, Error> => "host.getOrCreateComputeId";

        /// Publishes an attached resident session for this listener's lifetime without copying it.
        params "Publishes a resident session attached to the listener's owning connection."
        returns "The existing runtime identity and its resource on the listener."
        experimental(rpc) pub async fn publish_session(&self, params: HostPublishSessionRequest) -> Result<HostPublishSessionResult, Error> => "host.publishSession";

        /// Runs the admitted CLI host's private credential lifecycle protocol. The runtime retains each transaction and its displaced registration. Callback admission uses the original connection in this same engine. This is host migration plumbing, not a public credential API.
        params "Private host protocol for one runtime-owned credential transaction. Only the admitted in-process CLI host can use this protocol."
        returns "Projection of the authoritative runtime credential transaction."
        experimental(rpc) pub(crate) async fn credentials(&self, params: HostCredentialLifecycleRequest) -> Result<HostCredentialLifecycleResult, Error> => "host.credentials";

        /// Withdraws a live or dormant application publication from an owned live host and revokes AHP attachments without deleting local session history, worktrees, or ongoing work. Returns false when already absent; rejects nonapplication publications.
        params "Withdraws an application publication without deleting its underlying local session."
        returns "Publication withdrawal outcome; local history, worktrees and ongoing work are preserved."
        experimental(rpc) pub async fn unpublish_session(&self, params: HostUnpublishSessionRequest) -> Result<HostUnpublishSessionResult, Error> => "host.unpublishSession";

        /// Reads the complete advertised live and dormant session catalog of an existing host owned by this connection. Does not start hosting, subscribe to sessions, or guarantee resumability.
        params "Reads a running host's catalog or the runtime's saved default catalog."
        returns "The complete live and dormant advertised catalog, without subscribing to sessions."
        experimental(rpc) pub async fn list_sessions(&self, params: HostListSessionsRequest) -> Result<HostListSessionsResult, Error> => "host.listSessions";

        /// Requests app-owned materialization over the owning SDK participant.
        params "One application-owned session handoff, requested by the supervised hosting participant."
        returns "The resident session the application has materialized on its own connection."
        experimental(rpc) pub(crate) async fn create_session(&self, params: HostSessionCreateRequest) -> Result<HostSessionCreateResult, Error> => "host.createSession";

        /// Releases app ownership retention after AHP detaches.
        params "Ends one participation, not the application's session lifetime."
        returns "Empty acknowledgement for a completed host lifecycle operation."
        experimental(rpc) pub(crate) async fn release_session(&self, params: HostSessionReleaseRequest) -> Result<HostEmptyResult, Error> => "host.releaseSession";

        /// Starts a connection-owned AHP host with explicit localServer and/or githubEnvironment transports as a supervised SDK participant.
        params "Starts a supervised AHP host with at least one explicitly selected transport."
        returns "Listener readiness, returned only after binding and the supervised participant's SDK handshake."
        experimental(rpc) pub async fn start(&self, params: HostStartRequest) -> Result<HostStartResult, Error> => "host.start";

        /// Starts a connection-owned AHP host with explicit localServer and/or githubEnvironment transports as a supervised SDK participant.
        params "Starts a supervised AHP host with at least one explicitly selected transport."
        returns "Listener readiness, returned only after binding and the supervised participant's SDK handshake."
        notes {
            ///
            /// Retains additional response fields without changing [`Self::start`].
        }
        experimental(rpc) pub async fn start_details(&self, params: HostStartRequest) -> Result<HostStartResultDetails, Error> => "host.start";

        /// Starts a connection-owned AHP host with explicit localServer and/or githubEnvironment transports as a supervised SDK participant.
        params "Starts a supervised AHP host with at least one explicitly selected transport."
        returns "Listener readiness, returned only after binding and the supervised participant's SDK handshake."
        notes {
            ///
            /// Accepts [`HostStartOptions`], including inputs added after [`HostStartRequest`].
        }
        experimental(rpc) pub async fn start_with_options(&self, params: HostStartOptions) -> Result<HostStartResult, Error> => "host.start";

        /// Stops a listener owned by this SDK connection and joins its cleanup without deleting sessions.
        params "Stops a connection-owned listener and joins its teardown."
        returns "Empty acknowledgement for a completed host lifecycle operation."
        experimental(rpc) pub async fn dispose(&self, params: HostDisposeRequest) -> Result<HostEmptyResult, Error> => "host.dispose";

        /// Applies supplied session-default fields to this SDK-owned runtime host. Only its original native SDK owner can update defaults. Omitted fields and existing sessions stay unchanged. configDirectory is startup-only and is rejected here. Hosts can resolve policy through the runtime before configuring defaults and starting transports.
        params "Session defaults for an SDK-owned in-process runtime. Omitted values retain runtime defaults.\n\nAuthentication remains with the live auth owner or the SDK's authentication configuration."
        experimental(rpc) pub(crate) async fn configure_session_defaults(&self, params: RuntimeHostConfiguration) -> Result<(), Error> => "host.configureSessionDefaults", discard serde::de::IgnoredAny;

        /// Validates explicit GitHub-account MCP server approvals and retains the native grants on this canonical host. Only the original runtime controller may call this method, before sessions use the policy. Returns the remaining explicit MCP configuration without exporting approval handles.
        params "Explicit GitHub-account approvals for MCP servers supplied by the runtime owner."
        returns "Remaining MCP configuration after the canonical runtime records GitHub-account approvals."
        experimental(rpc) pub(crate) async fn prepare_mcp_github_auth(&self, params: HostPrepareMcpGitHubAuthRequest) -> Result<HostPrepareMcpGitHubAuthResult, Error> => "host.prepareMcpGithubAuth";

        /// Supplies resolved application facts to a runtime started with applicationTelemetry enabled. Only the original SDK controller can configure this process pipeline. Configuration is accepted once, before telemetry initialization completes; credentials remain with the live runtime auth owner.
        params "Application facts for the runtime-owned process telemetry pipeline."
        experimental(rpc) pub(crate) async fn configure_telemetry(&self, params: HostTelemetryConfiguration) -> Result<(), Error> => "host.configureTelemetry", discard serde::de::IgnoredAny;

        /// Publishes the original SDK controller's existing local foreground selection without requesting a UI switch. Null clears selection. Publication requests return an exact cleanup receipt; conditional clears preserve successor selections. Only the original runtime controller can publish, and the selected local session must belong to this host.
        params "The foreground selection already made by the original runtime controller."
        returns "Null by default, or the outcome of an explicit publication or conditional clear."
        experimental(rpc) pub(crate) async fn set_foreground_session(&self, params: HostSetForegroundSessionRequest) -> Result<HostSetForegroundSessionResult, Error> => "host.setForegroundSession";

        /// Retains an existing local session for the original SDK controller independently of foreground selection. The runtime binds the lease to its session generation and controller connection. Controller disconnection releases the lease.
        params "A session retained by the original runtime controller."
        returns "A connection-owned session retention lease."
        experimental(rpc) pub(crate) async fn retain_session(&self, params: HostRetainSessionRequest) -> Result<HostRetainSessionResult, Error> => "host.retainSession";

        /// Releases a retention lease only on its original SDK controller connection. Returns false for a foreign, unknown, or already released lease. Does not close the session.
        params "Release a session retention lease from its original controller connection."
        returns "Whether the caller released its session retention lease."
        experimental(rpc) pub(crate) async fn release_session_retention(&self, params: HostReleaseSessionRetentionRequest) -> Result<HostReleaseSessionRetentionResult, Error> => "host.releaseSessionRetention";

        /// Changes remote creation admission on a host owned by this SDK connection without disconnecting clients. Acknowledgement means subsequent admissions use the new policy; already-admitted creation may complete.
        params "Changes remote session creation admission without disconnecting clients."
        returns "Empty acknowledgement for a completed host lifecycle operation."
        experimental(rpc) pub async fn set_session_creation_policy(&self, params: HostSetSessionCreationPolicyRequest) -> Result<HostEmptyResult, Error> => "host.setSessionCreationPolicy";

        /// Resolves current authenticated credentials and remote-control policy only for the runtime-owned Mission Control hosting participant.
        returns "Private credentials delivered only to a runtime-owned Mission Control hosting participant."
        experimental(rpc) pub(crate) async fn get_environment_credentials(&self) -> Result<HostEnvironmentCredentials, Error> => "host.getEnvironmentCredentials";

        /// Returns listener settings only to the supervised hosting participant over its SDK connection.
        returns "Normalized listener settings delivered only to the supervised hosting participant."
        experimental(rpc) pub(crate) async fn get_configuration(&self) -> Result<HostConfiguration, Error> => "host.getConfiguration";

        /// Resolves the host account credential without applying Mission Control transport policy, only for its supervised GitHub hosting participant.
        returns "Private credentials delivered only to a runtime-owned Mission Control hosting participant."
        experimental(rpc) pub(crate) async fn get_authentication_credentials(&self) -> Result<HostEnvironmentCredentials, Error> => "host.getAuthenticationCredentials";

        /// Validates a decrypted admission credential through the owning application, only for its supervised custom-authentication participant.
        params "A decrypted credential presented by a supervised hosting participant."
        returns "Validated admission credential, or null when the application rejects it."
        experimental(rpc) pub(crate) async fn authenticate(&self, params: HostAuthenticateRequest) -> Result<HostAuthenticateResult, Error> => "host.authenticate";

        /// Cancels a supervised participant's pending admission validation.
        params "Cancels a pending validation on the supervised participant's connection."
        returns "Empty acknowledgement for a completed host lifecycle operation."
        experimental(rpc) pub(crate) async fn cancel_authentication(&self, params: HostCancelAuthenticationRequest) -> Result<HostEmptyResult, Error> => "host.cancelAuthentication";

        /// Reports a supervised hosting participant's bound AHP endpoint after its SDK handshake.
        params "Readiness reported by the supervised hosting participant on its own SDK connection."
        returns "Empty acknowledgement for a completed host lifecycle operation."
        experimental(rpc) pub(crate) async fn ready(&self, params: HostReadyRequest) -> Result<HostEmptyResult, Error> => "host.ready";

    }
}

impl<'a> ClientRpcHostCallbacks<'a> {
    rpc_methods! { call_client(client);
        /// Registers narrow foreground and controller-local spawn callbacks on the original SDK-owned runtime connection. Other connections cannot register them. Replaces this owner's previous registration and cancels its pending callbacks. Omitted flags disable their callback; disabling both clears the registration. The runtime keeps canonical session ownership.
        params "Callbacks supplied by the original SDK-owned runtime controller."
        experimental(rpc) pub async fn register(&self, params: HostCallbacksRegisterRequest) -> Result<(), Error> => "host.callbacks.register", discard serde::de::IgnoredAny;

        /// Updates application callback capabilities only on the original SDK runtime controller. Omitted flags preserve their current values; false disables the selected callback. This registration does not change foreground or spawn callbacks. The runtime retains session and process ownership.
        params "Application callbacks from the original SDK-owned runtime controller."
        experimental(rpc) pub(crate) async fn register_application(&self, params: HostApplicationCallbacksRegisterRequest) -> Result<(), Error> => "host.callbacks.registerApplication", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcHostEvents<'a> {
    rpc_methods! { call_client(client);
        /// Resolves after the runtime sends this connection every host.event notification emitted before the request, so a client that reads notifications in order has received them first. Session-scoped events held behind a pending create or resume response stay held. Marked internal because it exists to carry the CLI host-event barrier off the napi boundary.
        experimental(rpc) pub(crate) async fn flush(&self) -> Result<(), Error> => "host.events.flush", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcHostTransports<'a> {
    rpc_methods! { call_client(client);
        /// Starts a runtime-owned JSON-RPC or ACP transport on this connection's existing engine. Requires native SDK host-controller admission; ordinary protocol clients cannot start listeners. The runtime owns connections and cleanup.
        params "Starts a transport on the caller's existing runtime host. Requires private admission of the owning native SDK connection."
        returns "A transport that is ready to accept requests on the existing runtime engine."
        experimental(rpc) pub async fn start(&self, params: HostTransportStartRequest) -> Result<HostTransportStartResult, Error> => "host.transports.start"
            { self.client.start_host_transport(params, tokio_util::sync::CancellationToken::new()) };

        /// Cancels this operation without closing other transports.
        /// A canceled start waits for its response and stops any returned listener.
        /// Dropping this future also cleans up a late successful start.
        pub async fn start_with_cancellation(&self, params: HostTransportStartRequest, cancellation: tokio_util::sync::CancellationToken) -> Result<HostTransportStartResult, Error>
            { self.client.start_host_transport(params, cancellation) };

        /// Stops a transport owned by this SDK connection and waits for its connections to finish cleanup. Does not stop the runtime host or other transports.
        params "Selects a transport owned by this SDK connection."
        returns "Empty acknowledgement for a completed host lifecycle operation."
        experimental(rpc) pub async fn stop(&self, params: HostTransportRequest) -> Result<HostEmptyResult, Error> => "host.transports.stop";

        /// Waits for an owned transport to end and reports transport failures. Waiting does not request shutdown; owner disconnection or runtime shutdown stops the transport.
        params "Selects a transport owned by this SDK connection."
        returns "Empty acknowledgement for a completed host lifecycle operation."
        experimental(rpc) pub async fn wait(&self, params: HostTransportRequest) -> Result<HostEmptyResult, Error> => "host.transports.wait";

        /// Cancels this operation without closing other transports.
        pub async fn wait_with_cancellation(&self, params: HostTransportRequest, cancellation: tokio_util::sync::CancellationToken) -> Result<HostEmptyResult, Error>
            { self.client.wait_host_transport(params, cancellation) };

    }
}

impl<'a> ClientRpcInstructions<'a> {
    rpc_methods! { call_client(client);
        /// Returns the prompt the `init` command runs to author repository instructions. A host offering its own initialize action sends this text so the instructions it produces match the ones the CLI produces. The text is fixed for a build and depends on no configuration, session or repository.
        returns "The prompt the init command runs."
        experimental(rpc) pub(crate) async fn get_init_prompt(&self) -> Result<InstructionsInitPromptResult, Error> => "instructions.getInitPrompt";

        /// Discovers instruction sources across user, repository, and plugin sources.
        params "Optional project paths to include in instruction discovery."
        returns "Instruction sources discovered across user, repository, and plugin sources."
        experimental(rpc) pub async fn discover(&self, params: InstructionsDiscoverRequest) -> Result<ServerInstructionSourceList, Error> => "instructions.discover";

        /// Discovers the instruction sources for one caller-named location and returns them in the order the runtime applies them. `discover` answers for a set of project paths and derives the rest of its scope itself; this one instead takes every argument from the caller — the extra directories to scan and whether to descend into nested instruction files — and honors them as given. It also includes instruction directories from trusted repository settings, matching native repository discovery. Use it when the caller knows its own scope and no session exists to derive that scope from, such as a host reporting how many instruction files a directory contributes before any session starts. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on.
        params "Explicit discovery arguments for one location, supplied by the caller rather than derived from a session."
        returns "Instruction sources discovered across user, repository, and plugin sources."
        experimental(rpc) pub(crate) async fn discover_repo_sources(&self, params: InstructionsDiscoverRepoSourcesRequest) -> Result<ServerInstructionSourceList, Error> => "instructions.discoverRepoSources";

        /// Returns the canonical files and directories where a client may create custom instructions that the runtime will recognize, including ones that do not exist yet. Repository targets become active once created.
        params "Optional project paths to include when enumerating instruction discovery targets."
        returns "Canonical files and directories where custom instructions can be created so the runtime will recognize them."
        experimental(rpc) pub async fn get_discovery_paths(&self, params: InstructionsGetDiscoveryPathsRequest) -> Result<InstructionDiscoveryPathList, Error> => "instructions.getDiscoveryPaths";

        /// Drops the runtime's in-memory cache of discovered custom instructions so the next discovery reads them from disk again. A host calls this after it changes instruction files, or after it trusts a folder whose instructions an earlier discovery skipped, so that a session started afterwards sees the current files instead of a cached earlier answer. The call performs no I/O of its own and removes nothing from disk; it only invalidates, so the cost lands on the next discovery.         Returns once the cache is clear, which is what lets a caller order a session start after it. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on.
        experimental(rpc) pub(crate) async fn clear_cache(&self) -> Result<(), Error> => "instructions.clearCache", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcLlmInference<'a> {
    rpc_methods! { call_client(client);
        /// Registers an SDK client as the LLM inference callback provider.
        returns "Indicates whether the calling client was registered as the LLM inference provider."
        experimental(rpc) pub async fn set_provider(&self) -> Result<LlmInferenceSetProviderResult, Error> => "llmInference.setProvider";

        /// Delivers the response head (status + headers) for an in-flight request, correlated by the requestId the runtime supplied in httpRequestStart. Must be called exactly once per request before any httpResponseChunk frames.
        params "Response head."
        returns "Whether the start frame was accepted."
        experimental(rpc) pub async fn http_response_start(&self, params: LlmInferenceHttpResponseStartRequest) -> Result<LlmInferenceHttpResponseStartResult, Error> => "llmInference.httpResponseStart";

        /// Delivers a body byte range (or a terminal transport error) for an in-flight response, correlated by requestId. Set `end` true on the last chunk. When `error` is set the response terminates with a transport-level failure and the runtime raises an APIConnectionError.
        params "A response body chunk or terminal error."
        returns "Whether the chunk was accepted."
        experimental(rpc) pub async fn http_response_chunk(&self, params: LlmInferenceHttpResponseChunkRequest) -> Result<LlmInferenceHttpResponseChunkResult, Error> => "llmInference.httpResponseChunk";

    }
}

impl<'a> ClientRpcLocalModels<'a> {
    rpc_methods! { call_client(client);
        /// Configures this SDK connection's local model manager. Runtime admission, credentials, jobs, files, progress, and cancellation remain connection-owned. A source session supplies live registration and selection without extending its lifetime.
        params "Host preferences for its connection-owned manager, not authorization claims."
        returns "Snapshot and transient notifications for one connection-owned manager."
        experimental(rpc) pub async fn configure(&self, params: LocalModelsConfigureRequest) -> Result<LocalModelsSnapshot, Error> => "localModels.configure";

        /// Reads this connection's local model state without scanning files or contacting a registry. Does not expose another connection's jobs.
        returns "Snapshot and transient notifications for one connection-owned manager."
        experimental(rpc) pub async fn inspect(&self) -> Result<LocalModelsSnapshot, Error> => "localModels.inspect";

        /// Waits for a newer local model revision and returns current state plus unacknowledged host notifications. Only this SDK connection's manager is visible. Connection closure cancels the wait.
        params "Acknowledged position in this connection's manager updates."
        returns "Snapshot and transient notifications for one connection-owned manager."
        experimental(rpc) pub async fn watch(&self, params: LocalModelsWatchRequest) -> Result<LocalModelsSnapshot, Error> => "localModels.watch";

        /// Scans this connection's model files and schedules a catalog refresh under its current preferences and runtime admission.
        params "Catalog refresh intent."
        experimental(rpc) pub async fn refresh(&self, params: LocalModelsRefreshRequest) -> Result<(), Error> => "localModels.refresh", discard serde::de::IgnoredAny;

        /// Loads the local model catalog under the background policy without repeating a completed successful fetch for unchanged access.
        experimental(rpc) pub async fn prefetch(&self) -> Result<(), Error> => "localModels.prefetch", discard serde::de::IgnoredAny;

        /// Resolves current artifact access and resource requirements without changing the caller's descriptor or starting a download.
        params "A model returned by this connection's catalog."
        returns "Runtime catalog entry, including installation and inference metadata."
        experimental(rpc) pub async fn prepare(&self, params: LocalModelsModelRequest) -> Result<LocalModelDescriptor, Error> => "localModels.prepare";

        /// Downloads, updates, or repairs a model through runtime-owned acquisition, registration, activation, and compensation. The connection-owned job can finish its saved registration after its source session closes. The call completes with that job.
        params "Setup intent for one catalog model."
        experimental(rpc) pub async fn setup(&self, params: LocalModelsSetupRequest) -> Result<(), Error> => "localModels.setup", discard serde::de::IgnoredAny;

        /// Removes a managed model's live and saved registration and local files under the connection-owned family lease. Preserves files if registration cleanup cannot safely finish.
        params "A model returned by this connection's catalog."
        experimental(rpc) pub async fn delete_model(&self, params: LocalModelsModelRequest) -> Result<(), Error> => "localModels.deleteModel", discard serde::de::IgnoredAny;

        /// Requests cancellation of this connection's setup job for the given catalog identifier. An identifier never grants access to another connection's jobs.
        params "Identifier of a job or notice owned by this connection."
        experimental(rpc) pub async fn cancel(&self, params: LocalModelsModelIdRequest) -> Result<(), Error> => "localModels.cancel", discard serde::de::IgnoredAny;

        /// Cancels this connection's active setup jobs and waits for their cleanup. Removal jobs finish instead of stopping halfway through registration cleanup.
        experimental(rpc) pub async fn cancel_all(&self) -> Result<(), Error> => "localModels.cancelAll", discard serde::de::IgnoredAny;

        /// Dismisses one notice from this connection's local model state.
        params "Identifier of a job or notice owned by this connection."
        experimental(rpc) pub async fn dismiss_notice(&self, params: LocalModelsModelIdRequest) -> Result<(), Error> => "localModels.dismissNotice", discard serde::de::IgnoredAny;

    }
}

rpc_children! { ClientRpcLogging<'a>, client: Client;
    pub fn file(&self) -> ClientRpcLoggingFile<'a> = "logging.file.*";
    pub(crate) fn runtime(&self) -> ClientRpcLoggingRuntime<'a> = "logging.runtime.*";
}

impl<'a> ClientRpcLoggingFile<'a> {
    rpc_methods! { call_client(client);
        /// Opens the exact file target granted out of band to this SDK connection by its native host. Requests cannot select paths. The resource closes on disconnect.
        params "Opens the exact output target granted by the native host, never a request-selected path."
        returns "Identifies a file logger owned by the originating SDK connection generation."
        experimental(rpc) pub async fn open(&self, params: FileLogOpenRequest) -> Result<FileLogResource, Error> => "logging.file.open";

        /// Appends a redacted record through the runtime logger. Await writes in order before flushing or closing.
        params "Appends a redacted record to an owned file logger."
        experimental(rpc) pub async fn write(&self, params: FileLogWriteRequest) -> Result<(), Error> => "logging.file.write", discard serde::de::IgnoredAny;

        /// Waits for preceding writes to reach the owned file and reports writer failures.
        params "Identifies a file logger owned by the originating SDK connection generation."
        experimental(rpc) pub async fn flush(&self, params: FileLogResource) -> Result<(), Error> => "logging.file.flush", discard serde::de::IgnoredAny;

        /// Flushes and closes the owned file logger, reporting flush errors even when closing succeeds. The identifier cannot be reused.
        params "Identifies a file logger owned by the originating SDK connection generation."
        experimental(rpc) pub async fn close(&self, params: FileLogResource) -> Result<(), Error> => "logging.file.close", discard serde::de::IgnoredAny;

        /// Returns the AHP companion file of an owned process log once its writer has created it, and fails with a recorded write failure. Marked internal because it exists to carry the CLI's incoming-connections log display off the napi boundary.
        params "Identifies a file logger owned by the originating SDK connection generation."
        returns "The AHP companion log of an owned process log."
        experimental(rpc) pub(crate) async fn ahp_path(&self, params: FileLogResource) -> Result<FileLogAhpPathResult, Error> => "logging.file.ahpPath";

    }
}

impl<'a> ClientRpcLoggingRuntime<'a> {
    rpc_methods! { call_client(client);
        /// Starts forwarding the runtime's own tracing records to the trusted CLI host as log host events, for a host that has no runtime-written process log. The first call sets the level; later calls do nothing. Marked internal because it exists to carry the CLI's runtime log sink off the napi boundary.
        params "Forwards the runtime's own `tracing` records to the calling host."
        experimental(rpc) pub(crate) async fn forward(&self, params: RuntimeLogForwardRequest) -> Result<(), Error> => "logging.runtime.forward", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcLsp<'a> {
    rpc_methods! { call_client(client);
        /// Reads the process-wide language-server inventory for a working directory without starting servers. Uses the host configuration home and persisted workspace trust.
        params "Parameters for a process-wide, read-only language-server inventory."
        returns "Runtime-owned configuration inventory and configuration diagnostics."
        experimental(rpc) pub async fn list(&self, params: LspGlobalConfigurationRequest) -> Result<LspConfigurationSnapshot, Error> => "lsp.list";

    }
}

rpc_children! { ClientRpcManagedSettings<'a>, client: Client;
    pub fn permissions(&self) -> ClientRpcManagedSettingsPermissions<'a> = "managedSettings.permissions.*";
}

impl<'a> ClientRpcManagedSettings<'a> {
    rpc_methods! { call_client(client);
        /// Discovers device-managed settings the way the runtime's own device layer does, and reports the sandbox floor and the load outcome alongside the validated document. This differs from `managedSettings.read` in three ways a policy-enforcing host depends on: a document that validates to an empty object is reported as absent rather than as an empty policy, a discovery error does not suppress a document that still validates, and a failure is reported as a flag rather than only as error text. Hosts that compose the device layer into an effective policy use this, because `managedSettings.read` cannot distinguish "no device policy" from "device policy could not be read" and would silently hand the user's own layer the win.
        returns "The device-managed settings layer, with the sandbox floor and the load outcome a host needs to compose it into an effective policy."
        experimental(rpc) pub(crate) async fn read_device(&self) -> Result<ManagedSettingsReadDeviceResult, Error> => "managedSettings.readDevice";

        /// Retains the supplied managed layers as this runtime process's startup policy and re-applies the result to every live session. Hosts that own their own short-lived process policy use this, so a guarded mutation is checked against the policy the host actually fetched. Retaining is a whole-process replacement rather than a merge, so a host that already resolved a good policy must not retain a partial one over it. The failure flags are honest inputs rather than assumptions: reporting a fetch or load that failed keeps the layers already retained, and the interim fail-closed state, instead of clearing them.
        params "The managed layers to retain as this process's startup policy, with the outcome of fetching each one."
        experimental(rpc) pub(crate) async fn retain_policy(&self, params: ManagedSettingsRetainPolicyParams) -> Result<(), Error> => "managedSettings.retainPolicy", discard serde::de::IgnoredAny;

        /// Stamps an effective managed policy's individually-controlled entries onto a user settings document, returning the settings a host should actually act on. The managed layer wins on every plugin spec and marketplace name it names, and leaves everything it does not name as the user wrote it. Hosts use this rather than merging the two documents themselves, because the merge is per entry rather than per document and a whole-document overlay would either discard the user's unmanaged entries or let a user entry outrank a managed one. Omitting the managed layer returns the settings unchanged, which is what an unmanaged host wants. Rejects when either document is present but is not a JSON object rather than treating it as absent, since silently dropping a malformed policy hands the user's layer the win on exactly the entries the policy exists to control.
        params "A user settings document and the effective managed policy whose controlled entries should be stamped onto it."
        returns "The user settings with the managed layer's controlled entries stamped on."
        experimental(rpc) pub(crate) async fn apply_controls(&self, params: ManagedSettingsApplyControlsParams) -> Result<ManagedSettingsApplyControlsResult, Error> => "managedSettings.applyControls";

        /// Validates the managed settings a client is supplying for a session it is about to open, and returns them reduced to the keys a client is allowed to set. A client-supplied policy is not the same thing as an administrator's: it may only narrow permissions, so this accepts `permissions` and rejects every other key outright rather than ignoring it. Rejecting is the point — a host that silently dropped an unsupported key would report a policy as applied while running without it. Hosts call this before opening the session rather than letting the open fail, so a malformed policy is reported against the request that carried it. The runtime applies the same rule again when the session starts, so this cannot be used to smuggle a wider document past it. An accepted document that sets nothing comes back as an empty object, which is distinct from supplying nothing at all.
        params "The client-supplied managed settings to validate and normalize. Omitting them is valid and yields no policy."
        returns "The accepted managed settings, reduced to the keys a client is allowed to set."
        experimental(rpc) pub(crate) async fn parse_client_value(&self, params: ManagedSettingsParseClientValueParams) -> Result<ManagedSettingsParseClientValueResult, Error> => "managedSettings.parseClientValue";

        /// Composes the supplied server, device/MDM, device sandbox floor and policy-helper layers into the single effective managed policy a host should enforce, resolving each key across the layers by the runtime's own precedence rules. Hosts that assemble managed layers themselves use this so their precedence matches the runtime's exactly instead of reimplementing it. The composition is not a pure function of its inputs: an advisory sandbox force-on that arrived over the server channel is declined when this host cannot run a sandbox, so the result reflects the runtime host's capabilities, and the returned settings carry `sandboxAdvisoryFloorDeclined: true` when that happened. Enforced channels (device/MDM and policy helper) are never declined, and a server force-on carrying `failIfUnavailable` is preserved so the session fails loudly instead of quietly running unsandboxed. Rejects when a supplied layer is present but is not a JSON object, rather than treating it as unmanaged, because silently dropping a malformed policy would hand the user's own layer the win on exactly the keys the policy exists to control.
        params "The managed-settings layers to compose into an effective policy. Every layer is optional; omitting all of them yields no effective policy."
        returns "The effective managed policy composed from the supplied layers."
        experimental(rpc) pub(crate) async fn resolve_effective_value(&self, params: ManagedSettingsResolveEffectiveValueParams) -> Result<ManagedSettingsResolveEffectiveValueResult, Error> => "managedSettings.resolveEffectiveValue";

        /// Decides what a host must do to its bypass-permissions state after a managed-policy resolution lands, given the state already in force and the account now signed in. A host holds two pieces of state — which layer disabled bypass mode, and for a server-delivered disable, the account it was pinned to — and cannot decide the next step from the new policy alone. Three rules make that so, and each one is a control rather than a preference. A device/MDM disable outranks the account, so a later server answer never lifts it. An unknown policy, which is what a failed fetch or a refusal this build cannot enforce yields, preserves whatever is in force instead of reverting to permissive. And a server disable is lifted only when the account it was pinned to is no longer the signed-in one, which is what makes signing in to an unrestricted account recover without a restart while a reconnect on the same restricted account does not. Hosts call this rather than reimplementing it because getting the pinning backwards either strands a disable on an account that never carried one or drops one that still applies. `setDisabledState` is omitted when the host must leave its stored flag untouched, which is distinct from being told to set it to false.
        params "The bypass-permissions state a host holds today, the account now signed in, and what the managed-policy resolution said."
        returns "The bypass-permissions state a host should hold after the resolution, and what it must do to get there."
        experimental(rpc) pub(crate) async fn resolve_bypass_disable_transition(&self, params: ManagedSettingsResolveBypassDisableTransitionParams) -> Result<ManagedSettingsResolveBypassDisableTransitionResult, Error> => "managedSettings.resolveBypassDisableTransition";

        /// Resolves managed (enterprise policy) settings for a host from every layer at once: the account's server-delivered policy, the device/MDM layer, and a platform policy helper. Hosts use this instead of fetching and composing the layers themselves, because the per-layer precedence and the fail-closed rules that apply when a layer cannot be confirmed are the runtime's own and must match the policy a session will later enforce. It does not retain or apply anything to process-global policy state, so a host may call it before any session exists — which is the point, since plugin activation and one-shot commands resolve policy before a session is available to carry it. The returned per-layer outcome flags are load-bearing rather than diagnostic: a host must distinguish an unmanaged device from a managed device whose policy could not be confirmed, and apply its fail-closed gates in the second case. Reports its diagnostics in `logMessages` rather than logging them, so a host that runs before a log sink exists still sees them.
        params "Inputs describing the host and account an ingestion should resolve managed policy for."
        returns "The managed policy layers an ingestion resolved, together with the per-layer outcome flags a host needs to decide how much to trust the result. The flags are reported rather than folded into the settings because a host must be able to distinguish an unmanaged device from a managed device whose policy could not be confirmed, and apply its fail-closed gates in the second case."
        experimental(rpc) pub(crate) async fn ingest(&self, params: ManagedSettingsIngestParams) -> Result<ManagedSettingsIngestResult, Error> => "managedSettings.ingest";

        /// Resolves managed policy and retains its complete authoritative layers and fail-closed decisions for a trusted host that owns process startup policy. Unlike a separate ingest followed by retainPolicy, this keeps typed network restrictions, permission floors, helper authority, and source provenance inside the runtime. One-shot plugin hosts use the returned effective policy before guarded mutations. Session-owning hosts should use normal session policy resolution instead.
        params "Inputs describing the host and account an ingestion should resolve managed policy for."
        returns "The resolved host policy and the separate outcome of retaining it. A read-only host may display the ingestion after a retention failure; mutation hosts must stop."
        experimental(rpc) pub(crate) async fn ingest_and_retain(&self, params: ManagedSettingsIngestParams) -> Result<ManagedSettingsIngestAndRetainResult, Error> => "managedSettings.ingestAndRetain";

        /// Resolves the managed (enterprise policy) settings a host must enforce from startup, and judges the account against the enterprise sign-in pin in the same pass. This composes the layers the way `managedSettings.ingest` does and then answers the two questions a host cannot answer for itself: which fail-closed floors apply when a layer could not be confirmed, and whether this credential is allowed to sign in at all. The sign-in verdict is the reason a host must not assemble this itself from `managedSettings.ingest` — a pinned organization is an access control, and a host that composed the layers but skipped the pin would let a developer sign in with a personal or another enterprise's account and escape every control that keys off the signed-in identity. The verdict is computed on every resolution, including one that is not retained, so declining to apply policy never widens access. Set `retainAndApply` to keep the resolved policy as this runtime process's startup policy; leave it false to resolve without side effects.
        params "Inputs describing the host and account a startup policy resolution should run for. Mirrors `managedSettings.ingest`, and adds the decision of whether the resolved policy is retained for this runtime process."
        returns "The startup policy a resolution composed, the per-layer outcome flags a host needs to decide how much to trust it, and the enterprise sign-in verdict for the credential it ran against. The flags are reported rather than folded into the settings because a host must distinguish an unmanaged device from a managed device whose policy could not be confirmed, and apply its fail-closed gates in the second case."
        experimental(rpc) pub(crate) async fn resolve_startup_policy(&self, params: ManagedSettingsResolveStartupPolicyParams) -> Result<ManagedSettingsResolveStartupPolicyResult, Error> => "managedSettings.resolveStartupPolicy";

        /// Resolves the managed `remoteControl` policy for an account on its own, for a host deciding whether a remote-control session may start. Composes the same layers as `managedSettings.ingest` and returns only that one key, so a host does not have to know which layer won. An absent policy means the account is unmanaged for this capability and the host may proceed; that default is safe only while absence really does mean "no policy", so a service refusal that says an account policy exists which this client is too old to enforce resolves to an explicit disabled policy instead of to absence. A resolution that cannot be completed is rejected rather than answered as absence, for the same reason.
        params "Inputs describing the host and account whose managed remote-control policy should be resolved. Mirrors `managedSettings.ingest`, and deliberately carries no retention decision: reading this gate never becomes this runtime process's startup policy."
        returns "The managed remote-control policy in force for an account, if any. An absent policy means the account is unmanaged for this capability, which a host reads as allowed — so absence here is a positive statement that no policy applies, never a stand-in for a resolution that failed. A resolution that cannot be completed is rejected instead."
        experimental(rpc) pub(crate) async fn load_remote_control(&self, params: ManagedSettingsLoadRemoteControlParams) -> Result<ManagedSettingsLoadRemoteControlResult, Error> => "managedSettings.loadRemoteControl";

        /// Evaluates the device-channel enterprise sign-in pin (MDM plist, registry, or managed-settings file) against a credential, without resolving any server-delivered policy. This is the gate an entry point runs before it branches, and the only one that can refuse a developer's first sign-in: it is local, needs no credential, and a server-delivered pin only ever reaches accounts already inside the organization. It fails closed by construction — a discovery that cannot determine whether a pin exists refuses rather than allows, because a control that fails open under a triggerable condition is not a control. Hosts that also want the server channel should call `managedSettings.resolveStartupPolicy`, which folds both channels into one verdict.
        params "The credential and environment to evaluate the device-channel sign-in pin against."
        returns "The verdict of the `forceLoginOrgs` enterprise sign-in pin for one credential. A managed device may pin Copilot to an approved set of GitHub organizations so a developer cannot sign in with a personal — or another enterprise's — account and escape every control that keys off the signed-in identity. A host must refuse to proceed when `allowed` is false; the remaining fields explain the refusal rather than qualifying it."
        experimental(rpc) pub(crate) async fn resolve_device_force_login_orgs_gate(&self, params: ManagedSettingsResolveDeviceForceLoginOrgsGateParams) -> Result<ForceLoginOrgsDecision, Error> => "managedSettings.resolveDeviceForceLoginOrgsGate";

        /// Discovers device-managed settings from production MDM and managed-file sources, validates them against the runtime-owned managed-settings schema, and returns the canonical JSON without requiring a session. `managedSettings.resolve` returns the same device settings together with the account's server policy.
        returns "Validated device-managed settings discovered before a session exists."
        experimental(rpc) pub async fn read(&self) -> Result<ManagedSettingsReadResult, Error> => "managedSettings.read";

        /// Force-refreshes enterprise managed settings for every account: wipes the persistent server-policy cache (the whole `<cacheHome>/managed-settings` directory) and drops this runtime process's in-memory retained server policy. It does not itself fetch policy — the effect is that the next time a session resolves managed settings for an account, that resolution re-fetches the account's org policy from the network instead of serving a cached response. Note that `managedSettings.read` returns only device/MDM settings and never triggers the account server-policy fetch, so a host implementing "sync account policy" should call `managedSettings.resolve` or start a fresh session resolution rather than treat a subsequent `managedSettings.read` as the refreshed org policy. Mirrors the invalidation a sign-out performs, broadened from the one signing-out account to all of them; device/MDM layers describe the machine, not the account, and are left untouched. Rejects if the on-disk cache cannot be removed.
        experimental(rpc) pub async fn clear_cache(&self) -> Result<(), Error> => "managedSettings.clearCache", discard serde::de::IgnoredAny;

        /// Resolves the effective enterprise managed settings without a session, from the device channel and, when an account is available, the account's server policy through the same per-account cache sessions use. A cached server policy less than an hour old is used without a fetch; otherwise the policy is fetched, and when the fetch fails a cached policy up to 24 hours old is used instead, unless `forceRemoteSettingsRefresh` requires a live fetch. With no account requested or signed in, it reports device policy only; signing out removes the account's cached policy. It can fetch server policy over the network when the cache is stale, so call it off latency-critical paths such as startup rather than before listing models. The policy helper is not run. `layers` lists each channel's document before merging, and `values` and `meta` carry typed effective values and their lock state for the keys typed so far.
        returns "Effective enterprise managed settings for an account, resolved without a session."
        experimental(rpc) pub async fn resolve(&self) -> Result<ManagedSettingsResolveResult, Error> => "managedSettings.resolve";

        /// Resolves the effective enterprise managed settings without a session, from the device channel and, when an account is available, the account's server policy through the same per-account cache sessions use. A cached server policy less than an hour old is used without a fetch; otherwise the policy is fetched, and when the fetch fails a cached policy up to 24 hours old is used instead, unless `forceRemoteSettingsRefresh` requires a live fetch. With no account requested or signed in, it reports device policy only; signing out removes the account's cached policy. It can fetch server policy over the network when the cache is stale, so call it off latency-critical paths such as startup rather than before listing models. The policy helper is not run. `layers` lists each channel's document before merging, and `values` and `meta` carry typed effective values and their lock state for the keys typed so far.
        params "Optional opaque account selection or GitHub token whose managed settings are resolved."
        returns "Effective enterprise managed settings for an account, resolved without a session."
        experimental(rpc) pub async fn resolve_with_params(&self, params: ManagedSettingsResolveRequest) -> Result<ManagedSettingsResolveResult, Error> => "managedSettings.resolve";

        /// Returns the managed-settings authoring JSON schema with descriptive `x-composition` annotations aligned with the shared settings-engine vocabulary. These annotations are not a complete runtime composition contract: model, effortLevel, and contextTier remain coupled. Use `managedSettings.compose` for the runtime's effective result. Performs no I/O.
        returns "The authoring JSON schema for managed settings recognized by this runtime."
        experimental(rpc) pub async fn schema(&self) -> Result<ManagedSettingsSchemaResult, Error> => "managedSettings.schema";

        /// Validates a candidate managed-settings document the way the runtime validates delivered policy, without applying it. Reports errors that would reject the document, warnings for content the runtime ignores, and the canonical document it would apply. Document text nested more than 64 levels deep is rejected. Performs no I/O.
        params "A candidate managed-settings document to validate without applying it."
        returns "Result of validating a managed-settings document."
        experimental(rpc) pub async fn validate(&self, params: ManagedSettingsValidateRequest) -> Result<ManagedSettingsValidateResult, Error> => "managedSettings.validate";

        /// Merges candidate managed-settings documents for the device, server, and policy-helper channels into the effective settings the runtime would enforce on this host, using the same precedence and composition rules as live resolution, without applying them. Like live resolution, a server's advisory sandbox force-enable is declined on a host that cannot run the sandbox. Does not fetch policy or read policy files, but may perform blocking OS or subprocess probes for sandbox support. Preview documents are limited to 1 MiB and 64 levels of nesting.
        params "Candidate managed-settings documents to merge without applying them."
        returns "The effective managed settings the runtime would enforce for the given documents, in the same shape `managedSettings.resolve` returns."
        experimental(rpc) pub async fn compose(&self, params: ManagedSettingsComposeRequest) -> Result<ManagedSettingsComposeResult, Error> => "managedSettings.compose";

    }
}

impl<'a> ClientRpcManagedSettingsPermissions<'a> {
    rpc_methods! { call_client(client);
        /// Pure, sessionless evaluation of operations against a supplied permissionsContext. Performs no policy discovery, I/O, prompting, navigation, permission grants, or sandbox changes. Obtain the context from managedSettings.resolve or session.managedSettings.get, or reuse an in-memory context. Results preserve input order and duplicates. Consumers must block deny, obtain approval for ask, and use their normal permission flow for unmanaged. Unknown policy returns failClosed with every operation denied. This is not a substitute for user permissions or other security controls.
        params "Managed policy context and ordered operations for pure, sessionless evaluation."
        returns "Ordered managed permission verdicts and the supplied policy's fail-closed posture."
        experimental(rpc) pub async fn evaluate(&self, params: ManagedPermissionsEvaluateRequest) -> Result<ManagedPermissionsEvaluateResult, Error> => "managedSettings.permissions.evaluate";

    }
}

rpc_children! { ClientRpcMcp<'a>, client: Client;
    pub(crate) fn computer_use(&self) -> ClientRpcMcpComputerUse<'a> = "mcp.computerUse.*";
    pub fn config(&self) -> ClientRpcMcpConfig<'a> = "mcp.config.*";
    pub(crate) fn github(&self) -> ClientRpcMcpGitHub<'a> = "mcp.github.*";
    pub fn installations(&self) -> ClientRpcMcpInstallations<'a> = "mcp.installations.*";
    pub(crate) fn oauth(&self) -> ClientRpcMcpOauth<'a> = "mcp.oauth.*";
    pub(crate) fn registry(&self) -> ClientRpcMcpRegistry<'a> = "mcp.registry.*";
    pub fn secrets(&self) -> ClientRpcMcpSecrets<'a> = "mcp.secrets.*";
}

impl<'a> ClientRpcMcp<'a> {
    rpc_methods! { call_client(client);
        /// Discovers MCP servers from user, workspace, plugin, and builtin sources.
        params "Optional working directory used as context for MCP server discovery."
        returns "MCP servers discovered from user, workspace, plugin, and built-in sources."
        experimental(rpc) pub async fn discover(&self, params: McpDiscoverRequest) -> Result<McpDiscoverResult, Error> => "mcp.discover";

        /// Discovers MCP servers from user, workspace, plugin, and builtin sources.
        params "Optional working directory used as context for MCP server discovery."
        returns "MCP servers discovered from user, workspace, plugin, and built-in sources."
        notes {
            ///
            /// Accepts [`McpDiscoverOptions`], including inputs added after [`McpDiscoverRequest`].
        }
        experimental(rpc) pub async fn discover_with_options(&self, params: McpDiscoverOptions) -> Result<McpDiscoverResult, Error> => "mcp.discover";

        /// Lists the MCP servers the runtime supplies itself, so a host that disables the built-ins wholesale suppresses exactly the set the runtime would otherwise add. The names are fixed for a build and depend on no configuration, session or account.
        returns "Names of the MCP servers the runtime supplies itself."
        experimental(rpc) pub(crate) async fn list_builtin_server_names(&self) -> Result<McpListBuiltinServerNamesResult, Error> => "mcp.listBuiltinServerNames";

        /// Resolves built-in GitHub MCP exposure, source attribution, and workspace restrictions. Optionally builds a secretless descriptor through the calling connection's authentication owner. IDE and ACP hosts use this before session creation. Policy-only requests do not resolve credentials or probe the host.
        params "Resolve GitHub MCP exposure and optionally build a secretless server descriptor."
        returns "Effective GitHub MCP configuration and override attribution."
        experimental(rpc) pub(crate) async fn resolve_git_hub_config(&self, params: McpResolveGitHubConfigRequest) -> Result<McpResolveGitHubConfigResult, Error> => "mcp.resolveGitHubConfig";

        /// Reports whether the gh-replaceable GitHub MCP tools may be clipped for a session, which a host feeds back as the `excludeGhReplaceableTools` build option. The tools are redundant only when the session can reach a shell *and* the host has the `gh` that would replace them, so both halves are decided here. The shell half runs the platform shell tool through the runtime's own tool-filter matcher, so entry forms like `builtin:bash` and `builtin:*` behave exactly as they do when a session builds its tool catalog. The host half probes for `gh`, and is skipped entirely when the filters already rule the shell out. Host presence alone is not enough: a session restricted to, say, `view` would otherwise lose the built-in issue-read fallback while having no shell to replace it with. The answer describes the host the runtime runs on, so it is never forwarded to a remote engine.
        params "The session tool filters that decide whether the session still has a shell to run `gh` with."
        returns "Whether the gh-replaceable GitHub MCP tools may be clipped for the session described by the request."
        experimental(rpc) pub(crate) async fn should_exclude_git_hub_tools(&self, params: McpShouldExcludeGitHubToolsRequest) -> Result<McpShouldExcludeGitHubToolsResult, Error> => "mcp.shouldExcludeGitHubTools";

        /// Requests a side-effect-free MCP install plan from a catalog candidate handle or a caller-supplied card. This host-implemented server method is available through SDK/TUI hosts; standalone and C-ABI runtimes whose host does not implement server-method dispatch return JSON-RPC MethodNotFound. A runtime with planning available returns a normalised plan and opaque single-use plan handle; a runtime without it returns the typed planning-unavailable result. A completed plan reports resource identity, provenance, eligible transport choices, the user-scope target, required typed values and secret placeholders, the policy result, the configuration changes installing would make, and whether a reload would be needed. Planning never writes configuration, stores a secret, or reloads MCP servers, so abandoning a plan needs no call and leaves nothing behind.
        params "A side-effect-free request for an MCP install plan. Computing a plan never writes configuration, stores a secret, or reloads MCP servers."
        returns "Outcome of an mcp.planInstall call: either a normalised plan, or one typed refusal. Nothing is written in either case."
        experimental(rpc) pub async fn plan_install(&self, params: McpPlanInstallRequest) -> Result<McpPlanInstallResult, Error> => "mcp.planInstall";

        /// Consumes a bound catalogue plan and retains one exact fully resolved personal remote MCP operation requiring no supplied values or configured secrets. Returns its runtime operation ID and original expiry before any confirmation, activation, writer initialisation or installation effect. Register the original connection, operation and selected-session binding before calling applyInstall. Missing lower owned admission is unavailable, never a raw-config fallback.
        params "Side-effect-free preparation of one original bound remote MCP choice."
        returns "Management result with contract receipt, or a typed request/negotiation refusal."
        experimental(rpc) pub async fn prepare_install(&self, params: McpPrepareInstallRequest) -> Result<McpInstallationManagementResult, Error> => "mcp.prepareInstall";

        /// Consumes a retained prepared MCP operation once, revalidates its original authority, requests explicit human consent through installations.confirm on the original connection, then revalidates source and applies the sealed transaction. An uncertain result requires original-operation inspection or recovery, never replay.
        params "Applies exactly one previously prepared operation on its original connection."
        returns "An installation result together with the exact honoured contract, or a negotiation refusal."
        experimental(rpc) pub async fn apply_install(&self, params: McpApplyInstallRequest) -> Result<McpInstallationResult, Error> => "mcp.applyInstall";

        /// Prepares a read-only removal plan for an exact owned receipt under the selected existing session. Returns the original operation ID before confirmation; neither planning nor abandonment changes configuration or shared OAuth credentials.
        params "Read-only preparation of one owned removal under fresh selected-session authority."
        returns "Management result with contract receipt, or a typed request/negotiation refusal."
        experimental(rpc) pub async fn plan_uninstall(&self, params: McpPlanUninstallRequest) -> Result<McpInstallationManagementResult, Error> => "mcp.planUninstall";

        /// Consumes the original owned-removal plan once and requests fresh exact human confirmation on its original connection. Drift is refused; unrelated manual configuration and shared OAuth credentials are preserved.
        params "One-use application of the exact retained removal plan."
        returns "An installation result together with the exact honoured contract, or a negotiation refusal."
        experimental(rpc) pub async fn apply_uninstall(&self, params: McpApplyUninstallRequest) -> Result<McpInstallationResult, Error> => "mcp.applyUninstall";

        /// Previews MCP servers from an explicit plugin set without merging ambient user or workspace configuration or starting servers. Builtin selection uses only the runtime's registered builtin roots.
        params "Plugin-only MCP configuration preview, without ambient user or workspace servers."
        returns "MCP server configurations keyed by server name."
        experimental(rpc) pub async fn discover_plugin_servers(&self, params: McpDiscoverPluginServersRequest) -> Result<McpServersConfig, Error> => "mcp.discoverPluginServers";

    }
}

impl<'a> ClientRpcMcpComputerUse<'a> {
    rpc_methods! { call_client(client);
        /// Applies the runtime host's existing Computer Use platform overlay to a complete MCP server map and effective disabled list. Preserves configuration and provenance outside that overlay and starts no server.
        params "Apply the host's Computer Use platform overlay without starting a server."
        returns "Effective configuration after the existing platform overlay."
        experimental(rpc) pub(crate) async fn apply_configuration(&self, params: McpComputerUseApplyConfigurationRequest) -> Result<McpComputerUseApplyConfigurationResult, Error> => "mcp.computerUse.applyConfiguration";

    }
}

impl<'a> ClientRpcMcpConfig<'a> {
    rpc_methods! { call_client(client);
        /// Lists MCP servers from user configuration.
        returns "User-configured MCP servers, keyed by server name."
        experimental(rpc) pub async fn list(&self) -> Result<McpConfigList, Error> => "mcp.config.list";

        /// Lists MCP servers from user configuration.
        params "Optional configuration root for user MCP servers. Omission retains the connection's root."
        returns "User-configured MCP servers, keyed by server name."
        experimental(rpc) pub async fn list_with_params(&self, params: McpConfigListRequest) -> Result<McpConfigList, Error> => "mcp.config.list";

        /// Adds an MCP server to user configuration.
        params "MCP server name and configuration to add to user configuration."
        experimental(rpc) pub async fn add(&self, params: McpConfigAddRequest) -> Result<(), Error> => "mcp.config.add", discard serde::de::IgnoredAny;

        /// Adds an MCP server to user configuration.
        params "MCP server name and configuration to add to user configuration."
        notes {
            ///
            /// Accepts [`McpConfigAddOptions`], including inputs added after [`McpConfigAddRequest`].
        }
        experimental(rpc) pub async fn add_with_options(&self, params: McpConfigAddOptions) -> Result<(), Error> => "mcp.config.add", discard serde::de::IgnoredAny;

        /// Reads a persisted MCP document or fresh raw user membership from the selected MCP configuration root. Uses a separate result to preserve existing normalized list response construction in all SDKs.
        returns "Persisted MCP document or raw user membership. Separate from the existing normalized list result to preserve public SDK construction patterns."
        experimental(rpc) pub(crate) async fn read(&self) -> Result<McpConfigReadResult, Error> => "mcp.config.read";

        /// Reads a persisted MCP document or fresh raw user membership from the selected MCP configuration root. Uses a separate result to preserve existing normalized list response construction in all SDKs.
        params "Persisted MCP document or fresh raw membership selection. Does not change the existing normalized list response."
        returns "Persisted MCP document or raw user membership. Separate from the existing normalized list result to preserve public SDK construction patterns."
        experimental(rpc) pub(crate) async fn read_with_params(&self, params: McpConfigReadRequest) -> Result<McpConfigReadResult, Error> => "mcp.config.read";

        /// Writes a complete persisted MCP configuration document atomically under the existing installation ownership lease and updates its validated cache. Unlike per-server mutations, preserves document-level fields and bulk replacement semantics.
        params "Atomic bulk MCP document write. Uses the same runtime-owned installation leases, validation, metadata preservation, and cache update as persisted configuration writes."
        experimental(rpc) pub(crate) async fn write(&self, params: McpConfigWriteRequest) -> Result<(), Error> => "mcp.config.write", discard serde::de::IgnoredAny;

        /// Lists regular JSON files and their modification and birth times in the selected MCP configuration directory, using the existing platform metadata and ordering rules.
        returns "Regular JSON files in the MCP configuration directory, newest modification time first. Unreadable or absent directories return an empty list."
        experimental(rpc) pub(crate) async fn files(&self) -> Result<McpConfigFilesResult, Error> => "mcp.config.files";

        /// Lists regular JSON files and their modification and birth times in the selected MCP configuration directory, using the existing platform metadata and ordering rules.
        params "MCP configuration directory selection for metadata enumeration."
        returns "Regular JSON files in the MCP configuration directory, newest modification time first. Unreadable or absent directories return an empty list."
        experimental(rpc) pub(crate) async fn files_with_params(&self, params: McpConfigFilesRequest) -> Result<McpConfigFilesResult, Error> => "mcp.config.files";

        /// Updates an MCP server in user configuration.
        params "MCP server name and replacement configuration to write to user configuration."
        experimental(rpc) pub async fn update(&self, params: McpConfigUpdateRequest) -> Result<(), Error> => "mcp.config.update", discard serde::de::IgnoredAny;

        /// Removes an MCP server from user configuration.
        params "MCP server name to remove from user configuration."
        experimental(rpc) pub async fn remove(&self, params: McpConfigRemoveRequest) -> Result<(), Error> => "mcp.config.remove", discard serde::de::IgnoredAny;

        /// Removes an MCP server from user configuration.
        params "MCP server name to remove from user configuration."
        notes {
            ///
            /// Accepts [`McpConfigRemoveOptions`], including inputs added after [`McpConfigRemoveRequest`].
        }
        experimental(rpc) pub async fn remove_with_options(&self, params: McpConfigRemoveOptions) -> Result<(), Error> => "mcp.config.remove", discard serde::de::IgnoredAny;

        /// Enables MCP servers in user configuration for new sessions.
        params "MCP server names to enable for new sessions."
        experimental(rpc) pub async fn enable(&self, params: McpConfigEnableRequest) -> Result<(), Error> => "mcp.config.enable", discard serde::de::IgnoredAny;

        /// Enables MCP servers in user configuration for new sessions.
        params "MCP server names to enable for new sessions."
        notes {
            ///
            /// Accepts [`McpConfigEnableOptions`], including inputs added after [`McpConfigEnableRequest`].
        }
        experimental(rpc) pub async fn enable_with_options(&self, params: McpConfigEnableOptions) -> Result<(), Error> => "mcp.config.enable", discard serde::de::IgnoredAny;

        /// Disables MCP servers in user configuration for new sessions.
        params "MCP server names to disable for new sessions."
        experimental(rpc) pub async fn disable(&self, params: McpConfigDisableRequest) -> Result<(), Error> => "mcp.config.disable", discard serde::de::IgnoredAny;

        /// Disables MCP servers in user configuration for new sessions.
        params "MCP server names to disable for new sessions."
        notes {
            ///
            /// Accepts [`McpConfigDisableOptions`], including inputs added after [`McpConfigDisableRequest`].
        }
        experimental(rpc) pub async fn disable_with_options(&self, params: McpConfigDisableOptions) -> Result<(), Error> => "mcp.config.disable", discard serde::de::IgnoredAny;

        /// Drops this runtime process's in-memory MCP server-definition cache so the next MCP config read observes disk.
        experimental(rpc) pub async fn reload(&self) -> Result<(), Error> => "mcp.config.reload", discard serde::de::IgnoredAny;

        /// Validates and composes additional MCP documents in precedence order without modifying persisted configuration.
        params "Validates and combines additional MCP documents in source order."
        returns "Validated additional MCP servers in source precedence order. Runtime-owned filtering remains outside the serialized document."
        experimental(rpc) pub(crate) async fn compose_additional(&self, params: McpConfigComposeAdditionalRequest) -> Result<McpConfigComposeAdditionalResult, Error> => "mcp.config.composeAdditional";

        /// Reads fresh persisted user MCP server names under an explicit configuration root, including invalid entries but excluding installation-owned entries. Leaves the validated cache unchanged and requires a trusted host or direct SDK caller.
        params "Selects an explicit user MCP configuration root without changing the connection owner."
        returns "Fresh user MCP server names, including invalid entries but excluding installation-owned entries. This read does not change the validated configuration cache."
        experimental(rpc) pub(crate) async fn user_server_names_for_config_dir(&self, params: McpConfigForConfigDirRequest) -> Result<McpConfigUserServerNamesResult, Error> => "mcp.config.userServerNamesForConfigDir";

        /// Composes explicit MCP source inventories through the shared loader, including trusted workspace and on-device sources. This read-only result grants no execution authority.
        params "Read-only MCP configuration composition from explicit source inventories. The result grants no execution authority."
        returns "The composed MCP configuration and all omitted-source diagnostics."
        experimental(rpc) pub(crate) async fn merge_sources(&self, params: McpConfigMergeSourcesRequest) -> Result<McpConfigMergeSourcesResult, Error> => "mcp.config.mergeSources";

    }
}

impl<'a> ClientRpcMcpGitHub<'a> {
    rpc_methods! { call_client(client);
        /// Resolves a secret-free built-in GitHub MCP descriptor through this connection's original credential owner. Preserves invocation tool overrides, shell filters, Azure DevOps narrowing, and cached GitHub IQ selection within the existing two-second inspection budget. Does not start an MCP connection.
        params "Resolve the authentication-derived built-in without a session or MCP connection."
        returns "A secret-free GitHub descriptor, an ordinary signed-out result, or a bounded degraded result."
        experimental(rpc) pub(crate) async fn resolve_for_invocation(&self, params: McpGitHubResolveInvocationRequest) -> Result<McpGitHubResolveInvocationResult, Error> => "mcp.github.resolveForInvocation";

    }
}

impl<'a> ClientRpcMcpInstallations<'a> {
    rpc_methods! { call_client(client);
        /// Reads receipt-owned MCP inventory for the selected account and host without activating servers or reconstructing missing ownership. Configuration ownership does not prove session-specific usability.
        params "New-work inventory or recovery request under an explicitly selected existing session."
        returns "Management result with contract receipt, or a typed request/negotiation refusal."
        experimental(rpc) pub async fn list(&self, params: McpInstallationsRequest) -> Result<McpInstallationManagementResult, Error> => "mcp.installations.list";

        /// Reconciles already-confirmed durable MCP transactions, then inspects owned inventory. Does not replay apply or reconstruct deleted ownership metadata; unresolved or unsafe evidence remains an explicit refusal.
        params "New-work inventory or recovery request under an explicitly selected existing session."
        returns "Management result with contract receipt, or a typed request/negotiation refusal."
        experimental(rpc) pub async fn recover(&self, params: McpInstallationsRequest) -> Result<McpInstallationManagementResult, Error> => "mcp.installations.recover";

        /// Inspects a known operation only on its original connection. Remains available after account or selected-session loss; does not acquire new authority or rebind an operation.
        params "Existing-operation control. A new session selector is deliberately not accepted."
        returns "Management result with contract receipt, or a typed request/negotiation refusal."
        experimental(rpc) pub async fn status(&self, params: McpInstallationOperationRequest) -> Result<McpInstallationManagementResult, Error> => "mcp.installations.status";

        /// Requests cancellation of a known operation on its original connection, including before apply or confirmation. Already-started effects retain their transaction lease and report an honest terminal or recovery outcome.
        params "Existing-operation control. A new session selector is deliberately not accepted."
        returns "Management result with contract receipt, or a typed request/negotiation refusal."
        experimental(rpc) pub async fn cancel(&self, params: McpInstallationOperationRequest) -> Result<McpInstallationManagementResult, Error> => "mcp.installations.cancel";

    }
}

impl<'a> ClientRpcMcpOauth<'a> {
    rpc_methods! { call_client(client);
        /// Reads the static OAuth client a remote MCP server configuration pins, so a host can decide whether to register a client dynamically or reuse the configured one. Omits `clientConfig` when no non-empty `oauthClientId` is configured. The client secret is deliberately never carried here: the runtime loads it from the OAuth secret store at flow time.
        params "A remote MCP server configuration whose pinned OAuth client should be read."
        returns "The OAuth client the configuration pins, when it pins one."
        experimental(rpc) pub(crate) async fn static_client_config(&self, params: McpOauthStaticClientConfigRequest) -> Result<McpOauthStaticClientConfigResult, Error> => "mcp.oauth.staticClientConfig";

        /// Reads raw protected-resource metadata after a 401 establishes that OAuth is required. Uses the metadata URL from the server's `WWW-Authenticate` challenge when provided; otherwise, tries conventional metadata endpoints derived from the request URL. A host configuring a remote server interactively needs the unparsed document to classify the challenge before it starts OAuth. The request URL and each metadata URL pass through the named session's egress policy and sandbox proxy. The runtime refuses URLs that the session may not reach.
        params "An OAuth challenge from a remote MCP server whose protected-resource metadata should be read."
        returns "Raw protected-resource metadata from the explicit metadata URL or conventional discovery."
        experimental(rpc) pub(crate) async fn fetch_protected_resource_metadata(&self, params: McpOauthFetchProtectedResourceMetadataRequest) -> Result<McpOauthFetchProtectedResourceMetadataResult, Error> => "mcp.oauth.fetchProtectedResourceMetadata";

        /// Asks a remote MCP server's authorization server whether it supports Dynamic Client Registration, after a 401 has already established that OAuth is required. A host configuring a remote server interactively needs this to choose between registering a client automatically and asking the user for client credentials. The request travels through the named session's egress policy and sandbox proxy, so a server that session may not reach is refused rather than contacted.
        params "A remote MCP server whose authorization server should be asked about Dynamic Client Registration."
        returns "Whether the server's authorization server registers clients dynamically."
        experimental(rpc) pub(crate) async fn check_dcr_support(&self, params: McpOauthCheckDcrSupportRequest) -> Result<McpOauthCheckDcrSupportResult, Error> => "mcp.oauth.checkDcrSupport";

        /// Reports whether an authorization server URL belongs to Microsoft Entra ID. Entra does not support Dynamic Client Registration, so a host that finds no DCR support can still authorize against it with a pre-registered client instead of asking the user for client credentials.
        params "An authorization server URL to classify."
        returns "Whether the URL is a Microsoft Entra ID authorization server."
        experimental(rpc) pub(crate) async fn is_microsoft_authorization_server(&self, params: McpOauthIsMicrosoftAuthorizationServerRequest) -> Result<McpOauthIsMicrosoftAuthorizationServerResult, Error> => "mcp.oauth.isMicrosoftAuthorizationServer";

    }
}

impl<'a> ClientRpcMcpRegistry<'a> {
    rpc_methods! { call_client(client);
        /// Allocates an ID for one cancellable MCP registry search. The ID exists before the search starts, so callers can cancel before it starts. The networking stack supplies the cancellation namespace. The runtime retains at most 1,024 unused IDs. At capacity, another allocation can reclaim an unused ID. Active searches retain their IDs until they finish.
        returns "Request id naming a cancellable registry search."
        experimental(rpc) pub(crate) async fn allocate_request_id(&self) -> Result<McpRegistryRequestIdResult, Error> => "mcp.registry.allocateRequestId";

        /// Searches the MCP registry the supplied credential may read, resolving the registry endpoint from policy first. Hosts usually send credential-free `AuthIdentity`; a `token` identity can be resolved only when it embeds a token, while `env` and `gh-cli` identities can use a token embedded in the request first. The runtime follows registry pages, keeps the newest entry per server name, cuts the list to `limit`, and sorts an empty-query result by GitHub stars. Each server object is carried opaquely.
        params "Registry search terms, the credential to search under, and the request id that makes the search cancellable."
        returns "Servers selected from the registry response."
        experimental(rpc) pub(crate) async fn search(&self, params: McpRegistrySearchRequest) -> Result<McpRegistrySearchResult, Error> => "mcp.registry.search";

        /// Abandons the registry search that uses the given request ID. It acts only on IDs from `mcp.registry.allocateRequestId`, so it never cancels another component's request. Answers `canceled: true` when it stops a running search. Answers `canceled: false` for unknown or reclaimed IDs, completed or canceled searches, and unused reservations. It releases an unused reservation, so a later search with that ID is refused.
        params "Registry search to abandon."
        returns "Whether the cancel reached a live search."
        experimental(rpc) pub(crate) async fn cancel(&self, params: McpRegistryCancelRequest) -> Result<McpRegistryCancelResult, Error> => "mcp.registry.cancel";

        /// Resolves the enterprise MCP registry policy for a host that starts MCP servers outside a runtime session. The runtime resolves the account's credential, fetches the policy for the repository at `cwd`, and keeps each credential it resolves redacted from runtime output until the calling connection closes. The credential never crosses the boundary. A policy fetch failure resolves a policy that blocks every non-default server.
        params "The account and workspace whose MCP registry policy a host applies to servers it starts itself."
        returns "The resolved MCP registry policy, its telemetry metadata, and its log messages."
        experimental(rpc) pub(crate) async fn resolve_policy(&self, params: McpRegistryResolvePolicyRequest) -> Result<McpRegistryResolvePolicyResult, Error> => "mcp.registry.resolvePolicy";

        /// Removes the non-default MCP servers that a resolved registry policy blocks from a configuration. A registry policy asks each configured registry about each non-default server. Default servers always pass. The call keeps no state, so a host may filter several configurations with one policy.
        params "An MCP server configuration to filter through a resolved registry policy."
        returns "The configuration with blocked servers removed, and the policy decision for each non-default server."
        experimental(rpc) pub(crate) async fn filter_config(&self, params: McpRegistryFilterConfigRequest) -> Result<McpRegistryFilterConfigResult, Error> => "mcp.registry.filterConfig";

    }
}

impl<'a> ClientRpcMcpSecrets<'a> {
    rpc_methods! { call_client(client);
        /// Persists a legacy MCP configuration credential in the runtime-owned store. Returns the selected backend; storage and installation-ownership errors propagate. Installation-owned credentials require the installation APIs.
        params "A legacy MCP configuration credential to persist in the host's secret store."
        returns "Whether the OS keychain accepted the saved MCP credential."
        experimental(rpc) pub async fn save(&self, params: McpSecretSaveRequest) -> Result<McpSecretSaveResult, Error> => "mcp.secrets.save";

        /// Deletes a legacy MCP configuration credential from the runtime-owned store. Installation-owned credentials require the installation APIs.
        params "An MCP configuration credential to remove from the host's secret store."
        experimental(rpc) pub async fn delete(&self, params: McpSecretDeleteRequest) -> Result<(), Error> => "mcp.secrets.delete", discard serde::de::IgnoredAny;

        /// Deletes legacy credentials indexed for an MCP server. Slash-named servers require MCP configuration removal to preserve shared credential ownership.
        params "A legacy MCP server whose configuration credentials must be removed."
        experimental(rpc) pub async fn delete_server(&self, params: McpSecretDeleteServerRequest) -> Result<(), Error> => "mcp.secrets.deleteServer", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcMcpSource<'a> {
    rpc_methods! { call_client(client);
        /// Validates explicit account-authenticated MCP approvals and retains opaque grants in the original engine before any session opens. Requires the private CLI host capability.
        params "Explicit host approval for account-authenticated MCP endpoints."
        returns "Configuration after the original engine retains approved account-authenticated servers."
        experimental(rpc) pub(crate) async fn prepare_git_hub_auth(&self, params: McpGitHubAuthPrepareRequest) -> Result<McpGitHubAuthPrepareResult, Error> => "mcpSource.prepareGitHubAuth";

    }
}

impl<'a> ClientRpcMemories<'a> {
    rpc_methods! { call_client(client);
        /// Validates and imports semantic memory JSONL through original-owner credentials and scoped runtime sessions. Preserves account policy and conflicts. Dry runs perform no authentication, network calls, or writes.
        params "Memory import input. Authentication remains bound to the calling runtime owner."
        returns "Semantic memory import outcome."
        experimental(rpc) pub(crate) async fn import_semantic(&self, params: MemoriesImportSemanticRequest) -> Result<MemoriesImportSemanticResult, Error> => "memories.importSemantic";

        /// Validates semantic memory JSONL and stores records under the server's account and repository policy. Dry runs submit no records.
        params "Input for a semantic memory import."
        returns "Result of a semantic memory import."
        experimental(rpc) pub async fn import(&self, params: MemoryImportRequest) -> Result<MemoryImportResult, Error> => "memories.import";

    }
}

impl<'a> ClientRpcModels<'a> {
    rpc_methods! { call_client(client);
        /// Lists Copilot models available to the authenticated user.
        returns "List of Copilot models available to the resolved user, including capabilities and billing metadata."
        experimental(rpc) pub async fn list(&self) -> Result<ModelList, Error> => "models.list";

        /// Lists Copilot models available to the authenticated user.
        params "Optional opaque account selection, compatibility GitHub token, streamer-mode masking, or utility-model listing used to list models."
        returns "List of Copilot models available to the resolved user, including capabilities and billing metadata."
        experimental(rpc) pub async fn list_with_params(&self, params: ModelsListRequest) -> Result<ModelList, Error> => "models.list";

        /// Resolves a trusted host's captured selection using its local provider context without changing a session.
        params "Captured host inputs for resolving a session's selected model."
        returns "Selection facts without mutating the session."
        experimental(rpc) pub(crate) async fn resolve_selection(&self, params: ModelResolveSelectionRequest) -> Result<ModelResolveSelectionResult, Error> => "models.resolveSelection";

        /// Returns the running runtime's complete catalog of well-known built-in model IDs without authentication or network access.
        returns "The running runtime's complete catalog of well-known built-in model IDs, including supported models and additional IDs with built-in metadata."
        experimental(rpc) pub async fn get_built_in_catalog(&self) -> Result<BuiltInModelCatalog, Error> => "models.getBuiltInCatalog";

        /// Resolves the model, Auto routing profile, reasoning effort, and context tier a host's first session starts with, from the command-line, settings, and environment sources the host gathered. Command-line values win over settings, and settings win over the environment. Rejects a command-line Auto routing profile with a concrete model, an unknown profile, or a command-line profile the host cannot route on. An ambient profile the host cannot route on is ignored and reported in `autoTierFallbackNotice`. Needs no session, credentials, or network access.
        params "The model selection sources a host gathered before it creates its first session."
        returns "The model, Auto routing profile, reasoning effort, and context tier a host's first session starts with."
        experimental(rpc) pub(crate) async fn resolve_startup_configuration(&self, params: ModelsResolveStartupConfigurationRequest) -> Result<ModelsResolveStartupConfigurationResult, Error> => "models.resolveStartupConfiguration";

        /// Validates the model, reasoning effort, and plan-mode selection a trusted in-process CLI host gathered for a non-interactive session before its first turn. Reads the calling host's state for `sessionId`, claims an explicit command-line reasoning effort, and records the plan-mode Auto fallback.
        params "The model selection a non-interactive host validates before its first turn."
        returns "The validated model, reasoning effort, and plan-mode selection for a non-interactive first turn."
        experimental(rpc) pub(crate) async fn resolve_headless_configuration(&self, params: ModelsResolveHeadlessConfigurationRequest) -> Result<ModelsResolveHeadlessConfigurationResult, Error> => "models.resolveHeadlessConfiguration";

        /// Reports the unit of each model's published token prices: AI Credits or nano-AIU. Pair these units with models.list prices by model ID and use identical account-selection options for both calls. When options are omitted, the current account and its model providers are used.
        returns "Price units for every catalog model that publishes token prices."
        experimental(rpc) pub async fn list_token_price_units(&self) -> Result<ModelTokenPriceUnitList, Error> => "models.listTokenPriceUnits";

        /// Reports the unit of each model's published token prices: AI Credits or nano-AIU. Pair these units with models.list prices by model ID and use identical account-selection options for both calls. When options are omitted, the current account and its model providers are used.
        params "Optional opaque account selection, compatibility GitHub token, streamer-mode masking, or utility-model listing used to list models."
        returns "Price units for every catalog model that publishes token prices."
        experimental(rpc) pub async fn list_token_price_units_with_params(&self, params: ModelsListRequest) -> Result<ModelTokenPriceUnitList, Error> => "models.listTokenPriceUnits";

        /// Resolves the default model from the calling host's settings, without the managed model of any session.
        params "Host inputs for resolving the default model without retaining an agent's selection."
        returns "Default selection facts. Resolution does not change the session or persisted settings."
        experimental(rpc) pub(crate) async fn resolve_default(&self, params: ModelResolveDefaultRequest) -> Result<ModelResolveDefaultResult, Error> => "models.resolveDefault";

        /// Reads Auto picker availability from the controller's local session snapshot.
        params "Selects the controller's local session projection for an Auto picker read."
        returns "Whether Auto is available in the controller's model picker."
        experimental(rpc) pub(crate) async fn host_auto_availability(&self, params: ModelHostAutoAvailabilityRequest) -> Result<ModelsHostAutoAvailabilityResult, Error> => "models.hostAutoAvailability";

    }
}

impl<'a> ClientRpcNetwork<'a> {
    rpc_methods! { call_client(client);
        /// Registers the calling SDK client's network callbacks, replacing any previous registration. With `resolveProxy`, the client decides the proxies for every request the runtime would otherwise route by ambient proxy settings (proxy environment variables, `NO_PROXY` and operating-system settings), or leaves a request to that routing; requests with an explicitly configured proxy and loopback targets never consult it. With `authenticateNegotiate`, the client supplies the Kerberos tokens for Negotiate proxy challenges instead of native credential lookup. With `authenticateBasic`, the client supplies the credentials for Basic proxy challenges; the runtime prefers Negotiate when a proxy offers both. The callbacks serve requests made for the client's sessions and, with `runtime` scope, the runtime's shared traffic, which includes background requests and remote MCP server connections; only one connection may hold `runtime` scope. The registration ends when the connection closes.
        params "Registers the calling SDK connection's network callbacks, replacing any previous registration."
        experimental(rpc) pub async fn set_provider(&self, params: NetworkSetProviderRequest) -> Result<(), Error> => "network.setProvider", discard serde::de::IgnoredAny;

    }
}

rpc_children! { ClientRpcPermissions<'a>, client: Client;
    pub fn extension_approvals(&self) -> ClientRpcPermissionsExtensionApprovals<'a> = "permissions.extensionApprovals.*";
    pub fn folder_trust(&self) -> ClientRpcPermissionsFolderTrust<'a> = "permissions.folderTrust.*";
    pub(crate) fn locations(&self) -> ClientRpcPermissionsLocations<'a> = "permissions.locations.*";
}

impl<'a> ClientRpcPermissions<'a> {
    rpc_methods! { call_client(client);
        /// Interprets a verbatim managed `permissions` slice into the three policy questions a host asks before granting elevated permissions: whether bypass-permissions mode is forbidden, whether a policy exists that this build could not determine, and whether the layer supplies permission rules the session must enforce. An absent or empty slice means no managed policy applies. The runtime and its permission service share one policy type, so a new managed permission setting is interpreted in exactly one place; a host that reimplements the reading would silently diverge the first time that set grows. Hosts must fail closed on an undetermined policy rather than treating it as permission granted.
        params "Managed policy to interpret, supplied as either a legacy permissions slice or full settings. The two inputs are mutually exclusive."
        returns "The policy questions a host asks before granting elevated permissions."
        experimental(rpc) pub(crate) async fn evaluate_managed_policy(&self, params: PermissionsEvaluateManagedPolicyParams) -> Result<PermissionsEvaluateManagedPolicyResult, Error> => "permissions.evaluateManagedPolicy";

        /// Interprets a verbatim managed `permissions` slice into the three policy questions a host asks before granting elevated permissions: whether bypass-permissions mode is forbidden, whether a policy exists that this build could not determine, and whether the layer supplies permission rules the session must enforce. An absent or empty slice means no managed policy applies. The runtime and its permission service share one policy type, so a new managed permission setting is interpreted in exactly one place; a host that reimplements the reading would silently diverge the first time that set grows. Hosts must fail closed on an undetermined policy rather than treating it as permission granted.
        params "Managed policy to interpret, supplied as either a legacy permissions slice or full settings. The two inputs are mutually exclusive."
        returns "The policy questions a host asks before granting elevated permissions."
        notes {
            ///
            /// Retains additional response fields without changing [`Self::evaluate_managed_policy`].
        }
        experimental(rpc) pub(crate) async fn evaluate_managed_policy_details(&self, params: PermissionsEvaluateManagedPolicyParams) -> Result<PermissionsEvaluateManagedPolicyResultDetails, Error> => "permissions.evaluateManagedPolicy";

    }
}

impl<'a> ClientRpcPermissionsExtensionApprovals<'a> {
    rpc_methods! { call_client(client);
        /// Persists an eligible live plugin extension permission request for the user before the host answers that request normally.
        params "Identifies a live extension permission request to persist before the host answers it normally."
        returns "Whether the pending request was eligible and persisted."
        experimental(rpc) pub async fn grant(&self, params: PermissionsExtensionApprovalsGrantRequest) -> Result<PermissionsExtensionApprovalsGrantResult, Error> => "permissions.extensionApprovals.grant";

        /// Lists user-scoped plugin extension approvals across sessions.
        params "Lists user-scoped plugin extension approvals for the server profile or an attached session profile."
        returns "All user-scoped plugin extension approvals."
        experimental(rpc) pub async fn list(&self, params: PermissionsExtensionApprovalsListRequest) -> Result<PermissionsExtensionApprovalsListResult, Error> => "permissions.extensionApprovals.list";

        /// Revokes one user-scoped plugin extension approval by extension and installation identity.
        params "Identifies one plugin extension installation approval to revoke."
        returns "Whether a matching approval was revoked."
        experimental(rpc) pub async fn revoke(&self, params: PermissionsExtensionApprovalsRevokeRequest) -> Result<PermissionsExtensionApprovalsRevokeResult, Error> => "permissions.extensionApprovals.revoke";

    }
}

impl<'a> ClientRpcPermissionsFolderTrust<'a> {
    rpc_methods! { call_client(client);
        /// Reports whether a folder is trusted, reading the persisted trusted-folders list directly rather than through a session. Use this from a host that has no session yet, such as a one-shot command deciding whether to honor a checkout's own settings. It differs from the session-scoped check in two ways that matter: it takes the configuration directory to read the list from, instead of inheriting the session's, and it answers only from the persisted list, so trust a user granted for the lifetime of one session is not visible here. A host that has a session should prefer the session-scoped check, which also covers session-only trust.
        params "A folder to check against a persisted trusted-folders list, and the configuration directory holding that list."
        returns "Folder trust check result."
        experimental(rpc) pub(crate) async fn check_trust(&self, params: FolderTrustIsTrustedParams) -> Result<FolderTrustCheckResult, Error> => "permissions.folderTrust.checkTrust";

        /// Remembers a local folder in the caller's persisted trusted-folders list without creating or changing a session. CLI-backed desktop hosts can use this before session creation through their existing CLI-owned SDK connection. The runtime canonicalizes the path and applies its existing Git-root and atomic persistence rules. An explicit configDir selects the caller's configuration root; otherwise COPILOT_HOME and the OS home apply, not the server or session root. Rejects persistence failures with the existing Failed to add trusted folder prefix. Requires a live, privately admitted CLI host connection or direct internal runtime dispatch. Ordinary SDK clients and AHP peers cannot grant this local trust.
        params "Local folder and configuration root for persistent trust."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn add_trusted(&self, params: FolderTrustAddTrustedParams) -> Result<PermissionsFolderTrustAddTrustedResult, Error> => "permissions.folderTrust.addTrusted";

    }
}

impl<'a> ClientRpcPermissionsLocations<'a> {
    rpc_methods! { call_client(client);
        /// Drops stored per-location permission grants whose directory no longer exists, and reports which location keys were removed. Runs against the permission store under the runtime's own Copilot home, the same store `session.permissions.locations.resolve` reads. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract; it is migration plumbing, not a surface consumers are meant to depend on. It can become public once an SDK consumer needs to prune its own permission store.
        returns "Which stored location permissions were dropped because their directory is gone."
        experimental(rpc) pub(crate) async fn cleanup_orphaned(&self) -> Result<LocationPermissionsCleanupResult, Error> => "permissions.locations.cleanupOrphaned";

    }
}

impl<'a> ClientRpcPersistence<'a> {
    rpc_methods! { call_client(client);
        /// Atomically replaces a JSON file's entire contents while holding the runtime's per-path lock. The lock lives in the runtime process, so a host that writes these files itself takes no part in it and can tear a concurrent runtime write; route the write here instead. Unlike a merging write this never reads or parses the existing file, so a previously corrupted snapshot is replaced wholesale rather than failing every later write. Use it only for callers that always persist a complete snapshot.
        params "A complete JSON snapshot to write under the runtime's per-path file lock."
        returns "The outcome of a locked snapshot write."
        experimental(rpc) pub(crate) async fn write_raw_json_locked(&self, params: PersistenceWriteRawJsonLockedRequest) -> Result<PersistenceWriteRawJsonLockedResult, Error> => "persistence.writeRawJsonLocked";

    }
}

rpc_children! { ClientRpcPlugins<'a>, client: Client;
    pub fn builtin(&self) -> ClientRpcPluginsBuiltin<'a> = "plugins.builtin.*";
    pub fn marketplaces(&self) -> ClientRpcPluginsMarketplaces<'a> = "plugins.marketplaces.*";
    pub(crate) fn policy(&self) -> ClientRpcPluginsPolicy<'a> = "plugins.policy.*";
    pub(crate) fn sources(&self) -> ClientRpcPluginsSources<'a> = "plugins.sources.*";
}

impl<'a> ClientRpcPlugins<'a> {
    rpc_methods! { call_client(client);
        /// Lists plugin inventory with invocation settings and policy without changing the existing plugin list operation.
        params "Inspects persisted and live plugins under an explicit effective configuration without changing the existing user-only plugins.list API."
        returns "Persisted, live, built-in, and host-directory plugins with canonical shadowing and scan diagnostics."
        experimental(rpc) pub(crate) async fn inspect_inventory(&self, params: PluginInspectInventoryRequest) -> Result<PluginInvocationInventoryResult, Error> => "plugins.inspectInventory";

        /// Plans installation of an Agent Plugin search candidate from its verified Agent Finder materialisation without writing files. Only candidates that carry a handle can be planned. The review shows only verified data, and installing leaves the plugin disabled until it is enabled through plugins.enable.
        params "Side-effect-free planning of one Agent Plugin search candidate through its Agent Finder materialisation."
        returns "Agent Plugin installation planning result with the honoured contract, or a typed refusal."
        experimental(rpc) pub async fn plan_install(&self, params: PluginPlanInstallRequest) -> Result<PluginInstallationManagementResult, Error> => "plugins.planInstall";

        /// Consumes one verified Agent Plugin installation plan, requests explicit human consent through installations.confirm on the original connection, then reacquires and verifies every file and registers the plugin, disabled, exactly as a direct plugin install. The installed plugin is listed, enabled and uninstalled through the existing plugins methods.
        params "Applies exactly one retained verified Agent Plugin installation plan."
        returns "Agent Plugin installation result with the honoured contract, or a typed request/negotiation refusal."
        experimental(rpc) pub async fn apply_install(&self, params: PluginApplyInstallRequest) -> Result<PluginInstallationResult, Error> => "plugins.applyInstall";

        /// Lists plugins installed in user/global state.
        returns "Plugins installed in user/global state."
        experimental(rpc) pub async fn list(&self) -> Result<PluginListResult, Error> => "plugins.list";

        /// Lists plugins installed in user/global state.
        params "Optional read-only plugin discovery context. The runtime resolves account, policy, and workspace trust. This query does not change settings."
        returns "Plugins installed in user/global state."
        experimental(rpc) pub async fn list_with_params(&self, params: PluginsListRequest) -> Result<PluginListResult, Error> => "plugins.list";

        /// Installs a plugin from a marketplace, GitHub repo, URL, or local path.
        params "Plugin source and optional working directory for relative-path resolution."
        returns "Result of installing a plugin."
        experimental(rpc) pub async fn install(&self, params: PluginsInstallRequest) -> Result<PluginInstallResult, Error> => "plugins.install";

        /// Uninstalls an installed plugin.
        params "Name (or spec) of the plugin to uninstall."
        experimental(rpc) pub async fn uninstall(&self, params: PluginsUninstallRequest) -> Result<(), Error> => "plugins.uninstall", discard serde::de::IgnoredAny;

        /// Updates an installed plugin to its latest published version.
        params "Name (or spec) of the plugin to update."
        returns "Result of updating a single plugin."
        experimental(rpc) pub async fn update(&self, params: PluginsUpdateRequest) -> Result<PluginUpdateResult, Error> => "plugins.update";

        /// Updates every installed plugin to its latest published version.
        returns "Result of updating all installed plugins."
        experimental(rpc) pub async fn update_all(&self) -> Result<PluginUpdateAllResult, Error> => "plugins.updateAll";

        /// Updates every installed plugin to its latest published version.
        params "Optional workspace settings for a plugin catalog or bulk update through the original caller's runtime. Omission retains the server's configuration."
        returns "Result of updating all installed plugins."
        experimental(rpc) pub async fn update_all_with_params(&self, params: PluginsInvocationRequest) -> Result<PluginUpdateAllResult, Error> => "plugins.updateAll";

        /// Enables installed plugins for new sessions.
        params "Plugin names (or specs) to enable, plus the optional working directory the repository-controlled guard is evaluated against."
        experimental(rpc) pub async fn enable(&self, params: PluginsEnableRequest) -> Result<(), Error> => "plugins.enable", discard serde::de::IgnoredAny;

        /// Disables installed plugins for new sessions.
        params "Plugin names (or specs) to disable, plus the optional working directory the repository-controlled guard is evaluated against."
        experimental(rpc) pub async fn disable(&self, params: PluginsDisableRequest) -> Result<(), Error> => "plugins.disable", discard serde::de::IgnoredAny;

        /// Runs the sessionStart hooks of one built-in plugin without a session, so that the plugin can do its host setup before the first turn. Settings and managed policy that turn off the plugin or its hooks apply. The hooks run on the host, not in a session sandbox, so managed policy that turns on the sandbox prevents activation. The call fails when managed policy cannot be determined. Extension callers cannot use this method.
        params "Built-in plugin to activate."
        returns "The result of a built-in plugin activation."
        experimental(rpc) pub async fn activate(&self, params: PluginsActivateRequest) -> Result<PluginsActivateResult, Error> => "plugins.activate";

        /// Inspects explicit plugin directories without installation or activation. Configuration editors can preview recognized mounts and manifest diagnostics in caller precedence order.
        params "Explicit directories to inspect without installing or activating their contents."
        returns "Recognized directory mounts and their manifest diagnostics."
        experimental(rpc) pub async fn scan_directories(&self, params: PluginsScanDirectoriesRequest) -> Result<PluginsScanDirectoriesResult, Error> => "plugins.scanDirectories";

    }
}

impl<'a> ClientRpcPluginsBuiltin<'a> {
    rpc_methods! { call_client(client);
        /// Replaces this server's trusted built-in plugin directories while no sessions are active.
        params "Trusted built-in plugin directories to use for this runtime process."
        experimental(rpc) pub async fn set(&self, params: PluginsBuiltinSetRequest) -> Result<(), Error> => "plugins.builtin.set", discard serde::de::IgnoredAny;

        /// Replaces this server's trusted built-in plugin directories while no sessions are active.
        params "Trusted built-in plugin directories to use for this runtime process."
        notes {
            ///
            /// Accepts [`PluginsBuiltinSetOptions`], including inputs added after [`PluginsBuiltinSetRequest`].
        }
        experimental(rpc) pub async fn set_with_options(&self, params: PluginsBuiltinSetOptions) -> Result<(), Error> => "plugins.builtin.set", discard serde::de::IgnoredAny;

        /// Discovers bundled plugins through the installed distribution resolver and authoritative manifest scanner.
        params "Locates bundled plugin manifests relative to one installed host directory."
        returns "Bundled plugin records and diagnostics from the original manifest scanner."
        experimental(rpc) pub(crate) async fn discover(&self, params: PluginBuiltinDiscoverRequest) -> Result<PluginBuiltinDiscoverResult, Error> => "plugins.builtin.discover";

        /// Resolves bundled Browser activation from managed-over-user whole-plugin policy through this connection's original credential owner. Preserves policy-helper and forced-refresh failures and the existing two-second inspection budget.
        params "Resolve managed Browser activation through the connection's original credential owner."
        returns "Browser activation after the managed-over-user whole-plugin policy."
        experimental(rpc) pub(crate) async fn resolve_activation(&self, params: PluginsBuiltinResolveActivationRequest) -> Result<PluginsBuiltinResolveActivationResult, Error> => "plugins.builtin.resolveActivation";

    }
}

impl<'a> ClientRpcPluginsMarketplaces<'a> {
    rpc_methods! { call_client(client);
        /// Lists all registered marketplaces (defaults + user-added).
        returns "All registered marketplaces, including built-in defaults."
        experimental(rpc) pub async fn list(&self) -> Result<MarketplaceListResult, Error> => "plugins.marketplaces.list";

        /// Lists all registered marketplaces (defaults + user-added).
        params "Optional workspace settings for a plugin catalog or bulk update through the original caller's runtime. Omission retains the server's configuration."
        returns "All registered marketplaces, including built-in defaults."
        experimental(rpc) pub async fn list_with_params(&self, params: PluginsInvocationRequest) -> Result<MarketplaceListResult, Error> => "plugins.marketplaces.list";

        /// Restores a retired default marketplace in the runtime's configured profile when a retained plugin install still needs it. Uses retained managed policy without fetching catalogs or policy. Returns the persisted result so a launcher can report the settings change before opening a session or running a plugin command. Repeated calls are guarded per profile; malformed settings and write failures reject the call.
        returns "The retired marketplace migration result for the runtime's configured profile."
        experimental(rpc) pub async fn migrate_retired_default(&self) -> Result<MarketplaceMigrationResult, Error> => "plugins.marketplaces.migrateRetiredDefault";

        /// Registers a new marketplace from a source (owner/repo, URL, or local path).
        params "Marketplace source and optional working directory for relative-path resolution."
        returns "Result of registering a new marketplace."
        experimental(rpc) pub async fn add(&self, params: PluginsMarketplacesAddRequest) -> Result<MarketplaceAddResult, Error> => "plugins.marketplaces.add";

        /// Removes a previously-registered marketplace. When the marketplace has dependent plugins and `force` is not set, the marketplace is left intact and the result lists the dependents so the caller can decide whether to retry with `force=true`.
        params "Name of the marketplace to remove and an optional force flag."
        returns "Outcome of the remove attempt, including dependent-plugin info when applicable."
        experimental(rpc) pub async fn remove(&self, params: PluginsMarketplacesRemoveRequest) -> Result<MarketplaceRemoveResult, Error> => "plugins.marketplaces.remove";

        /// Lists plugins advertised by a registered marketplace.
        params "Name of the marketplace whose plugin catalog to fetch."
        returns "Plugins advertised by the marketplace."
        experimental(rpc) pub async fn browse(&self, params: PluginsMarketplacesBrowseRequest) -> Result<MarketplaceBrowseResult, Error> => "plugins.marketplaces.browse";

        /// Re-fetches one or all registered marketplace catalogs.
        returns "Result of refreshing one or more marketplace catalogs."
        experimental(rpc) pub async fn refresh(&self) -> Result<MarketplaceRefreshResult, Error> => "plugins.marketplaces.refresh";

        /// Re-fetches one or all registered marketplace catalogs.
        params "Optional marketplace name; omit to refresh all."
        returns "Result of refreshing one or more marketplace catalogs."
        experimental(rpc) pub async fn refresh_with_params(&self, params: PluginsMarketplacesRefreshRequest) -> Result<MarketplaceRefreshResult, Error> => "plugins.marketplaces.refresh";

    }
}

impl<'a> ClientRpcPluginsPolicy<'a> {
    rpc_methods! { call_client(client);
        /// Resolves plugin policy through the original connection's credential owner and retains the effective managed settings layers.
        params "Resolves plugin policy through the requesting connection's original credential owner."
        returns "Resolved plugin policy and authoritative failure posture. Fresh successful resolutions retain the original policy layers for mutation guards; cache-only inspection never changes retained policy."
        experimental(rpc) pub(crate) async fn resolve_for_invocation(&self, params: PluginPolicyResolveInvocationRequest) -> Result<PluginPolicyResolveInvocationResult, Error> => "plugins.policy.resolveForInvocation";

    }
}

impl<'a> ClientRpcPluginsSources<'a> {
    rpc_methods! { call_client(client);
        /// Resolves persisted, explicit, and trusted live plugins with runtime-owned managed policy. Live records remain separate from persisted installations.
        params "Resolves active plugin sources with runtime-owned folder trust and managed policy."
        returns "Active plugins and the separate persisted inventory, without persisting live directory records."
        experimental(rpc) pub(crate) async fn resolve(&self, params: PluginSourcesResolveRequest) -> Result<PluginSourcesResolveResult, Error> => "plugins.sources.resolve";

    }
}

rpc_children! { ClientRpcProviders<'a>, client: Client;
    pub fn config(&self) -> ClientRpcProvidersConfig<'a> = "providers.config.*";
}

impl<'a> ClientRpcProviders<'a> {
    rpc_methods! { call_client(client);
        /// Resolves the host provider context and its diagnostics before creating a session.
        params "Inputs for resolving a host provider context."
        returns "Provider context and diagnostics for the host."
        experimental(rpc) pub(crate) async fn resolve_context(&self, params: ProviderContextResolveRequest) -> Result<ProviderContextResolveResult, Error> => "providers.resolveContext";

    }
}

impl<'a> ClientRpcProvidersConfig<'a> {
    rpc_methods! { call_client(client);
        /// Reads the server's saved provider settings and credential availability without returning secrets or activating models.
        returns "Saved configuration. Reading does not activate, select, or load a model."
        experimental(rpc) pub async fn read(&self) -> Result<SavedProviderConfigurationReadResult, Error> => "providers.config.read";

        /// Updates shared connection settings for a saved provider while preserving its credentials and other sensitive fields. This durable operation does not change any live session.
        params "Request to replace shared settings for one saved provider."
        returns "Result of updating shared saved provider settings."
        experimental(rpc) pub async fn update_provider(&self, params: SavedProviderConfigurationUpdateProviderRequest) -> Result<SavedProviderConfigurationUpdateProviderResult, Error> => "providers.config.updateProvider";

        /// Updates one saved provider model without changing its sibling models. This durable operation does not change any live session.
        params "Request to replace one saved provider-local model definition."
        returns "Result of updating one saved provider model."
        experimental(rpc) pub async fn update_model(&self, params: SavedProviderConfigurationUpdateModelRequest) -> Result<SavedProviderConfigurationUpdateModelResult, Error> => "providers.config.updateModel";

        /// Removes one model from the server's saved provider configuration and removes its provider only when no saved models remain. This durable operation does not change any live session.
        params "Request to remove one saved provider-local model definition."
        returns "Result of removing one saved provider model."
        experimental(rpc) pub async fn remove_model(&self, params: SavedProviderConfigurationRemoveModelRequest) -> Result<SavedProviderConfigurationRemoveModelResult, Error> => "providers.config.removeModel";

        /// Adds a model to the server's saved provider configuration. This durable operation does not change any live session.
        params "Request to add a model to the server-owned saved provider configuration."
        returns "Result of adding a model to the saved provider configuration."
        experimental(rpc) pub async fn add_model(&self, params: SavedProviderConfigurationAddModelRequest) -> Result<SavedProviderConfigurationAddModelResult, Error> => "providers.config.addModel";

    }
}

impl<'a> ClientRpcRemote<'a> {
    rpc_methods! { call_client(client);
        /// Reads the Mission Control task URL that this host registered for a session, or null without a registration.
        params "Reads the task link this host registered for a session it does not own."
        returns "The runtime-registered task link for this session. The URL is null when no Mission Control attachment exists."
        experimental(rpc) pub(crate) async fn get_registered_frontend_url(&self, params: RemoteGetRegisteredFrontendUrlRequest) -> Result<RemoteGetFrontendUrlResult, Error> => "remote.getRegisteredFrontendUrl";

    }
}

impl<'a> ClientRpcRemoteHosts<'a> {
    rpc_methods! { call_client(client);
        /// Executes a closed native relay operation through an outgoing engine owned by this SDK connection. Does not accept arbitrary JSON-RPC methods or copy canonical session state.
        params "Execute a closed native operation on an owned remote host."
        returns "Result of a closed native relay operation."
        experimental(rpc) pub(crate) async fn command(&self, params: RemoteHostCommandRequest) -> Result<RemoteHostCommandResult, Error> => "remoteHosts.command";

        /// Allocates an inert outgoing AHP connection owned by this SDK connection. Direct credential sharing requires explicit permission; credentials never cross this interface.
        params "Allocate an inert outgoing connection under the calling SDK connection."
        returns "An allocated, inert outgoing connection."
        experimental(rpc) pub(crate) async fn create(&self, params: RemoteHostCreateRequest) -> Result<RemoteHostCreateResult, Error> => "remoteHosts.create";

        /// Connects an owned outgoing AHP engine using its original transport and renewable account credential.
        params "Address an outgoing connection owned by this SDK connection."
        returns "An outgoing connection's canonical engine snapshot."
        experimental(rpc) pub(crate) async fn connect(&self, params: RemoteHostRequest) -> Result<RemoteHostStateResult, Error> => "remoteHosts.connect";

        /// Reconnects the same outgoing AHP engine and restores its admitted subscriptions without changing account identity.
        params "Address an outgoing connection owned by this SDK connection."
        returns "An outgoing connection's canonical engine snapshot."
        experimental(rpc) pub(crate) async fn reconnect(&self, params: RemoteHostRequest) -> Result<RemoteHostStateResult, Error> => "remoteHosts.reconnect";

        /// Reads the existing outgoing engine snapshot without network access.
        params "Address an outgoing connection owned by this SDK connection."
        returns "An outgoing connection's canonical engine snapshot."
        experimental(rpc) pub(crate) async fn get_state(&self, params: RemoteHostRequest) -> Result<RemoteHostStateResult, Error> => "remoteHosts.getState";

        /// Refreshes the owned remote host's session inventory without attaching to its sessions.
        params "Address an outgoing connection owned by this SDK connection."
        returns "An outgoing connection's canonical engine snapshot."
        experimental(rpc) pub(crate) async fn list_sessions(&self, params: RemoteHostRequest) -> Result<RemoteHostStateResult, Error> => "remoteHosts.listSessions";

        /// Cancels pending allocation and disposes an outgoing connection. Safe before create completes and after prior disposal.
        params "Address an outgoing connection owned by this SDK connection."
        returns "Completion of an outgoing connection operation with no result."
        experimental(rpc) pub(crate) async fn dispose(&self, params: RemoteHostRequest) -> Result<RemoteHostEmptyResult, Error> => "remoteHosts.dispose";

        /// Answers advertised and explicitly requested protected resources with this connection's renewable GitHub credential. Reports independent outcomes.
        params "Authenticate resources using the connection owner's renewable credential."
        returns "Independent authentication outcomes; one failure does not hide other outcomes."
        experimental(rpc) pub(crate) async fn authenticate_resources(&self, params: RemoteHostAuthenticateResourcesRequest) -> Result<RemoteHostAuthenticateResourcesResult, Error> => "remoteHosts.authenticateResources";

        /// Creates a remote session, including native project provisioning when requested, and returns the engine's existing post-creation refresh.
        params "Create a session on the existing remote host."
        returns "The created session and the refresh already performed by its owning engine."
        experimental(rpc) pub(crate) async fn create_session(&self, params: RemoteHostCreateSessionRequest) -> Result<RemoteHostCreateSessionResult, Error> => "remoteHosts.createSession";

        /// Deletes a session through its existing outgoing host engine without creating a local session model.
        params "Operate on a session belonging to an owned outgoing connection."
        returns "Completion of an outgoing connection operation with no result."
        experimental(rpc) pub(crate) async fn delete_session(&self, params: RemoteHostSessionRequest) -> Result<RemoteHostEmptyResult, Error> => "remoteHosts.deleteSession";

        /// Retains a native refcounted remote session subscription and delivers projected actions to the owning SDK connection.
        params "Operate on a session belonging to an owned outgoing connection."
        returns "Completion of an outgoing connection operation with no result."
        experimental(rpc) pub(crate) async fn subscribe_session(&self, params: RemoteHostSessionRequest) -> Result<RemoteHostEmptyResult, Error> => "remoteHosts.subscribeSession";

        /// Releases one native remote session subscription without deleting or stopping the remote session.
        params "Operate on a session belonging to an owned outgoing connection."
        returns "Completion of an outgoing connection operation with no result."
        experimental(rpc) pub(crate) async fn unsubscribe_session(&self, params: RemoteHostSessionRequest) -> Result<RemoteHostEmptyResult, Error> => "remoteHosts.unsubscribeSession";

    }
}

rpc_children! { ClientRpcRepo<'a>, client: Client;
    pub(crate) fn settings(&self) -> ClientRpcRepoSettings<'a> = "repo.settings.*";
}

impl<'a> ClientRpcRepoSettings<'a> {
    rpc_methods! { call_client(client);
        /// Atomically edits one allowed top-level repository setting. Reads the raw file, preserves unrelated keys, applies one scalar or list edit, validates the result and writes under one file lock, so concurrent sibling or list edits are not lost. A malformed or unsafe existing file returns `invalid` without a write; rejected keys, invalid values and I/O errors reject the call.
        params "One atomic edit of an allowed top-level repository setting."
        returns "Outcome of an atomic user or repository settings edit."
        experimental(rpc) pub(crate) async fn edit(&self, params: RepoSettingsEditRequest) -> Result<SettingsEditResult, Error> => "repo.settings.edit";

        /// Reads one repository settings file without settings normalization or layering. The existing JSONC parser accepts comments and trailing commas and applies its prototype-safety rules. Missing or blank files return an empty valid config. Invalid files return an empty config with invalid=true; other read failures reject.
        params "Which repository settings file to read."
        returns "Parsed repository settings without normalization or layering."
        experimental(rpc) pub(crate) async fn read_raw(&self, params: RepoSettingsReadRawRequest) -> Result<RepoSettingsReadRawResult, Error> => "repo.settings.readRaw";

        /// Writes or removes one allowed top-level repository setting through the existing validator and file lock. Preserves unrelated stored keys. Invalid keys, values, existing documents, and I/O errors reject without replacing the file. Deletion requires delete=true; otherwise value must be present.
        params "One key to write or remove in a repository settings file."
        experimental(rpc) pub(crate) async fn write_key(&self, params: RepoSettingsWriteKeyRequest) -> Result<(), Error> => "repo.settings.writeKey", discard serde::de::IgnoredAny;

        /// Replaces the repository-overridable settings in one locked write. Allowed keys present in settings are validated and written; allowed keys absent from settings are removed. Other input keys are ignored, and unknown keys already stored in the file remain unchanged. Invalid values or an invalid existing file reject without a partial write.
        params "The complete set of repository-overridable settings to store."
        experimental(rpc) pub(crate) async fn write_all(&self, params: RepoSettingsWriteAllRequest) -> Result<(), Error> => "repo.settings.writeAll", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcRuntime<'a> {
    rpc_methods! { call_client(client);
        /// Gracefully shuts down an SDK-owned runtime. The response is sent only after cleanup completes; callers may then terminate the owned runtime process.
        experimental(rpc) pub async fn shutdown(&self) -> Result<(), Error> => "runtime.shutdown", discard serde::de::IgnoredAny;

        /// Opens an authorization URL using the same browser policy as the runtime's OAuth flows, including BROWSER and COPILOT_DEBUG_BROWSER. Refuses extension callers.
        params "An authorization URL for the host browser."
        experimental(rpc) pub(crate) async fn open_browser(&self, params: RuntimeOpenBrowserRequest) -> Result<(), Error> => "runtime.openBrowser", discard serde::de::IgnoredAny;

        /// Opens an authorization URL with the platform browser or COPILOT_DEBUG_BROWSER. Requires a trusted in-process CLI host.
        params "An authorization URL for the host browser."
        experimental(rpc) pub(crate) async fn open_platform_browser(&self, params: RuntimeOpenBrowserRequest) -> Result<(), Error> => "runtime.openPlatformBrowser", discard serde::de::IgnoredAny;

    }
}

rpc_children! { ClientRpcSandbox<'a>, client: Client;
    pub fn proxy_ca(&self) -> ClientRpcSandboxProxyCa<'a> = "sandbox.proxyCa.*";
    pub(crate) fn proxy_secret(&self) -> ClientRpcSandboxProxySecret<'a> = "sandbox.proxySecret.*";
    pub(crate) fn settings(&self) -> ClientRpcSandboxSettings<'a> = "sandbox.settings.*";
}

impl<'a> ClientRpcSandbox<'a> {
    rpc_methods! { call_client(client);
        /// Atomically consumes the first-enable sandbox onboarding marker in the supplied host context. Reports whether this call first recorded the marker, including prior consumption through the sandbox enable command. The caller owns its onboarding message.
        params "The filesystem and environment facts a user-settings file is resolved from. Passed explicitly rather than read from the runtime's own process, so a host whose configuration directory differs from its process environment resolves the file it means."
        returns "The result of atomically consuming the user's first-enable sandbox marker."
        experimental(rpc) pub(crate) async fn consume_onboarding(&self, params: UserSettingsHostContext) -> Result<SandboxConsumeOnboardingResult, Error> => "sandbox.consumeOnboarding";

        /// Returns the runtime's writable temporary directory for local hosts that stage files for sandboxed tools. On macOS without TMPDIR, this is the runtime's private directory, not another host library's independent private directory. Remote clients must not interpret this runtime-local filesystem path.
        returns "The runtime-local temporary directory allowed by the default sandbox grants, with Node-style trailing-separator trimming."
        experimental(rpc) pub(crate) async fn get_temporary_directory(&self) -> Result<SandboxGetTemporaryDirectoryResult, Error> => "sandbox.getTemporaryDirectory";

        /// Returns sandbox opt-out capability and managed-policy notices from the same authoritative policy rules. Hosts use this projection to keep status labels and policy notices consistent without duplicating policy defaults.
        params "Policy values a host needs to describe the effective sandbox."
        returns "Authoritative policy labels and opt-out capability for a host."
        experimental(rpc) pub(crate) async fn get_policy_presentation(&self, params: SandboxPolicyPresentationParams) -> Result<SandboxPolicyPresentationResult, Error> => "sandbox.getPolicyPresentation";

        /// Probes how shell commands start under the managed learning policy and explains why a host cannot apply permissive learning mode. Hosts must await this probe instead of assuming denial capture support.
        params "Effective sandbox and managed policy used for the learning-mode probe."
        returns "How shell commands start under the managed learning policy."
        experimental(rpc) pub(crate) async fn get_learning_mode_start(&self, params: SandboxLearningModeStartParams) -> Result<SandboxLearningModeStartResult, Error> => "sandbox.getLearningModeStart";

        /// Normalizes a sandbox credential host pattern or proxy URL with the runtime validation rule before a host saves it. Invalid host patterns fail the request; invalid proxy URLs return no accepted value.
        params "One sandbox value to normalize before saving it."
        returns "Normalized value, absent when the runtime rejects a proxy URL."
        experimental(rpc) pub(crate) async fn normalize_input(&self, params: SandboxNormalizeInputParams) -> Result<SandboxNormalizeInputResult, Error> => "sandbox.normalizeInput";

        /// Compares sandbox configurations under runtime identity rules, ignoring managed routing provenance and inactive routing flags. Hosts use this result to avoid restarting services when their effective policy does not change.
        params "Sandbox configurations to compare under runtime identity rules."
        returns "Whether both configurations describe the same effective sandbox."
        experimental(rpc) pub(crate) async fn configs_equal(&self, params: SandboxConfigsEqualParams) -> Result<SandboxConfigsEqualResult, Error> => "sandbox.configsEqual";

        /// Raises a user's sandbox settings to an administrator's managed sandbox floor and returns the result a session should actually run under. The floor can only tighten: an enterprise force-on is reflected even when the user's own `enabled` is false, and a user cannot lower a setting the floor raised. The result is normalized through the declared sandbox shape, so a key reorder or an undeclared passthrough key is not mistaken for a policy change by callers that diff two results. A host must call this rather than merge the two layers itself, because reimplementing the direction of the fold is what turns an administrator's floor into a suggestion.
        params "The user's sandbox settings and the managed sandbox floor to raise them to."
        returns "The user's sandbox settings raised to the managed floor."
        experimental(rpc) pub(crate) async fn resolve_floored_config(&self, params: SandboxResolveFlooredConfigParams) -> Result<SandboxResolveFlooredConfigResult, Error> => "sandbox.resolveFlooredConfig";

        /// Builds the effective filesystem policy one `@`-file picker checks its suggestions against, so Git discovery and grant canonicalization run once for the picker's lifetime instead of on every debounced keystroke. Returns no policy when the sandbox is absent or disabled, which the paired filter reads as "keep every candidate". A host must pair this with `sandbox.filterPickerCandidates` rather than resolve a grant list itself, because the picker's grants are narrower than a file tool's — the same path a built-in tool may read can be one the picker must not offer.
        params "The working directory and sandbox settings to build a file-picker policy from."
        returns "The prepared file-picker policy, or none when the sandbox is disabled."
        experimental(rpc) pub(crate) async fn prepare_picker_policy(&self, params: SandboxPreparePickerPolicyParams) -> Result<SandboxPreparePickerPolicyResult, Error> => "sandbox.preparePickerPolicy";

        /// Checks a batch of `@`-file picker suggestions against a policy prepared by `sandbox.preparePickerPolicy` and returns one allow decision per candidate, positionally aligned with the request. Batched deliberately: each check canonicalizes a path component-by-component through the real filesystem, so one call amortizes that over a single hop rather than dozens while the user types. A directory the policy does not itself allow can still be kept as a waypoint to an allowed subtree. An absent policy keeps every candidate.
        params "A batch of file-picker candidates to check against a prepared policy."
        returns "Per-candidate allow decisions, positionally aligned with the request."
        experimental(rpc) pub(crate) async fn filter_picker_candidates(&self, params: SandboxFilterPickerCandidatesParams) -> Result<SandboxFilterPickerCandidatesResult, Error> => "sandbox.filterPickerCandidates";

        /// The sandbox a single named feature actually launches under, which is not the same as the session's sandbox. A feature is routed out of the sandbox by its own flag — `sandboxMcpServers`, `sandboxLspServers` — so an enabled session can still start one server confined and another free. Returns a disabled sandbox rather than an error when the host has no sandbox slice at all, so an absent config and an opted-out feature read alike at the launch site. A host must ask per feature rather than reuse the session config, because reading only `enabled` confines a server the user opted out of, or reports as sandboxed one that is not.
        params "A sandbox config and the per-feature routing flag to resolve it for."
        returns "The sandbox a named feature actually launches under."
        experimental(rpc) pub(crate) async fn resolve_for_optional(&self, params: SandboxEffectiveForOptionalParams) -> Result<SandboxEffectiveForOptionalResult, Error> => "sandbox.resolveForOptional";

        /// Reports whether this machine can run an OS-level command sandbox at all. A host must ask before it offers sandboxing, because the answer is a property of the machine rather than of any setting: on Linux it depends on bubblewrap being installed, and on Windows on the OS build supporting BaseContainer. Probing it requires spawning a process the first time, so the answer is cached for the life of the runtime. A host that assumes support and enables the sandbox anyway produces a session in which every shell command fails.
        returns "True when an OS-level sandbox can run on this host."
        experimental(rpc) pub(crate) async fn check_platform_support(&self) -> Result<SandboxCheckPlatformSupportResult, Error> => "sandbox.checkPlatformSupport";

        /// Reports whether this Windows host's BaseContainer implementation can reach the host's loopback interface directly, which is what a local-network policy needs to avoid routing through the egress proxy. Like `sandbox.checkPlatformSupport`, the answer is a property of the machine's OS build rather than of any setting, and resolving it the first time spawns a platform probe. A host that offers the direct local-network option on a machine that lacks the capability produces a session whose sandboxed commands cannot reach local services. Always false off Windows.
        returns "True when the sandbox on this host can reach host loopback directly."
        experimental(rpc) pub(crate) async fn check_windows_host_loopback_support(&self) -> Result<SandboxCheckWindowsHostLoopbackSupportResult, Error> => "sandbox.checkWindowsHostLoopbackSupport";

        /// The explanation a host shows when it refuses an explicit request to turn the sandbox on for a machine that cannot run one. Carries the platform-specific remedy — install bubblewrap, update Windows — and the documentation link, so a host that got `false` from `sandbox.checkPlatformSupport` does not have to compose its own reason and cannot describe the same machine differently from the runtime's own spawn path.
        returns "The user-facing refusal, including the platform remedy and the documentation link."
        experimental(rpc) pub(crate) async fn get_unsupported_message(&self) -> Result<SandboxGetUnsupportedMessageResult, Error> => "sandbox.getUnsupportedMessage";

        /// The notice a host shows when a stored `sandbox` setting is being ignored for this session because the machine cannot enforce it. Distinct from `sandbox.getUnsupportedMessage`, which refuses an explicit request: this one reports that a setting the user already saved is inert, states that commands will run unsandboxed, and confirms the stored setting itself is left alone. A host that stays silent here leaves the user believing a sandbox is active.
        returns "The user-facing notice that a saved sandbox setting is inert for this session."
        experimental(rpc) pub(crate) async fn get_unsupported_setting_disabled_notice(&self) -> Result<SandboxGetUnsupportedSettingDisabledNoticeResult, Error> => "sandbox.getUnsupportedSettingDisabledNotice";

        /// The warning a host prints at startup when a session asked for a sandbox on a machine that cannot run one. The third of the unsupported notices, and the only one that depends on the policy in force: it names the remedy the reader can actually act on, which is the stored setting for an unmanaged host, an administrator for a managed one, and waiting for the policy to resolve when the sandbox stayed on only because the policy could not be determined. Returns no notice when the machine does support a sandbox, so a host can call it unconditionally on the startup path. A host that composes its own warning tells a managed user to change a setting their policy will overwrite.
        params "The managed sandbox policy in force, which selects which remedy the notice offers."
        returns "The startup warning, absent when the machine can run a sandbox."
        experimental(rpc) pub(crate) async fn get_unsupported_startup_notice(&self, params: SandboxUnsupportedStartupNoticeParams) -> Result<SandboxUnsupportedStartupNoticeResult, Error> => "sandbox.getUnsupportedStartupNotice";

        /// The warning to show before a user adds a sandbox path grant, when the sandbox backend cannot honor it. On Windows a read/write grant on a drive root such as `C:\` or `V:\` is accepted but gives no access to the files inside it, so the warning steers the user to a specific folder. A read-only grant on a drive root works and gets no warning. The grant is still stored as written: this only advises. Returns no warning on other platforms and for paths that are not a drive root, so a host can call it unconditionally while the user types. A host must ask rather than test the path itself, because which volume shapes the backend honors is a property of the backend, and a host-side check goes stale when it changes.
        params "The path a user is about to grant."
        returns "Advice for a path grant, when it needs any."
        experimental(rpc) pub(crate) async fn get_path_grant_warning(&self, params: SandboxPathGrantWarningParams) -> Result<SandboxPathGrantWarningResult, Error> => "sandbox.getPathGrantWarning";

        /// Whether one slash command stays reachable while sandbox enforcement is unavailable and the session is otherwise blocked. The permitted set is deliberately narrow — commands that only report state, and the few that let the user repair or leave the situation — and it is keyed on the arguments as well as the name, so `/sandbox status` is admitted where `/sandbox enable` is not. A host must ask rather than keep its own list: a command this returns false for is one the runtime would refuse anyway, and a divergent list either strands the user with no way out or admits a command that acts on an unenforced session.
        params "One slash command, as typed, to test against the enforcement-block allowlist."
        returns "True when the command stays available while enforcement is blocked."
        experimental(rpc) pub(crate) async fn check_enforcement_command(&self, params: SandboxEnforcementCommandAllowedParams) -> Result<SandboxCheckEnforcementCommandResult, Error> => "sandbox.checkEnforcementCommand";

        /// Returns the documentation URL a host should point a user at when it declines or downgrades a sandbox setting. The runtime owns the address so every surface cites the same page and a host does not hard-code a link that later moves.
        returns "The documentation URL a host cites when it declines or downgrades a sandbox setting."
        experimental(rpc) pub(crate) async fn get_docs_url(&self) -> Result<SandboxDocsUrlResult, Error> => "sandbox.getDocsUrl";

        /// Reports whether the host running this runtime can run the command sandbox, without starting a session or spawning a sandboxed command.
        returns "Whether the host running this runtime can run the command sandbox. The runtime checks `supported` once per process. A capability answer can change while the process runs, for example after the user installs a missing package."
        experimental(rpc) pub async fn get_host_support(&self) -> Result<SandboxHostSupport, Error> => "sandbox.getHostSupport";

        /// Lists every host dependency the command sandbox needs for both filesystem and network isolation, with whether each is met, and the fixed command that installs the missing ones. Each requirement is checked directly rather than through the sandbox backend's own probe, which stops at the first missing piece. Changes nothing on the host. Only Linux has installable dependencies.
        returns "Every host dependency of the command sandbox and how to install the missing ones. Only Linux has installable dependencies; other platforms report no requirements."
        experimental(rpc) pub async fn check_requirements(&self) -> Result<SandboxRequirementsReport, Error> => "sandbox.checkRequirements";

        /// Checks that the command sandbox works by running it: an explicit Bubblewrap launch, a sandbox that must enforce read/write, read-only and denied paths, and a request from inside the sandbox. Use it after installing the missing requirements to decide whether the repair worked and whether the runtime process must restart before sessions can use the sandbox. Can take tens of seconds on a slow network.
        returns "Result of running the sandbox for real to check that its host dependencies work."
        experimental(rpc) pub async fn verify_requirements(&self) -> Result<SandboxRequirementsVerification, Error> => "sandbox.verifyRequirements";

    }
}

impl<'a> ClientRpcSandboxProxyCa<'a> {
    rpc_methods! { call_client(client);
        /// Atomically replaces a stale stored certificate authority only if OS trust does not include it. Never trusts the replacement. Returns false when no certificate authority exists, it is current, or another process already trusted it. A host can use this after a user declines an update without granting consent to trust a replacement.
        params "Selects a Copilot profile and the credential hosts that its sandbox credential-proxy certificate authority must cover. The runtime always adds the hosts from that profile's saved user settings."
        returns "True when the untrusted stale certificate authority was replaced."
        experimental(rpc) pub async fn rotate_if_untrusted(&self, params: SandboxProxyCaProfileRequest) -> Result<SandboxProxyCaRotateIfUntrustedResult, Error> => "sandbox.proxyCa.rotateIfUntrusted";

        /// Removes the stored certificate authority for the selected Copilot configuration directory from OS trust. Keeps the stored certificate authority. Can show an OS authentication prompt. The sandboxConfig field does not affect removal.
        params "Selects a Copilot profile and the credential hosts that its sandbox credential-proxy certificate authority must cover. The runtime always adds the hosts from that profile's saved user settings."
        returns "Status of the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn remove_for_config_dir(&self, params: SandboxProxyCaProfileRequest) -> Result<SandboxProxyCaStatus, Error> => "sandbox.proxyCa.removeForConfigDir";

        /// Reports whether the user declined the ordinary certificate-authority installation offer in this explicit host context. A stale certificate authority still needs a new consent decision.
        params "The filesystem and environment facts a user-settings file is resolved from. Passed explicitly rather than read from the runtime's own process, so a host whose configuration directory differs from its process environment resolves the file it means."
        returns "True when the ordinary installation offer was declined."
        experimental(rpc) pub async fn get_declined(&self, params: UserSettingsHostContext) -> Result<SandboxProxyCaGetDeclinedResult, Error> => "sandbox.proxyCa.getDeclined";

        /// Remembers a user's decline of the ordinary certificate-authority installation offer in this explicit host context. Changes no certificate or OS trust. Hosts must not call this when an offer was never shown or when the user declines an update to a stale certificate authority.
        params "The filesystem and environment facts a user-settings file is resolved from. Passed explicitly rather than read from the runtime's own process, so a host whose configuration directory differs from its process environment resolves the file it means."
        experimental(rpc) pub async fn decline(&self, params: UserSettingsHostContext) -> Result<(), Error> => "sandbox.proxyCa.decline", discard serde::de::IgnoredAny;

        /// Reports whether this runtime process can offer installing the sandbox credential-proxy certificate authority into OS trust.
        returns "True when this process can offer installing the sandbox credential-proxy certificate authority into OS trust."
        experimental(rpc) pub async fn check_installation_support(&self) -> Result<SandboxProxyCaCheckInstallationSupportResult, Error> => "sandbox.proxyCa.checkInstallationSupport";

        /// Reports whether this sandbox configuration uses the credential proxy and can need certificate-authority setup.
        params "Identifies the credential hosts that the persistent certificate authority of the sandbox credential proxy must cover. The runtime always adds the hosts from the saved user settings."
        returns "True when the sandbox configuration uses the credential proxy and can need certificate-authority setup."
        experimental(rpc) pub async fn check_relevance(&self, params: SandboxProxyCaRequest) -> Result<SandboxProxyCaCheckRelevanceResult, Error> => "sandbox.proxyCa.checkRelevance";

        /// Reports whether the persistent certificate authority of the sandbox credential proxy exists, whether OS trust includes it, and whether it must be rotated. Changes nothing.
        params "Identifies the credential hosts that the persistent certificate authority of the sandbox credential proxy must cover. The runtime always adds the hosts from the saved user settings."
        returns "Status of the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn get_status(&self, params: SandboxProxyCaRequest) -> Result<SandboxProxyCaStatus, Error> => "sandbox.proxyCa.getStatus";

        /// Creates the persistent certificate authority of the sandbox credential proxy if none is stored, without changing OS trust, and returns the path of its public certificate. Keeps an existing certificate authority, even one that must be rotated. Fails where OS trust is unsupported. Trust it with sandbox.proxyCa.trust: the CLI trusts only the hosts in the saved user settings, so it refuses a certificate authority that also covers hosts from sandboxConfig.
        params "Identifies the credential hosts that the persistent certificate authority of the sandbox credential proxy must cover. The runtime always adds the hosts from the saved user settings."
        returns "Result of creating the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn create(&self, params: SandboxProxyCaRequest) -> Result<SandboxProxyCaCreateResult, Error> => "sandbox.proxyCa.create";

        /// Replaces the persistent certificate authority of the sandbox credential proxy with a new one for the current credential hosts. If OS trust included the old one, removes it and trusts the new one, which can show an OS authentication prompt. Running sandboxed tools keep the old certificate authority until they restart.
        params "Identifies the credential hosts that the persistent certificate authority of the sandbox credential proxy must cover. The runtime always adds the hosts from the saved user settings."
        returns "Status of the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn rotate(&self, params: SandboxProxyCaRequest) -> Result<SandboxProxyCaStatus, Error> => "sandbox.proxyCa.rotate";

        /// Adds the persistent certificate authority of the sandbox credential proxy to OS trust, so sandboxed clients that read only OS trust accept the proxy. Call create first. Refuses a certificate authority that is not constrained to the current credential hosts. Can show an OS authentication prompt.
        params "Identifies the credential hosts that the persistent certificate authority of the sandbox credential proxy must cover. The runtime always adds the hosts from the saved user settings."
        returns "Status of the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn trust(&self, params: SandboxProxyCaRequest) -> Result<SandboxProxyCaStatus, Error> => "sandbox.proxyCa.trust";

        /// Reports whether the selected Copilot profile's sandbox credential-proxy certificate authority exists, whether OS trust includes it, and whether it needs rotation. Changes nothing.
        params "Selects a Copilot profile and the credential hosts that its sandbox credential-proxy certificate authority must cover. The runtime always adds the hosts from that profile's saved user settings."
        returns "Status of the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn get_status_for_config_dir(&self, params: SandboxProxyCaProfileRequest) -> Result<SandboxProxyCaStatus, Error> => "sandbox.proxyCa.getStatusForConfigDir";

        /// Creates the selected Copilot profile's sandbox credential-proxy certificate authority if none exists. Returns its public certificate path without changes to OS trust. Keeps an existing certificate authority, even when it needs rotation. Fails where OS trust is unsupported. Use sandbox.proxyCa.trustForConfigDir to trust it.
        params "Selects a Copilot profile and the credential hosts that its sandbox credential-proxy certificate authority must cover. The runtime always adds the hosts from that profile's saved user settings."
        returns "Result of creating the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn create_for_config_dir(&self, params: SandboxProxyCaProfileRequest) -> Result<SandboxProxyCaCreateResult, Error> => "sandbox.proxyCa.createForConfigDir";

        /// Replaces the selected Copilot profile's sandbox credential-proxy certificate authority for its current credential hosts. If OS trust included the old certificate authority, removes it and trusts the replacement. Can show an OS authentication prompt. Active sandboxed tools keep the old certificate authority until they restart.
        params "Selects a Copilot profile and the credential hosts that its sandbox credential-proxy certificate authority must cover. The runtime always adds the hosts from that profile's saved user settings."
        returns "Status of the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn rotate_for_config_dir(&self, params: SandboxProxyCaProfileRequest) -> Result<SandboxProxyCaStatus, Error> => "sandbox.proxyCa.rotateForConfigDir";

        /// Adds the selected Copilot profile's sandbox credential-proxy certificate authority to OS trust. Call createForConfigDir first. Refuses a certificate authority that is not constrained to the current credential hosts. Can show an OS authentication prompt.
        params "Selects a Copilot profile and the credential hosts that its sandbox credential-proxy certificate authority must cover. The runtime always adds the hosts from that profile's saved user settings."
        returns "Status of the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn trust_for_config_dir(&self, params: SandboxProxyCaProfileRequest) -> Result<SandboxProxyCaStatus, Error> => "sandbox.proxyCa.trustForConfigDir";

        /// Validates and adds a supplied credential-proxy CA certificate to OS trust. Device-management hosts can distribute a certificate file and explicitly permit its credential hosts. Includes the selected profile's saved credential hosts. Refuses unsafe certificate constraints before any OS trust change. Without a file, uses the selected profile's stored CA. Can show an OS authentication prompt.
        params "A certificate file and the credential hosts permitted by the caller for OS trust."
        returns "Status of the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn trust_certificate(&self, params: SandboxProxyCaTrustCertificateRequest) -> Result<SandboxProxyCaStatus, Error> => "sandbox.proxyCa.trustCertificate";

        /// Removes the persistent certificate authority of the sandbox credential proxy from OS trust. Keeps the stored certificate authority. Can show an OS authentication prompt. Sandboxed clients that read only OS trust then reject the proxy; clients that read the per-process certificate bundle continue to work.
        returns "Status of the persistent certificate authority of the sandbox credential proxy."
        experimental(rpc) pub async fn remove(&self) -> Result<SandboxProxyCaStatus, Error> => "sandbox.proxyCa.remove";

    }
}

impl<'a> ClientRpcSandboxProxySecret<'a> {
    rpc_methods! { call_client(client);
        /// Reports where this runtime keeps the sandbox proxy password: the credential store directory and the entry identifier within it. Both are derived from the configuration directory this runtime was started with, so a host does not resolve them itself. Read this to recognize a `${secret:…}` value in stored sandbox settings as this runtime's own proxy password rather than a reference the user wrote by hand. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract.
        returns "Where this runtime keeps the sandbox proxy password."
        experimental(rpc) pub(crate) async fn get_location(&self) -> Result<SandboxProxySecretLocation, Error> => "sandbox.proxySecret.getLocation";

        /// Reads the stored sandbox proxy password from the credential store `sandbox.proxySecret.getLocation` names, preferring the OS keychain and falling back to the on-disk store. Reports an absent value rather than failing when no entry exists. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract.
        returns "The stored sandbox proxy password, if one is present."
        experimental(rpc) pub(crate) async fn get(&self) -> Result<SandboxProxySecretGetResult, Error> => "sandbox.proxySecret.get";

        /// Stores the sandbox proxy password in the credential store `sandbox.proxySecret.getLocation` names, replacing any existing entry. Reports whether the OS keychain accepted it or it fell back to the on-disk store. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract.
        params "The sandbox proxy password to store."
        returns "Where the sandbox proxy password was stored."
        experimental(rpc) pub(crate) async fn save(&self, params: SandboxProxySecretSaveRequest) -> Result<SandboxProxySecretSaveResult, Error> => "sandbox.proxySecret.save";

        /// Removes the stored sandbox proxy password from the credential store `sandbox.proxySecret.getLocation` names. Succeeds when no entry exists, so it is safe to call while clearing a proxy password whose origin is unknown. Marked internal because it exists to carry a CLI call site off the napi boundary onto the SDK contract.
        experimental(rpc) pub(crate) async fn delete(&self) -> Result<(), Error> => "sandbox.proxySecret.delete", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcSandboxSettings<'a> {
    rpc_methods! { call_client(client);
        /// Resolves a stored sandbox settings object into the effective one, filling every value the user left unset with its default. Read this to render or reason about the sandbox configuration a session would actually run under, rather than the sparse document the user wrote.
        params "The stored sandbox settings to resolve against the defaults."
        returns "The effective sandbox settings, with every unset value resolved to its default."
        experimental(rpc) pub(crate) async fn apply_defaults(&self, params: SandboxApplyDefaultsRequest) -> Result<SandboxSettingsApplyDefaultsResult, Error> => "sandbox.settings.applyDefaults";

        /// Resolves the settings file for an explicit host context. Editors can capture their file baseline before an asynchronous settings read.
        params "The filesystem and environment facts a user-settings file is resolved from. Passed explicitly rather than read from the runtime's own process, so a host whose configuration directory differs from its process environment resolves the file it means."
        returns "The settings file selected by the supplied configuration directory, home directory, and environment."
        experimental(rpc) pub(crate) async fn get_path(&self, params: UserSettingsHostContext) -> Result<SandboxSettingsGetPathResult, Error> => "sandbox.settings.getPath";

        /// Reads sandbox settings from the supplied host context and applies runtime defaults. Editors and other local hosts can inspect both the resolved settings and the sparse stored override.
        params "The host context to read sandbox settings from."
        returns "The resolved sandbox settings and the user's sparse stored override."
        experimental(rpc) pub(crate) async fn load(&self, params: SandboxSettingsLoadRequest) -> Result<SandboxSettingsLoadResult, Error> => "sandbox.settings.load";

        /// Merges and persists a sandbox settings patch under the runtime settings transaction. Filesystem, network, and seatbelt patches update userPolicy without replacing unrelated settings.
        params "A sandbox settings patch and the host context that selects its settings file."
        experimental(rpc) pub(crate) async fn update(&self, params: SandboxSettingsUpdateRequest) -> Result<(), Error> => "sandbox.settings.update", discard serde::de::IgnoredAny;

        /// Saves an accepted sandbox path grant for future sessions. Grants remain literal, duplicate entries are not added, and reported read-only entries are removed only by their exact stored spelling.
        params "A literal sandbox path grant to save in the user's settings."
        experimental(rpc) pub(crate) async fn persist_path_grant(&self, params: SandboxSettingsPersistPathGrantRequest) -> Result<(), Error> => "sandbox.settings.persistPathGrant", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcSecrets<'a> {
    rpc_methods! { call_client(client);
        /// Redacts host output with the runtime's current secret sources, including when SDK-managed secret registration is disabled. Extensions cannot call this method. Does not retain the input.
        params "Content to redact with the runtime's process filter."
        returns "Content after runtime-owned redaction."
        experimental(rpc) pub(crate) async fn filter_for_host(&self, params: SecretsFilterRequest) -> Result<SecretsFilterResult, Error> => "secrets.filterForHost";

        /// Registers secret values for best-effort redaction in session logs and exports while this client remains connected. Repeated adds are idempotent. Discouraged for runtime code: retain an owned secret registration instead. Remove rotating or unused values with secrets.removeFilterValues; historical output and late echoes may no longer be redacted after removal or disconnect.
        params "Secret values to add to the redaction filter."
        returns "Confirmation that the secret values were registered."
        experimental(rpc) pub async fn add_filter_values(&self, params: SecretsAddFilterValuesRequest) -> Result<SecretsAddFilterValuesResult, Error> => "secrets.addFilterValues";

        /// Releases values previously added by this client. Repeated or unmatched removals are no-ops; other live registrations remain effective. Only remove values once they are reasonably unlikely to be logged again: historical output and late echoes may no longer be redacted.
        params "Secret values this client no longer needs redacted."
        returns "Confirmation that this client's registrations were released."
        experimental(rpc) pub async fn remove_filter_values(&self, params: SecretsRemoveFilterValuesRequest) -> Result<SecretsRemoveFilterValuesResult, Error> => "secrets.removeFilterValues";

        /// Redacts text or JSON with the runtime's process filter, including registered values and live environment sources. Requires COPILOT_ENABLE_SECRET_FILTERING=true in the runtime's environment, as for secrets.addFilterValues.
        params "Content to redact with the runtime's process filter."
        returns "Content after runtime-owned redaction."
        experimental(rpc) pub async fn filter(&self, params: SecretsFilterRequest) -> Result<SecretsFilterResult, Error> => "secrets.filter";

    }
}

impl<'a> ClientRpcSessionFs<'a> {
    rpc_methods! { call_client(client);
        /// Registers an SDK client as the session filesystem provider.
        params "Initial working directory, session-state path layout, and path conventions used to register the calling SDK client as the session filesystem provider. A registered provider is authoritative for path interpretation and filesystem facts used by workspace permission validation. Paths are interpreted lexically; home-relative paths (`~` and `~/...`) and Windows drive-relative paths such as `C:foo` are unsupported. Until provider-side canonicalization is supported, providers must not expose symlinks inside allowed roots that escape those roots."
        returns "Indicates whether the calling client was registered as the session filesystem provider."
        experimental(rpc) pub async fn set_provider(&self, params: SessionFsSetProviderRequest) -> Result<SessionFsSetProviderResult, Error> => "sessionFs.setProvider";

    }
}

rpc_children! { ClientRpcSessions<'a>, client: Client;
    pub(crate) fn forge_proposals(&self) -> ClientRpcSessionsForgeProposals<'a> = "sessions.forgeProposals.*";
}

impl<'a> ClientRpcSessions<'a> {
    rpc_methods! { call_client(client);
        /// Validates an explicit session name with the canonical session naming rules and returns an optional error.
        params "A friendly name to validate before a session mutation."
        returns "The shared session-name policy decision."
        experimental(rpc) pub(crate) async fn validate_name(&self, params: SessionsValidateNameRequest) -> Result<SessionsValidateNameResult, Error> => "sessions.validateName";

        /// Validates semantic session JSONL and imports canonical events into a fresh local session with rollback. Dry runs perform no authentication, network calls, or writes.
        params "Semantic conversation input for local import or validation."
        returns "Semantic session import outcome."
        experimental(rpc) pub(crate) async fn import_semantic(&self, params: SessionsImportSemanticRequest) -> Result<SessionsImportSemanticResult, Error> => "sessions.importSemantic";

        /// Validates semantic session JSONL and imports canonical events into a fresh local session with rollback. Dry runs perform no authentication, network calls, or writes.
        params "Semantic conversation input for local import or validation."
        returns "Semantic session import outcome."
        notes {
            ///
            /// Accepts [`SessionsImportSemanticOptions`], including inputs added after [`SessionsImportSemanticRequest`].
        }
        experimental(rpc) pub(crate) async fn import_semantic_with_options(&self, params: SessionsImportSemanticOptions) -> Result<SessionsImportSemanticResult, Error> => "sessions.importSemantic";

        /// Validates semantic session JSONL and imports a new local session. Dry runs create no session.
        params "Input for a semantic session import."
        returns "Result of a semantic session import."
        experimental(rpc) pub async fn import(&self, params: SessionImportRequest) -> Result<SessionImportResult, Error> => "sessions.import";

        /// Validates semantic session JSONL and imports a new local session. Dry runs create no session.
        params "Input for a semantic session import."
        returns "Result of a semantic session import."
        notes {
            ///
            /// Accepts [`SessionImportOptions`], including inputs added after [`SessionImportRequest`].
        }
        experimental(rpc) pub async fn import_with_options(&self, params: SessionImportOptions) -> Result<SessionImportResult, Error> => "sessions.import";

        /// Creates or resumes a local session and returns the opened session ID.
        params "Open a session by creating, resuming, attaching, connecting to a remote, or handing off."
        returns "Result of opening a session."
        experimental(rpc) pub async fn open(&self, params: SessionOpenParams) -> Result<SessionOpenResult, Error> => "sessions.open";

        /// Creates a new session by forking persisted history from an existing session.
        params "Source session identifier to fork from, optional event-ID boundary, and optional friendly name for the new session."
        returns "Identifier and optional friendly name assigned to the newly forked session."
        experimental(rpc) pub async fn fork(&self, params: SessionsForkRequest) -> Result<SessionsForkResult, Error> => "sessions.fork";

        /// Connects to an existing remote session and exposes it as an SDK session.
        params "Remote session connection parameters."
        returns "Remote session connection result."
        experimental(rpc) pub async fn connect(&self, params: ConnectRemoteSessionParams) -> Result<RemoteSessionConnectionResult, Error> => "sessions.connect";

        /// Lists sessions, optionally filtered by source and working-directory context. Returned entries are discriminated by `isRemote`: local entries carry only the lightweight `LocalSessionMetadataValue` shape; remote entries carry the full `RemoteSessionMetadataValue` shape (repository, PR number, taskType, etc.).
        returns "Sessions matching the filter, ordered most-recently-modified first."
        experimental(rpc) pub async fn list(&self) -> Result<SessionList, Error> => "sessions.list";

        /// Lists sessions, optionally filtered by source and working-directory context. Returned entries are discriminated by `isRemote`: local entries carry only the lightweight `LocalSessionMetadataValue` shape; remote entries carry the full `RemoteSessionMetadataValue` shape (repository, PR number, taskType, etc.).
        params "Optional source filter, metadata-load limit, and context filter applied to the returned sessions."
        returns "Sessions matching the filter, ordered most-recently-modified first."
        experimental(rpc) pub async fn list_with_params(&self, params: SessionsListRequest) -> Result<SessionList, Error> => "sessions.list";

        /// Lists canonical live session identities owned by this engine. Includes SDK and protocol sessions without scanning saved history or consulting terminal views.
        returns "Canonical live membership owned by this runtime engine."
        experimental(rpc) pub(crate) async fn list_active(&self) -> Result<SessionsListActiveResult, Error> => "sessions.listActive";

        /// Lists canonical live session identities owned by this engine. Includes SDK and protocol sessions without scanning saved history or consulting terminal views.
        params "Optional private projections of canonical live membership."
        returns "Canonical live membership owned by this runtime engine."
        experimental(rpc) pub(crate) async fn list_active_with_params(&self, params: SessionsListActiveRequest) -> Result<SessionsListActiveResult, Error> => "sessions.listActive";

        /// Reads lightweight persisted metadata for one local session without opening it.
        params "Session ID whose persisted metadata should be read."
        returns "Persisted local session metadata when the session exists."
        experimental(rpc) pub(crate) async fn get_metadata(&self, params: SessionsGetMetadataRequest) -> Result<SessionsGetMetadataResult, Error> => "sessions.getMetadata";

        /// Lists persisted local sessions with optional exact working-directory, repository, detached-session, and result-limit pushdown. Hydrates disk-backed session metadata lazily in newest-modified, ascending-ID order until the limit is satisfied.
        params "Lists persisted local sessions with optional filter and result limit pushdown."
        returns "Sessions matching the filter, ordered most-recently-modified first."
        experimental(rpc) pub(crate) async fn list_local(&self, params: SessionsListLocalRequest) -> Result<SessionList, Error> => "sessions.listLocal";

        /// Lists one step of the signed-in user's Mission Control tasks, including archived tasks, as remote session metadata. Each step follows the task list's `Link: rel="next"` header (falling back to the next page number when there is none) for up to one active and one archived page, and returns a continuation for the next step. HTTP failures are reported in `failure` rather than as an RPC error so callers keep the status, payload and `retryAfterMs`.
        params "Requests the next step of a Mission Control task listing that follows `Link: rel=\"next\"` pagination."
        returns "One step of a Mission Control task listing: up to one active page and one archived page."
        experimental(rpc) pub(crate) async fn list_remote_page(&self, params: SessionsListRemotePageRequest) -> Result<SessionsListRemotePageResult, Error> => "sessions.listRemotePage";

        /// Reads client-owned metadata for multiple persisted local sessions without opening them. Results preserve request order and report missing, corrupt, unsupported, or temporarily unavailable sessions independently.
        params "Bounded batch request for client-owned metadata from persisted local sessions."
        returns "Ordered client metadata outcomes for the requested local sessions."
        experimental(rpc) pub async fn get_client_metadata(&self, params: SessionsGetClientMetadataRequest) -> Result<SessionsGetClientMetadataResult, Error> => "sessions.getClientMetadata";

        /// Reads a page of durable events directly from a local session's persisted journal without creating, resuming, or activating the session. The first read pins the currently opened journal generation and its byte-length boundary; opaque cursor continuations remain on that generation across runtime-owned compaction, truncation, and rewrite operations, which replace the live path atomically, and events appended after the boundary are excluded. For cold hydration, await the first successful page before activation and establish lossless live-event buffering before resume; merge subsequent live events by ID, preserving persisted order and letting live payloads win. Continuations are process-local, single-use capabilities bound to the originating session and storage context and must be paged sequentially; concurrent or repeated use of the same cursor expires that duplicate read rather than reading the generation twice. A complete snapshot has cursorStatus 'ok' and hasMore false. Snapshots expire after five idle minutes, with at most eight retained per process and idle-only eviction under pressure; completion and cancelled-worker exit release their handles. No transcript copy is created, but retained handles may keep replaced files' disk blocks alive until release. A recorded built-in ask_user response, its direct durable session.binary_asset children, and any intervening ancestry-transparent receipts are returned as one chronological reconstruction unit; the children are otherwise private, and binaryReferences 'keep' omits them because the response's images stay referenced by the tool.execution_complete that follows it. When that unit is the page's first item it may exceed the requested event count or soft 1 MiB serialized event-array budget so the response is never exposed without its image records, but a later unit is deferred after the budget is exhausted. One other oversized event is returned alone to guarantee progress. Working memory also includes a record/lookahead and asset resolution; resolving the first binary reference may scan the full pinned generation to build a bounded offset index; binaryReferences 'keep' skips asset resolution. If the snapshot expires, is evicted, is cancelled before a continuation is established, or becomes unreadable after an observable unsupported in-place shortening, the continuation returns cursorStatus 'expired' with an empty terminal page and never falls back to a different generation. A missing or initially unreadable journal is an RPC error. Persisted history excludes ephemeral events and may omit payloads that are reconstructed only for an active session; use the active session event stream for post-resume live events.
        params "Pagination options for reading an inactive or active local session's persisted event journal."
        returns "Batch of session events returned by a read, with cursor and continuation metadata."
        experimental(rpc) pub async fn read_persisted_events(&self, params: SessionsReadPersistedEventsRequest) -> Result<EventsReadResult, Error> => "sessions.readPersistedEvents";

        /// Reads a page of durable events directly from a local session's persisted journal without creating, resuming, or activating the session. The first read pins the currently opened journal generation and its byte-length boundary; opaque cursor continuations remain on that generation across runtime-owned compaction, truncation, and rewrite operations, which replace the live path atomically, and events appended after the boundary are excluded. For cold hydration, await the first successful page before activation and establish lossless live-event buffering before resume; merge subsequent live events by ID, preserving persisted order and letting live payloads win. Continuations are process-local, single-use capabilities bound to the originating session and storage context and must be paged sequentially; concurrent or repeated use of the same cursor expires that duplicate read rather than reading the generation twice. A complete snapshot has cursorStatus 'ok' and hasMore false. Snapshots expire after five idle minutes, with at most eight retained per process and idle-only eviction under pressure; completion and cancelled-worker exit release their handles. No transcript copy is created, but retained handles may keep replaced files' disk blocks alive until release. A recorded built-in ask_user response, its direct durable session.binary_asset children, and any intervening ancestry-transparent receipts are returned as one chronological reconstruction unit; the children are otherwise private, and binaryReferences 'keep' omits them because the response's images stay referenced by the tool.execution_complete that follows it. When that unit is the page's first item it may exceed the requested event count or soft 1 MiB serialized event-array budget so the response is never exposed without its image records, but a later unit is deferred after the budget is exhausted. One other oversized event is returned alone to guarantee progress. Working memory also includes a record/lookahead and asset resolution; resolving the first binary reference may scan the full pinned generation to build a bounded offset index; binaryReferences 'keep' skips asset resolution. If the snapshot expires, is evicted, is cancelled before a continuation is established, or becomes unreadable after an observable unsupported in-place shortening, the continuation returns cursorStatus 'expired' with an empty terminal page and never falls back to a different generation. A missing or initially unreadable journal is an RPC error. Persisted history excludes ephemeral events and may omit payloads that are reconstructed only for an active session; use the active session event stream for post-resume live events.
        params "Pagination options for reading an inactive or active local session's persisted event journal."
        returns "Batch of session events returned by a read, with cursor and continuation metadata."
        notes {
            ///
            /// Accepts [`SessionsReadPersistedEventsOptions`], including inputs added after [`SessionsReadPersistedEventsRequest`].
        }
        experimental(rpc) pub async fn read_persisted_events_with_options(&self, params: SessionsReadPersistedEventsOptions) -> Result<EventsReadResult, Error> => "sessions.readPersistedEvents";

        /// Reads one binary asset that a local session's history references by assetId, such as a reference returned by session.eventLog.read or sessions.readPersistedEvents with binaryReferences 'keep', without creating, resuming, or activating the session. An active session answers from its asset registry and stored history; otherwise, or when the active session cannot answer, the runtime reads the persisted journal, including archived predecessor journals that still exist and checkpoint copies that outlived a deleted predecessor. The result omits the asset when the history holds no usable record with this id. A missing or unreadable journal is an RPC error, like sessions.readPersistedEvents. An inactive read may scan the whole persisted history. It opens the journal from the same limited pool as sessions.readPersistedEvents snapshots, but never evicts an idle snapshot to do so: when the pool is full it fails with the same capacity error, and the caller can retry after an active read finishes or an idle snapshot expires.
        params "Session and content-addressed id of a binary asset to read from its persisted history."
        returns "The requested binary asset, when the session's history holds a usable copy of it."
        experimental(rpc) pub async fn read_binary_asset(&self, params: SessionsReadBinaryAssetRequest) -> Result<SessionsReadBinaryAssetResult, Error> => "sessions.readBinaryAsset";

        /// Lists recent local session IDs that contain user-visible history, omitting housekeeping-only sessions.
        params "Limit for non-empty local session IDs."
        returns "Recent local session IDs that contain user-visible history."
        experimental(rpc) pub(crate) async fn list_non_empty_session_ids(&self, params: SessionsListNonEmptySessionIdsRequest) -> Result<SessionsListNonEmptySessionIdsResult, Error> => "sessions.listNonEmptySessionIds";

        /// Finds the local session bound to a GitHub task ID, if any.
        params "GitHub task ID to look up."
        returns "ID of the local session bound to the given GitHub task, or omitted when none."
        experimental(rpc) pub async fn find_by_task_id(&self, params: SessionsFindByTaskIDRequest) -> Result<SessionsFindByTaskIDResult, Error> => "sessions.findByTaskId";

        /// Resolves a UUID prefix to a unique session ID, if exactly one session matches.
        params "UUID prefix to resolve to a unique session ID."
        returns "Session ID matching the prefix, omitted when no unique match exists."
        experimental(rpc) pub async fn find_by_prefix(&self, params: SessionsFindByPrefixRequest) -> Result<SessionsFindByPrefixResult, Error> => "sessions.findByPrefix";

        /// Resolves a UUID prefix across resident and persisted sessions, including incomplete and detached sessions. Requires a trusted in-process CLI host.
        params "UUID prefix to resolve to a unique session ID."
        returns "Session ID matching the prefix, omitted when no unique match exists."
        experimental(rpc) pub(crate) async fn resolve_persisted_prefix(&self, params: SessionsFindByPrefixRequest) -> Result<SessionsFindByPrefixResult, Error> => "sessions.resolvePersistedPrefix";

        /// Applies process-exit flush limits to every current session before a trusted in-process host closes its protocol connections. This changes neither admission nor session lifetime; the host still owns its shutdown order.
        experimental(rpc) pub(crate) async fn prepare_process_exit(&self) -> Result<(), Error> => "sessions.prepareProcessExit", discard serde::de::IgnoredAny;

        /// Finds all exact friendly-name candidates in the configured or explicitly selected local session profile without opening sessions or reading history. Matches persisted workspace names, not deprecated summaries. Unreadable or malformed candidate metadata is skipped. A missing store returns no matches; other store enumeration errors fail the request.
        params "Friendly name to find in the configured or explicitly selected session profile."
        returns "All local persisted name candidates, including candidates without resumable history."
        experimental(rpc) pub async fn find_by_name(&self, params: SessionsFindByNameRequest) -> Result<SessionsFindByNameResult, Error> => "sessions.findByName";

        /// Returns the most-relevant prior session for a given working-directory context.
        params "Optional working-directory context used to score session relevance."
        returns "Most-relevant session ID for the supplied context, or omitted when no sessions exist."
        experimental(rpc) pub async fn get_last_for_context(&self, params: SessionsGetLastForContextRequest) -> Result<SessionsGetLastForContextResult, Error> => "sessions.getLastForContext";

        /// Checks whether a local session's persisted event-log path exists, including an empty log, without opening the session or scanning the session catalog. Hosts use this to prefer an exact local session over a remote task or a UUID-prefix lookup. Metadata-only sessions without a log return false.
        params "Local session whose persisted event-log presence to check without opening or scanning it."
        returns "Whether the local session has a persisted event-log path, including an empty log."
        experimental(rpc) pub async fn has_events(&self, params: SessionsHasEventsRequest) -> Result<SessionsHasEventsResult, Error> => "sessions.hasEvents";

        /// Computes the absolute path to a session's persisted events.jsonl file. Internal: filesystem paths are only meaningful in-process (CLI and runtime share a filesystem). Currently used by the CLI's contribution-graph feature to read historical events directly. Remote SDK consumers must not depend on this; a proper event-query API would replace it if the contribution graph ever needed to work over the wire.
        params "Session ID whose event-log file path to compute."
        returns "Absolute path to the session's events.jsonl file on disk."
        experimental(rpc) pub(crate) async fn get_event_file_path(&self, params: SessionsGetEventFilePathRequest) -> Result<SessionsGetEventFilePathResult, Error> => "sessions.getEventFilePath";

        /// Returns the on-disk byte size of each session's workspace directory.
        returns "Map of sessionId -> on-disk size in bytes for each session's workspace directory."
        experimental(rpc) pub async fn get_sizes(&self) -> Result<SessionSizes, Error> => "sessions.getSizes";

        /// Returns the subset of the supplied session IDs that are currently held by another running process.
        params "Session IDs to test for live in-use locks."
        returns "Session IDs from the input set that are currently in use by another process."
        experimental(rpc) pub async fn check_in_use(&self, params: SessionsCheckInUseRequest) -> Result<SessionsCheckInUseResult, Error> => "sessions.checkInUse";

        /// Returns a session's persisted remote-steerable flag, if any has been recorded. Internal: this is CLI-specific book-keeping used by `--continue` / `--resume` to inherit the prior session's remote-steerable preference. SDK consumers that want similar behavior should manage their own persistence around start/stop calls rather than relying on this runtime-side flag.
        params "Session ID to look up the persisted remote-steerable flag for."
        returns "The session's persisted remote-steerable flag, or omitted when no value has been persisted."
        experimental(rpc) pub(crate) async fn get_persisted_remote_steerable(&self, params: SessionsGetPersistedRemoteSteerableRequest) -> Result<SessionsGetPersistedRemoteSteerableResult, Error> => "sessions.getPersistedRemoteSteerable";

        /// Closes a session: emits shutdown, flushes pending events, releases the in-use lock, and disposes the active session.
        params "Session ID to close."
        returns "Closes a session: emits shutdown, flushes pending events to disk, releases the in-use lock, disposes the active session. Idempotent: succeeds even if the session is not currently active."
        experimental(rpc) pub async fn close(&self, params: SessionsCloseRequest) -> Result<SessionsCloseResult, Error> => "sessions.close";

        /// Closes, deactivates, and deletes a set of sessions, returning the bytes freed per session.
        params "Session IDs to close, deactivate, and delete from disk."
        returns "Map of sessionId -> bytes freed by removing the session's workspace directory."
        experimental(rpc) pub async fn bulk_delete(&self, params: SessionsBulkDeleteRequest) -> Result<SessionBulkDeleteResult, Error> => "sessions.bulkDelete";

        /// Deletes one local session from disk after running the same lifecycle hooks as the session manager.
        params "Session ID to delete from disk."
        experimental(rpc) pub(crate) async fn delete(&self, params: SessionsDeleteRequest) -> Result<(), Error> => "sessions.delete", discard serde::de::IgnoredAny;

        /// Deletes sessions older than the given threshold, with optional dry-run and exclusion list.
        params "Age threshold and optional flags controlling which old sessions are pruned (or simulated when dryRun is true)."
        returns "Outcome of the prune operation: deleted IDs, dry-run candidates, skipped IDs, total bytes freed, and the dry-run flag."
        experimental(rpc) pub async fn prune_old(&self, params: SessionsPruneOldRequest) -> Result<SessionPruneResult, Error> => "sessions.pruneOld";

        /// Flushes a session's pending events to disk.
        params "Session ID whose pending events should be flushed to disk."
        returns "Flush a session's pending events to disk. No-op when no writer exists for the session (e.g., already closed)."
        experimental(rpc) pub async fn save(&self, params: SessionsSaveRequest) -> Result<SessionsSaveResult, Error> => "sessions.save";

        /// Flushes a session's pending events to disk.
        params "Session ID whose pending events should be flushed to disk."
        returns "Flush a session's pending events to disk. No-op when no writer exists for the session (e.g., already closed)."
        notes {
            ///
            /// Accepts [`SessionsSaveOptions`], including inputs added after [`SessionsSaveRequest`].
        }
        experimental(rpc) pub async fn save_with_options(&self, params: SessionsSaveOptions) -> Result<SessionsSaveResult, Error> => "sessions.save";

        /// Releases the in-use lock held by this process for a session.
        params "Session ID whose in-use lock should be released."
        returns "Release the in-use lock held by this process for the given session. No-op when this process does not currently hold a lock for the session."
        experimental(rpc) pub async fn release_lock(&self, params: SessionsReleaseLockRequest) -> Result<SessionsReleaseLockResult, Error> => "sessions.releaseLock";

        /// Atomically claims the in-use lock for an unused local session ID before the session is created. Internal: backs the CLI's `--new-session-id` collision check. A later create with the same ID takes over the claim, and `sessions.releaseLock` releases it.
        params "Caller-supplied session ID to reserve for a new local session."
        returns "Outcome of reserving a caller-supplied session ID."
        experimental(rpc) pub(crate) async fn reserve_new(&self, params: SessionsReserveNewRequest) -> Result<SessionsReserveNewResult, Error> => "sessions.reserveNew";

        /// Backfills missing summary and context fields on the supplied session metadata records.
        params "Session metadata records to enrich with summary and context information."
        returns "The enriched metadata records, with summary and context fields backfilled where available. Sessions confirmed empty and unnamed are omitted."
        experimental(rpc) pub async fn enrich_metadata(&self, params: SessionsEnrichMetadataRequest) -> Result<SessionEnrichMetadataResult, Error> => "sessions.enrichMetadata";

        /// Creates the workspace record for a session that has not been opened yet. A host that hands a session off to another application — writing the record and then launching that application against the session ID — needs the record on disk before any session exists to carry it, which the session-scoped workspace methods cannot do. Replaces any existing record and resets the checkpoint index. When writing to the local filesystem, a stored `fork_count` survives on disk. Returns the record it built, so a surviving stored `fork_count` can differ from the answer.
        params "Identity, state location and starting context for a workspace record."
        returns "The workspace record that was written."
        experimental(rpc) pub(crate) async fn create_workspace(&self, params: SessionsCreateWorkspaceRequest) -> Result<SessionsCreateWorkspaceResult, Error> => "sessions.createWorkspace";

        /// Reads a session's workspace record straight from disk, without opening the session. Resuming by session ID has to know where the session lives before it can connect, so the lookup cannot come from the session-scoped workspace methods, which resolve their location from a live session's context. Returns no record when the file is absent.
        params "Where the session's state lives, as a root directory and the session ID under it."
        returns "The workspace record on disk, omitted when the session has none."
        experimental(rpc) pub(crate) async fn load_workspace(&self, params: SessionsLoadWorkspaceRequest) -> Result<SessionsLoadWorkspaceResult, Error> => "sessions.loadWorkspace";

        /// Merges fields into a session's workspace record on disk, creating the record when it is absent. The counterpart to `sessions.loadWorkspace`, for the same before-the-session-exists case. It preserves stored workspace-schema fields the request does not supply, does not preserve stored keys outside the workspace schema, and never replaces a stored `fork_count`.
        params "Where the session's state lives, plus workspace-schema fields to merge into its workspace record. Stored keys outside the schema are not preserved, and a stored `fork_count` is never replaced."
        returns "The merge completed. The record carries the supplied workspace-schema fields, but a stored `fork_count` stays."
        experimental(rpc) pub(crate) async fn update_workspace_fields(&self, params: SessionsUpdateWorkspaceFieldsRequest) -> Result<SessionsUpdateWorkspaceFieldsResult, Error> => "sessions.updateWorkspaceFields";

        /// Reloads user, plugin, and (optionally) repo hooks on the active session.
        params "Active session ID and an optional flag for deferring repo-level hooks until folder trust."
        returns "Reload all hooks (user, plugin, optionally repo) and apply them to the active session. Call after installing or removing plugins so their hooks take effect immediately. No-op when no active session matches the given sessionId."
        experimental(rpc) pub async fn reload_plugin_hooks(&self, params: SessionsReloadPluginHooksRequest) -> Result<SessionsReloadPluginHooksResult, Error> => "sessions.reloadPluginHooks";

        /// Reloads user, plugin, and (optionally) repo hooks on the active session.
        params "Active session ID and an optional flag for deferring repo-level hooks until folder trust."
        returns "Reload all hooks (user, plugin, optionally repo) and apply them to the active session. Call after installing or removing plugins so their hooks take effect immediately. No-op when no active session matches the given sessionId."
        notes {
            ///
            /// Accepts [`SessionsReloadPluginHooksOptions`], including inputs added after [`SessionsReloadPluginHooksRequest`].
        }
        experimental(rpc) pub async fn reload_plugin_hooks_with_options(&self, params: SessionsReloadPluginHooksOptions) -> Result<SessionsReloadPluginHooksResult, Error> => "sessions.reloadPluginHooks";

        /// Loads previously-deferred repo-level hooks on the active session, returning queued startup prompts.
        params "Active session ID whose deferred repo-level hooks should be loaded."
        returns "Queued repo-level startup prompts and the total hook command count after loading."
        experimental(rpc) pub async fn load_deferred_repo_hooks(&self, params: SessionsLoadDeferredRepoHooksRequest) -> Result<SessionLoadDeferredRepoHooksResult, Error> => "sessions.loadDeferredRepoHooks";

        /// Replaces the manager-wide additional plugins registered with the session manager.
        params "Manager-wide additional plugins to register; replaces any previously-configured set."
        returns "Replace the manager-wide additional plugins. New session creations and subsequent hook reloads see the new set; already-running sessions keep their existing hook installation until the next reload."
        experimental(rpc) pub async fn set_additional_plugins(&self, params: SessionsSetAdditionalPluginsRequest) -> Result<SessionsSetAdditionalPluginsResult, Error> => "sessions.setAdditionalPlugins";

        /// Gets the dynamic-context board entry count associated with a session, when available. Internal: this exists solely so CLI telemetry events (`rem_spawn_gate`, `rem_consolidation_complete`) can pair START / END board counts around the detached rem-agent spawn. "Dynamic context board" is a runtime-internal concept that is not part of the public SDK contract; the long-term plan is to relocate the telemetry emission into the runtime so this method can be deleted entirely.
        params "Session ID whose board entry count should be returned."
        returns "Dynamic-context board entry count, when available."
        experimental(rpc) pub(crate) async fn get_board_entry_count(&self, params: SessionsGetBoardEntryCountRequest) -> Result<SessionsGetBoardEntryCountResult, Error> => "sessions.getBoardEntryCount";

        /// Attaches the runtime-managed remote-control singleton to a session, awaiting initial setup. If remote control is already attached to a different session, the singleton is transferred (preserving the underlying Mission Control connection). Returns the final status.
        params "Parameters for attaching the remote-control singleton to a session."
        returns "Wrapper for the singleton's current status."
        experimental(rpc) pub async fn start_remote_control(&self, params: SessionsStartRemoteControlRequest) -> Result<RemoteControlStatusResult, Error> => "sessions.startRemoteControl";

        /// Atomically rebinds the remote-control singleton to a different session, preserving the underlying Mission Control connection. When `expectedFromSessionId` is provided and does not match the singleton's current `attachedSessionId`, the transfer is rejected with `transferred: false` and the current status is returned unchanged.
        params "Parameters for atomically rebinding the remote-control singleton."
        returns "Outcome of a transferRemoteControl call."
        experimental(rpc) pub async fn transfer_remote_control(&self, params: SessionsTransferRemoteControlRequest) -> Result<RemoteControlTransferResult, Error> => "sessions.transferRemoteControl";

        /// Patches the steering state of the active remote-control singleton. When remote control is off, this is a no-op and the off status is returned. Today only `enabled: true` is actionable on the underlying exporter; passing `false` is reserved for future use.
        params "Patch for the singleton's steering state."
        returns "Wrapper for the singleton's current status."
        experimental(rpc) pub async fn set_remote_control_steering(&self, params: SessionsSetRemoteControlSteeringRequest) -> Result<RemoteControlStatusResult, Error> => "sessions.setRemoteControlSteering";

        /// Stops the remote-control singleton. When `expectedSessionId` is provided and does not match the singleton's current `attachedSessionId`, the stop is rejected with `stopped: false` and the current status is returned unchanged (unless `force` is set, in which case the singleton is unconditionally torn down).
        returns "Outcome of a stopRemoteControl call."
        experimental(rpc) pub async fn stop_remote_control(&self) -> Result<RemoteControlStopResult, Error> => "sessions.stopRemoteControl";

        /// Stops the remote-control singleton. When `expectedSessionId` is provided and does not match the singleton's current `attachedSessionId`, the stop is rejected with `stopped: false` and the current status is returned unchanged (unless `force` is set, in which case the singleton is unconditionally torn down).
        params "Parameters for stopping the remote-control singleton."
        returns "Outcome of a stopRemoteControl call."
        experimental(rpc) pub async fn stop_remote_control_with_params(&self, params: SessionsStopRemoteControlRequest) -> Result<RemoteControlStopResult, Error> => "sessions.stopRemoteControl";

        /// Returns the current state of the remote-control singleton, including the attached session id and frontend URL when active.
        returns "Wrapper for the singleton's current status."
        experimental(rpc) pub async fn get_remote_control_status(&self) -> Result<RemoteControlStatusResult, Error> => "sessions.getRemoteControlStatus";

        /// Attaches (or detaches) an in-process ExtensionController delegate for the given session in a local host adapter. Pass `controller: undefined` to detach. Internal because the controller cannot cross the JSON-RPC boundary; the runtime manages its own session extension service.
        params "Runtime-owned extension discovery and launch controls for a local host."
        experimental(rpc) pub(crate) async fn configure_session_extensions(&self, params: ConfigureSessionExtensionsParams) -> Result<(), Error> => "sessions.configureSessionExtensions", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcSessionsForgeProposals<'a> {
    rpc_methods! { call_client(client);
        /// Reads a Forge proposal's before-generation capture from the canonical store owned by the configured runtime host. The request cannot select a database.
        params "Proposal identifier whose before-generation capture is requested."
        returns "Stored before-generation capture, or null when no capture exists."
        experimental(rpc) pub(crate) async fn workspace_before(&self, params: ForgeProposalWorkspaceBeforeRequest) -> Result<ForgeProposalWorkspaceBeforeResult, Error> => "sessions.forgeProposals.workspaceBefore";

        /// Reconciles a generated artifact with canonical Forge proposals. Reuses a ready or reviewing fingerprint, completes an eligible generation, or creates and completes an on-demand generation. Existing store transitions retain their transaction and persisted compatibility semantics. SDK skill-review clients can use the same canonical lifecycle without implementing another store.
        params "Reconciles a generated artifact with the configured canonical store."
        returns "Existing ready proposal or completed generation; null for an ineligible automatic generation."
        experimental(rpc) pub(crate) async fn reconcile(&self, params: ForgeProposalReconcileRequest) -> Result<ForgeProposalReconcileResult, Error> => "sessions.forgeProposals.reconcile";

        /// Marks stale generating proposals failed in the configured canonical store. The runtime clock and existing store transition own the cutoff and persisted update.
        params "Fails stale generations in one canonical proposal scope."
        returns "Number of generations that the canonical store marked failed."
        experimental(rpc) pub(crate) async fn fail_stale(&self, params: ForgeProposalFailStaleRequest) -> Result<ForgeProposalFailStaleResult, Error> => "sessions.forgeProposals.failStale";

        /// Reads a Forge proposal's exact binary before-generation capture from the canonical store owned by the configured runtime host. The request cannot select a database.
        params "Proposal identifier whose exact binary before-generation capture is requested."
        returns "Exact binary before-generation capture of one proposal."
        experimental(rpc) pub(crate) async fn binary_before(&self, params: ForgeProposalBinaryBeforeRequest) -> Result<ForgeProposalBinaryBeforeResult, Error> => "sessions.forgeProposals.binaryBefore";

        /// Lists Forge proposals in one repository and branch scope from the configured canonical store, most recently updated first. The request cannot select a database.
        params "Lists canonical Forge proposals in one scope."
        returns "Canonical Forge proposals in one scope."
        experimental(rpc) pub(crate) async fn list(&self, params: ForgeProposalListRequest) -> Result<ForgeProposalListResult, Error> => "sessions.forgeProposals.list";

        /// Starts a Forge proposal generation in the configured canonical store. The runtime assigns the identifier and creation time, and supersedes generating, ready and reviewing proposals in the same scope in one transaction.
        params "Starts an on-demand or automatic Forge proposal generation."
        returns "Generating proposal created by the runtime."
        experimental(rpc) pub(crate) async fn begin(&self, params: ForgeProposalBeginRequest) -> Result<ForgeProposalBeginResult, Error> => "sessions.forgeProposals.begin";

        /// Moves a Forge proposal to another status in the configured canonical store when its current status is expected. The runtime clock sets the update time, and a terminal status clears the exact binary capture.
        params "Moves one canonical Forge proposal to another status."
        returns "Whether the canonical store changed the proposal."
        experimental(rpc) pub(crate) async fn transition(&self, params: ForgeProposalTransitionRequest) -> Result<ForgeProposalTransitionResult, Error> => "sessions.forgeProposals.transition";

    }
}

impl<'a> ClientRpcSettings<'a> {
    rpc_methods! { call_client(client);
        /// Removes one key from a settings file addressed by path, leaving every other key untouched. Takes the key exactly as written rather than a canonical setting path, because its purpose is to delete a key the loader refused: a misspelling, or a setting that no longer exists. Refuses rather than overwrites when the file does not parse, so a malformed file is never replaced by a rewrite that drops everything it could not read.
        params "One key to remove from a settings file, named exactly as it appears in the file."
        returns "The outcome of the settings-file edit."
        experimental(rpc) pub(crate) async fn remove_raw_key(&self, params: SettingsRemoveRawKeyRequest) -> Result<SettingsRemoveRawKeyResult, Error> => "settings.removeRawKey";

        /// Replaces the secret-bearing parts of a settings value with a redacted placeholder, so the value can be shown to a user or written to a log. `basePath` is where the value sits in the settings tree, which is what decides whether a field is secret.
        params "A settings value to redact before showing it."
        returns "A settings value with its secret-bearing parts replaced."
        experimental(rpc) pub(crate) async fn redact_value_for_display(&self, params: SettingsRedactValueForDisplayRequest) -> Result<SettingsRedactValueForDisplayResult, Error> => "settings.redactValueForDisplay";

    }
}

impl<'a> ClientRpcShell<'a> {
    rpc_methods! { call_client(client);
        /// Filters the supplied host environment with the runtime's mandatory interactive-shell credential and telemetry exclusions, adds Git hardening, and removes any extra names the host supplies. An IDE terminal host or an in-process CLI uses this before launching an inherited terminal. The result derives only from the caller's supplied environment, never the runtime process environment.
        params "Caller-owned environment to filter under the runtime's interactive-shell credential policy."
        returns "Filtered caller environment with the runtime's Git hardening applied; never includes the runtime process environment."
        experimental(rpc) pub async fn build_interactive_environment(&self, params: ShellBuildInteractiveEnvironmentRequest) -> Result<ShellBuildInteractiveEnvironmentResult, Error> => "shell.buildInteractiveEnvironment";

    }
}

rpc_children! { ClientRpcSkills<'a>, client: Client;
    pub fn config(&self) -> ClientRpcSkillsConfig<'a> = "skills.config.*";
    pub fn installations(&self) -> ClientRpcSkillsInstallations<'a> = "skills.installations.*";
    pub(crate) fn resources(&self) -> ClientRpcSkillsResources<'a> = "skills.resources.*";
}

impl<'a> ClientRpcSkills<'a> {
    rpc_methods! { call_client(client);
        /// Plans installation of a verified Agent Finder Skill candidate without writing files. The returned review is safe to present to a user and installing always leaves the Skill disabled until separately enabled.
        params "Side-effect-free planning of one verified Agent Finder Skill candidate."
        returns "Skill installation management result with the honoured contract, or a typed refusal."
        experimental(rpc) pub async fn plan_install(&self, params: SkillPlanInstallRequest) -> Result<SkillInstallationManagementResult, Error> => "skills.planInstall";

        /// Consumes one verified Skill installation plan, requests explicit human consent through installations.confirm on the original connection, then revalidates and installs the Skill disabled.
        params "Applies exactly one retained verified Skill installation plan."
        returns "Skill installation result with the honoured contract, or a typed request/negotiation refusal."
        experimental(rpc) pub async fn apply_install(&self, params: SkillApplyInstallRequest) -> Result<SkillInstallationResult, Error> => "skills.applyInstall";

        /// Prepares a read-only removal plan for an owned verified Agent Finder Skill installation. Uninstall planning is never gated by the Skill-install feature flag.
        params "Read-only preparation of one owned Skill removal under fresh selected-session authority."
        returns "Skill installation management result with the honoured contract, or a typed refusal."
        experimental(rpc) pub async fn plan_uninstall(&self, params: SkillPlanUninstallRequest) -> Result<SkillInstallationManagementResult, Error> => "skills.planUninstall";

        /// Consumes an owned Skill removal plan, requests explicit human consent through installations.confirm, refuses drift, and removes the exact owned files through quarantine.
        params "One-use application of the exact retained Skill removal plan."
        returns "Skill installation result with the honoured contract, or a typed request/negotiation refusal."
        experimental(rpc) pub async fn apply_uninstall(&self, params: SkillApplyUninstallRequest) -> Result<SkillInstallationResult, Error> => "skills.applyUninstall";

        /// Loads complete local skill definitions for editor previews and inline expansion. The runtime resolves configured sources, plugin activation, trust, and cache invalidation. Explicit source inputs support clients with their own discovery scope.
        params "Local discovery options. The runtime owns configuration, parsing, and caches."
        returns "Parsed definitions and source diagnostics from one canonical runtime load."
        experimental(rpc) pub async fn load(&self, params: SkillsLoadRequest) -> Result<SkillsLoadResult, Error> => "skills.load";

        /// Invalidates the runtime's parsed skill cache and returns its new generation. The next load reads source definitions again.
        returns "Current runtime skill cache generation."
        experimental(rpc) pub async fn invalidate(&self) -> Result<SkillsCacheGeneration, Error> => "skills.invalidate";

        /// Reads the runtime's skill cache generation without scanning source directories.
        returns "Current runtime skill cache generation."
        experimental(rpc) pub async fn get_cache_generation(&self) -> Result<SkillsCacheGeneration, Error> => "skills.getCacheGeneration";

        /// Discovers skills across global and project sources.
        params "Optional project paths and additional skill directories to include in discovery."
        returns "Skills discovered across global and project sources."
        experimental(rpc) pub async fn discover(&self, params: SkillsDiscoverRequest) -> Result<ServerSkillList, Error> => "skills.discover";

        /// Discovers skills across global and project sources.
        params "Optional project paths and additional skill directories to include in discovery."
        returns "Skills discovered across global and project sources."
        notes {
            ///
            /// Accepts [`SkillsDiscoverOptions`], including inputs added after [`SkillsDiscoverRequest`].
        }
        experimental(rpc) pub async fn discover_with_options(&self, params: SkillsDiscoverOptions) -> Result<ServerSkillList, Error> => "skills.discover";

        /// Returns the canonical directories where a client may create skills that the runtime will recognize, including ones that do not exist yet. Project directories become active once created.
        params "Optional project paths to enumerate."
        returns "Canonical locations where skills can be created so the runtime will recognize them."
        experimental(rpc) pub async fn get_discovery_paths(&self, params: SkillsGetDiscoveryPathsRequest) -> Result<SkillDiscoveryPathList, Error> => "skills.getDiscoveryPaths";

        /// Returns the canonical directories where a client may create skills that the runtime will recognize, including ones that do not exist yet. Project directories become active once created.
        params "Optional project paths to enumerate."
        returns "Canonical locations where skills can be created so the runtime will recognize them."
        notes {
            ///
            /// Accepts [`SkillsGetDiscoveryPathsOptions`], including inputs added after [`SkillsGetDiscoveryPathsRequest`].
        }
        experimental(rpc) pub async fn get_discovery_paths_with_options(&self, params: SkillsGetDiscoveryPathsOptions) -> Result<SkillDiscoveryPathList, Error> => "skills.getDiscoveryPaths";

        /// Installs a user-selected HTTPS or local skill file into personal or project storage, or registers a local discovery directory. This direct-source operation preserves source installation behavior; it does not accept or replace verified catalog plans, request catalog confirmation, or change skill enablement. The caller persists the returned discovery directories.
        params "Installs a user-selected skill source without catalog plan semantics."
        returns "Result of direct source installation. Catalog consent and defaults remain separate."
        experimental(rpc) pub async fn install_source(&self, params: SkillsInstallSourceRequest) -> Result<SkillsInstallSourceResult, Error> => "skills.installSource";

        /// Removes a directly installed local skill or unregisters a discovery directory without deleting its contents. Directory removal needs no skill inventory. Other targets return needs-inventory without mutation when inventory is absent. This operation preserves direct-source ownership rules and does not replace receipt-backed verified uninstall plans or their consent. The caller persists returned discovery directories and manages disabled settings.
        params "Removes a user-selected source without changing verified catalog removal."
        returns "Direct removal or a request for the inventory needed to resolve a file."
        experimental(rpc) pub async fn remove_source(&self, params: SkillsRemoveSourceRequest) -> Result<SkillsRemoveSourceOutcome, Error> => "skills.removeSource";

    }
}

impl<'a> ClientRpcSkillsConfig<'a> {
    rpc_methods! { call_client(client);
        /// Replaces the global list of disabled skills.
        params "Skill names to mark as disabled in global configuration, replacing any previous list."
        experimental(rpc) pub async fn set_disabled_skills(&self, params: SkillsConfigSetDisabledSkillsRequest) -> Result<(), Error> => "skills.config.setDisabledSkills", discard serde::de::IgnoredAny;

        /// Atomically adds or removes one skill from the disabled list.
        params "Adds or removes a single skill from the global disabled list, leaving every other entry untouched."
        experimental(rpc) pub async fn set_skill_disabled(&self, params: SkillsConfigSetSkillDisabledRequest) -> Result<(), Error> => "skills.config.setSkillDisabled", discard serde::de::IgnoredAny;

        /// Atomically adds or removes one skill from the disabled list.
        params "Adds or removes a single skill from the global disabled list, leaving every other entry untouched."
        notes {
            ///
            /// Accepts [`SkillsConfigSetSkillDisabledOptions`], including inputs added after [`SkillsConfigSetSkillDisabledRequest`].
        }
        experimental(rpc) pub async fn set_skill_disabled_with_options(&self, params: SkillsConfigSetSkillDisabledOptions) -> Result<(), Error> => "skills.config.setSkillDisabled", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcSkillsInstallations<'a> {
    rpc_methods! { call_client(client);
        /// Lists owned verified Agent Finder Skill installations for the selected existing session. Listing is never gated by the Skill-install feature flag.
        params "Inventory request under an explicitly selected existing session."
        returns "Skill installation management result with the honoured contract, or a typed refusal."
        experimental(rpc) pub async fn list(&self, params: SkillInstallationsRequest) -> Result<SkillInstallationManagementResult, Error> => "skills.installations.list";

        /// Reconciles interrupted owned Skill installation work for the selected existing session, then inspects owned inventory. Recovery is never gated by the Skill-install feature flag.
        params "Inventory request under an explicitly selected existing session."
        returns "Skill installation management result with the honoured contract, or a typed refusal."
        experimental(rpc) pub async fn recover(&self, params: SkillInstallationsRequest) -> Result<SkillInstallationManagementResult, Error> => "skills.installations.recover";

        /// Inspects a known Skill installation operation on its original runtime connection. Status is never gated by the Skill-install feature flag.
        params "Existing-operation control. A new session selector is deliberately not accepted."
        returns "Skill installation management result with the honoured contract, or a typed refusal."
        experimental(rpc) pub async fn status(&self, params: SkillInstallationOperationRequest) -> Result<SkillInstallationManagementResult, Error> => "skills.installations.status";

        /// Requests cancellation of a known Skill installation operation before commit. Already-started durable work requires recovery instead of silent replay.
        params "Existing-operation control. A new session selector is deliberately not accepted."
        returns "Skill installation management result with the honoured contract, or a typed refusal."
        experimental(rpc) pub async fn cancel(&self, params: SkillInstallationOperationRequest) -> Result<SkillInstallationManagementResult, Error> => "skills.installations.cancel";

        /// Atomically persists enablement for one owned Agent Finder Skill and reconciles the selected bound session. Enablement is installation-scoped by receipt identity and is never gated by the Skill-install feature flag.
        params "Persisted enablement update for one owned Skill installation."
        returns "Skill installation management result with the honoured contract, or a typed refusal."
        experimental(rpc) pub async fn set_enabled(&self, params: SkillSetEnabledRequest) -> Result<SkillInstallationManagementResult, Error> => "skills.installations.setEnabled";

    }
}

impl<'a> ClientRpcSkillsResources<'a> {
    rpc_methods! { call_client(client);
        /// Loads standalone skill records and diagnostics with explicit host settings, workspace paths, and plugin sources.
        params "Loads full local skill records, including disabled records and command metadata."
        returns "Full local skill inventory and report-and-ignore source diagnostics."
        experimental(rpc) pub(crate) async fn discover(&self, params: SkillResourceDiscoverRequest) -> Result<SkillResourceDiscoverResult, Error> => "skills.resources.discover";

        /// Registers a skill directory or installs a local or HTTPS definition through the original runtime owner.
        params "Registers a skill directory or installs a local or HTTPS skill definition."
        returns "The persisted result of a skill source installation."
        experimental(rpc) pub(crate) async fn install(&self, params: SkillResourceInstallRequest) -> Result<SkillResourceInstallResult, Error> => "skills.resources.install";

        /// Removes a personal or project skill or unregisters a directory with the existing scoped removal rules.
        params "Removes a personal or project skill, or unregisters a custom directory."
        returns "The completed skill removal, with conservative disabled-state cleanup."
        experimental(rpc) pub(crate) async fn remove(&self, params: SkillResourceRemoveRequest) -> Result<SkillResourceRemoveResult, Error> => "skills.resources.remove";

        /// Atomically changes one user's skill disable entry under explicit host settings paths.
        params "Atomically changes only one user's disabled skill entry under explicit host paths."
        experimental(rpc) pub(crate) async fn set_enabled(&self, params: SkillResourceSetEnabledRequest) -> Result<(), Error> => "skills.resources.setEnabled", discard serde::de::IgnoredAny;

    }
}

impl<'a> ClientRpcTaskAnalytics<'a> {
    rpc_methods! { call_client(client);
        /// Classifies a recorded Copilot or ATIF trajectory using the runtime's production analytics pipeline. No conversation session is required or created, archived tools are never executed, and classification telemetry is not emitted. Calling this method explicitly requests model processing of retained trajectory content through the connection's GitHub CAPI credentials, independently of background telemetry consent; BYOK endpoints are not used. Callers must authorize that processing and validate archive provenance. Content is not automatically redacted or sanitized for prompt injection. Model-derived results can be manipulated by trajectory content and must not be used as authorization or security decisions.
        params "Retrospectively classify a recorded Copilot or ATIF trajectory without a conversation session. Explicitly requests model processing through the connection's GitHub CAPI credentials, independently of background telemetry consent, not through BYOK endpoints. Callers must be authorized to send the supplied content for analysis. Does not execute archived tools, append conversation history, or emit classification telemetry."
        returns "Categorical retrospective measurements of the supplied trajectory, not verification that its claims are true. Model-derived classifications can be inaccurate or manipulated by adversarial content. Treat them as untrusted measurements; independently validate results used for consequential decisions and never use them as authorization or security decisions."
        experimental(rpc) pub async fn classify_trajectory(&self, params: TaskAnalyticsClassifyTrajectoryRequest) -> Result<TaskAnalyticsClassifyTrajectoryResult, Error> => "taskAnalytics.classifyTrajectory";

    }
}

impl<'a> ClientRpcTelemetry<'a> {
    rpc_methods! { call_client(client);
        /// Updates the trusted in-process CLI host's process-wide editor attribution after protocol negotiation. The runtime validates bounded editor names and versions before telemetry export. An omitted or unrecognized editor clears attribution. This method requires private CLI host admission; request metadata never establishes authority.
        params "Editor identity for the trusted host's process-wide usage attribution."
        experimental(rpc) pub(crate) async fn set_host_editor_attribution(&self, params: HostEditorAttributionRequest) -> Result<(), Error> => "telemetry.setHostEditorAttribution", discard serde::de::IgnoredAny;

    }
}

rpc_children! { ClientRpcTools<'a>, client: Client;
    pub(crate) fn large_output(&self) -> ClientRpcToolsLargeOutput<'a> = "tools.largeOutput.*";
}

impl<'a> ClientRpcTools<'a> {
    rpc_methods! { call_client(client);
        /// Lists built-in tools available for a model.
        params "Optional model identifier whose tool overrides should be applied to the listing."
        returns "Built-in tools available for the requested model, with their parameters and instructions."
        experimental(rpc) pub async fn list(&self, params: ToolsListRequest) -> Result<ToolList, Error> => "tools.list";

    }
}

impl<'a> ClientRpcToolsLargeOutput<'a> {
    rpc_methods! { call_client(client);
        /// Removes expired tool output files using the runtime's retention policy. Refuses extension callers.
        experimental(rpc) pub(crate) async fn cleanup(&self) -> Result<(), Error> => "tools.largeOutput.cleanup", discard serde::de::IgnoredAny;

    }
}

rpc_children! { ClientRpcUser<'a>, client: Client;
    pub fn settings(&self) -> ClientRpcUserSettings<'a> = "user.settings.*";
}

impl<'a> ClientRpcUserSettings<'a> {
    rpc_methods! { call_client(client);
        /// Adds or removes one hook key in the user `disabledHooks` setting, rewriting settings.json in place and leaving every other setting untouched. Reports a typed outcome rather than failing the call, so a host can tell an unparseable settings file apart from a write that could not complete.
        params "One hook to disable or re-enable."
        returns "Outcome of rewriting the `disabledHooks` setting."
        experimental(rpc) pub(crate) async fn set_hook_disabled(&self, params: UserSettingsSetHookDisabledRequest) -> Result<UserSettingsSetHookDisabledResult, Error> => "user.settings.setHookDisabled";

        /// Reads the user's settings document as `user.settings.loadWithWarning` does, without its warning, but from a caller-supplied configuration directory instead of the one the server resolved for itself. Use this when a consumer scopes a session to its own Copilot home — the SDK's per-session `configDir` override — so the settings read match the directory that session actually uses. An absent or empty `configDir` resolves the server's own home, making this identical to the `settings` that `user.settings.loadWithWarning` returns. Hook-validation relaxations are deliberately not caller-supplied: they continue to come from the server's environment, so a consumer cannot widen the host's hook policy through this method.
        params "Selects the configuration directory whose user settings to read."
        returns "The stored user settings document, keyed by setting name."
        experimental(rpc) pub(crate) async fn load_for_config_dir(&self, params: UserSettingsLoadForConfigDirRequest) -> Result<UserSettingsLoadForConfigDirResult, Error> => "user.settings.loadForConfigDir";

        /// Reads normalized user settings for an explicit host context, preserving its paths and literal hook environment. Returns JSON text so that nested settings do not consume the JSON-RPC envelope's nesting budget.
        params "Selects the settings document and hook environment for an explicit host."
        returns "The normalized user settings document as JSON text."
        experimental(rpc) pub(crate) async fn load_for_config_dir_json(&self, params: UserSettingsForContextRequest) -> Result<UserSettingsLoadForConfigDirJsonResult, Error> => "user.settings.loadForConfigDirJson";

        /// Reads a repository's checked-in settings document as stored, normalized, together with any diagnostic raised while reading it. This is the repository half of the layering `user.settings.get` reports: `user.settings.loadWithWarning` reads the user's own document, and this reads the one a repository checks in to govern the keys `user.settings.listGovernanceKeys` lists as repo-governable. A document that fails to parse, or that sets a key a repository may not govern, is reported through `warning` while the settings that did load are still returned, so a consumer surfaces the diagnostic and continues rather than failing the session. When `repoRoot` is the user's home directory the Claude-compatible configuration is skipped, so a home-directory session does not inherit a personal config as repository policy.
        params "Selects the repository whose checked-in settings to read."
        returns "A repository's settings as stored, together with any diagnostic raised while reading them."
        experimental(rpc) pub(crate) async fn load_repo(&self, params: UserSettingsLoadRepoRequest) -> Result<UserSettingsLoadRepoResult, Error> => "user.settings.loadRepo";

        /// Reads a repository's checked-in settings document as stored, normalized, together with any diagnostic raised while reading it. This is the repository half of the layering `user.settings.get` reports: `user.settings.loadWithWarning` reads the user's own document, and this reads the one a repository checks in to govern the keys `user.settings.listGovernanceKeys` lists as repo-governable. A document that fails to parse, or that sets a key a repository may not govern, is reported through `warning` while the settings that did load are still returned, so a consumer surfaces the diagnostic and continues rather than failing the session. When `repoRoot` is the user's home directory the Claude-compatible configuration is skipped, so a home-directory session does not inherit a personal config as repository policy.
        params "Selects the repository whose checked-in settings to read."
        returns "A repository's settings as stored, together with any diagnostic raised while reading them."
        notes {
            ///
            /// Accepts [`UserSettingsLoadRepoOptions`], including inputs added after [`UserSettingsLoadRepoRequest`].
            /// Returns the expanded response, including fields added after the original result.
        }
        experimental(rpc) pub(crate) async fn load_repo_with_options(&self, params: UserSettingsLoadRepoOptions) -> Result<UserSettingsLoadRepoResultDetails, Error> => "user.settings.loadRepo";

        /// Reads a repository's settings and merges them over a supplied user layer in one step, returning the settings a consumer should act on inside that repository. Use this rather than reading the two layers separately: the merge is per setting and collection-aware, so a repository adds to the collections it is allowed to influence without replacing the user's own entries, and a whole-document overlay would get that wrong. Any diagnostic raised while reading the repository layer is returned rather than printed, so the consumer decides how to surface it; the settings that did load are merged regardless.
        params "A repository to read settings from, and the user layer they are merged over."
        returns "The settings a consumer should act on inside a repository, together with any diagnostic raised while reading the repository layer."
        experimental(rpc) pub(crate) async fn load_and_merge_repo(&self, params: UserSettingsLoadAndMergeRepoRequest) -> Result<UserSettingsLoadAndMergeRepoResult, Error> => "user.settings.loadAndMergeRepo";

        /// Reports the on-disk path of the settings document `user.settings.loadWithWarning` and `user.settings.set` read and write. Resolved the same way those methods resolve it, so a host that shows or opens the settings file names the file the runtime actually uses, including the extensionless legacy `settings` file when that is what is present.
        returns "The on-disk location of the user's settings document."
        experimental(rpc) pub(crate) async fn get_path(&self) -> Result<UserSettingsPathResult, Error> => "user.settings.getPath";

        /// Reads stored settings together with parser diagnostics. Omit context to keep the server's paths and hook environment. An optional trusted-host context selects both instead. The settings that did load remain available alongside the warning, so a consumer can report a partial read without discarding its result.
        returns "The user's stored settings, together with any diagnostic raised while reading them."
        experimental(rpc) pub(crate) async fn load_with_warning(&self) -> Result<UserSettingsLoadWithWarningResult, Error> => "user.settings.loadWithWarning";

        /// Reads stored settings together with parser diagnostics. Omit context to keep the server's paths and hook environment. An optional trusted-host context selects both instead. The settings that did load remain available alongside the warning, so a consumer can report a partial read without discarding its result.
        params "Selects an optional trusted-host context for settings and parser diagnostics."
        returns "The user's stored settings, together with any diagnostic raised while reading them."
        experimental(rpc) pub(crate) async fn load_with_warning_with_params(&self, params: UserSettingsLoadWithWarningRequest) -> Result<UserSettingsLoadWithWarningResult, Error> => "user.settings.loadWithWarning";

        /// Folds a user settings layer over a managed (enterprise policy) layer and returns the merged settings. The managed layer's governance keys win, `autoTier` resolves through its overridable form, and the two per-entry control maps (`enabledPlugins`, `extraKnownMarketplaces`) union across the layers and are then stamped back from the managed layer, so each entry an administrator declares wins while the user keeps control of the rest. The parameters are named for their layers rather than being a generic base/override pair: nothing about a settings object identifies which layer produced it, so the runtime cannot detect a transposed call, and transposing one resolves the governance keys in the user's favour instead of the administrator's. Supplying only one layer returns it unchanged, and supplying neither returns an empty object. Rejects a managed `autoTier` that is neither a user-configurable tier nor a single-key overridable form, rather than silently dropping it.
        params "The managed (enterprise policy) layer and the user layer to fold together. The field names carry the layer identity: nothing about a settings object identifies which layer produced it, so a generic base/override pair would let a caller transpose them and silently resolve the governance keys in the user's favour."
        returns "The user layer folded over the managed layer."
        experimental(rpc) pub(crate) async fn merge_managed_and_user(&self, params: UserSettingsMergeManagedAndUserParams) -> Result<UserSettingsMergeManagedAndUserResult, Error> => "user.settings.mergeManagedAndUser";

        /// Folds a repository's settings layer into the user layer. Each repo-overridable key carries a directional policy chosen so a repository can only add restrictions and never relax the user's own. The two per-entry managed control maps are the exception those directional rules cannot express — a repository may legitimately enable plugins and declare marketplaces — so they are re-stamped afterwards from the runtime's ambient managed policy. That makes the result depend on the runtime process's managed state and not on the arguments alone: a host must call this rather than reimplement the fold, or a repository could relax a restriction the administrator imposed. Rejects when either layer is not a JSON object.
        params "The user layer and the repository layer to fold together."
        returns "The repository layer folded into the user layer."
        experimental(rpc) pub(crate) async fn merge_repo_value(&self, params: UserSettingsMergeRepoValueParams) -> Result<UserSettingsMergeRepoValueResult, Error> => "user.settings.mergeRepoValue";

        /// Runs the one-time migration that moves a staff account's update channel to stable, and records that it ran. Idempotent and self-gating: it takes a lock over the global-state file, re-reads the completion stamp inside it, and returns `current` rather than migrating twice, so two hosts racing at startup cannot both migrate. Only a `migrated` status means the persisted settings changed and the caller should reload them. An account on the experimental channel is deliberately left alone and reported as `excluded-experimental`.
        params "The filesystem and environment facts a user-settings file is resolved from. Passed explicitly rather than read from the runtime's own process, so a host whose configuration directory differs from its process environment resolves the file it means."
        returns "The outcome of the one-time staff update-channel migration."
        experimental(rpc) pub(crate) async fn migrate_staff_update_channel_once(&self, params: UserSettingsHostContext) -> Result<UserSettingsMigrateStaffUpdateChannelOnceResult, Error> => "user.settings.migrateStaffUpdateChannelOnce";

        /// Runs the one-time reset that clears a staff account's pinned model selection, and reports the timestamp the host should record. Idempotent and self-gating: the reset is gated on a fixed cutoff, so a caller that passes back the timestamp it recorded gets `didReset: false` rather than a second reset. It applies to staff accounts only; any other account is reported as not reset without the settings document being opened. Only `didReset: true` means the persisted settings changed, and only then are the updated settings returned for the host to adopt.
        params "Selects the configuration directory to run the one-time staff model-selection reset against, and supplies the caller's record of whether it has already run."
        returns "The outcome of the one-time staff model-selection reset."
        experimental(rpc) pub(crate) async fn reset_staff_model_selection_once(&self, params: UserSettingsResetStaffModelSelectionOnceRequest) -> Result<UserSettingsResetStaffModelSelectionOnceResult, Error> => "user.settings.resetStaffModelSelectionOnce";

        /// Reports the top-level keys in the user settings document that the runtime does not recognize, phrased for display to the user. This is a separate question from the warning `user.settings.loadWithWarning` returns: that one describes parts of the document the loader had to ignore to load the rest, whereas an unknown key parses cleanly and is simply not a setting, so a host that surfaces only the load warning silently accepts a misspelled key that will never take effect. Nothing is reported when the document is absent, unreadable, or failed to load, because an unknown-key list derived from a document the runtime could not read would be misleading rather than helpful. Inspection never modifies the document.
        params "Selects the configuration directory whose user settings document should be inspected for unrecognized top-level keys."
        returns "The unrecognized top-level keys found in the user settings document, already phrased for display."
        experimental(rpc) pub(crate) async fn get_unknown_keys_warning(&self, params: UserSettingsUnknownKeysWarningRequest) -> Result<UserSettingsUnknownKeysWarningResult, Error> => "user.settings.getUnknownKeysWarning";

        /// Resolves the effective runtime settings for a host that is about to start a session, layering the given overrides over the settings documents, the environment and the platform defaults. A host cannot assemble this itself: the precedence between a user document, a repository document, the managed layers and the environment is the runtime's own rule, and a host that re-implements it drifts from the server it is configuring. The working directory, environment and platform are taken as arguments rather than read from the server process, so a host resolving settings for a directory other than its own gets that directory's answer. Nothing is written; this only computes.
        params "The overrides and host context to resolve effective runtime settings from."
        returns "The effective runtime settings, keyed by setting name. Keys this runtime does not recognize are preserved rather than dropped, so a caller reading a document written by a newer runtime keeps every value."
        experimental(rpc) pub(crate) async fn build_runtime(&self, params: UserSettingsBuildRuntimeRequest) -> Result<UserSettingsBuildRuntimeResult, Error> => "user.settings.buildRuntime";

        /// Runs the one-time migration that moves a staff account's log level to the current default, and records that it ran. Idempotent and self-gating: it takes a lock over the global-state file and re-reads the completion stamp inside it, so two hosts racing at startup cannot both migrate. Only `refreshed` can have changed the persisted settings, and the settings it returns are the document re-read after the write, so a host should adopt them rather than reloading separately and racing the next writer.
        params "Selects the configuration directory to run the one-time staff log-level migration against, and supplies the caller's record of whether it has already run."
        returns "The outcome of the one-time staff log-level migration."
        experimental(rpc) pub(crate) async fn migrate_staff_log_level_once(&self, params: UserSettingsMigrateStaffLogLevelOnceRequest) -> Result<UserSettingsMigrateStaffLogLevelOnceResult, Error> => "user.settings.migrateStaffLogLevelOnce";

        /// Runs the one-time cleanup that removes obsolete CLI-owned settings and legacy rubber-duck keys from the user's settings document, and reports what it did. Idempotent and safe to call on every startup: with nothing obsolete left it reports `unchanged` and writes nothing. The cleanup preserves every key it does not recognize, so a setting written by a newer host is never dropped by an older one, and a document that fails to parse is reported `invalid` and left untouched rather than rewritten from a partial read. The cleaned document is not returned: it is written before this replies, so `user.settings.loadWithWarning` reads it authoritatively. A host that surfaces unrecognized keys through `user.settings.getUnknownKeysWarning` wants this first, because the keys this retires would otherwise be shown to the user as if they were misspelled settings.
        params "Selects the configuration directory whose settings document to clean."
        returns "The outcome of the one-time obsolete-settings cleanup."
        experimental(rpc) pub(crate) async fn migrate_obsolete_on_disk(&self, params: UserSettingsMigrateObsoleteOnDiskRequest) -> Result<UserSettingsMigrateObsoleteOnDiskResult, Error> => "user.settings.migrateObsoleteOnDisk";

        /// Lists every known user setting from settings.json, each with its effective value, its default, and whether it is at the default — so settings the user has never set still appear with their default value. Does not include repository- or enterprise-managed overrides that the runtime layers on top at session time.
        returns "Per-key metadata for every known user setting in settings.json, including settings left at their default. Excludes repository- and enterprise-managed overrides."
        experimental(rpc) pub async fn get(&self) -> Result<UserSettingsGetResult, Error> => "user.settings.get";

        /// Resolves the on-disk locations of the settings files this runtime reads, so a consumer can show or open them. The user path is the same file `user.settings.get`, `user.settings.loadWithWarning`, and `user.settings.set` operate on. Supply `repoRoot` to also resolve that repository's checked-in and local settings paths. A path is reported whether or not the file exists.
        params "Selects which settings file paths to resolve."
        returns "On-disk locations of the settings files this runtime reads. A path is reported whether or not the file exists."
        experimental(rpc) pub(crate) async fn get_paths(&self, params: UserSettingsGetPathsRequest) -> Result<UserSettingsGetPathsResult, Error> => "user.settings.getPaths";

        /// Writes one or more user settings to settings.json, replacing each provided top-level key. A key whose value is null is removed.
        params "Partial user settings to write to settings.json. Each top-level key is written individually, replacing the existing value; a key whose value is null is removed."
        experimental(rpc) pub async fn set(&self, params: UserSettingsSetRequest) -> Result<(), Error> => "user.settings.set", discard serde::de::IgnoredAny;

        /// Lists the top-level user-setting keys by who is allowed to govern them: `repo` keys a repository may override through `.github/copilot/settings.json`, `claudeRepo` keys a repository may override through a Claude-compatible config, and `managed` keys an enterprise policy may fix. The lists are static for a given runtime build and fail closed: a key absent from a list cannot be governed that way.
        returns "Top-level user-setting keys grouped by who may govern them."
        experimental(rpc) pub(crate) async fn list_governance_keys(&self) -> Result<UserSettingsGovernanceKeysResult, Error> => "user.settings.listGovernanceKeys";

        /// Atomically edits one canonical user setting inside its settings-file lock. Reads, canonicalizes touched aliases, applies the edit, validates the resulting top-level setting and writes before releasing the lock. An explicit autoUpdatesChannel set completes the staff migration in the same transaction. Only a malformed existing file returns `invalid`; refused keys, invalid values and I/O errors reject the call. Optional trusted-host context selects paths and hook environment; configDir and context cannot be combined.
        params "One atomic edit of a canonical setting in settings.json."
        returns "Outcome of an atomic user or repository settings edit."
        experimental(rpc) pub(crate) async fn edit(&self, params: UserSettingsEditRequest) -> Result<SettingsEditResult, Error> => "user.settings.edit";

        /// Atomically edits one canonical user setting inside its settings-file lock. Reads, canonicalizes touched aliases, applies the edit, validates the resulting top-level setting and writes before releasing the lock. An explicit autoUpdatesChannel set completes the staff migration in the same transaction. Only a malformed existing file returns `invalid`; refused keys, invalid values and I/O errors reject the call. Optional trusted-host context selects paths and hook environment; configDir and context cannot be combined.
        params "One atomic edit of a canonical setting in settings.json."
        returns "Outcome of an atomic user or repository settings edit."
        notes {
            ///
            /// Accepts [`UserSettingsEditOptions`], including inputs added after [`UserSettingsEditRequest`].
        }
        experimental(rpc) pub(crate) async fn edit_with_options(&self, params: UserSettingsEditOptions) -> Result<SettingsEditResult, Error> => "user.settings.edit";

        /// Rewrites legacy and snake_case setting names in a settings object to their canonical spelling. A caller editing settings.json must normalize before writing: a legacy key left in place survives the write, is re-normalized on the next load, and silently shadows the canonical value the write just stored.
        params "Settings object whose key names should be canonicalized."
        returns "Settings object with canonical key names."
        experimental(rpc) pub(crate) async fn normalize(&self, params: UserSettingsNormalizeRequest) -> Result<UserSettingsNormalizeResult, Error> => "user.settings.normalize";

        /// Diagnoses a set of already-loaded settings layers, reporting each key that will not take effect and why. Settings load tolerantly so that one bad key does not stop a session from starting; this method surfaces what was dropped so a caller can report it instead of silently ignoring the user's intent. Takes the layers as given rather than reading them, so a caller can diagnose exactly the content it is showing, including unsaved edits. Never echoes a setting's value, because a value may be a token or another secret. Marked internal because it exists to carry a CLI call site off the native addon, not to serve a consumer-facing need; it becomes public once an SDK consumer needs to inspect settings health itself.
        params "The settings layers to diagnose."
        returns "The settings that will not take effect across the given layers."
        experimental(rpc) pub(crate) async fn diagnose_problems(&self, params: UserSettingsProblemsRequest) -> Result<UserSettingsProblemsResult, Error> => "user.settings.diagnoseProblems";

        /// Diagnoses a set of already-loaded settings layers, reporting each key that will not take effect and why. Settings load tolerantly so that one bad key does not stop a session from starting; this method surfaces what was dropped so a caller can report it instead of silently ignoring the user's intent. Takes the layers as given rather than reading them, so a caller can diagnose exactly the content it is showing, including unsaved edits. Never echoes a setting's value, because a value may be a token or another secret. Marked internal because it exists to carry a CLI call site off the native addon, not to serve a consumer-facing need; it becomes public once an SDK consumer needs to inspect settings health itself.
        params "The settings layers to diagnose."
        returns "The settings that will not take effect across the given layers."
        notes {
            ///
            /// Accepts [`UserSettingsProblemsOptions`], including inputs added after [`UserSettingsProblemsRequest`].
        }
        experimental(rpc) pub(crate) async fn diagnose_problems_with_options(&self, params: UserSettingsProblemsOptions) -> Result<UserSettingsProblemsResult, Error> => "user.settings.diagnoseProblems";

        /// Validates one top-level setting subtree and writes just that key to settings.json as a single step. Doing both here closes the race a caller cannot close itself: between a separate preflight read and the write, the file may change. Rewriting only the touched key keeps legacy siblings out of settings.json. Answers a status rather than failing, so a validation problem and a write problem stay distinguishable.
        params "A single top-level setting subtree to validate and write."
        returns "Outcome of validating and writing one top-level setting subtree."
        experimental(rpc) pub(crate) async fn apply_top_key(&self, params: UserSettingsApplyTopKeyRequest) -> Result<UserSettingsApplyTopKeyResult, Error> => "user.settings.applyTopKey";

        /// Writes or removes one raw user setting under the settings transaction and file locks. Preserves unrelated keys and legacy spellings, and records explicit mutations so startup cleanup cannot delete the user's choice. Unlike applyTopKey, this operation does not validate or canonicalize settings. Invalid or unreadable files are replaced by default, matching the existing raw writer; set refuseOnReadFailure=true to reject instead. Set refuseOnUnrecoverableReadFailure=true to refuse content no JSONC recovery pass can read as an object, while retaining lenient recovery unless refuseOnReadFailure is also true. Deletion requires delete=true; otherwise value must be present.
        params "A raw top-level setting edit with explicit read-failure behavior."
        experimental(rpc) pub(crate) async fn write_key(&self, params: UserSettingsWriteKeyRequest) -> Result<(), Error> => "user.settings.writeKey", discard serde::de::IgnoredAny;

        /// Replaces the user settings file's entire content in one write. A key absent from `settings` is removed, which is what distinguishes this from `user.settings.set`: that one merges, so it can never clear a key the caller has dropped. For a caller saving the result of a raw edit, a merge would silently resurrect every key the user deleted. Records the same one-time mutation marks a per-key write records, so a setting the user has now chosen explicitly stops being migrated for them.
        params "The whole content to store in the user settings file."
        experimental(rpc) pub(crate) async fn write_all(&self, params: UserSettingsWriteAllRequest) -> Result<(), Error> => "user.settings.writeAll", discard serde::de::IgnoredAny;

        /// Replaces the entire user settings object only when the file still contains exactly expectedFileText, including whitespace and comments. The comparison and replacement share the settings transaction and file locks. Returns false without writing or recording mutations on a mismatch. A missing file compares as "{}\n"; other read errors and write errors reject. Successful writes record changes to showReasoning and logLevel for startup cleanup. An explicit context requires a trusted host or direct SDK caller; otherwise the configured host profile applies. Settings editors can use this operation to save raw edits without overwriting another writer.
        params "A whole-file settings replacement guarded by the exact original file text."
        returns "True when the replacement committed; false when the original file text no longer matches."
        experimental(rpc) pub(crate) async fn write_all_if_unchanged(&self, params: UserSettingsWriteAllIfUnchangedRequest) -> Result<UserSettingsWriteAllIfUnchangedResult, Error> => "user.settings.writeAllIfUnchanged";

        /// Merges a partial object into one top-level user setting under its cross-process transaction and local file lock. Unlike `user.settings.set`, this preserves unnamed sub-fields when the stored and supplied values are objects; otherwise the supplied value replaces the stored value. Optional `ifFieldsMatch` checks shallow fields of the stored object under those same locks, with missing fields equivalent to JSON null. A mismatch leaves the file unchanged and returns `applied: false`. A match returns `applied: true`. Without a precondition, the update remains unconditional and omits `applied`. Returns the current stored value in `value`.
        params "Names the user setting to merge into, and the partial object to merge."
        returns "The stored value of the user setting after the merge."
        experimental(rpc) pub(crate) async fn update(&self, params: UserSettingsUpdateRequest) -> Result<UserSettingsUpdateResult, Error> => "user.settings.update";

        /// Reads settings.json as stored for a caller that is about to edit it. Unlike `user.settings.get`, this returns file values rather than per-key metadata and defaults. Reports `missing` for an absent file and `invalid` when the existing file will not parse. Retired config.json and extensionless files are not read. An optional configDir overrides the configured host directory.
        returns "Contents of settings.json as stored, for a caller about to rewrite it."
        experimental(rpc) pub(crate) async fn load_for_edit(&self) -> Result<UserSettingsLoadForEditResult, Error> => "user.settings.loadForEdit";

        /// Reads settings.json as stored for a caller that is about to edit it. Unlike `user.settings.get`, this returns file values rather than per-key metadata and defaults. Reports `missing` for an absent file and `invalid` when the existing file will not parse. Retired config.json and extensionless files are not read. An optional configDir overrides the configured host directory.
        params "Selects the configuration directory whose user settings to read."
        returns "Contents of settings.json as stored, for a caller about to rewrite it."
        experimental(rpc) pub(crate) async fn load_for_edit_with_params(&self, params: UserSettingsLoadForConfigDirRequest) -> Result<UserSettingsLoadForEditResult, Error> => "user.settings.loadForEdit";

        /// Validates one top-level setting subtree without writing it, reporting each problem with the path it applies to. Scoped to a single top-level key on purpose: validating the whole file would reject an edit whenever an unrelated pre-existing field is malformed, locking the user out of the very tool that could fix it. Optional trusted-host context supplies the hook environment; omission keeps the existing process defaults.
        params "A single top-level setting subtree to validate."
        returns "Outcome of validating one top-level setting subtree."
        experimental(rpc) pub(crate) async fn validate(&self, params: UserSettingsValidateRequest) -> Result<UserSettingsValidateResult, Error> => "user.settings.validate";

        /// Validates one top-level setting subtree without writing it, reporting each problem with the path it applies to. Scoped to a single top-level key on purpose: validating the whole file would reject an edit whenever an unrelated pre-existing field is malformed, locking the user out of the very tool that could fix it. Optional trusted-host context supplies the hook environment; omission keeps the existing process defaults.
        params "A single top-level setting subtree to validate."
        returns "Outcome of validating one top-level setting subtree."
        notes {
            ///
            /// Accepts [`UserSettingsValidateOptions`], including inputs added after [`UserSettingsValidateRequest`].
        }
        experimental(rpc) pub(crate) async fn validate_with_options(&self, params: UserSettingsValidateOptions) -> Result<UserSettingsValidateResult, Error> => "user.settings.validate";

        /// Reads advisory repository-owned resource disables under explicit host paths and persisted workspace trust.
        params "Reads only the trusted repository contribution to one resource disable list."
        returns "The advisory repository disable list. A read failure returns no names and a diagnostic, rather than blocking a listing or mutation."
        experimental(rpc) pub(crate) async fn repository_disabled_names(&self, params: RepositoryDisabledNamesRequest) -> Result<RepositoryDisabledNamesResult, Error> => "user.settings.repositoryDisabledNames";

        /// Reads contextual user settings with the trusted repository overlay for one working directory.
        params "Reads a contextual user document with trusted repository settings for one working directory."
        returns "The normalized user document with trusted repository settings."
        experimental(rpc) pub(crate) async fn load_for_working_directory(&self, params: UserSettingsForWorkingDirectoryRequest) -> Result<UserSettingsLoadForWorkingDirectoryResult, Error> => "user.settings.loadForWorkingDirectory";

        /// Atomically writes and deletes top-level settings keys without replacing unrelated stored values or malformed documents.
        params "An atomic set of top-level settings updates that preserves unrelated stored values."
        returns "Reports whether the atomic update succeeded or the existing document was invalid."
        experimental(rpc) pub(crate) async fn write_keys(&self, params: UserSettingsWriteKeysRequest) -> Result<UserSettingsWriteKeysResult, Error> => "user.settings.writeKeys";

        /// Atomically returns or creates the AHP environment compute identity under the explicit host settings context.
        params "Selects the settings document and hook environment for an explicit host."
        returns "The persisted AHP environment compute identity."
        experimental(rpc) pub(crate) async fn get_or_create_ahp_environment_compute_id(&self, params: UserSettingsForContextRequest) -> Result<UserSettingsGetOrCreateAhpEnvironmentComputeIdResult, Error> => "user.settings.getOrCreateAhpEnvironmentComputeId";

    }
}

/// Typed view over a [`crate::session::Session`]'s RPC namespace.
#[derive(Clone, Copy)]
pub struct SessionRpc<'a> {
    pub(crate) session: &'a dyn SessionRpcTarget,
}

rpc_children! { SessionRpc<'a>, session: dyn SessionRpcTarget;
    pub fn account(&self) -> SessionRpcAccount<'a> = "session.account.*";
    pub fn agent(&self) -> SessionRpcAgent<'a> = "session.agent.*";
    pub(crate) fn autopilot(&self) -> SessionRpcAutopilot<'a> = "session.autopilot.*";
    pub fn autopilot_objective(&self) -> SessionRpcAutopilotObjective<'a> = "session.autopilotObjective.*";
    pub(crate) fn cafe_metrics(&self) -> SessionRpcCafeMetrics<'a> = "session.cafeMetrics.*";
    pub fn canvas(&self) -> SessionRpcCanvas<'a> = "session.canvas.*";
    pub(crate) fn canvas_source(&self) -> SessionRpcCanvasSource<'a> = "session.canvasSource.*";
    pub(crate) fn capabilities(&self) -> SessionRpcCapabilities<'a> = "session.capabilities.*";
    pub fn commands(&self) -> SessionRpcCommands<'a> = "session.commands.*";
    pub fn completions(&self) -> SessionRpcCompletions<'a> = "session.completions.*";
    pub fn connectors(&self) -> SessionRpcConnectors<'a> = "session.connectors.*";
    pub fn content_exclusion(&self) -> SessionRpcContentExclusion<'a> = "session.contentExclusion.*";
    pub fn customizations(&self) -> SessionRpcCustomizations<'a> = "session.customizations.*";
    pub fn debug(&self) -> SessionRpcDebug<'a> = "session.debug.*";
    pub fn diagnostics(&self) -> SessionRpcDiagnostics<'a> = "session.diagnostics.*";
    pub fn dynamic_context(&self) -> SessionRpcDynamicContext<'a> = "session.dynamicContext.*";
    pub fn event_log(&self) -> SessionRpcEventLog<'a> = "session.eventLog.*";
    pub fn extensions(&self) -> SessionRpcExtensions<'a> = "session.extensions.*";
    pub fn feature_flags(&self) -> SessionRpcFeatureFlags<'a> = "session.featureFlags.*";
    pub fn fleet(&self) -> SessionRpcFleet<'a> = "session.fleet.*";
    pub fn git_hub_auth(&self) -> SessionRpcGitHubAuth<'a> = "session.gitHubAuth.*";
    pub(crate) fn github(&self) -> SessionRpcGitHub<'a> = "session.github.*";
    pub fn history(&self) -> SessionRpcHistory<'a> = "session.history.*";
    pub(crate) fn host(&self) -> SessionRpcHost<'a> = "session.host.*";
    pub fn index(&self) -> SessionRpcIndex<'a> = "session.index.*";
    pub fn instructions(&self) -> SessionRpcInstructions<'a> = "session.instructions.*";
    pub fn limit_prediction(&self) -> SessionRpcLimitPrediction<'a> = "session.limitPrediction.*";
    pub fn lsp(&self) -> SessionRpcLsp<'a> = "session.lsp.*";
    pub fn managed_settings(&self) -> SessionRpcManagedSettings<'a> = "session.managedSettings.*";
    pub fn management(&self) -> SessionRpcManagement<'a> = "session.management.*";
    pub fn mcp(&self) -> SessionRpcMcp<'a> = "session.mcp.*";
    pub(crate) fn mcp_source(&self) -> SessionRpcMcpSource<'a> = "session.mcpSource.*";
    pub fn memory(&self) -> SessionRpcMemory<'a> = "session.memory.*";
    pub fn metadata(&self) -> SessionRpcMetadata<'a> = "session.metadata.*";
    pub fn mode(&self) -> SessionRpcMode<'a> = "session.mode.*";
    pub fn model(&self) -> SessionRpcModel<'a> = "session.model.*";
    pub fn name(&self) -> SessionRpcName<'a> = "session.name.*";
    pub fn next_action_prediction(&self) -> SessionRpcNextActionPrediction<'a> = "session.nextActionPrediction.*";
    pub fn options(&self) -> SessionRpcOptions<'a> = "session.options.*";
    pub fn permissions(&self) -> SessionRpcPermissions<'a> = "session.permissions.*";
    pub(crate) fn persistence(&self) -> SessionRpcPersistence<'a> = "session.persistence.*";
    pub fn plan(&self) -> SessionRpcPlan<'a> = "session.plan.*";
    pub fn plugins(&self) -> SessionRpcPlugins<'a> = "session.plugins.*";
    pub(crate) fn pr_auto(&self) -> SessionRpcPrAuto<'a> = "session.prAuto.*";
    pub fn provider(&self) -> SessionRpcProvider<'a> = "session.provider.*";
    pub fn providers(&self) -> SessionRpcProviders<'a> = "session.providers.*";
    pub fn queue(&self) -> SessionRpcQueue<'a> = "session.queue.*";
    pub fn remote(&self) -> SessionRpcRemote<'a> = "session.remote.*";
    pub(crate) fn research(&self) -> SessionRpcResearch<'a> = "session.research.*";
    pub fn sandbox(&self) -> SessionRpcSandbox<'a> = "session.sandbox.*";
    pub fn schedule(&self) -> SessionRpcSchedule<'a> = "session.schedule.*";
    pub(crate) fn settings(&self) -> SessionRpcSettings<'a> = "session.settings.*";
    pub fn shell(&self) -> SessionRpcShell<'a> = "session.shell.*";
    pub fn skills(&self) -> SessionRpcSkills<'a> = "session.skills.*";
    pub(crate) fn task_analytics(&self) -> SessionRpcTaskAnalytics<'a> = "session.taskAnalytics.*";
    pub fn tasks(&self) -> SessionRpcTasks<'a> = "session.tasks.*";
    pub fn telemetry(&self) -> SessionRpcTelemetry<'a> = "session.telemetry.*";
    pub fn tools(&self) -> SessionRpcTools<'a> = "session.tools.*";
    pub fn ui(&self) -> SessionRpcUi<'a> = "session.ui.*";
    pub fn usage(&self) -> SessionRpcUsage<'a> = "session.usage.*";
    pub fn visibility(&self) -> SessionRpcVisibility<'a> = "session.visibility.*";
    pub fn workflow(&self) -> SessionRpcWorkflow<'a> = "session.workflow.*";
    pub fn workspaces(&self) -> SessionRpcWorkspaces<'a> = "session.workspaces.*";
}

impl<'a> SessionRpc<'a> {
    rpc_methods! { call_session(session);
        /// Suspends the session while preserving persisted state for later resume.
        experimental(rpc) pub async fn suspend(&self) -> Result<(), Error> => "session.suspend", discard serde::de::IgnoredAny;

        /// Suspends the session while preserving persisted state for later resume.
        params "Options for suspending a session."
        experimental(rpc) pub async fn suspend_with_params(&self, params: SessionSuspendRequest) -> Result<(), Error> => "session.suspend", discard serde::de::IgnoredAny;

        /// Retains the active session for a subscribed view without creating, resuming, or copying it. Editors and other SDK clients use this while a view outlives its original connection owner. The token belongs to this connection and session generation. Connection teardown releases it automatically.
        returns "One connection-owned view retention for the current session generation."
        experimental(rpc) pub(crate) async fn retain_view(&self) -> Result<SessionViewRetainResult, Error> => "session.retainView";

        /// Releases one view retention from the original connection and session generation. Unknown tokens, tokens owned by another connection, and tokens from an older generation return released false. Explicit session close and deletion keep their existing behavior.
        params "Releases one view retention acquired by this connection for this session generation."
        returns "Whether this request released its original view retention."
        experimental(rpc) pub(crate) async fn release_view(&self, params: SessionReleaseViewParams) -> Result<SessionViewReleaseResult, Error> => "session.releaseView";

        /// Sends a user message to the session and returns its message ID.
        params "Parameters for sending a user message to the session"
        returns "Result of sending a user message"
        experimental(rpc) pub async fn send(&self, params: SendRequest) -> Result<SendResult, Error> => "session.send";

        /// Sends a user message to the session and returns its message ID.
        params "Parameters for sending a user message to the session"
        returns "Result of sending a user message"
        notes {
            ///
            /// Accepts [`SendOptions`], including inputs added after [`SendRequest`].
        }
        experimental(rpc) pub async fn send_with_options(&self, params: SendOptions) -> Result<SendResult, Error> => "session.send";

        /// Submits one message through normal admission and waits for its request-owned completion. Returns the exact root assistant event, or an explicit aborted/no-response outcome. Cancelling or timing out the wait does not abort agent work. Unsupported execution hosts reject the method before admitting the message.
        params "Parameters for sending a user message to the session"
        returns "Internal request-correlated completion of one submitted message."
        experimental(rpc) pub(crate) async fn send_and_wait(&self, params: SendRequest) -> Result<SendAndWaitResult, Error> => "session.sendAndWait";

        /// Submits one message through normal admission and waits for its request-owned completion. Returns the exact root assistant event, or an explicit aborted/no-response outcome. Cancelling or timing out the wait does not abort agent work. Unsupported execution hosts reject the method before admitting the message.
        params "Parameters for sending a user message to the session"
        returns "Internal request-correlated completion of one submitted message."
        notes {
            ///
            /// Accepts [`SendOptions`], including inputs added after [`SendRequest`].
        }
        experimental(rpc) pub(crate) async fn send_and_wait_with_options(&self, params: SendOptions) -> Result<SendAndWaitResult, Error> => "session.sendAndWait";

        /// Appends messages in order and runs one agent turn over the resulting history. An empty batch runs over existing history. The owning in-process SDK host may mix user prompts with system and developer instructions on supported BYOK routes: OpenAI Chat Completions and Responses, Anthropic Messages, and Gemini Interactions. Instructions are stored in history unless their `lifetime` is `turn`, which limits them to the turn the batch starts. Mixed batches require at least one user prompt and cannot steer an in-flight turn. Remote-backed (Mission Control) sessions do not support this method.
        params "Parameters for submitting an ordered batch of messages in a single turn. Remote-backed (Mission Control) sessions do not support this method and will return an error."
        returns "Result of sending an ordered batch of messages"
        experimental(rpc) pub async fn send_messages(&self, params: SendMessagesRequest) -> Result<SendMessagesResult, Error> => "session.sendMessages";

        /// Appends messages in order and runs one agent turn over the resulting history. An empty batch runs over existing history. The owning in-process SDK host may mix user prompts with system and developer instructions on supported BYOK routes: OpenAI Chat Completions and Responses, Anthropic Messages, and Gemini Interactions. Instructions are stored in history unless their `lifetime` is `turn`, which limits them to the turn the batch starts. Mixed batches require at least one user prompt and cannot steer an in-flight turn. Remote-backed (Mission Control) sessions do not support this method.
        params "Parameters for submitting an ordered batch of messages in a single turn. Remote-backed (Mission Control) sessions do not support this method and will return an error."
        returns "Result of sending an ordered batch of messages"
        notes {
            ///
            /// Accepts [`SendMessagesOptions`], including inputs added after [`SendMessagesRequest`].
        }
        experimental(rpc) pub async fn send_messages_with_options(&self, params: SendMessagesOptions) -> Result<SendMessagesResult, Error> => "session.sendMessages";

        /// Queues or sends an internal system notification to the session according to its passive policy.
        params "Internal request for sending a system notification."
        experimental(rpc) pub(crate) async fn send_system_notification(&self, params: SendSystemNotificationRequest) -> Result<(), Error> => "session.sendSystemNotification", discard serde::de::IgnoredAny;

        /// Aborts the current agent turn.
        params "Parameters for aborting the current turn"
        returns "Result of aborting the current turn"
        experimental(rpc) pub async fn abort(&self, params: AbortRequest) -> Result<AbortResult, Error> => "session.abort";

        /// Escalates the current or most recent Auto/Fusion turn to a stronger pre-minted model or plan, aborting it if running, and dispatches a continuation handoff turn.
        params "Parameters for escalating the current or most recent Auto/Fusion turn to a stronger pre-minted model or plan (Escalate & Fix)."
        returns "Result of escalating a session turn to a stronger model or Fusion plan (Escalate & Fix)."
        experimental(rpc) pub async fn escalate(&self, params: EscalateRequest) -> Result<EscalateResult, Error> => "session.escalate";

        /// Interrupts the current main agent turn while leaving running background work (subagents, sidekicks, and promoted attached shells) alive. No-op when the main loop is not processing.
        params "Parameters for interrupting the main agent turn."
        returns "Result of interrupting the main agent turn."
        experimental(rpc) pub async fn interrupt_main_turn(&self, params: InterruptMainTurnRequest) -> Result<InterruptMainTurnResult, Error> => "session.interruptMainTurn";

        /// Cancels every running background agent (task-registry subagents plus sidekick agents) without interrupting the main agent loop. Stops attached background shells, including promoted shells, started by cancelled task-registry agents or their descendants. Detached shells and shells belonging to unrelated agents are left running.
        returns "The number of running background agents (task-registry agents) that were cancelled."
        experimental(rpc) pub async fn cancel_all_background_agents(&self) -> Result<SessionCancelAllBackgroundAgentsResult, Error> => "session.cancelAllBackgroundAgents";

        /// Shuts down the session and persists its final state. Awaits any deferred sessionEnd hooks before resolving so user-supplied hook scripts complete before the runtime tears down.
        params "Parameters for shutting down the session"
        experimental(rpc) pub async fn shutdown(&self, params: ShutdownRequest) -> Result<(), Error> => "session.shutdown", discard serde::de::IgnoredAny;

        /// Emits a user-visible session log event.
        params "Message text, optional severity level, persistence flag, optional follow-up URL, and optional tip."
        returns "Identifier of the session event that was emitted for the log message."
        experimental(rpc) pub async fn log(&self, params: LogRequest) -> Result<LogResult, Error> => "session.log";

    }
}

impl<'a> SessionRpcAccount<'a> {
    rpc_methods! { call_session(session);
        /// Reads the session's already-selected account, or null when none is resolved. Does not discover or apply credentials.
        returns "The selected account, or null when none is active."
        experimental(rpc) pub async fn get_active(&self) -> Result<AccountGetActiveResult, Error> => "session.account.getActive";

        /// Gets validation errors from the most recent authentication attempt, not errors for a specific account.
        returns "Validation errors from the most recent authentication attempt."
        experimental(rpc) pub async fn last_errors(&self) -> Result<AuthValidationErrors, Error> => "session.account.lastErrors";

        /// Switches to an available saved account by accountId using its saved credentials. Does not select external credentials.
        params "Select a signed-in account for this session."
        experimental(rpc) pub async fn set_active(&self, params: AccountSetActiveRequest) -> Result<(), Error> => "session.account.setActive", discard serde::de::IgnoredAny;

        /// Logs out the session's active account without selecting a fallback. Removes runtime-owned credentials without deleting externally owned credentials. To remove another saved account, use account.logout.
        experimental(rpc) pub async fn logout(&self) -> Result<(), Error> => "session.account.logout", discard serde::de::IgnoredAny;

        /// Gets quota for the session's current inference account, including credentials owned by the session.
        returns "Current account quota, including the latest available readings from the provider."
        experimental(rpc) pub async fn get_quota(&self) -> Result<Quota, Error> => "session.account.getQuota";

        /// Gets quota for the session's current inference account, including credentials owned by the session.
        params "Read quota using the session's current account."
        returns "Current account quota, including the latest available readings from the provider."
        experimental(rpc) pub async fn get_quota_with_params(&self, params: SessionAccountGetQuotaRequest) -> Result<Quota, Error> => "session.account.getQuota";

    }
}

impl<'a> SessionRpcAgent<'a> {
    rpc_methods! { call_session(session);
        /// Lists agents available to the session. Defaults to custom agents only; pass includeBuiltInAgents to include the effective built-in agents.
        returns "Agents available to the session."
        experimental(rpc) pub async fn list(&self) -> Result<AgentList, Error> => "session.agent.list";

        /// Lists agents available to the session. Defaults to custom agents only; pass includeBuiltInAgents to include the effective built-in agents.
        params "Controls whether built-in agents and authored prompt text are included."
        returns "Agents available to the session."
        experimental(rpc) pub async fn list_with_params(&self, params: AgentListRequest) -> Result<AgentList, Error> => "session.agent.list";

        /// Reads the session's already loaded custom-agent definitions and its selected custom-agent definition without running discovery, plugin admission, or publishing events. Applies the agents lockdown filter to both and preserves session order. Returns session-provided agents while the discovery cache is empty.
        returns "Already loaded and selected custom-agent definitions without discovery, plugin admission, or events."
        experimental(rpc) pub(crate) async fn get_available_snapshot(&self) -> Result<AgentAvailableSnapshotResult, Error> => "session.agent.getAvailableSnapshot";

        /// Sets an in-memory authored prompt override for an available agent. For built-in agents, this replaces only the static base prompt while preserving runtime-owned dynamic prompt composition and behavior. The special `general-purpose` agent is not overrideable. Overrides are not persisted; resumed and forked sessions start without them, so the host must re-apply them.
        params "An in-memory authored prompt override for an available agent."
        experimental(rpc) pub async fn set_prompt(&self, params: AgentSetPromptRequest) -> Result<(), Error> => "session.agent.setPrompt", discard serde::de::IgnoredAny;

        /// Fetches the authored prompt of a remote custom agent with the session's credentials. Session prompt overrides do not apply. The result omits the prompt when the service does not find the agent.
        params "Repository and name of a remote custom agent whose authored prompt to fetch."
        returns "The authored prompt of a remote custom agent."
        experimental(rpc) pub(crate) async fn fetch_remote_prompt(&self, params: AgentFetchRemotePromptRequest) -> Result<AgentFetchRemotePromptResult, Error> => "session.agent.fetchRemotePrompt";

        /// Gets the currently selected custom agent for the session.
        returns "The currently selected custom agent, or null when using the default agent."
        experimental(rpc) pub async fn get_current(&self) -> Result<AgentGetCurrentResult, Error> => "session.agent.getCurrent";

        /// Selects a custom agent for subsequent turns in the session.
        params "Name of the custom agent to select for subsequent turns."
        returns "The newly selected custom agent."
        experimental(rpc) pub async fn select(&self, params: AgentSelectRequest) -> Result<AgentSelectResult, Error> => "session.agent.select";

        /// Clears the selected custom agent and returns the session to the default agent.
        experimental(rpc) pub async fn deselect(&self) -> Result<(), Error> => "session.agent.deselect", discard serde::de::IgnoredAny;

        /// Reloads custom agent definitions and returns the refreshed list.
        returns "Custom agents available to the session after reloading definitions from disk."
        experimental(rpc) pub async fn reload(&self) -> Result<AgentReloadResult, Error> => "session.agent.reload";

        /// Accepts one custom-agent metadata attempt using an ephemeral child of the bound session. Preserves its provider and renewable credential owner, selects the existing generation model, suppresses tools and subagent hooks, and limits generation to one turn. The accepting connection owns the attempt until result consumption, cancellation, or session closure.
        params "Accepts one metadata attempt under the bound session's model, provider, and renewable credential owner."
        returns "A metadata attempt owned by the accepting connection and session incarnation."
        experimental(rpc) pub(crate) async fn start_metadata_generation(&self, params: AgentStartMetadataGenerationRequest) -> Result<AgentMetadataGeneration, Error> => "session.agent.startMetadataGeneration";

        /// Waits for the accepted metadata execution, then consumes its result. The existing child owner retains asynchronous teardown. Only the accepting connection and session incarnation may consume the result, once.
        params "Identifies an accepted metadata attempt for result consumption or cancellation."
        returns "The validated metadata or the existing model-generation error."
        experimental(rpc) pub(crate) async fn get_metadata_generation_result(&self, params: AgentMetadataGenerationRequest) -> Result<AgentMetadataGenerationResult, Error> => "session.agent.getMetadataGenerationResult";

        /// Cancels an accepted metadata attempt and joins its execution worker. The existing child owner retains asynchronous teardown. Cancellation works before or after a result wait starts, and releases a completed but unconsumed result. Only the accepting connection and session incarnation may cancel the attempt.
        params "Identifies an accepted metadata attempt for result consumption or cancellation."
        experimental(rpc) pub(crate) async fn cancel_metadata_generation(&self, params: AgentMetadataGenerationRequest) -> Result<(), Error> => "session.agent.cancelMetadataGeneration", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcAutopilot<'a> {
    rpc_methods! { call_session(session);
        /// Applies the runtime-owned Autopilot continuation policy at the session-idle decision point and routes any admitted continuation through the normal session send lifecycle. Only the SDK connection that owns the session can invoke this method.
        returns "Result of applying the ordinary session-idle Autopilot continuation decision."
        experimental(rpc) pub(crate) async fn evaluate_idle_continuation(&self) -> Result<AutopilotEvaluateIdleContinuationResult, Error> => "session.autopilot.evaluateIdleContinuation";

    }
}

impl<'a> SessionRpcAutopilotObjective<'a> {
    rpc_methods! { call_session(session);
        /// Reads the current canonical autopilot objective state for this session.
        returns "Canonical runtime state for the session's current autopilot objective."
        experimental(rpc) pub async fn get_state(&self) -> Result<AutopilotObjectiveGetStateResult, Error> => "session.autopilotObjective.getState";

        /// Reads the current canonical autopilot objective state for this session.
        returns "Canonical runtime state for the session's current autopilot objective."
        notes {
            ///
            /// Retains additional response fields without changing [`Self::get_state`].
        }
        experimental(rpc) pub async fn get_state_details(&self) -> Result<crate::types::AutopilotObjectiveGetStateDetails, Error> => "session.autopilotObjective.getState";

        /// Sets whether completing or pausing this session's objective preserves autopilot mode. This in-memory preference defaults to true and must be reapplied when attaching a client.
        params "Client-resolved preference for retaining autopilot mode after objective completion or pause."
        experimental(rpc) pub async fn set_stay_in_autopilot(&self, params: AutopilotObjectiveSetStayInAutopilotRequest) -> Result<(), Error> => "session.autopilotObjective.setStayInAutopilot", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcCafeMetrics<'a> {
    rpc_methods! { call_session(session);
        /// Records live model-call events, including subagents, and root compaction events. Replaces any earlier recorder. Requires the private trusted CLI host capability.
        experimental(rpc) pub(crate) async fn attach(&self) -> Result<(), Error> => "session.cafeMetrics.attach", discard serde::de::IgnoredAny;

        /// Stops recording this session. Does nothing if it has no recorder. Requires the private trusted CLI host capability.
        experimental(rpc) pub(crate) async fn detach(&self) -> Result<(), Error> => "session.cafeMetrics.detach", discard serde::de::IgnoredAny;

    }
}

rpc_children! { SessionRpcCanvas<'a>, session: dyn SessionRpcTarget;
    pub fn action(&self) -> SessionRpcCanvasAction<'a> = "session.canvas.action.*";
    pub(crate) fn provider(&self) -> SessionRpcCanvasProvider<'a> = "session.canvas.provider.*";
}

impl<'a> SessionRpcCanvas<'a> {
    rpc_methods! { call_session(session);
        /// Lists canvases declared for the session.
        returns "Declared canvases available in this session."
        experimental(rpc) pub async fn list(&self) -> Result<CanvasList, Error> => "session.canvas.list";

        /// Lists currently open canvas instances for the live session.
        returns "Live open-canvas snapshot."
        experimental(rpc) pub async fn list_open(&self) -> Result<CanvasListOpenResult, Error> => "session.canvas.listOpen";

        /// Opens or focuses a canvas instance.
        params "Canvas open parameters."
        returns "Open canvas instance snapshot."
        experimental(rpc) pub async fn open(&self, params: CanvasOpenRequest) -> Result<OpenCanvasInstance, Error> => "session.canvas.open";

        /// Closes an open canvas instance.
        params "Canvas close parameters."
        experimental(rpc) pub async fn close(&self, params: CanvasCloseRequest) -> Result<(), Error> => "session.canvas.close", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcCanvasAction<'a> {
    rpc_methods! { call_session(session);
        /// Invokes an action on an open canvas instance.
        params "Canvas action invocation parameters."
        returns "Canvas action invocation result."
        experimental(rpc) pub async fn invoke(&self, params: CanvasActionInvokeRequest) -> Result<CanvasActionInvokeResult, Error> => "session.canvas.action.invoke";

    }
}

impl<'a> SessionRpcCanvasProvider<'a> {
    rpc_methods! { call_session(session);
        /// Registers an internal canvas provider connection and its contributions.
        params "Internal canvas provider registration parameters."
        experimental(rpc) pub(crate) async fn register(&self, params: CanvasProviderRegisterRequest) -> Result<(), Error> => "session.canvas.provider.register", discard serde::de::IgnoredAny;

        /// Unregisters an internal canvas provider connection.
        params "Internal canvas provider unregistration parameters."
        experimental(rpc) pub(crate) async fn unregister(&self, params: CanvasProviderUnregisterRequest) -> Result<(), Error> => "session.canvas.provider.unregister", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcCanvasSource<'a> {
    rpc_methods! { call_session(session);
        /// Closes a canvas through its original session source. Requires the privately admitted in-process CLI host.
        params "Closes a canvas through its original owned or attached session namespace."
        experimental(rpc) pub(crate) async fn close(&self, params: CanvasSourceCloseRequest) -> Result<(), Error> => "session.canvasSource.close", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcCapabilities<'a> {
    rpc_methods! { call_session(session);
        /// Reads the session capabilities that this runtime's own session representation currently has, in the `SessionCapabilities` shape. Includes host-owned capabilities, direct capability updates, and attached providers without registering a provider. For a remote session, reports this runtime's local capabilities, not the remote execution host's capabilities. Omits connection-scoped `autoModeRecovery`.
        returns "This runtime's current session capabilities, in the `SessionCapabilities` shape."
        experimental(rpc) pub(crate) async fn get_local(&self) -> Result<LocalSessionCapabilities, Error> => "session.capabilities.getLocal";

    }
}

impl<'a> SessionRpcCommands<'a> {
    rpc_methods! { call_session(session);
        /// Lists slash commands available in the session.
        returns "Slash commands available in the session, after applying any include/exclude filters."
        notes {
            ///
            /// Returns complete presentation metadata without changing the published command DTO.
        }
        experimental(rpc) pub async fn list_with_metadata(&self) -> Result<CommandListWithMetadata, Error> => "session.commands.list";

        /// Lists slash commands available in the session.
        params "Optional filters controlling which command sources to include in the listing."
        returns "Slash commands available in the session, after applying any include/exclude filters."
        notes {
            ///
            /// Applies source filters and returns complete presentation metadata.
        }
        experimental(rpc) pub async fn list_with_metadata_with_params(&self, params: CommandsListRequest) -> Result<CommandListWithMetadata, Error> => "session.commands.list";

        /// Lists slash commands available in the session.
        returns "Slash commands available in the session, after applying any include/exclude filters."
        experimental(rpc) pub async fn list(&self) -> Result<CommandList, Error> => "session.commands.list";

        /// Lists slash commands available in the session.
        params "Optional filters controlling which command sources to include in the listing."
        returns "Slash commands available in the session, after applying any include/exclude filters."
        experimental(rpc) pub async fn list_with_params(&self, params: CommandsListRequest) -> Result<CommandList, Error> => "session.commands.list";

        /// Invokes a slash command in the session.
        params "Slash command name and optional raw input string to invoke."
        returns "Result of invoking the slash command (text output, prompt to send to the agent, completion, or subcommand selection)."
        experimental(rpc) pub async fn invoke(&self, params: CommandsInvokeRequest) -> Result<SlashCommandInvocationResult, Error> => "session.commands.invoke";

        /// Finalizes persistence associated with a client-applied slash-command effect.
        params "The pending slash-command invocation effect to finalize, plus whether the host applied or cancelled it."
        returns "Whether finalizing the invocation effect succeeded, and the failure reason when it did not."
        experimental(rpc) pub(crate) async fn finalize_invocation_effect(&self, params: CommandsFinalizeInvocationEffectRequest) -> Result<CommandsFinalizeInvocationEffectResult, Error> => "session.commands.finalizeInvocationEffect";

        /// Reports completion of a pending client-handled slash command.
        params "Pending command request ID and an optional error if the client handler failed."
        returns "Indicates whether the pending client-handled command was completed successfully."
        experimental(rpc) pub async fn handle_pending_command(&self, params: CommandsHandlePendingCommandRequest) -> Result<CommandsHandlePendingCommandResult, Error> => "session.commands.handlePendingCommand";

        /// Executes a slash command synchronously and returns any error.
        params "Slash command name and argument string to execute synchronously."
        returns "Error message produced while executing the command, if any."
        experimental(rpc) pub async fn execute(&self, params: ExecuteCommandParams) -> Result<ExecuteCommandResult, Error> => "session.commands.execute";

        /// Enqueues a slash command for FIFO processing on the local session.
        params "Slash-prefixed command string to enqueue for FIFO processing."
        returns "Indicates whether the command was accepted into the local execution queue."
        experimental(rpc) pub async fn enqueue(&self, params: EnqueueCommandParams) -> Result<EnqueueCommandResult, Error> => "session.commands.enqueue";

        /// Reports whether the host actually executed a queued command and whether to continue processing.
        params "Queued-command request ID and the result indicating whether the host executed it (and whether to stop processing further queued commands)."
        returns "Indicates whether the queued-command response was matched to a pending request."
        experimental(rpc) pub async fn respond_to_queued_command(&self, params: CommandsRespondToQueuedCommandRequest) -> Result<CommandsRespondToQueuedCommandResult, Error> => "session.commands.respondToQueuedCommand";

        /// Reports that the host's execution of a queued command started or stopped waiting for runtime state, so lifecycle progress can attribute the wait. Observational only: it never changes command execution.
        params "Host report that its execution of a queued command started or stopped waiting for runtime state. The report is observational and never changes command execution."
        returns "Whether the runtime recorded the queued-command wait."
        experimental(rpc) pub(crate) async fn report_queued_command_wait(&self, params: CommandsReportQueuedCommandWaitRequest) -> Result<CommandsReportQueuedCommandWaitResult, Error> => "session.commands.reportQueuedCommandWait";

    }
}

impl<'a> SessionRpcCompletions<'a> {
    rpc_methods! { call_session(session);
        /// Gets the characters that should trigger host-driven completions for the session. Empty disables host-driven completions (e.g. local sessions, or a relay host that does not advertise them).
        returns "Characters that, when typed in the composer, should trigger a `completions.request`. Empty when the session has no host-driven completions (e.g. local sessions, or a relay host that does not advertise `completionTriggerCharacters`)."
        experimental(rpc) pub async fn get_trigger_characters(&self) -> Result<CompletionsGetTriggerCharactersResult, Error> => "session.completions.getTriggerCharacters";

        /// Requests host-driven completion items for the current composer input. Returns an empty list when the host has no items or does not support completions.
        params "Request host-driven completions for the current composer input."
        returns "Host-driven completion items for the current composer input. Empty when the host returns no items or does not support completions."
        experimental(rpc) pub async fn request(&self, params: CompletionsRequestRequest) -> Result<CompletionsRequestResult, Error> => "session.completions.request";

    }
}

rpc_children! { SessionRpcConnectors<'a>, session: dyn SessionRpcTarget;
    pub(crate) fn git_hub_cli_authorization(&self) -> SessionRpcConnectorsGitHubCliAuthorization<'a> = "session.connectors.gitHubCliAuthorization.*";
}

impl<'a> SessionRpcConnectors<'a> {
    rpc_methods! { call_session(session);
        /// Returns feature availability and bounded polling limits for the EXPERIMENTAL session connector API. This method never performs a Connector service request.
        returns "Feature detection and hard polling limits for the EXPERIMENTAL session connector API."
        experimental(rpc) pub async fn get_capabilities(&self) -> Result<ConnectorCapabilities, Error> => "session.connectors.getCapabilities";

        /// Returns the session account selection, or null.
        returns "Session account selection, or null."
        experimental(rpc) pub async fn get_account(&self) -> Result<ConnectorSessionAccountResult, Error> => "session.connectors.getAccount";

        /// Returns authoritative session Connector state from current availability, pinned account selection, cached catalog, and live MCP projection without performing a Connector service request.
        returns "Authoritative session connector state. Account IDs are opaque routing identifiers and credentials are never included."
        experimental(rpc) pub async fn get_status(&self) -> Result<ConnectorStatus, Error> => "session.connectors.getStatus";

        /// Returns the cached Connector catalog for the pinned opaque account selection, fetching it only when this session has no cached catalog.
        params "Pins a Connector operation to one host-owned GitHub account through its opaque selection ID. Provider tokens are never accepted."
        returns "Validated Connector catalog snapshot cached by the session."
        experimental(rpc) pub async fn list(&self, params: ConnectorAccountRequest) -> Result<ConnectorCatalogResult, Error> => "session.connectors.list";

        /// Refreshes and validates the Connector catalog for the pinned opaque account selection.
        params "Pins a Connector operation to one host-owned GitHub account through its opaque selection ID. Provider tokens are never accepted."
        returns "Validated Connector catalog snapshot cached by the session."
        experimental(rpc) pub async fn refresh(&self, params: ConnectorAccountRequest) -> Result<ConnectorCatalogResult, Error> => "session.connectors.refresh";

        /// Initiates an idempotent Connector connection request without opening a browser. Returns connected when the service is immediately authoritative, consent_required with a validated URL, or pending with an opaque continuation ID.
        params "Selects one Connector and the pinned host-owned account used for its service and MCP authorization."
        returns "Typed result of initiating or continuing a Connector connection."
        experimental(rpc) pub async fn connect(&self, params: ConnectorConnectRequest) -> Result<ConnectorConnectResult, Error> => "session.connectors.connect";

        /// Re-initiates an idempotent Connector connection request without browser or UI effects, with the same typed outcomes as connect.
        params "Selects one Connector and the pinned host-owned account used for its service and MCP authorization."
        returns "Typed result of initiating or continuing a Connector connection."
        experimental(rpc) pub async fn reconnect(&self, params: ConnectorConnectRequest) -> Result<ConnectorConnectResult, Error> => "session.connectors.reconnect";

        /// Continues a pending Connector connection with caller-supplied attempt, interval, and deadline bounds. The runtime never opens the returned consent URL.
        params "Explicitly bounded continuation of a pending Connector connection."
        returns "Typed result of initiating or continuing a Connector connection."
        experimental(rpc) pub async fn continue_connection(&self, params: ConnectorContinueRequest) -> Result<ConnectorConnectResult, Error> => "session.connectors.continueConnection";

        /// Disconnects one Connector for the pinned opaque account selection, refreshes the authoritative catalog, and removes its session-owned MCP projection.
        params "Selects one Connector and the pinned host-owned account used for its service and MCP authorization."
        returns "Authoritative result after disconnect and MCP reconciliation."
        experimental(rpc) pub async fn disconnect(&self, params: ConnectorConnectRequest) -> Result<ConnectorDisconnectResult, Error> => "session.connectors.disconnect";

        /// Reconciles the authoritative cached or freshly requested Connector catalog into the session Connector MCP projection and returns live status.
        params "Requests authoritative Connector-to-MCP reconciliation for the pinned account."
        returns "Authoritative session connector state. Account IDs are opaque routing identifiers and credentials are never included."
        experimental(rpc) pub async fn reconcile(&self, params: ConnectorReconcileRequest) -> Result<ConnectorStatus, Error> => "session.connectors.reconcile";

        /// Reconciles a fresh authoritative Connector catalog during startup. The shared deadline fails unfinished server starts individually; catalog, admission, and structural failures withdraw the Connector projection.
        params "Pins a Connector operation to one host-owned GitHub account through its opaque selection ID. Provider tokens are never accepted."
        returns "Authoritative session connector state. Account IDs are opaque routing identifiers and credentials are never included."
        experimental(rpc) pub(crate) async fn reconcile_for_startup(&self, params: ConnectorAccountRequest) -> Result<ConnectorStatus, Error> => "session.connectors.reconcileForStartup";

        /// Removes the runtime-owned Connector MCP projection without changing service-side connections.
        returns "Authoritative session connector state. Account IDs are opaque routing identifiers and credentials are never included."
        experimental(rpc) pub(crate) async fn withdraw_projection(&self) -> Result<ConnectorStatus, Error> => "session.connectors.withdrawProjection";

    }
}

impl<'a> SessionRpcConnectorsGitHubCliAuthorization<'a> {
    rpc_methods! { call_session(session);
        /// Starts `gh auth refresh` to add the Connector scopes to the session's current GitHub CLI account. The selection ID must match the session's current credential. The flow belongs to this connection, and closing the connection abandons it.
        params "Starts GitHub CLI scope expansion for the session's current GitHub CLI account."
        returns "A started GitHub CLI scope expansion."
        experimental(rpc) pub(crate) async fn begin(&self, params: ConnectorGitHubCliAuthorizationBeginRequest) -> Result<ConnectorGitHubCliAuthorizationBegun, Error> => "session.connectors.gitHubCliAuthorization.begin";

        /// Reads the GitHub CLI instructions written so far. The output can contain a one-time code.
        params "Identifies one GitHub CLI scope expansion."
        returns "Transient GitHub CLI instructions."
        experimental(rpc) pub(crate) async fn read_output(&self, params: ConnectorGitHubCliAuthorizationRequest) -> Result<ConnectorGitHubCliAuthorizationOutput, Error> => "session.connectors.gitHubCliAuthorization.readOutput";

        /// Waits for GitHub CLI authorization to finish and verifies that gh still uses the original account. Returns the refreshed credential-source selection and credential-free identity. It does not change the session credential.
        params "Identifies one GitHub CLI scope expansion."
        returns "One resolved credential owner's selection and credential-free identity."
        experimental(rpc) pub(crate) async fn complete(&self, params: ConnectorGitHubCliAuthorizationRequest) -> Result<SessionAuthState, Error> => "session.connectors.gitHubCliAuthorization.complete";

        /// Applies the verified GitHub CLI credential to the session. The flow ends when this succeeds.
        params "Identifies one GitHub CLI scope expansion."
        experimental(rpc) pub(crate) async fn apply(&self, params: ConnectorGitHubCliAuthorizationRequest) -> Result<(), Error> => "session.connectors.gitHubCliAuthorization.apply", discard serde::de::IgnoredAny;

        /// Requests cancellation of a running GitHub CLI authorization. Call abandon to end the flow.
        params "Identifies one GitHub CLI scope expansion."
        experimental(rpc) pub(crate) async fn cancel(&self, params: ConnectorGitHubCliAuthorizationRequest) -> Result<(), Error> => "session.connectors.gitHubCliAuthorization.cancel", discard serde::de::IgnoredAny;

        /// Ends the flow without applying it. When gh already rotated the credential, restores the session's previous credential if possible. Returns the credential the session was left on after an abandoned or failed apply, or null.
        params "Identifies one GitHub CLI scope expansion."
        returns "The resolved credential-owner state, or null when no account is available."
        experimental(rpc) pub(crate) async fn abandon(&self, params: ConnectorGitHubCliAuthorizationRequest) -> Result<SessionAuthStateResult, Error> => "session.connectors.gitHubCliAuthorization.abandon";

    }
}

impl<'a> SessionRpcContentExclusion<'a> {
    rpc_methods! { call_session(session);
        /// Checks local file system absolute paths within the session working directory against its content-exclusion policy. Results preserve input order. Unsupported paths/filesystems and unavailable policy evaluation return available false, and callers must treat every requested path as excluded.
        params "Local file system absolute paths within the session working directory to check against its content-exclusion policy."
        returns "Batch content-exclusion result. Callers must fail closed when policy evaluation is unavailable."
        experimental(rpc) pub async fn check_paths(&self, params: ContentExclusionCheckPathsRequest) -> Result<ContentExclusionCheckPathsResult, Error> => "session.contentExclusion.checkPaths";

    }
}

impl<'a> SessionRpcCustomizations<'a> {
    rpc_methods! { call_session(session);
        /// Reads current enterprise restrictions on this session's customization surfaces without fetching policy or changing the session. Clients can use this advisory snapshot for their controls; the runtime independently enforces policy when customizations load.
        returns "Current enterprise restrictions on session customizations. Malformed managed policy fails closed. MCP also remains restricted while its policy is pending; other surfaces reflect resolved policy."
        experimental(rpc) pub(crate) async fn get_policy(&self) -> Result<CustomizationPolicy, Error> => "session.customizations.getPolicy";

        /// For local sessions, reconciles repository context and discovered instructions, plugins, skills, agents, hooks, MCP servers, and extensions after files appear or change under the working directory. Independent component failures are returned in outcomes and errors; a rejected call can have partially applied earlier steps. Remote sessions must reload on their agent host instead. The model-facing context is rebuilt on the next turn.
        returns "Results of reloading discovered session customizations. Inspect outcomes for reloaded, skipped, or failed subsystems; a rejection may follow partial mutation. Changes to the model-facing prompt and tools apply on the next turn."
        experimental(rpc) pub async fn reload(&self) -> Result<CustomizationsReloadResult, Error> => "session.customizations.reload";

    }
}

impl<'a> SessionRpcDebug<'a> {
    rpc_methods! { call_session(session);
        /// Collects a session debug log bundle into a local archive or staging directory. Logs are redacted by default; redaction can be configured per caller-provided diagnostic entry. The runtime includes session-owned logs by default and accepts caller-provided diagnostic entries so host applications can add their own files without changing this API shape.
        params "Options for collecting a session debug bundle with configurable redaction."
        returns "Result of collecting a session debug bundle."
        experimental(rpc) pub async fn collect_logs(&self, params: DebugCollectLogsRequest) -> Result<DebugCollectLogsResult, Error> => "session.debug.collectLogs";

    }
}

rpc_children! { SessionRpcDiagnostics<'a>, session: dyn SessionRpcTarget;
    pub(crate) fn lifecycle(&self) -> SessionRpcDiagnosticsLifecycle<'a> = "session.diagnostics.lifecycle.*";
}

impl<'a> SessionRpcDiagnostics<'a> {
    rpc_methods! { call_session(session);
        /// Patches configured session diagnostic sources without restarting their producers. Setting a source level to off clears its retained diagnostics and invalidates cursors selecting that source.
        params "Patch session diagnostic thresholds for explicitly supplied sources."
        returns "Per-source session diagnostics configuration."
        experimental(rpc) pub async fn configure(&self, params: DiagnosticsConfigureRequest) -> Result<DiagnosticsConfiguration, Error> => "session.diagnostics.configure";

        /// Reads a bounded batch of retained session diagnostics for the selected sources. Records are never consumed and each reader advances independently through its opaque cursor.
        params "Cursor-based request for session diagnostics. The default limit is 100 (maximum 500); the default waitMs is zero (maximum 30000)."
        returns "One cursor-addressed page of retained session diagnostics."
        experimental(rpc) pub async fn read(&self, params: DiagnosticsReadRequest) -> Result<DiagnosticsReadResult, Error> => "session.diagnostics.read";

    }
}

impl<'a> SessionRpcDiagnosticsLifecycle<'a> {
    rpc_methods! { call_session(session);
        /// Reads a bounded page of retained experimental runtime lifecycle diagnostic events. The read is passive and never prepares conversation history or starts subsystem work.
        params "Cursor-based request for experimental runtime lifecycle diagnostic events. The default max is 100 (maximum 500); the default waitMs is zero (maximum 30000)."
        returns "One cursor-addressed page of retained experimental runtime lifecycle diagnostic events."
        experimental(rpc) pub(crate) async fn read(&self, params: LifecycleDiagnosticsReadRequest) -> Result<LifecycleDiagnosticsReadResult, Error> => "session.diagnostics.lifecycle.read";

    }
}

impl<'a> SessionRpcDynamicContext<'a> {
    rpc_methods! { call_session(session);
        /// Reads this session's context-board metadata, or null when absent or incomplete. Metadata is not a store capability.
        returns "Current context-board metadata, with an explicit null when absent or incomplete."
        experimental(rpc) pub async fn get_config(&self) -> Result<SessionDynamicContextGetConfigResponse, Error> => "session.dynamicContext.getConfig";

        /// Sets this session's context-board metadata and its internal default-agent tool exclusion. Empty fields retain their existing semantics. This operation does not open the store.
        params "Context-board configuration for the bound session. This operation does not open the store."
        experimental(rpc) pub async fn set_config(&self, params: SessionDynamicContextSetConfigRequest) -> Result<(), Error> => "session.dynamicContext.setConfig", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcEventLog<'a> {
    rpc_methods! { call_session(session);
        /// Publishes an existing event type for an admitted controller. The runtime validates, timestamps, orders, projects, and stores the event.
        params "Publishes a controller event through the runtime-owned session log."
        returns "Runtime acceptance of a controller event."
        experimental(rpc) pub(crate) async fn publish(&self, params: SessionEventLogPublishParams) -> Result<SessionEventPublishResult, Error> => "session.eventLog.publish";

        /// Reads a batch of session events from a cursor, optionally waiting for new events. Supports tail-first reads via `direction: backward`.
        params "Cursor, batch size, and optional long-poll/filter parameters for reading session events."
        returns "Batch of session events returned by a read, with cursor and continuation metadata."
        experimental(rpc) pub async fn read(&self, params: EventLogReadRequest) -> Result<crate::types::EventsReadResultWithMetadata, Error> => "session.eventLog.read";

        /// Reads a batch of session events from a cursor, optionally waiting for new events. Supports tail-first reads via `direction: backward`.
        params "Cursor, batch size, and optional long-poll/filter parameters for reading session events."
        returns "Batch of session events returned by a read, with cursor and continuation metadata."
        notes {
            ///
            /// Accepts [`EventLogReadOptions`], including inputs added after [`EventLogReadRequest`].
        }
        experimental(rpc) pub async fn read_with_options(&self, params: EventLogReadOptions) -> Result<crate::types::EventsReadResultWithMetadata, Error> => "session.eventLog.read";

        /// Returns a snapshot of the current tail cursor without consuming events.
        returns "Snapshot of the current tail cursor without returning any events. Use this when a consumer wants to subscribe to live events going forward without first paginating through the entire persisted history (which would happen if `read` were called without a cursor on a long-lived session)."
        experimental(rpc) pub async fn tail(&self) -> Result<EventLogTailResult, Error> => "session.eventLog.tail";

        /// Attempts to release in-memory copies of persisted events without removing history or changing the model context. Subsequent history reads can return the same reduced payloads as a resumed session.
        experimental(rpc) pub async fn evict(&self) -> Result<(), Error> => "session.eventLog.evict", discard serde::de::IgnoredAny;

        /// Registers consumer interest in an event type for runtime gating purposes.
        params "Event type to register consumer interest for, used by runtime gating logic."
        returns "Opaque handle representing an event-type interest registration."
        experimental(rpc) pub async fn register_interest(&self, params: RegisterEventInterestParams) -> Result<RegisterEventInterestResult, Error> => "session.eventLog.registerInterest";

        /// Releases a consumer's previously-registered interest in an event type.
        params "Opaque handle previously returned by `registerInterest` to release."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn release_interest(&self, params: ReleaseEventInterestParams) -> Result<EventLogReleaseInterestResult, Error> => "session.eventLog.releaseInterest";

    }
}

impl<'a> SessionRpcExtensions<'a> {
    rpc_methods! { call_session(session);
        /// Updates the original host's live extension management-tool gate. Returns false when no service is configured.
        params "Updates the original host's live management-tool gate without reinstalling its extension service."
        experimental(rpc) pub(crate) async fn set_management_tools_enabled(&self, params: SessionExtensionsSetManagementToolsEnabledRequest) -> Result<SessionExtensionsSetManagementToolsEnabledResult, Error> => "session.extensions.setManagementToolsEnabled";

        /// Configures the original host's extension service with runtime-owned settings, policy, plugin discovery, and lifecycle fences. Only the original session host may supply launch resources.
        params "Host launch resources and lifecycle options for the original session's extension service."
        returns "Distinguishes an absent extension service from an installed service with an empty inventory."
        experimental(rpc) pub(crate) async fn configure_host(&self, params: SessionExtensionsConfigureHostRequest) -> Result<SessionExtensionsInspectServiceResult, Error> => "session.extensions.configureHost";

        /// Inspects whether the selected session has an attached extension service and returns its current inventory without starting or replacing it.
        returns "Distinguishes an absent extension service from an installed service with an empty inventory."
        experimental(rpc) pub(crate) async fn inspect_service(&self) -> Result<SessionExtensionsInspectServiceResult, Error> => "session.extensions.inspectService";

        /// Installs the canonical extension service for a local session through the host's registered extension launch provider. Preserves startup barriers, trust source restrictions, disabled overrides, launch gates, and unchanged activations. Available only to the original SDK-owned runtime controller or the trusted in-process CLI host. Network clients and extensions cannot configure the host service.
        params "Host-owned extension installation inputs. The runtime retains the service, process policy, and connection lifecycle."
        experimental(rpc) pub(crate) async fn configure(&self, params: ExtensionsConfigureRequest) -> Result<(), Error> => "session.extensions.configure", discard serde::de::IgnoredAny;

        /// Reads canonical extension opt-out and startup state for an existing local session. Only the original runtime controller or its trusted in-process session host may query this state. A failed or canceled resume preserves the preceding explicit opt-out.
        returns "Canonical extension policy and readiness for an existing local session."
        experimental(rpc) pub(crate) async fn get_host_state(&self) -> Result<ExtensionsHostState, Error> => "session.extensions.getHostState";

        /// Changes the live management gate on the canonical extension service without restarting its processes. Available only to the original SDK-owned runtime controller or the trusted in-process CLI host. A session without an installed service remains unchanged.
        params "The live extension management gate for the current session service."
        experimental(rpc) pub(crate) async fn set_management_tools(&self, params: ExtensionsSetManagementToolsRequest) -> Result<(), Error> => "session.extensions.setManagementTools", discard serde::de::IgnoredAny;

        /// Stops the canonical extension service and waits for its process and contribution cleanup. Available only to the original SDK-owned runtime controller or the trusted in-process CLI host. Does not close the session or its host.
        experimental(rpc) pub(crate) async fn shutdown(&self) -> Result<(), Error> => "session.extensions.shutdown", discard serde::de::IgnoredAny;

        /// Returns the runtime-derived extension policy for the session's actual project and managed-settings context. managedAllowedSources reports only the effective managed policy; it does not include user enablement, session source selection, plugin activation, discovered entries, or launch approval. A null managedAllowedSources value means policy is unresolved, while omission means the runtime does not support this report. enforcementVersion 1 means this runtime enforces strictPluginOnlyCustomization for executable extensions. Hosts executing independent extension targets must deny standalone targets unless standalone is allowed; plugin_only requires runtime-verified eligible plugin provenance, not a caller-supplied source label or transport bridge. pending is not confirmed absence. Older runtimes return method-not-found and must not be represented as enforcing this restriction. Re-read on managed-settings changes; a snapshot is not a launch authorization token.
        returns "Runtime support and session-context standalone executable extension policy."
        experimental(rpc) pub async fn get_policy(&self) -> Result<ExtensionManagedPolicy, Error> => "session.extensions.getPolicy";

        /// Lists extensions discovered for the session and their current status.
        returns "Extensions discovered for the session, with their current status."
        experimental(rpc) pub async fn list(&self) -> Result<ExtensionList, Error> => "session.extensions.list";

        /// Enables an extension for the session and persists the preference when the session has a settings store. Hosts synchronizing effective membership should use extensions.reconcile instead.
        params "Source-qualified extension identifier to enable for the session."
        experimental(rpc) pub async fn enable(&self, params: ExtensionsEnableRequest) -> Result<(), Error> => "session.extensions.enable", discard serde::de::IgnoredAny;

        /// Disables an extension for the session and persists the preference when the session has a settings store. Hosts synchronizing effective membership should use extensions.reconcile instead.
        params "Source-qualified extension identifier to disable for the session."
        experimental(rpc) pub async fn disable(&self, params: ExtensionsDisableRequest) -> Result<(), Error> => "session.extensions.disable", discard serde::de::IgnoredAny;

        /// Replaces the session-scoped list of disabled extension IDs without modifying persisted user settings or saved launch approvals. Composes restrictively (union) with persisted global disables and managed policy: global disables and managed denials always win. Stops newly disabled extensions and hides their tools, canvases, and commands, and re-admits newly re-enabled extensions without restarting unrelated running extensions. Callable only by the session owner.
        params "Session-scoped extension identifiers to disable without modifying persisted user settings."
        returns "Extensions discovered for the session, with their current status."
        experimental(rpc) pub async fn set_disabled(&self, params: ExtensionsSetDisabledRequest) -> Result<crate::types::ExtensionListDetails, Error> => "session.extensions.setDisabled";

        /// Reloads extension definitions and processes for the session.
        experimental(rpc) pub async fn reload(&self) -> Result<(), Error> => "session.extensions.reload", discard serde::de::IgnoredAny;

        /// Host-only reconciliation of authoritative session-effective extension membership and enablement. Refreshes runtime-owned discovery and preferences without persisting settings, installing plugins, or restarting unchanged activations. Returns ExtensionList only after required starts and process/contribution cleanup settle. Success means every stop, cleanup, contribution refresh and revalidation completed; an enabled extension that fails to start does not fail reconciliation and is reported with status failed, so read statuses rather than assuming every enabled extension is running. Takes no caller inventory or overrides. Missing controllers, unready/incomplete discovery, unavailable workspaces, superseded inputs, and other lifecycle failures (including managed-policy launch denials and failed stops or cleanup) are errors, not empty membership. Independently proven revocations may be applied before an error; retry converges without restarting healthy activations. Error data contains lifecycleChangesApplied and code: extension_reconciliation_host_required, extension_reconciliation_unavailable, extension_reconciliation_not_ready, extension_reconciliation_discovery_failed, extension_reconciliation_workspace_unavailable, extension_reconciliation_superseded, or extension_reconciliation_lifecycle_failed. Mark host reconciliation state applied only on success. On older runtimes, method-not-found must not fall back to global discovery and persistent extension disables.
        returns "Extensions discovered for the session, with their current status."
        experimental(rpc) pub async fn reconcile(&self) -> Result<ExtensionList, Error> => "session.extensions.reconcile";

        /// Push attachments into the next user-message turn from an extension. The host should surface them as composer pills and forward them via the next session.send call. Callable only by extension-owned connections.
        params "Parameters for session.extensions.sendAttachmentsToMessage."
        experimental(rpc) pub async fn send_attachments_to_message(&self, params: SendAttachmentsToMessageParams) -> Result<(), Error> => "session.extensions.sendAttachmentsToMessage", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcFeatureFlags<'a> {
    rpc_methods! { call_session(session);
        /// Configures the bound session's original feature service without changing its owner or assignment account. Explicit assignments disable online fetching. Configuration does not write user settings. Extensions and unrelated external peers cannot access this service.
        params "Evaluation inputs for the bound session's feature service, not authentication claims."
        returns "Current service state, without configuration documents or credentials."
        experimental(rpc) pub async fn configure(&self, params: SessionFeatureFlagsConfigureParams) -> Result<SessionFeatureFlagsConfigureResult, Error> => "session.featureFlags.configure";

        /// Reads the bound session's feature service and requested runtime evaluations. Omission of readiness options returns the current snapshot without waiting for online assignments. A revision barrier uses the original service notification and ends when this attachment closes. The opt-in displayOnly mode returns a redacted UI projection without assignment data or requested evaluations. Only the trusted runtime host can read that generation-bound projection.
        params "Optional evaluations and readiness barriers for one feature snapshot."
        returns "One authoritative snapshot and the requested evaluations."
        experimental(rpc) pub async fn read(&self, params: SessionFeatureFlagsReadParams) -> Result<SessionFeatureFlagsReadResult, Error> => "session.featureFlags.read";

        /// Updates the original session feature service through its existing config merge, explicit unset, assignment replacement, and context operations. Changes apply in request field order and do not write settings to disk.
        params "Changes apply in field order: config, preference, assignments, secondary context."
        returns "Current service state, without configuration documents or credentials."
        experimental(rpc) pub async fn update(&self, params: SessionFeatureFlagsUpdateParams) -> Result<SessionFeatureFlagsUpdateResult, Error> => "session.featureFlags.update";

    }
}

impl<'a> SessionRpcFleet<'a> {
    rpc_methods! { call_session(session);
        /// Starts fleet mode by submitting the fleet orchestration prompt to the session.
        params "Parameters for starting fleet orchestration: an optional user prompt combined with the fleet instructions, plus the send options forwarded to the resulting turn."
        returns "Indicates whether fleet mode was successfully activated."
        experimental(rpc) pub async fn start(&self, params: FleetStartRequest) -> Result<FleetStartResult, Error> => "session.fleet.start";

    }
}

impl<'a> SessionRpcGitHubAuth<'a> {
    rpc_methods! { call_session(session);
        /// Gets authentication status and account metadata for the session.
        returns "Authentication status and account metadata for the session."
        experimental(rpc) pub async fn get_status(&self) -> Result<SessionAuthStatus, Error> => "session.gitHubAuth.getStatus";

        /// Gets authentication status and account metadata for the session.
        returns "Authentication status and account metadata for the session."
        notes {
            ///
            /// Retains additional response fields without changing [`Self::get_status`].
        }
        experimental(rpc) pub async fn get_status_details(&self) -> Result<SessionAuthStatusDetails, Error> => "session.gitHubAuth.getStatus";

        /// Updates the session's auth credentials used for outbound model and API requests.
        params "New auth credentials to install on the session. Omit to leave credentials unchanged."
        returns "Indicates whether the credential update succeeded."
        experimental(rpc) pub async fn set_credentials(&self, params: SessionSetCredentialsParams) -> Result<SessionSetCredentialsResult, Error> => "session.gitHubAuth.setCredentials";

        /// Gets the current authentication information for internal session hosts.
        returns "Current authentication information, or null when no authentication is active."
        experimental(rpc) pub(crate) async fn get_current_auth_info(&self) -> Result<SessionAuthInfoResult, Error> => "session.gitHubAuth.getCurrentAuthInfo";

        /// Resolves authentication through the session's existing credential owner and applies it before returning a credential-free identity, or null when no account is available. Internal hosts use this before a model request when background sign-in has not finished. Preserves the session's provider and configuration; does not create another auth manager.
        returns "Current authentication information, or null when no authentication is active."
        experimental(rpc) pub(crate) async fn resolve_current_auth_info(&self) -> Result<SessionAuthInfoResult, Error> => "session.gitHubAuth.resolveCurrentAuthInfo";

        /// Resolves the session's existing credential manager and frozen environment without applying credentials or changing the foreground binding. Returns its exact credential-source selection identity and credential-free metadata together, or null after sign-out. Joins existing account resolution on a cache miss. An optional timeout bounds this lookup, not shared account work.
        params "Options for resolving the session credential owner's current identity without applying credentials."
        returns "The resolved credential-owner state, or null when no account is available."
        experimental(rpc) pub(crate) async fn resolve_current_state(&self, params: SessionGitHubAuthResolveCurrentStateParams) -> Result<SessionAuthStateResult, Error> => "session.gitHubAuth.resolveCurrentState";

        /// Resolves the account of the session's credential manager and applies it to the session's credentials, without changing the manager's selection. Returns its credential-source selection identity and credential-free metadata, or null when no account is available. A credential that the session does not accept is not reported as an error.
        returns "The resolved credential-owner state, or null when no account is available."
        experimental(rpc) pub(crate) async fn apply_current_state(&self) -> Result<SessionAuthStateResult, Error> => "session.gitHubAuth.applyCurrentState";

        /// Applies one account, resolved by the source session's credential manager, to this session's credentials, without changing any manager's selection. Fails when the source session cannot resolve the selection. Returns whether the session accepted the credential.
        params "An account selection to apply to the session's credentials."
        returns "Whether the session accepted the selected account."
        experimental(rpc) pub(crate) async fn apply_selection(&self, params: SessionGitHubAuthApplySelectionParams) -> Result<SessionAuthApplySelectionResult, Error> => "session.gitHubAuth.applySelection";

        /// Removes the credentials of a session that could not accept its selected account, so stale credentials cannot authorize later turns, and clears the credential manager's cache so a later lookup retries. Does not sign out the account.
        experimental(rpc) pub(crate) async fn clear_credentials(&self) -> Result<(), Error> => "session.gitHubAuth.clearCredentials", discard serde::de::IgnoredAny;

        /// Gets all authentication accounts available to the internal session host.
        returns "Authentication accounts available to the internal session host."
        experimental(rpc) pub(crate) async fn get_all_auth_available(&self) -> Result<SessionGitHubAuthGetAllAuthAvailableResult, Error> => "session.gitHubAuth.getAllAuthAvailable";

        /// Refreshes Copilot account metadata for the session's current authentication. With `apply` true or omitted, the session's authentication manager fetches the Copilot user, installs it as the session's authentication and publishes an authentication change, as before; a failed or superseded refresh returns `unavailable`, or `authentication-required` when the session has no authentication. With `apply` false, each call resolves the session's current credential and makes one new lookup against the credential's GitHub host, bounded to 15 seconds, without reading or writing cached or host-supplied Copilot user metadata and without other side effects. A missing, unsupported, or rejected credential, or a credential for another `host`, returns `authentication-required`. A changed account selection, logout, disposal, offline mode, timeout, redirect, or invalid response returns `unavailable` or `authentication-required` instead of an error. `userAgent` and `host` require `apply` false.
        params "Options for refreshing the Copilot user of the session's current authentication."
        returns "Outcome of refreshing the Copilot user of the session's current authentication."
        experimental(rpc) pub(crate) async fn refresh_copilot_user(&self, params: SessionGitHubAuthRefreshCopilotUserRequest) -> Result<SessionGitHubAuthRefreshCopilotUserResult, Error> => "session.gitHubAuth.refreshCopilotUser";

        /// Logs in a GitHub user through the internal session host.
        params "Internal GitHub login parameters."
        returns "Authentication credentials accepted only at native protocol ingress. Runtime outputs use credential-free `AuthIdentity` metadata."
        experimental(rpc) pub(crate) async fn login(&self, params: SessionAuthLoginRequest) -> Result<AuthInfo, Error> => "session.gitHubAuth.login";

        /// Switches the session to another available authentication.
        params "Parameters for switching the session's active authentication."
        experimental(rpc) pub(crate) async fn switch_to_auth(&self, params: SessionAuthSwitchRequest) -> Result<(), Error> => "session.gitHubAuth.switchToAuth", discard serde::de::IgnoredAny;

        /// Logs out a specific GitHub authentication.
        params "Parameters identifying a GitHub authentication to log out."
        returns "Whether the requested authentication was logged out."
        experimental(rpc) pub(crate) async fn logout_user(&self, params: SessionAuthLogoutUserRequest) -> Result<SessionGitHubAuthLogoutUserResult, Error> => "session.gitHubAuth.logoutUser";

        /// Waits until staff-mode activation settles for the session's current account. Returns true only for the one call that claims this runtime's activation notice, and false when the account was already configured, the session closes, or the caller detaches. A pending or ineligible account keeps waiting for a later account.
        returns "Whether this call claimed the staff-mode activation notice."
        experimental(rpc) pub(crate) async fn wait_for_staff_mode_activation(&self) -> Result<SessionGitHubAuthWaitForStaffModeActivationResult, Error> => "session.gitHubAuth.waitForStaffModeActivation";

    }
}

impl<'a> SessionRpcGitHub<'a> {
    rpc_methods! { call_session(session);
        /// Creates a secret GitHub gist with the bound session's renewable credential owner and existing account restrictions. Preserves session, research, debug, and prompt-mode export errors without returning credentials.
        params "Creates a secret gist through the bound session's original credential owner."
        returns "The URL returned by GitHub after it creates the secret gist."
        experimental(rpc) pub(crate) async fn create_secret_gist(&self, params: GitHubCreateSecretGistRequest) -> Result<GitHubCreateSecretGistResult, Error> => "session.github.createSecretGist";

    }
}

impl<'a> SessionRpcHistory<'a> {
    rpc_methods! { call_session(session);
        /// Appends imported user messages, assistant messages, tool invocations, and tool results without running a model or executing tools. Validates the batch before appending, generates native event IDs and timestamps, and flushes the configured event writer before returning. Call before sending new prompts.
        params "Conversation history to append through the session's canonical event writer."
        experimental(rpc) pub async fn import_conversation(&self, params: SessionHistoryImportConversationParams) -> Result<(), Error> => "session.history.importConversation", discard serde::de::IgnoredAny;

        /// Compacts the session history to reduce context usage.
        returns "Compaction outcome with the number of tokens and messages removed, summary text, and the resulting context window breakdown."
        experimental(rpc) pub async fn compact(&self) -> Result<HistoryCompactResult, Error> => "session.history.compact";

        /// Compacts the session history to reduce context usage.
        params "Optional compaction parameters."
        returns "Compaction outcome with the number of tokens and messages removed, summary text, and the resulting context window breakdown."
        experimental(rpc) pub async fn compact_with_params(&self, params: HistoryCompactRequest) -> Result<HistoryCompactResult, Error> => "session.history.compact";

        /// Truncates persisted session history to a specific event.
        params "Identifier of the event to truncate to; this event and all later events are removed."
        returns "Number of events that were removed by the truncation."
        experimental(rpc) pub async fn truncate(&self, params: HistoryTruncateRequest) -> Result<HistoryTruncateResult, Error> => "session.history.truncate";

        /// Lists the user turns that the session can rewind to. Never rejects for a busy session: rewind reads need the session's file-change captures to be settled, so a session that still holds active work answers with `unavailableReason: "session-busy"` and no points, which the caller can retry.
        returns "Rewind points and file-change-tracking availability for the session."
        experimental(rpc) pub async fn list_rewind_points(&self) -> Result<HistoryListRewindPointsResult, Error> => "session.history.listRewindPoints";

        /// Reports whether the local session's state directory holds durable evidence that file-change tracking was active in an earlier run. A passive disk read: it does not enable tracking or wait for the session to become idle. Reports false for a session without a local state directory.
        returns "Whether the session's local state directory holds durable evidence of earlier file-change tracking."
        experimental(rpc) pub(crate) async fn was_file_change_tracking_active(&self) -> Result<HistoryWasFileChangeTrackingActiveResult, Error> => "session.history.wasFileChangeTrackingActive";

        /// Enables rewind file-change tracking for a session with a local state directory. The rewind store loads earlier snapshots from that directory. Idempotent: a session that already tracks file changes is left unchanged. Fails for a session without a local state directory.
        experimental(rpc) pub(crate) async fn enable_file_change_tracking(&self) -> Result<(), Error> => "session.history.enableFileChangeTracking", discard serde::de::IgnoredAny;

        /// Stops rewind file-change tracking for the session's current registration. The rewind store finalizes the active turn and flushes it to disk. A later enable for the same registration does nothing. A no-op when the session does not track file changes.
        experimental(rpc) pub(crate) async fn disable_file_change_tracking(&self) -> Result<(), Error> => "session.history.disableFileChangeTracking", discard serde::de::IgnoredAny;

        /// Returns the session's chat history in conversation order. Deferred shell output is first written to the given directory or restored inline, and the hydrated history is kept on the session. Runtime-private message fields are removed.
        params "Where deferred shell output is written while the chat history is hydrated."
        returns "The session's chat history with deferred shell output hydrated."
        experimental(rpc) pub(crate) async fn get_chat_messages(&self, params: HistoryGetChatMessagesRequest) -> Result<HistoryGetChatMessagesResult, Error> => "session.history.getChatMessages";

        /// Previews the files that a conversation-and-files rewind would restore.
        params "Event boundary to preview for conversation-and-files rewind."
        returns "Files and aggregate changes for a prospective rewind."
        experimental(rpc) pub async fn preview_rewind(&self, params: HistoryPreviewRewindRequest) -> Result<HistoryPreviewRewindResult, Error> => "session.history.previewRewind";

        /// Rewinds the session conversation, optionally restoring files changed by the discarded turns. Not crash-atomic: file restore and conversation truncation are separate stores, applied in that order, so a process crash between them can leave the workspace rewound while the conversation still contains the discarded turns. There is no recovery journal; re-running the same rewind is the recovery path for a crash before truncation lands, since file restore is idempotent (already-restored files are reported as skipped) and truncation is re-derived from the still-retained boundary event. After truncation lands that boundary no longer exists, so the same request is rejected; the only stage that can still be outstanding is snapshot pruning, whose failure leaves orphan snapshots the capture store tolerates. The reverse inconsistency cannot occur, because truncation is never applied before file restore succeeds.
        params "Boundary and mode for rewinding session history."
        returns "Structured outcome of a rewind request."
        experimental(rpc) pub async fn rewind(&self, params: HistoryRewindRequest) -> Result<HistoryRewindResult, Error> => "session.history.rewind";

        /// Cancels any in-progress background compaction on a local session.
        returns "Indicates whether an in-progress background compaction was cancelled."
        experimental(rpc) pub async fn cancel_background_compaction(&self) -> Result<HistoryCancelBackgroundCompactionResult, Error> => "session.history.cancelBackgroundCompaction";

        /// Replaces this local session's compaction settings: the model, prompt and reasoning effort its automatic and manual compactions use. Each call replaces all three: an omitted field returns to its default. Settings are held in memory only, so re-apply them after resuming the session in a new process. A change applies to compactions that start afterwards, except that automatic compactions keep the model the running turn already chose for them until that turn ends; a compaction already in progress may still pick up a new reasoning effort. Rejects on a remote session.
        params "Compaction settings for this session. Each call replaces the previous settings: an omitted field returns to its default. Settings live in memory until the session ends; re-apply them after resuming a session in a new process."
        experimental(rpc) pub async fn set_compaction_config(&self, params: HistorySetCompactionConfigRequest) -> Result<(), Error> => "session.history.setCompactionConfig", discard serde::de::IgnoredAny;

        /// Aborts any in-progress manual compaction on a local session.
        returns "Indicates whether an in-progress manual compaction was aborted."
        experimental(rpc) pub async fn abort_manual_compaction(&self) -> Result<HistoryAbortManualCompactionResult, Error> => "session.history.abortManualCompaction";

        /// Produces a markdown summary of the session's conversation context for hand-off scenarios.
        returns "Markdown summary of the conversation context (empty when not available)."
        experimental(rpc) pub async fn summarize_for_handoff(&self) -> Result<HistorySummarizeForHandoffResult, Error> => "session.history.summarizeForHandoff";

        /// Clears the session's conversation history, keeping only system and developer messages, and seeds the fresh context window with a first user message. Must be called from inside a tool handler: the clear has to drop the results of the tool calls its wipe orphans, and it rejects when no tool call is in flight.
        params "Parameters for clearing the conversation and seeding the window that replaces it."
        returns "What a successful clear removed. A clear that could not be applied rejects instead of reporting a count."
        experimental(rpc) pub async fn clear_context(&self, params: HistoryClearContextRequest) -> Result<HistoryClearContextResult, Error> => "session.history.clearContext";

    }
}

impl<'a> SessionRpcHost<'a> {
    rpc_methods! { call_session(session);
        /// Updates transient callback and queue controls owned by the original private embedding host. Foreign and extension connections cannot update these controls.
        params "Transient controls owned by the original embedding host."
        returns "Queue scheduling work released by a host control update."
        experimental(rpc) pub(crate) async fn update_controls(&self, params: SessionHostUpdateControlsParams) -> Result<HostUpdateControlsResult, Error> => "session.host.updateControls";

        /// Returns the callback file sinks currently stored for the session. The original host reads them to configure its trajectory and events-log writers.
        returns "Callback file sinks currently stored for the session."
        experimental(rpc) pub(crate) async fn get_callback_file_sinks(&self) -> Result<HostCallbackFileSinksResult, Error> => "session.host.getCallbackFileSinks";

        /// Waits until this canonical session generation starts disposal or this original host attachment closes. The original host uses this subscription to release its SDK handles and callback channels.
        experimental(rpc) pub(crate) async fn watch_close(&self) -> Result<(), Error> => "session.host.watchClose", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcIndex<'a> {
    rpc_methods! { call_session(session);
        /// Requests an index of the session's repository, as an explicit user request. For the remote index, asks the forge that hosts the repository to index it for code search: checks the index status first and requests nothing when the repository is already indexed or being indexed. Independent of automatic remote indexing, which only a code search miss triggers.
        params "Which of the session's repository indexes to request."
        returns "Result of asking for the session's repository to be indexed. Describes the\nrepository as a whole."
        experimental(rpc) pub async fn request(&self, params: SessionIndexRequestParams) -> Result<IndexRequestResult, Error> => "session.index.request";

    }
}

impl<'a> SessionRpcInstructions<'a> {
    rpc_methods! { call_session(session);
        /// Gets instruction sources loaded for the session.
        returns "Instruction sources loaded for the session, in merge order."
        experimental(rpc) pub async fn get_sources(&self) -> Result<InstructionsGetSourcesResult, Error> => "session.instructions.getSources";

        /// For local sessions, invalidates instruction discovery and the model-facing prompt, then returns freshly discovered sources. The updated prompt takes effect on the next turn. Remote sessions must reload on their agent host instead.
        returns "Instruction sources loaded for the session, in merge order."
        experimental(rpc) pub async fn reload(&self) -> Result<InstructionsGetSourcesResult, Error> => "session.instructions.reload";

    }
}

impl<'a> SessionRpcLimitPrediction<'a> {
    rpc_methods! { call_session(session);
        /// Predicts an AI-credit session limit for the session's resolved model. Returns an unavailable result instead of falling back when the current model is unresolved auto.
        returns "Prediction result. Available results include prediction details; unavailable results include an explicit reason."
        experimental(rpc) pub async fn predict(&self) -> Result<SessionLimitPredictionResult, Error> => "session.limitPrediction.predict";

        /// Predicts an AI-credit session limit for the session's resolved model. Returns an unavailable result instead of falling back when the current model is unresolved auto.
        params "Parameters for predicting an AI-credit session limit. Omitting `modelId` uses the session's currently selected model."
        returns "Prediction result. Available results include prediction details; unavailable results include an explicit reason."
        experimental(rpc) pub async fn predict_with_params(&self, params: SessionLimitPredictionRequest) -> Result<SessionLimitPredictionResult, Error> => "session.limitPrediction.predict";

    }
}

impl<'a> SessionRpcLsp<'a> {
    rpc_methods! { call_session(session);
        /// Loads the merged LSP configuration set for the session's working directory.
        params "Parameters for (re)loading the merged LSP configuration set."
        experimental(rpc) pub async fn initialize(&self, params: LspInitializeRequest) -> Result<(), Error> => "session.lsp.initialize", discard serde::de::IgnoredAny;

        /// Reads language-server configuration and diagnostics using the session's settings and active plugins. Explicit force reloads the files from disk.
        params "Parameters for (re)loading the merged LSP configuration set."
        returns "Runtime-owned configuration inventory and configuration diagnostics."
        experimental(rpc) pub async fn list(&self, params: LspInitializeRequest) -> Result<LspConfigurationSnapshot, Error> => "session.lsp.list";

        /// Initializes and retains configured language servers under the session's effective LSP sandbox policy. The runtime owns client leases, callbacks, and process lifetime.
        params "Parameters for (re)loading the merged LSP configuration set."
        returns "The servers retained by the session after warmup."
        experimental(rpc) pub async fn start(&self, params: LspInitializeRequest) -> Result<LspWarmupResult, Error> => "session.lsp.start";

        /// Stops the session's language-server clients without changing another session or the process-wide inventory.
        experimental(rpc) pub async fn stop(&self) -> Result<(), Error> => "session.lsp.stop", discard serde::de::IgnoredAny;

        /// Probes one configured language-server process under the session's effective LSP sandbox policy, then terminates the probe process.
        params "A server selected for a startup probe."
        returns "Result of a language-server startup probe."
        experimental(rpc) pub async fn diagnose(&self, params: SessionLspDiagnoseParams) -> Result<LspProbeResult, Error> => "session.lsp.diagnose";

        /// Persists a user-level language-server enable override in the session's configuration home. Reload configuration to apply it.
        params "A persistent user-level server toggle."
        experimental(rpc) pub async fn set(&self, params: SessionLspSetParams) -> Result<(), Error> => "session.lsp.set", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcManagedSettings<'a> {
    rpc_methods! { call_session(session);
        /// Reads the current retained managed-settings event payload without waiting for application or publication. Returns null when no snapshot exists. It does not fetch policy or alter startup ordering.
        returns "Current retained policy event payload, or null before policy resolution."
        experimental(rpc) pub async fn get_current_snapshot(&self) -> Result<ManagedSettingsCurrentSnapshotResult, Error> => "session.managedSettings.getCurrentSnapshot";

        /// Re-emits the current retained managed-settings snapshot as an ephemeral `session.managed_settings_resolved` event. Does nothing when no snapshot exists. It does not fetch policy or wait for application.
        experimental(rpc) pub(crate) async fn emit_resolved_snapshot(&self) -> Result<(), Error> => "session.managedSettings.emitResolvedSnapshot", discard serde::de::IgnoredAny;

        /// Waits for the session's existing policy ingest and tracked applications. Preserves enforcement failures, detached event delivery, and resource replacement checks without starting a new fetch.
        experimental(rpc) pub async fn await_applied(&self) -> Result<(), Error> => "session.managedSettings.awaitApplied", discard serde::de::IgnoredAny;

        /// Waits only for the existing policy commit, not enforcement or MCP startup. This barrier permits extension admission without a policy enforcement cycle. Preserves errors and generation checks without starting a new fetch.
        experimental(rpc) pub async fn await_published(&self) -> Result<(), Error> => "session.managedSettings.awaitPublished", discard serde::de::IgnoredAny;

        /// Waits for the live session's in-flight managed-settings application, then returns the retained effective snapshot used by runtime enforcement and by `session.managed_settings_resolved`. It does not perform another account, device, or server resolution, and rejects when resolution has not produced a snapshot.
        returns "Effective enterprise managed settings and contributing channels. Session events report applied policy; sessionless resolve reports an account/device snapshot, and compose reports a non-applying preview of candidate documents. Device values take precedence over server values, then the policy helper, per ordinary key, while permissions compose restrictively. Session-local SDK-client policy is included only in session results. Marked experimental while the managed-settings surface stabilizes."
        experimental(rpc) pub async fn get(&self) -> Result<ManagedSettingsResolvedData, Error> => "session.managedSettings.get";

        /// Re-reads device policy and fetches fresh managed settings for a live session. Waits for tracked policy application, including MCP, and returns the same snapshot type as session.managedSettings.get. On failure, rejects rather than returning retained policy as fresh. Requires opting in to managed-settings fetching in the SDK's GitHub session options.
        returns "Effective enterprise managed settings and contributing channels. Session events report applied policy; sessionless resolve reports an account/device snapshot, and compose reports a non-applying preview of candidate documents. Device values take precedence over server values, then the policy helper, per ordinary key, while permissions compose restrictively. Session-local SDK-client policy is included only in session results. Marked experimental while the managed-settings surface stabilizes."
        experimental(rpc) pub async fn refresh(&self) -> Result<ManagedSettingsResolvedData, Error> => "session.managedSettings.refresh";

        /// Runs a fresh Policy Helper evaluation for the live session's current account, registration, working directory, repository and client context, bypassing only a completed cached helper result for that exact context while coalescing an equivalent execution already in flight. The previous failure and safeguards remain active until fresh success is applied. Returns the same retained snapshot as session.managedSettings.get after the recheck settles.
        returns "Effective enterprise managed settings and contributing channels. Session events report applied policy; sessionless resolve reports an account/device snapshot, and compose reports a non-applying preview of candidate documents. Device values take precedence over server values, then the policy helper, per ordinary key, while permissions compose restrictively. Session-local SDK-client policy is included only in session results. Marked experimental while the managed-settings surface stabilizes."
        experimental(rpc) pub async fn recheck_policy_helper(&self) -> Result<ManagedSettingsResolvedData, Error> => "session.managedSettings.recheckPolicyHelper";

    }
}

impl<'a> SessionRpcManagement<'a> {
    rpc_methods! { call_session(session);
        /// Updates opt-in session management policy live. Enabling the master enables all tools before applying individual overrides. Opt-in is scoped to the session's configuration directory.
        params "Updates the session's live policy without changing persistent host settings."
        returns "Opt-in policy for local session management."
        experimental(rpc) pub async fn configure(&self, params: SessionManagementConfigureRequest) -> Result<SessionManagementPolicy, Error> => "session.management.configure";

        /// Lists other live, opted-in sessions in the same configuration directory. Requires the list tool to be enabled.
        params "Lists opted-in local peers. The caller is omitted."
        returns "Eligible live peers reported by their owning runtimes."
        experimental(rpc) pub async fn list(&self, params: SessionManagementListRequest) -> Result<SessionManagementListResult, Error> => "session.management.list";

        /// Injects peer text into an opted-in session. Wakes an idle agent and safely queues delivery to a busy agent. Acceptance does not imply an answer or completed task.
        params "Sends peer text, never human approval, to another opted-in session."
        returns "Acceptance is not a completed turn or a reply."
        experimental(rpc) pub async fn message(&self, params: SessionManagementMessageRequest) -> Result<SessionManagementMessageResult, Error> => "session.management.message";

        /// Asks the owning host to create and supervise a separate session, preserving permissions and model restrictions. Omitted model, reasoning effort, context tier and cwd inherit the caller's current values; explicit overrides use normal model validation and workspace trust. Records durable creation lineage before delivering the initial task as peer text. Returns the new session ID, not task completion. Requires the create tool and a host creation handler.
        params "Requests a separate session. Omitted launch options inherit the caller's current configuration."
        returns "Identifies a session owned and supervised by the creating host."
        experimental(rpc) pub async fn create(&self, params: SessionManagementCreateRequest) -> Result<SessionManagementCreateResult, Error> => "session.management.create";

        /// Closes a live opted-in session created by the caller or one of its descendants, preserving saved history and leaving descendants open. Requires the close capability to be enabled. Self, ancestors, siblings and unrelated sessions cannot be closed.
        params "Closes one live opted-in descendant without deleting its saved history or closing its children."
        returns "Completion of the existing non-deleting close lifecycle."
        experimental(rpc) pub async fn close(&self, params: SessionManagementCloseRequest) -> Result<SessionManagementCloseResult, Error> => "session.management.close";

    }
}

rpc_children! { SessionRpcMcp<'a>, session: dyn SessionRpcTarget;
    pub fn apps(&self) -> SessionRpcMcpApps<'a> = "session.mcp.apps.*";
    pub(crate) fn external_client(&self) -> SessionRpcMcpExternalClient<'a> = "session.mcp.externalClient.*";
    pub fn headers(&self) -> SessionRpcMcpHeaders<'a> = "session.mcp.headers.*";
    pub fn ide(&self) -> SessionRpcMcpIde<'a> = "session.mcp.ide.*";
    pub fn oauth(&self) -> SessionRpcMcpOauth<'a> = "session.mcp.oauth.*";
    pub fn prompts(&self) -> SessionRpcMcpPrompts<'a> = "session.mcp.prompts.*";
    pub fn resources(&self) -> SessionRpcMcpResources<'a> = "session.mcp.resources.*";
}

impl<'a> SessionRpcMcp<'a> {
    rpc_methods! { call_session(session);
        /// Calls a session MCP tool with the existing server admission and tool permission checks. IDE calls require local host authority, including programmatic tools not exposed to the model. Returns null only when the IDE is disconnected. IDE open_diff waits for user action; other IDE calls use a 60-second timeout.
        params "Invokes a tool on a session MCP server through the server's permission policy."
        returns "A standard MCP tool result, or null when the IDE is disconnected."
        experimental(rpc) pub async fn call_tool(&self, params: SessionMcpCallToolParams) -> Result<McpCallToolResult, Error> => "session.mcp.callTool";

        /// Records the IDE the host is connected to, so the agent's system prompt can name it and its workspace folder. Null or an omitted `ide` clears the recorded value, which is how a host reports that it is disconnected; there is no separate clear method. Both `ideName` and `workspaceFolder` are required together, because half a state cannot be attributed to a project.
        params "Records which IDE the host is connected to, or clears it."
        experimental(rpc) pub(crate) async fn set_connected_ide_info(&self, params: SessionMcpSetConnectedIdeInfoParams) -> Result<(), Error> => "session.mcp.setConnectedIdeInfo", discard serde::de::IgnoredAny;

        /// Lists materialized MCP servers and their connection status. Cache misses may start and wait for MCP servers.
        returns "MCP servers configured for the session, with their connection status and host-level state."
        experimental(rpc) pub async fn list(&self) -> Result<McpServerList, Error> => "session.mcp.list";

        /// Lists effective MCP configuration without starting, restarting, authenticating, or waiting for servers. An optional live observation is from an already materialized matching server; this is not a readiness guarantee.
        returns "Effective MCP configuration with optional live observations from matching already materialized servers."
        experimental(rpc) pub async fn list_configured(&self) -> Result<McpConfiguredServerList, Error> => "session.mcp.listConfigured";

        /// Lists the tools exposed by a connected MCP server on this session's host. This performs a live `tools/list` request. Tool UI metadata is returned independently of whether MCP Apps rendering is enabled for the session.
        params "Server name whose tool list should be returned."
        returns "Tools exposed by the connected MCP server. Throws when the server is not connected."
        experimental(rpc) pub async fn list_tools(&self, params: McpListToolsRequest) -> Result<McpListToolsResult, Error> => "session.mcp.listTools";

        /// Enables an MCP server for the session.
        params "Name of the MCP server to enable for the session."
        experimental(rpc) pub async fn enable(&self, params: McpEnableRequest) -> Result<(), Error> => "session.mcp.enable", discard serde::de::IgnoredAny;

        /// Disables an MCP server for the session.
        params "Name of the MCP server to disable for the session."
        experimental(rpc) pub async fn disable(&self, params: McpDisableRequest) -> Result<(), Error> => "session.mcp.disable", discard serde::de::IgnoredAny;

        /// Releases a session-only MCP disable after the host saves that choice in its settings. The live server stays disabled. Later reloads use the saved settings instead of the released override.
        params "An MCP server whose saved disable replaces its session-only override."
        experimental(rpc) pub(crate) async fn release_session_disable(&self, params: McpReleaseSessionDisableRequest) -> Result<(), Error> => "session.mcp.releaseSessionDisable", discard serde::de::IgnoredAny;

        /// Reloads MCP server connections for the session.
        experimental(rpc) pub async fn reload(&self) -> Result<(), Error> => "session.mcp.reload", discard serde::de::IgnoredAny;

        /// Releases any turns waiting on an in-flight MCP load without cancelling the load, letting the agent proceed while MCP servers finish connecting in the background. No-op when no MCP load is in flight or waiting turns were already released.
        returns "Result of moving in-flight MCP loading to the background."
        experimental(rpc) pub async fn move_loading_to_background(&self) -> Result<MoveMcpLoadingToBackgroundResult, Error> => "session.mcp.moveLoadingToBackground";

        /// Reloads MCP server connections for the session with an explicit host-provided configuration.
        params "Opaque MCP reload configuration."
        returns "MCP server startup filtering result."
        experimental(rpc) pub(crate) async fn reload_with_config(&self, params: McpReloadWithConfigRequest) -> Result<McpStartServersResult, Error> => "session.mcp.reloadWithConfig";

        /// Reads the original host's MCP server map, GitHub MCP preferences, load state, and reload revision without starting servers or publishing events.
        params "Selects whether the MCP configuration state read waits for an in-flight reload."
        returns "The session's host-provided MCP configuration and its reload revision."
        experimental(rpc) pub(crate) async fn get_config_state(&self, params: McpGetConfigStateRequest) -> Result<McpConfigState, Error> => "session.mcp.getConfigState";

        /// Runs an MCP sampling inference on behalf of an MCP server.
        params "Identifiers and raw MCP CreateMessageRequest params used to run a sampling inference."
        returns "Outcome of an MCP sampling execution: success result, failure error, or cancellation."
        experimental(rpc) pub async fn execute_sampling(&self, params: McpExecuteSamplingParams) -> Result<McpSamplingExecutionResult, Error> => "session.mcp.executeSampling";

        /// Cancels an in-flight MCP sampling execution by request ID.
        params "The requestId previously passed to executeSampling that should be cancelled."
        returns "Indicates whether an in-flight sampling execution with the given requestId was found and cancelled."
        experimental(rpc) pub async fn cancel_sampling_execution(&self, params: McpCancelSamplingExecutionParams) -> Result<McpCancelSamplingExecutionResult, Error> => "session.mcp.cancelSamplingExecution";

        /// Sets how environment-variable values supplied to MCP servers are resolved (direct or indirect).
        params "Mode controlling how MCP server env values are resolved (`direct` or `indirect`)."
        returns "Env-value mode recorded on the session after the update."
        experimental(rpc) pub async fn set_env_value_mode(&self, params: McpSetEnvValueModeParams) -> Result<McpSetEnvValueModeResult, Error> => "session.mcp.setEnvValueMode";

        /// Removes the auto-managed `github` MCP server when present.
        returns "Indicates whether the auto-managed `github` MCP server was removed (false when nothing to remove)."
        experimental(rpc) pub async fn remove_git_hub(&self) -> Result<McpRemoveGitHubResult, Error> => "session.mcp.removeGitHub";

        /// Configures the built-in GitHub MCP server for the session's current auth context.
        params "Credential-free authentication identity used to configure GitHub MCP."
        returns "Result of configuring GitHub MCP."
        experimental(rpc) pub(crate) async fn configure_git_hub(&self, params: McpConfigureGitHubRequest) -> Result<McpConfigureGitHubResult, Error> => "session.mcp.configureGitHub";

        /// Starts an individual MCP server on the live session. Omit `config` for a config-free start-by-name of an already-configured server (reuses the server's already-registered configuration); supply `config` to start from a caller-supplied configuration. Session-scoped and ephemeral: the server is added to this session's running set only and is reaped when the session ends. Does NOT modify persistent user configuration (`mcp.config.*`), so it does not affect future sessions. The server surfaces through `session.mcp.list` and the `session.mcp_servers_loaded` / `session.mcp_server_status_changed` events like any other server. A local configuration connects the existing IDE endpoint under serverName `ide`. Runtime host admission controls the CLI policy exemption; request fields cannot grant it.
        params "Server name and optional configuration for an individual MCP server start. Omit `config` for a config-free start-by-name of an already-configured server."
        experimental(rpc) pub async fn start_server(&self, params: McpStartServerRequest) -> Result<(), Error> => "session.mcp.startServer", discard serde::de::IgnoredAny;

        /// Restarts an individual MCP server on the live session (stops then starts). Omit `config` for a config-free restart-by-name of an already-configured server; supply `config` to restart with a replacement configuration. Session-scoped and ephemeral: does NOT modify persistent user configuration (`mcp.config.*`).
        params "Server name and optional replacement configuration for an individual MCP server restart. Omit `config` for a config-free restart-by-name of an already-configured server."
        experimental(rpc) pub async fn restart_server(&self, params: McpRestartServerRequest) -> Result<(), Error> => "session.mcp.restartServer", discard serde::de::IgnoredAny;

        /// Stops one MCP server on the session's host. Omit transport for a generic stop by name. Set transport to local-http with serverName ide for endpoint-only cleanup. This cancels pending IDE initialization and removes the local IDE session, retained tools, identity, and selection. It preserves any ordinary server named ide.
        params "Server name and optional transport selector for an individual MCP server stop. Omit transport to stop the server by name."
        experimental(rpc) pub async fn stop_server(&self, params: McpStopServerRequest) -> Result<(), Error> => "session.mcp.stopServer", discard serde::de::IgnoredAny;

        /// Stops the session's MCP servers owned by one plugin. Only the original embedding host may perform this control.
        params "Plugin identity for a scoped MCP server stop."
        returns "Acknowledges completion of the scoped plugin MCP server stop."
        experimental(rpc) pub(crate) async fn stop_plugin_servers(&self, params: SessionMcpStopPluginServersParams) -> Result<McpStopPluginServersResult, Error> => "session.mcp.stopPluginServers";

        /// Registers a pre-connected external MCP client (e.g. IDE) on the session's host. The caller retains lifecycle ownership of the client and transport. Marked internal because the `client` and `transport` arguments are in-process MCP SDK instances that cannot be serialized across the JSON-RPC boundary; once the CLI moves on top of the SDK, external clients will be expressed as transport configs the runtime can construct itself.
        params "Registration parameters for an external MCP client."
        experimental(rpc) pub(crate) async fn register_external_client(&self, params: McpRegisterExternalClientRequest) -> Result<(), Error> => "session.mcp.registerExternalClient", discard serde::de::IgnoredAny;

        /// Unregisters a previously registered external MCP client by server name. Marked internal as the paired companion of `registerExternalClient`: only in-process callers that registered a client this way can meaningfully unregister it. Disappears alongside `registerExternalClient`: once external clients are described to the runtime as config rather than handed in as instances, lifecycle (including deregistration) is owned entirely by the runtime.
        params "Server name identifying the external client to remove."
        experimental(rpc) pub(crate) async fn unregister_external_client(&self, params: McpUnregisterExternalClientRequest) -> Result<(), Error> => "session.mcp.unregisterExternalClient", discard serde::de::IgnoredAny;

        /// Checks whether a named MCP server is currently running on the session's host.
        params "Server name to check running status for."
        returns "Whether the named MCP server is running."
        experimental(rpc) pub async fn is_server_running(&self, params: McpIsServerRunningRequest) -> Result<McpIsServerRunningResult, Error> => "session.mcp.isServerRunning";

        /// Reports how many context tokens each MCP server's tool definitions cost, per server and per tool, for the session's current tool set. Costs are counted with the session's selected model, or with the runtime's default context model when no model has been selected.
        returns "Per-server MCP tool definition token costs."
        experimental(rpc) pub async fn get_tool_token_breakdown(&self) -> Result<McpToolTokenBreakdownResult, Error> => "session.mcp.getToolTokenBreakdown";

        /// Inspects source configuration without starting servers or resolving credentials. Workspace trust comes from the bound session and only a matching activation snapshot can attest the requested directory.
        params "Inspects MCP source configuration without starting servers. The bound session owns workspace trust."
        returns "The composed MCP configuration and all omitted-source diagnostics."
        experimental(rpc) pub(crate) async fn inspect_configuration(&self, params: SessionMcpInspectConfigurationRequest) -> Result<McpConfigMergeSourcesResult, Error> => "session.mcp.inspectConfiguration";

        /// Reads whether the session's current account policy permits third-party MCP servers without starting servers.
        returns "Whether the session permits third-party MCP servers."
        experimental(rpc) pub async fn get_third_party_policy(&self) -> Result<SessionMcpGetThirdPartyPolicyResult, Error> => "session.mcp.getThirdPartyPolicy";

    }
}

impl<'a> SessionRpcMcpApps<'a> {
    rpc_methods! { call_session(session);
        /// Fetch an MCP resource (typically a `ui://` MCP App bundle, per SEP-1865) from a connected server. Requires the `mcp-apps` session capability.
        params "MCP server and resource URI to fetch."
        returns "Resource contents returned by the MCP server."
        experimental(rpc) pub async fn read_resource(&self, params: McpAppsReadResourceRequest) -> Result<McpAppsReadResourceResult, Error> => "session.mcp.apps.readResource";

        /// List tools that an MCP App view is allowed to call (SEP-1865 visibility filter). Returns tools whose `_meta.ui.visibility` is unset (default `["model","app"]`) or includes `"app"`.
        params "MCP server to list app-callable tools for."
        returns "App-callable tools from the named MCP server."
        experimental(rpc) pub async fn list_tools(&self, params: McpAppsListToolsRequest) -> Result<McpAppsListToolsResult, Error> => "session.mcp.apps.listTools";

        /// Call an MCP tool from an MCP App view (SEP-1865). Enforces the visibility check that prevents an app iframe from invoking model-only tools. Returns the standard MCP `CallToolResult`.
        params "MCP server, tool name, and arguments to invoke from an MCP App view."
        returns "Standard MCP CallToolResult"
        experimental(rpc) pub async fn call_tool(&self, params: McpAppsCallToolRequest) -> Result<SessionMcpAppsCallToolResult, Error> => "session.mcp.apps.callTool";

        /// Replace the host context returned to MCP App guests on `ui/initialize`. Hosts use this to advertise theme, locale, or other metadata to the guest UI.
        params "Host context to advertise to MCP App guests."
        experimental(rpc) pub async fn set_host_context(&self, params: McpAppsSetHostContextRequest) -> Result<(), Error> => "session.mcp.apps.setHostContext", discard serde::de::IgnoredAny;

        /// Read the current host context advertised to MCP App guests.
        returns "Current host context advertised to MCP App guests."
        experimental(rpc) pub async fn get_host_context(&self) -> Result<McpAppsHostContext, Error> => "session.mcp.apps.getHostContext";

        /// Diagnose MCP Apps wiring for a specific MCP server. Reports the session capability, feature-flag state, advertised extension, and how many tools have `_meta.ui` populated.
        params "MCP server to diagnose MCP Apps wiring for."
        returns "Diagnostic snapshot of MCP Apps wiring for the named server."
        experimental(rpc) pub async fn diagnose(&self, params: McpAppsDiagnoseRequest) -> Result<McpAppsDiagnoseResult, Error> => "session.mcp.apps.diagnose";

    }
}

impl<'a> SessionRpcMcpExternalClient<'a> {
    rpc_methods! { call_session(session);
        /// Private trusted CLI transport for a caller-owned live MCP client. Exchanges serializable advertisements, correlated tool and protocol callbacks, progress, reverse requests, cancellation, and catalog notifications. The caller retains the client and transport.
        params "Object envelope for one trusted live-client transport operation."
        returns "Operation-specific reply or a complete live-client callback frame."
        experimental(rpc) pub(crate) async fn exchange(&self, params: SessionMcpExternalClientExchangeParams) -> Result<McpExternalClientResult, Error> => "session.mcp.externalClient.exchange";

    }
}

impl<'a> SessionRpcMcpHeaders<'a> {
    rpc_methods! { call_session(session);
        /// Responds to a pending MCP dynamic headers refresh request. Hosts that subscribe to `mcp.headers_refresh_required` use this to provide short-lived per-server headers or to indicate that no dynamic headers are available for this refresh.
        params "MCP headers refresh request id and the host response."
        returns "Indicates whether the pending MCP headers refresh response was accepted."
        experimental(rpc) pub async fn handle_pending_headers_refresh_request(&self, params: McpHeadersHandlePendingHeadersRefreshRequestRequest) -> Result<McpHeadersHandlePendingHeadersRefreshRequestResult, Error> => "session.mcp.headers.handlePendingHeadersRefreshRequest";

    }
}

impl<'a> SessionRpcMcpIde<'a> {
    rpc_methods! { call_session(session);
        /// Returns the session-owned live IDE state, retained identity, and latest observed selection. It does not scan for IDEs or start a connection.
        returns "Live IDE state. This state never restores a connection from session history."
        experimental(rpc) pub async fn state(&self) -> Result<IdeConnectionState, Error> => "session.mcp.ide.state";

    }
}

impl<'a> SessionRpcMcpOauth<'a> {
    rpc_methods! { call_session(session);
        /// Resolves a pending MCP OAuth request with a host-provided token, cancellation, or a noninteractive runtime refresh handoff when the request advertises runtimeRefreshSupported. Acceptance resolves the host response, not credential installation, reconnect, or the original tool invocation.
        params "Pending MCP OAuth request ID and host token, cancellation, or advertised runtime refresh response."
        returns "Indicates whether the pending MCP OAuth response was accepted."
        experimental(rpc) pub async fn handle_pending_request(&self, params: McpOauthHandlePendingRequest) -> Result<McpOauthHandlePendingResult, Error> => "session.mcp.oauth.handlePendingRequest";

        /// Notifies the session that MCP OAuth authentication succeeded and updated credentials were persisted, so cached tool definitions can be refreshed.
        params "Identifies the MCP server whose persisted OAuth credentials were updated."
        experimental(rpc) pub async fn authentication_state_changed(&self, params: McpOauthAuthenticationStateChangedRequest) -> Result<(), Error> => "session.mcp.oauth.authenticationStateChanged", discard serde::de::IgnoredAny;

        /// Prepares an inert, expiring owned OAuth login bound to the original session requester and exact installation. Does not activate, connect, read credentials or open a browser.
        params "Effect-free preparation bound to the existing local session, requester and installation, with frozen options."
        returns "An inert runtime-issued login handle. Preparation alone performs no activation or OAuth work."
        experimental(rpc) pub async fn prepare_login(&self, params: SessionMcpOauthPrepareLoginParams) -> Result<McpOauthPrepareLoginResult, Error> => "session.mcp.oauth.prepareLogin";

        /// Reserves a host-driven OAuth flow identity before authentication or cancellation.
        params "Correlation identity reserved before an effectful authentication request."
        experimental(rpc) pub(crate) async fn prepare_flow(&self, params: SessionMcpOauthPrepareFlowParams) -> Result<(), Error> => "session.mcp.oauth.prepareFlow", discard serde::de::IgnoredAny;

        /// Cancels an exact host-driven OAuth flow on its original session requester.
        params "Correlation identity reserved before an effectful authentication request."
        experimental(rpc) pub(crate) async fn cancel_flow(&self, params: SessionMcpOauthCancelFlowParams) -> Result<(), Error> => "session.mcp.oauth.cancelFlow", discard serde::de::IgnoredAny;

        /// Authenticates an arbitrary MCP URL through the original session credential owner, with correlated host progress and authorization callbacks.
        params "Full host-driven authentication for an arbitrary, possibly unsaved, MCP URL."
        returns "Token projection for the existing host-delegated provider."
        experimental(rpc) pub(crate) async fn authenticate(&self, params: SessionMcpOauthAuthenticateParams) -> Result<McpOauthAuthenticateResult, Error> => "session.mcp.oauth.authenticate";

        /// Checks whether the selected MCP credential owner has a valid access token.
        params "A narrow token-validity query against the chosen credential owner."
        returns "Whether the credential operation succeeded."
        experimental(rpc) pub(crate) async fn has_valid_tokens(&self, params: SessionMcpOauthHasValidTokensParams) -> Result<SessionMcpOauthHasValidTokensResult, Error> => "session.mcp.oauth.hasValidTokens";

        /// Attempts silent MCP token refresh without opening a browser.
        params "A narrow token-validity query against the chosen credential owner."
        returns "Whether the credential operation succeeded."
        experimental(rpc) pub(crate) async fn try_refresh_tokens(&self, params: SessionMcpOauthTryRefreshTokensParams) -> Result<SessionMcpOauthTryRefreshTokensResult, Error> => "session.mcp.oauth.tryRefreshTokens";

        /// Stores a confidential MCP client's static secret in its selected credential owner.
        params "Persist a confidential client's static secret without exposing token-store CRUD."
        experimental(rpc) pub(crate) async fn save_static_client_secret(&self, params: SessionMcpOauthSaveStaticClientSecretParams) -> Result<(), Error> => "session.mcp.oauth.saveStaticClientSecret", discard serde::de::IgnoredAny;

        /// Releases an explicit host-owned MCP OAuth store on its original session requester.
        params "Dispose an explicit host store without altering the session authorizer's owner."
        experimental(rpc) pub(crate) async fn dispose_store(&self, params: SessionMcpOauthDisposeStoreParams) -> Result<(), Error> => "session.mcp.oauth.disposeStore", discard serde::de::IgnoredAny;

        /// Completes a tokenless initialize handshake for an unsaved remote MCP URL, preserving session egress and the refusing authentication challenge.
        params "Tokenless initialize handshake for a possibly unsaved remote MCP server."
        returns "Outcome of the tokenless handshake, with the original challenge when available."
        experimental(rpc) pub(crate) async fn test_connection(&self, params: SessionMcpOauthTestConnectionParams) -> Result<McpOauthTestConnectionResult, Error> => "session.mcp.oauth.testConnection";

        /// Derives an MCP credential key through the selected session account and store owner.
        params "Derive a credential key through the selected account and store owner."
        returns "The selected owner's OAuth credential key."
        experimental(rpc) pub(crate) async fn store_key(&self, params: SessionMcpOauthStoreKeyParams) -> Result<SessionMcpOauthStoreKeyResult, Error> => "session.mcp.oauth.storeKey";

        /// Starts OAuth authentication for a remote MCP server. Owned servers require the original one-use prepareLogin handle and exact installation ID; manual servers retain the existing direct login behaviour.
        params "Remote MCP server name and optional overrides controlling reauthentication, OAuth client display name, callback handling, and static OAuth client selection."
        returns "OAuth authorization URL the caller should open, or empty when cached tokens already authenticated the server."
        experimental(rpc) pub async fn login(&self, params: McpOauthLoginRequest) -> Result<McpOauthLoginResult, Error> => "session.mcp.oauth.login";

        /// Completes a runtime-managed MCP OAuth login after the authorization server redirects to a host-managed callback URL.
        params "Host-delivered callback for a runtime-managed MCP OAuth login."
        experimental(rpc) pub async fn complete(&self, params: McpOauthCompleteRequest) -> Result<(), Error> => "session.mcp.oauth.complete", discard serde::de::IgnoredAny;

        /// Passively probes a configured remote MCP server to classify whether OAuth is required or a cached/override token is accepted. Does not start OAuth, emit pending OAuth requests, or mutate MCP connection state.
        params "Remote MCP server name for a passive OAuth status probe."
        returns "Passive MCP OAuth probe result. `authenticated` means the server accepted the probe request while an OAuth-origin access token was attached; it does not prove the server required or independently validated that token. The probe does not make a second unauthenticated request. Failed is an expected probe-domain outcome; JSON-RPC errors are reserved for API-call failures."
        experimental(rpc) pub async fn probe(&self, params: McpOauthProbeRequest) -> Result<McpOauthProbeResult, Error> => "session.mcp.oauth.probe";

        /// Cancels the exact owned OAuth login issued to this original session requester, without clearing shared credentials.
        params "Targets only the original prepared/applying owned login on this exact session requester."
        returns "Honest terminal cancellation result; persistence or recovery failures remain RPC errors."
        experimental(rpc) pub async fn cancel_login(&self, params: SessionMcpOauthCancelLoginParams) -> Result<McpOauthCancelLoginResult, Error> => "session.mcp.oauth.cancelLogin";

        /// Responds to a pending MCP OAuth authorization request by its request id.
        params "Pending MCP OAuth request id to respond to."
        returns "Indicates whether the pending MCP OAuth response was accepted."
        experimental(rpc) pub async fn respond(&self, params: McpOauthRespondRequest) -> Result<McpOauthRespondResult, Error> => "session.mcp.oauth.respond";

    }
}

impl<'a> SessionRpcMcpPrompts<'a> {
    rpc_methods! { call_session(session);
        /// Enumerate one page of prompts a connected MCP server exposes (proxies MCP `prompts/list`). Pass `cursor` to continue from a prior result's `nextCursor`.
        params "MCP server whose prompts to enumerate."
        returns "One page of prompts advertised by the named MCP server."
        experimental(rpc) pub async fn list(&self, params: McpPromptsListRequest) -> Result<McpPromptsListResult, Error> => "session.mcp.prompts.list";

        /// Get a prompt's messages from a connected MCP server (proxies MCP `prompts/get`). Content is preserved as opaque JSON. Does not send messages to the model, execute tools, or fetch referenced resources.
        params "MCP server, prompt name, and optional string-valued arguments."
        returns "Prompt messages returned by the MCP server without sending them to the model."
        experimental(rpc) pub async fn get(&self, params: McpPromptsGetRequest) -> Result<McpPromptsGetResult, Error> => "session.mcp.prompts.get";

    }
}

impl<'a> SessionRpcMcpResources<'a> {
    rpc_methods! { call_session(session);
        /// Fetch an MCP resource from a connected server by URI (proxies MCP `resources/read`).
        params "MCP server and resource URI to fetch."
        returns "Resource contents returned by the MCP server."
        experimental(rpc) pub async fn read(&self, params: McpResourcesReadRequest) -> Result<McpResourcesReadResult, Error> => "session.mcp.resources.read";

        /// Enumerate one page of resources a connected MCP server exposes (proxies MCP `resources/list`). Pass `cursor` to continue from a prior result's `nextCursor`.
        params "MCP server whose resources to enumerate."
        returns "One page of resources advertised by the named MCP server."
        experimental(rpc) pub async fn list(&self, params: McpResourcesListRequest) -> Result<McpResourcesListResult, Error> => "session.mcp.resources.list";

        /// Enumerate one page of resource templates a connected MCP server exposes (proxies MCP `resources/templates/list`). Pass `cursor` to continue from a prior result's `nextCursor`.
        params "MCP server whose resource templates to enumerate."
        returns "One page of resource templates advertised by the named MCP server."
        experimental(rpc) pub async fn list_templates(&self, params: McpResourcesListTemplatesRequest) -> Result<McpResourcesListTemplatesResult, Error> => "session.mcp.resources.listTemplates";

    }
}

impl<'a> SessionRpcMcpSource<'a> {
    rpc_methods! { call_session(session);
        /// Manages the original trusted CLI host's live IDE client on the canonical session graph. Requires the private host capability and original session ownership; remote peers cannot confer first-party trust.
        params "Original-host request for a session-owned IDE bridge."
        returns "Result of an original-host IDE operation."
        experimental(rpc) pub(crate) async fn ide_client(&self, params: SessionMcpSourceIdeClientParams) -> Result<McpIdeClientResult, Error> => "session.mcpSource.ideClient";

    }
}

impl<'a> SessionRpcMemory<'a> {
    rpc_methods! { call_session(session);
        /// Imports one user-requested memory through the session's cloud memory service. Uses the session's credentials, repository, memory policy, permission checks, secret filtering, and telemetry. Returns conflicts and service failures without a local or host-store fallback.
        params "One memory to import through the session's cloud memory service."
        returns "Result from the session's cloud memory service, without a local fallback."
        experimental(rpc) pub async fn import_record(&self, params: SessionMemoryImportRecordParams) -> Result<MemoryImportRecordResult, Error> => "session.memory.importRecord";

    }
}

impl<'a> SessionRpcMetadata<'a> {
    rpc_methods! { call_session(session);
        /// Reads repository context only when the session host permits local Git operations.
        params "Working directory context options. Git access follows the original session host's authority."
        returns "Session host's working directory and optional repository context."
        experimental(rpc) pub async fn get_working_directory_context(&self, params: SessionMetadataGetWorkingDirectoryContextParams) -> Result<SessionMetadataGetWorkingDirectoryContextResult, Error> => "session.metadata.getWorkingDirectoryContext";

        /// Returns a snapshot of the session's identifying metadata, mode, agent, and remote info.
        returns "Point-in-time snapshot of slow-changing session identifier and state fields"
        experimental(rpc) pub async fn snapshot(&self) -> Result<SessionMetadataSnapshot, Error> => "session.metadata.snapshot";

        /// Returns a snapshot of the session's identifying metadata, mode, agent, and remote info.
        returns "Point-in-time snapshot of slow-changing session identifier and state fields"
        notes {
            ///
            /// Retains additional response fields without changing [`Self::snapshot`].
        }
        experimental(rpc) pub async fn snapshot_details(&self) -> Result<SessionMetadataSnapshotDetails, Error> => "session.metadata.snapshot";

        /// Returns the client-owned string metadata persisted with this local session. The metadata is not included in model context, events, telemetry, snapshots, or remote exports.
        returns "Client-owned, case-sensitive string metadata persisted with a local session. Clients should namespace keys by owner. Keys must be non-empty and at most 256 UTF-8 bytes; keys under `copilot/` and `github/` are reserved. Values may contain at most 16 KiB of UTF-8 data. A bag may contain at most 128 entries and its serialized sidecar may contain at most 64 KiB. The runtime stores but never interprets these values."
        experimental(rpc) pub async fn get_client_metadata(&self) -> Result<ClientMetadata, Error> => "session.metadata.getClientMetadata";

        /// Atomically patches the client-owned string metadata persisted with this local session and returns the committed bag.
        params "Atomic patch for client-owned session metadata. Operations apply in clear, remove, then set order. The resulting bag must satisfy the ClientMetadata entry and serialized-size limits. Local storage coordinates concurrent runtime processes; custom SessionFs providers must serialize writers that access the same session from multiple processes."
        returns "Client-owned, case-sensitive string metadata persisted with a local session. Clients should namespace keys by owner. Keys must be non-empty and at most 256 UTF-8 bytes; keys under `copilot/` and `github/` are reserved. Values may contain at most 16 KiB of UTF-8 data. A bag may contain at most 128 entries and its serialized sidecar may contain at most 64 KiB. The runtime stores but never interprets these values."
        experimental(rpc) pub async fn update_client_metadata(&self, params: MetadataUpdateClientMetadataRequest) -> Result<ClientMetadata, Error> => "session.metadata.updateClientMetadata";

        /// Reports whether the local session is currently processing user/agent messages.
        returns "Indicates whether the local session is currently processing a turn or background continuation."
        experimental(rpc) pub async fn is_processing(&self) -> Result<MetadataIsProcessingResult, Error> => "session.metadata.isProcessing";

        /// Reads identifying metadata from the live session without workspace I/O, execution-directory restoration, or event publication.
        returns "Identifying metadata held by the live session, read without workspace I/O or execution-directory restoration."
        experimental(rpc) pub(crate) async fn get_live_metadata(&self) -> Result<MetadataGetLiveMetadataResult, Error> => "session.metadata.getLiveMetadata";

        /// Returns a snapshot of activity flags for the session.
        returns "Current activity flags for the session."
        experimental(rpc) pub async fn activity(&self) -> Result<SessionActivity, Error> => "session.metadata.activity";

        /// Returns the token breakdown for the session's current context window for a given model.
        params "Model identifier and token limits used to compute the context-info breakdown."
        returns "Token breakdown for the session's current context window, or null if uninitialized."
        experimental(rpc) pub async fn context_info(&self, params: MetadataContextInfoRequest) -> Result<MetadataContextInfoResult, Error> => "session.metadata.contextInfo";

        /// Returns the experimental per-source attribution breakdown of the session's current context window as a flat list of entries (skills, subagents, MCP servers, built-in tools, plugin rollups, system/tool-definition costs, with nesting via parentId), plus the successful compaction count. The heaviest individual messages are available separately via `metadata.getContextHeaviestMessages`. Returns null until the session has initialized its system prompt and tool metadata.
        returns "Per-source attribution breakdown for the session's current context window, or null if uninitialized."
        experimental(rpc) pub async fn get_context_attribution(&self) -> Result<MetadataContextAttributionResult, Error> => "session.metadata.getContextAttribution";

        /// Returns the largest individual messages currently in the session's context window, most-expensive first. Companion to `metadata.getContextAttribution`. Returns an empty list until the session has initialized.
        params "Parameters for the heaviest-messages query."
        returns "The heaviest individual messages in the session's context window, most-expensive first."
        experimental(rpc) pub async fn get_context_heaviest_messages(&self, params: MetadataContextHeaviestMessagesRequest) -> Result<MetadataContextHeaviestMessagesResult, Error> => "session.metadata.getContextHeaviestMessages";

        /// Records a working-directory/git context change and emits a `session.context_changed` event. For a local session, a report whose `cwd` diverges from the session's current working directory is ignored (the call still succeeds but records nothing and emits no event): a local session's working directory is authoritative and is moved via `metadata.setWorkingDirectory` (or an SDK `session.resume` that supplies a `workingDirectory`), not by this method.
        params "Updated working-directory/git context to record on the session."
        returns "Notify the session that its working directory context has changed. Emits a `session.context_changed` event so consumers (telemetry, OTel tracker, ACP, the timeline UI) can react. Use this when the host has detected a cwd/branch/repo change outside the session's normal lifecycle (e.g., after a shell command in interactive mode). For a local session, a report whose `cwd` diverges from the session's current working directory is ignored (the call still succeeds but records nothing and emits no event); move a local session's working directory via `metadata.setWorkingDirectory` instead."
        experimental(rpc) pub async fn record_context_change(&self, params: MetadataRecordContextChangeRequest) -> Result<MetadataRecordContextChangeResult, Error> => "session.metadata.recordContextChange";

        /// Updates the session's working directory. For local sessions the target is validated first (an absolute path that exists on disk) and the permission primary directory is re-based; a rejected validation fails the call before any session state changes.
        params "Absolute path to set as the session's new working directory. For local sessions the path must be absolute and exist on disk: it is validated before any session state changes, and a failing validation rejects the call with nothing mutated, persisted, or emitted. Remote sessions record the path as-is."
        returns "Update the session's working directory. Used by the host when the user explicitly changes cwd (e.g., the `/cd` slash command). The host is responsible for any related side-effects (file index, etc.); it does NOT change the process working directory (a session's cwd is per-session, not process-global). For local sessions the runtime validates the target first (an absolute path that exists on disk) and re-bases the permission primary directory; a rejected validation fails the call before anything is mutated, persisted, or emitted. Location-scoped permission rules are then re-keyed to the new directory (best-effort). Remote sessions only record the path."
        experimental(rpc) pub async fn set_working_directory(&self, params: MetadataSetWorkingDirectoryRequest) -> Result<MetadataSetWorkingDirectoryResult, Error> => "session.metadata.setWorkingDirectory";

        /// Re-tokenizes the session's existing messages against a model and returns aggregate token totals.
        params "Model identifier to use when re-tokenizing the session's existing messages."
        returns "Re-tokenize the session's existing messages against `modelId` and return the token totals. Useful for hosts that want an initial estimate of context usage on session resume, before the next agent turn fires `session.usage_info` events. Returns zeros for an empty session."
        experimental(rpc) pub async fn recompute_context_tokens(&self, params: MetadataRecomputeContextTokensRequest) -> Result<MetadataRecomputeContextTokensResult, Error> => "session.metadata.recomputeContextTokens";

    }
}

impl<'a> SessionRpcMode<'a> {
    rpc_methods! { call_session(session);
        /// Gets the current agent interaction mode.
        returns "The session mode the agent is operating in"
        experimental(rpc) pub async fn get(&self) -> Result<SessionMode, Error> => "session.mode.get";

        /// Sets the current agent interaction mode.
        params "Agent interaction mode to apply to the session."
        returns "Outcome of a session mode change, including any model switch it triggered and follow-up the host must perform."
        experimental(rpc) pub async fn set(&self, params: ModeSetRequest) -> Result<ModeSetResult, Error> => "session.mode.set";

    }
}

rpc_children! { SessionRpcModel<'a>, session: dyn SessionRpcTarget;
    pub(crate) fn list_watch(&self) -> SessionRpcModelListWatch<'a> = "session.model.listWatch.*";
}

impl<'a> SessionRpcModel<'a> {
    rpc_methods! { call_session(session);
        /// Refines draft text with the original session's utility-model policy and renewable credentials. Does not send a conversation turn, run tools, or change history.
        params "Input for utility-model prompt refinement without a conversation turn."
        returns "Utility generation outcome under the session's model and credential policy."
        experimental(rpc) pub(crate) async fn refine_prompt(&self, params: SessionModelRefinePromptParams) -> Result<UtilityPromptResult, Error> => "session.model.refinePrompt";

        /// Generates a branch slug with the original session's model policy and renewable credentials, including its established derived-name fallback.
        params "Conversation and changes for a utility-model branch slug."
        returns "A generated or derived branch slug."
        experimental(rpc) pub(crate) async fn generate_branch_slug(&self, params: SessionModelGenerateBranchSlugParams) -> Result<ModelGenerateBranchSlugResult, Error> => "session.model.generateBranchSlug";

        /// Gets the session's authoritative model snapshot, including the committed Auto preference and any newer unclaimed Auto preference waiting for a future user turn.
        returns "The session's authoritative model snapshot. Auto preference fields are configuration for the virtual `auto` model and do not change the selected model identifier. The context tier is restored from the session journal on resume."
        experimental(rpc) pub async fn get_current(&self) -> Result<CurrentModel, Error> => "session.model.getCurrent";

        /// Gets the session's authoritative model snapshot, including the committed Auto preference and any newer unclaimed Auto preference waiting for a future user turn.
        params "Optional caller inputs for the current model snapshot."
        returns "The session's authoritative model snapshot. Auto preference fields are configuration for the virtual `auto` model and do not change the selected model identifier. The context tier is restored from the session journal on resume."
        experimental(rpc) pub(crate) async fn get_current_with_params(&self, params: ModelGetCurrentRequest) -> Result<CurrentModel, Error> => "session.model.getCurrent";

        /// Resolves a default model from fresh host settings, the host environment, and the caller's exact catalog snapshot, without retaining the current model or reasoning override. Does not fetch models, read the session catalog cache, or mutate selection. Requires a trusted host because the request supplies a settings context.
        params "Host inputs for resolving the default model without retaining an agent's selection."
        returns "Default selection facts. Resolution does not change the session or persisted settings."
        experimental(rpc) pub(crate) async fn resolve_default(&self, params: SessionModelResolveDefaultParams) -> Result<ModelResolveDefaultResult, Error> => "session.model.resolveDefault";

        /// Resolves a model from a trusted host's captured selection, settings, catalog, and provider context without changing the session.
        params "Captured host inputs for resolving a session's selected model."
        returns "Selection facts without mutating the session."
        experimental(rpc) pub(crate) async fn resolve_selection(&self, params: SessionModelResolveSelectionParams) -> Result<ModelResolveSelectionResult, Error> => "session.model.resolveSelection";

        /// Reads the session's cached startup model state without fetching a catalog or resolving credentials. An interactive host can claim the one-time enablement prompt after applying its startup configuration. Claims remain shared with the owning host and are scoped to this session's lifetime.
        params "Options for a host's startup model admission check."
        returns "A cached startup model snapshot and an optional one-time enablement prompt. This check never resolves credentials or fetches a catalog."
        experimental(rpc) pub async fn startup_admission(&self, params: ModelStartupAdmissionRequest) -> Result<ModelStartupAdmissionResult, Error> => "session.model.startupAdmission";

        /// Reports Auto eligibility for a model picker without fetching a catalog or resolving credentials. An unhydrated roster account is ineligible. Other accounts use the runtime process COPILOT_API_URL or the account API endpoint. This differs from turn resolution eligibility.
        returns "Whether Auto is available in the model picker."
        experimental(rpc) pub(crate) async fn is_auto_available_for_picker(&self) -> Result<SessionModelIsAutoAvailableForPickerResult, Error> => "session.model.isAutoAvailableForPicker";

        /// Classifies a serialized model-catalog error and returns request identifiers, authorization details, and the bound account's Copilot settings URL. Hosts use these facts to present catalog failures without parsing provider errors or deriving enterprise URLs themselves. Does not resolve credentials or fetch models.
        params "A serialized provider error from a failed model-catalog request."
        returns "Model-catalog failure facts without host-specific presentation text."
        experimental(rpc) pub(crate) async fn describe_load_error(&self, params: SessionModelDescribeLoadErrorParams) -> Result<ModelLoadErrorDetails, Error> => "session.model.describeLoadError";

        /// Switches the session to a model and optional reasoning configuration.
        params "Target model identifier and optional reasoning effort, summary, capability overrides, and context tier."
        returns "The model identifier active on the session after the switch."
        experimental(rpc) pub async fn switch_to(&self, params: ModelSwitchToRequest) -> Result<ModelSwitchToResult, Error> => "session.model.switchTo";

        /// Requests an Auto preference change without changing the session's selected model. The latest unclaimed request wins; the runtime commits it only after a later prompt using the `auto` model mints a usable model and token pair. A `pending` response confirms that the request was accepted, not that it committed. Observe eventual success through `session.model_change`, failure through the ephemeral `session.auto_tier_switch_failed` event, or current unclaimed state through `session.model.getCurrent`.
        params "An Auto preference request for the session. This updates Auto configuration only; it does not change the selected model to `auto`."
        returns "Immediate acknowledgement and Auto preference snapshot after a switch request. This result never implies that a pending preference committed."
        experimental(rpc) pub async fn switch_auto_tier(&self, params: ModelSwitchAutoTierRequest) -> Result<ModelSwitchAutoTierResult, Error> => "session.model.switchAutoTier";

        /// Requests a Copilot Fusion tier without changing the session's selected model, naming the tier as the CLI's `--fusion-tier` does. The runtime resolves the tier to the Auto routing preference it stands for and then behaves exactly like `switchAutoTier`: the latest unclaimed request wins, and the runtime commits it only after a later prompt using the `auto` model mints a usable model and token pair.
        params "A Copilot Fusion tier request for the session, named as the CLI's `--fusion-tier` names it. The runtime resolves the tier to the Auto routing preference it stands for and requests that preference exactly as `switchAutoTier` does. This updates Auto configuration only; it does not change the selected model to `auto`."
        returns "Immediate acknowledgement and Auto preference snapshot after a switch request. This result never implies that a pending preference committed."
        experimental(rpc) pub async fn switch_fusion_tier(&self, params: ModelSwitchFusionTierRequest) -> Result<ModelSwitchAutoTierResult, Error> => "session.model.switchFusionTier";

        /// Resolves and applies organization-managed and repository model overlays.
        params "Managed, repository, and CLI model overrides to overlay onto the session at startup."
        returns "The model identifier active on the session after the switch."
        experimental(rpc) pub(crate) async fn apply_startup_overlay(&self, params: ModelApplyStartupOverlayRequest) -> Result<ModelSwitchToResult, Error> => "session.model.applyStartupOverlay";

        /// Clears an unchanged startup model/provider seed before default-model resolution, optionally installing a session model assignment first. Never clears a resumed or user-selected model.
        experimental(rpc) pub(crate) async fn clear_startup_seed(&self, params: SessionModelClearStartupSeedParams) -> Result<ModelClearStartupSeedResult, Error> => "session.model.clearStartupSeed";

        /// Makes an AI-credit limit the host requested for a cold resume the session's limit, replacing the one replay restored, without a limit-change event or telemetry. A limit at or below the AI credits the session has already used is refused, and the session keeps its recorded limit.
        experimental(rpc) pub(crate) async fn apply_requested_session_limits(&self, params: SessionModelApplyRequestedSessionLimitsParams) -> Result<ModelApplyRequestedSessionLimitsResult, Error> => "session.model.applyRequestedSessionLimits";

        /// Replaces or clears the host-supplied model allowlist for a running session.
        params "Host-supplied exact model selection IDs to allow for this running session. CAPI IDs are intersected with repository `.github/allowed_models.txt` policy; provider-qualified IDs remain exempt from repository-only policy but are restricted by this host list. Omit or pass null to clear the host restriction; an explicit empty or disjoint list is rejected. Validation and pre-selection fallback failures preserve the previous restriction. Failures after a fallback selection commits retain the new restriction and selected model; callers should inspect current session state after such an error."
        returns "The applied host allowlist and effective session model policy after intersection."
        experimental(rpc) pub async fn set_allowed_models(&self, params: ModelSetAllowedModelsRequest) -> Result<ModelSetAllowedModelsResult, Error> => "session.model.setAllowedModels";

        /// Updates the session's reasoning effort without changing the selected model.
        params "Reasoning effort level to apply to the currently selected model."
        returns "Update the session's reasoning effort without changing the selected model. Use `switchTo` instead when you also need to change the model. The runtime applies the effort to the next new model request, including tool continuations, without changing retries of an already-started request."
        experimental(rpc) pub async fn set_reasoning_effort(&self, params: ModelSetReasoningEffortRequest) -> Result<ModelSetReasoningEffortResult, Error> => "session.model.setReasoningEffort";

        /// Reads pricing, enablement, entitled reasoning policy, and selectable context tiers from the session's cached and registered model catalog. IDE and protocol hosts use this to render model selectors without duplicating runtime policy. This read never resolves credentials or fetches a catalog. Call session.model.list first; ready remains false until a cached or registered model catalog is available.
        returns "Policy from cached and registered models without a network request."
        experimental(rpc) pub async fn get_selection_policy(&self) -> Result<ModelSelectionPolicy, Error> => "session.model.getSelectionPolicy";

        /// Reads pricing, enablement, entitled reasoning policy, and selectable context tiers from the session's cached and registered model catalog. IDE and protocol hosts use this to render model selectors without duplicating runtime policy. This read never resolves credentials or fetches a catalog. Call session.model.list first; ready remains false until a cached or registered model catalog is available.
        params "Optional caller inputs for model selection policy."
        returns "Policy from cached and registered models without a network request."
        experimental(rpc) pub(crate) async fn get_selection_policy_with_params(&self, params: ModelGetSelectionPolicyRequest) -> Result<ModelSelectionPolicy, Error> => "session.model.getSelectionPolicy";

        /// Reads allowed cached model metadata and runtime selection, account, and Auto policy without discovery, credential resolution, or mutation.
        params "Exclusions applied to a cache-only selection catalog read."
        returns "Immutable catalog and runtime selection facts, without discovery or Auto resolution."
        experimental(rpc) pub(crate) async fn get_selection_catalog(&self, params: SessionModelGetSelectionCatalogParams) -> Result<ModelSelectionCatalog, Error> => "session.model.getSelectionCatalog";

        /// Reads the session's model selection with its status-line label, Auto routing, and Auto billing facts. This read never resolves credentials, fetches a catalog, or changes the selection.
        returns "The session's model selection and the display facts derived from it."
        experimental(rpc) pub(crate) async fn get_status(&self) -> Result<ModelStatus, Error> => "session.model.getStatus";

        /// Reads the session's model selection with its status-line label, Auto routing, and Auto billing facts. This read never resolves credentials, fetches a catalog, or changes the selection.
        params "Presentation options for a model status read."
        returns "The session's model selection and the display facts derived from it."
        experimental(rpc) pub(crate) async fn get_status_with_params(&self, params: ModelGetStatusRequest) -> Result<ModelStatus, Error> => "session.model.getStatus";

        /// Resolves and commits the interactive host's startup model, reasoning effort, and context tier for its own session after the model catalog loads, then returns the resulting status. Requires the trusted in-process CLI host. Returns ready false while the catalog is not loaded.
        params "Startup inputs that an interactive host applies once to its own session."
        returns "The session's model selection and the display facts derived from it."
        experimental(rpc) pub(crate) async fn initialize_selection(&self, params: SessionModelInitializeSelectionParams) -> Result<ModelStatus, Error> => "session.model.initializeSelection";

        /// Updates the session's service tier preference without changing the selected model or its other settings.
        params "Service tier preference to apply to the session's model requests."
        returns "The service tier preference recorded on the session. The runtime applies it from the next model request, including tool continuations and retries in the current turn."
        experimental(rpc) pub async fn set_service_tier(&self, params: ModelSetServiceTierRequest) -> Result<ModelSetServiceTierResult, Error> => "session.model.setServiceTier";

        /// Reads canonical repository model restrictions and fallback choice for a directory supplied by the session's host. SDK applications use this to present repository restrictions separately from catalog pricing and host allowlists. The runtime inspects the supplied directory on this host, even for a relay session; it never substitutes the session directory. Missing or empty cwd returns a deny-all policy and a notice only once per runtime process. This read does not change model selection or host restrictions. Policy load errors reject the request.
        params "Directory supplied by a host for a repository policy read."
        returns "Repository policy and the runtime's process-wide missing-directory notice."
        experimental(rpc) pub(crate) async fn get_repository_policy(&self, params: SessionModelGetRepositoryPolicyParams) -> Result<ModelGetRepositoryPolicyResult, Error> => "session.model.getRepositoryPolicy";

        /// Reads the initial provider-defined reasoning effort for a session without changing its selection. An existing session effort takes precedence.
        params "Provider context for a session's initial reasoning effort."
        returns "The provider's initial reasoning effort, when applicable."
        experimental(rpc) pub(crate) async fn get_provider_reasoning_default(&self, params: ModelGetProviderReasoningDefaultRequest) -> Result<ModelGetProviderReasoningDefaultResult, Error> => "session.model.getProviderReasoningDefault";

        /// Computes whether the session's current model shows reasoning summaries and how a host should present them: the default Ctrl+T visibility, reasoning headers, the hidden-summaries hint, and whether a persisted `showReasoning` setting is redundant. The runtime folds in the session's model catalog, selection and reasoning-summaries experiment assignment; the host supplies only its own persisted setting and current visibility. This method reads the session's resolved model catalog rather than resolving it, so call `session.model.list` first on a session that has not listed models or run a turn; until then the result is `ready: false`. A session that resolves models without a Copilot catalog, that is a BYOK registry or an alternate provider, never caches one and stays `ready: false`.
        params "Host presentation state the reasoning-summaries policy depends on."
        returns "Reasoning-summaries presentation policy for the session's current model."
        experimental(rpc) pub async fn get_reasoning_summaries(&self, params: ModelGetReasoningSummariesRequest) -> Result<ModelGetReasoningSummariesResult, Error> => "session.model.getReasoningSummaries";

        /// Runs the one-time cleanup of a persisted `showReasoning` setting that only restates the session model's default. The runtime deletes the setting only when its value and in-process mutation revision are unchanged, then records the `reasoningSummariesCleanupDone` global state marker. It runs at most once for each session and does nothing when the marker exists or the global state document is unreadable. Returns `ready: false` without changes until the session has a model catalog and a selected model.
        params "Host settings for the one-time cleanup of a redundant reasoning-summaries setting."
        returns "Outcome of the one-time reasoning-summaries settings cleanup."
        experimental(rpc) pub(crate) async fn initialize_reasoning_summaries(&self, params: ModelInitializeReasoningSummariesRequest) -> Result<ModelInitializeReasoningSummariesResult, Error> => "session.model.initializeReasoningSummaries";

        /// Claims the `client_version_deprecated` warnings that the service published for the session's selected model, so the host can show them once at startup. The first call after the session has a model catalog and a selected model returns the warnings and records the claim for the session in this runtime process; later calls return no warnings. Calls before then return no warnings and do not record the claim. Only the session's original host can call this method.
        returns "Client-version deprecation warnings for the session's selected model, returned at most once for each session."
        experimental(rpc) pub(crate) async fn claim_startup_deprecation_warnings(&self) -> Result<ModelClaimStartupDeprecationWarningsResult, Error> => "session.model.claimStartupDeprecationWarnings";

        /// Gets the complementary-family critic model that the rubber-duck agent's `complementary` strategy selects for the session's selected model. The runtime resolves a model display name or alias against the session's model catalog and uses the catalog's price category for that model. This method reads the session's cached model catalog and does not resolve it, so call `session.model.list` first on a session that has not listed models or run a turn; until then `modelId` is omitted.
        returns "The complementary-family critic model for the session's selected model."
        experimental(rpc) pub(crate) async fn get_complementary_critic(&self) -> Result<ModelGetComplementaryCriticResult, Error> => "session.model.getComplementaryCritic";

        /// Describes this client's Copilot model catalog using the session's original authentication and integration. Remote clients can enrich host models without forwarding this request to that host or changing its advertised membership. The result preserves raw CAPI descriptions, including billing.token_prices, capability flags, and snake_case limits. Unlike models.list and session.model.list, it does not normalize model fields. Sessions without Copilot authentication or with a custom provider return an empty list. Omitted skipCache preserves existing cache behavior.
        params "Options for the client's session-authenticated description catalog."
        returns "Raw CAPI model descriptions for client-side catalog enrichment.\nUnlike `models.list` and `session.model.list`, this result does not normalize model fields."
        experimental(rpc) pub(crate) async fn describe_client_catalog(&self, params: SessionModelDescribeClientCatalogParams) -> Result<ModelDescribeClientCatalogResult, Error> => "session.model.describeClientCatalog";

        /// Enables the organization policy for a catalog model with the session's credentials. A failure returns type error and its message, not a rejected request.
        params "A model whose organization policy the user asks to enable."
        returns "The result of a model policy enablement."
        experimental(rpc) pub(crate) async fn enable_policy(&self, params: SessionModelEnablePolicyParams) -> Result<ModelEnablePolicyResult, Error> => "session.model.enablePolicy";

        /// Lists models available to this session using its own auth and integration context. Connected hosts (CLI TUI, GitHub App) should call this through the session client so remote sessions return the remote CLI's available models rather than the caller's.
        returns "The list of models available to this session."
        experimental(rpc) pub async fn list(&self) -> Result<SessionModelList, Error> => "session.model.list";

        /// Lists models available to this session using its own auth and integration context. Connected hosts (CLI TUI, GitHub App) should call this through the session client so remote sessions return the remote CLI's available models rather than the caller's.
        params "Optional listing options."
        returns "The list of models available to this session."
        experimental(rpc) pub async fn list_with_params(&self, params: ModelListRequest) -> Result<SessionModelList, Error> => "session.model.list";

    }
}

impl<'a> SessionRpcModelListWatch<'a> {
    rpc_methods! { call_session(session);
        /// Opens a model-list watch for the calling connection. The runtime keeps the watch's refresh generation, account ownership, retries, and Copilot Free activation, and refreshes the catalog when the session's credentials, providers, or settings change. Only the connection that opened a watch can use it, and the watch ends when that connection closes. Extensions cannot open a watch.
        returns "A new model-list watch."
        experimental(rpc) pub(crate) async fn open(&self) -> Result<ModelListWatchOpenResult, Error> => "session.model.listWatch.open";

        /// Sets the provider context and command-line model that select the watch's catalog. A changed provider context or model starts a new generation, so earlier outcomes are not published. An unresolvable provider context rejects the request and leaves the context unchanged.
        params "Provider and model inputs that select the catalog a watch lists."
        experimental(rpc) pub(crate) async fn update_context(&self, params: SessionModelListWatchUpdateContextParams) -> Result<(), Error> => "session.model.listWatch.updateContext", discard serde::de::IgnoredAny;

        /// Refreshes the watch's catalog and returns the generation and the outcome it committed. With expectedSelectionId, the runtime waits for that account's credentials and retries a catalog that another account listed. Other refreshes retry such a catalog in the background and publish the result through nextOutcome.
        params "Options for one model-list refresh."
        returns "The generation that a refresh started and the outcome it committed."
        experimental(rpc) pub(crate) async fn refresh(&self, params: SessionModelListWatchRefreshParams) -> Result<ModelListWatchRefreshResult, Error> => "session.model.listWatch.refresh";

        /// Waits for the next outcome that the runtime publishes for the watch's current generation, including refreshes that credential, provider, or settings changes start. Returns no publication when the watch closes.
        params "A model-list watch that the calling connection opened on the session."
        returns "The next published model-list outcome."
        experimental(rpc) pub(crate) async fn next_outcome(&self, params: SessionModelListWatchNextOutcomeParams) -> Result<ModelListWatchNextOutcomeResult, Error> => "session.model.listWatch.nextOutcome";

        /// Starts polling the catalog until the account lists Copilot Free models, for at most three attempts. Statuses arrive through nextActivationStatus. Returns started false when an activation for the watch is already running.
        params "A model-list watch that the calling connection opened on the session."
        returns "Whether a Copilot Free activation started."
        experimental(rpc) pub(crate) async fn start_copilot_free_activation(&self, params: SessionModelListWatchStartCopilotFreeActivationParams) -> Result<ModelListWatchStartCopilotFreeActivationResult, Error> => "session.model.listWatch.startCopilotFreeActivation";

        /// Waits for the next Copilot Free activation status of the watch. Returns no status when the watch closes.
        params "A model-list watch that the calling connection opened on the session."
        returns "The next Copilot Free activation status."
        experimental(rpc) pub(crate) async fn next_activation_status(&self, params: SessionModelListWatchNextActivationStatusParams) -> Result<ModelListWatchNextActivationStatusResult, Error> => "session.model.listWatch.nextActivationStatus";

        /// Closes the watch, stops its background retries and activation, and releases its pending waits. Rejects a watch that is unknown, closed, or opened by another session or connection.
        params "A model-list watch that the calling connection opened on the session."
        experimental(rpc) pub(crate) async fn close(&self, params: SessionModelListWatchCloseParams) -> Result<(), Error> => "session.model.listWatch.close", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcName<'a> {
    rpc_methods! { call_session(session);
        /// Generates a friendly session name with the original session's utility-model policy and renewable credentials. Does not change the stored name.
        params "Input for utility-model session name generation."
        returns "Utility generation outcome under the session's model and credential policy."
        experimental(rpc) pub(crate) async fn generate(&self, params: SessionNameGenerateParams) -> Result<UtilityPromptResult, Error> => "session.name.generate";

        /// Gets the session's friendly name.
        returns "The session's friendly name, or null when not yet set."
        experimental(rpc) pub async fn get(&self) -> Result<NameGetResult, Error> => "session.name.get";

        /// Sets the session's friendly name.
        params "New friendly name to apply to the session."
        experimental(rpc) pub async fn set(&self, params: NameSetRequest) -> Result<(), Error> => "session.name.set", discard serde::de::IgnoredAny;

        /// Persists an auto-generated session summary as the session's name when no user-set name exists.
        params "Auto-generated session summary to apply as the session's name when no user-set name exists."
        returns "Indicates whether the auto-generated summary was applied as the session's name."
        experimental(rpc) pub async fn set_auto(&self, params: NameSetAutoRequest) -> Result<NameSetAutoResult, Error> => "session.name.setAuto";

    }
}

impl<'a> SessionRpcNextActionPrediction<'a> {
    rpc_methods! { call_session(session);
        /// Reports what the user did with a Next Action Prediction suggestion.
        params "What the user did with a Next Action Prediction suggestion."
        experimental(rpc) pub async fn report_interaction(&self, params: NextActionPredictionReportInteractionRequest) -> Result<(), Error> => "session.nextActionPrediction.reportInteraction", discard serde::de::IgnoredAny;

        /// Reports the state of this connection's chat composer or a question's answer box, so the runtime doesn't steer over a user who is typing.
        params "The state of one of the client's inputs, keyed by connection and `inputId`; debounce updates to about 0.4 s."
        experimental(rpc) pub async fn update_input(&self, params: NextActionPredictionUpdateInputRequest) -> Result<(), Error> => "session.nextActionPrediction.updateInput", discard serde::de::IgnoredAny;

        /// Asks for a Next Action Prediction suggestion now: a reply while the agent waits, a steer while it works, or the rest of what the user is typing. Report the input with `updateInput` first. Waits for the prediction, whose suggestion is also published in `next_action_prediction.changed`.
        returns "What came of a `suggest` request: a suggestion's `id`, or why there is none. The suggestion is also in `next_action_prediction.changed`."
        experimental(rpc) pub async fn suggest(&self) -> Result<NextActionPredictionSuggestResult, Error> => "session.nextActionPrediction.suggest";

        /// Replaces the host client's typed external-session context for this session's Next Action Prediction. The data stays in memory until replaced or the session ends.
        params "The user's sessions the client lists that the runtime doesn't run. This session keeps them in memory only."
        experimental(rpc) pub async fn report_sessions(&self, params: NextActionPredictionReportSessionsRequest) -> Result<(), Error> => "session.nextActionPrediction.reportSessions", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcOptions<'a> {
    rpc_methods! { call_session(session);
        /// Patches the genuinely-mutable subset of session options.
        params "Patch of mutable session options to apply to the running session."
        returns "Indicates whether the session options patch was applied successfully."
        experimental(rpc) pub async fn update(&self, params: SessionUpdateOptionsParams) -> Result<SessionUpdateOptionsResult, Error> => "session.options.update";

    }
}

rpc_children! { SessionRpcPermissions<'a>, session: dyn SessionRpcTarget;
    pub fn additional_directories(&self) -> SessionRpcPermissionsAdditionalDirectories<'a> = "session.permissions.additionalDirectories.*";
    pub fn folder_trust(&self) -> SessionRpcPermissionsFolderTrust<'a> = "session.permissions.folderTrust.*";
    pub fn locations(&self) -> SessionRpcPermissionsLocations<'a> = "session.permissions.locations.*";
    pub fn paths(&self) -> SessionRpcPermissionsPaths<'a> = "session.permissions.paths.*";
    pub fn urls(&self) -> SessionRpcPermissionsUrls<'a> = "session.permissions.urls.*";
}

impl<'a> SessionRpcPermissions<'a> {
    rpc_methods! { call_session(session);
        /// Replaces selected session permission fields, including rules, paths, URLs, exclusions, allow-all flags, user-authored judge instructions, bounded host-supplied advisory judge context, owner-authenticated session authority, host-bound targets, delegated user messages, typed ephemeral authority grants, and the owner's host-policy declaration for its own tools.
        params "Patch of permission policy fields to apply (omit a field to leave it unchanged)."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn configure(&self, params: PermissionsConfigureParams) -> Result<PermissionsConfigureResult, Error> => "session.permissions.configure";

        /// Provides a decision for a pending tool permission request.
        params "Pending permission request ID and the decision to apply (approve/reject and scope)."
        returns "Indicates whether the permission decision was applied; false when the request was already resolved."
        experimental(rpc) pub async fn handle_pending_permission_request(&self, params: PermissionDecisionRequest) -> Result<PermissionRequestResult, Error> => "session.permissions.handlePendingPermissionRequest";

        /// Reconstructs the set of pending tool permission requests from the session's event history.
        returns "List of pending permission requests reconstructed from event history."
        experimental(rpc) pub async fn pending_requests(&self) -> Result<PendingPermissionRequestList, Error> => "session.permissions.pendingRequests";

        /// Enables or disables automatic approval of tool permission requests for the session.
        params "Allow-all toggle for tool permission requests, with an optional telemetry source."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn set_approve_all(&self, params: PermissionsSetApproveAllRequest) -> Result<PermissionsSetApproveAllResult, Error> => "session.permissions.setApproveAll";

        /// Sets the permission mode for the session. `manual` follows the normal approval flow, `assisted` attaches LLM safety recommendations, and `allow-all` automatically approves permission requests. The result returns the authoritative post-mutation mode so callers can update local state without racing the `session.permissions_changed` notification.
        params "Permission mode to apply for the session."
        returns "Indicates whether the requested permission mode was applied and reports the authoritative post-mutation mode."
        experimental(rpc) pub async fn set_mode(&self, params: PermissionsSetModeRequest) -> Result<PermissionsSetModeResult, Error> => "session.permissions.setMode";

        /// Returns the current permission mode for the session.
        returns "Current permission mode."
        experimental(rpc) pub async fn get_mode(&self) -> Result<PermissionsGetModeResult, Error> => "session.permissions.getMode";

        /// Returns the approval modes currently available under the session's feature and managed permission policy. This read does not change permissions; mutations must still check their authoritative result because policy may change.
        returns "Available permission modes, derived from current session policy."
        experimental(rpc) pub async fn get_capabilities(&self) -> Result<PermissionsCapabilities, Error> => "session.permissions.getCapabilities";

        /// Adds or removes session-scoped or location-scoped permission rules.
        params "Scope and add/remove instructions for modifying session- or location-scoped permission rules."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn modify_rules(&self, params: PermissionsModifyRulesParams) -> Result<PermissionsModifyRulesResult, Error> => "session.permissions.modifyRules";

        /// Reads effective escalation and the original launch baseline from the session permission owner.
        returns "Effective permission escalation and the original launch baseline."
        experimental(rpc) pub async fn get_allow_all(&self) -> Result<SessionPermissionsGetAllowAllResult, Error> => "session.permissions.getAllowAll";

        /// Checks standing MCP sampling approval against the session's live permission policy. Conditional sandbox-only blanket approval does not preapprove sampling; explicit server and wildcard sampling grants remain effective.
        params "MCP server whose standing sampling approval should be checked."
        returns "Standing sampling approval under the session's current permission policy."
        experimental(rpc) pub async fn check_sampling_approval(&self, params: SessionPermissionsCheckSamplingApprovalParams) -> Result<PermissionsCheckSamplingApprovalResult, Error> => "session.permissions.checkSamplingApproval";

        /// Checks whether the session's current managed policy requires review of a permission request.
        params "Permission request to evaluate against the session's current managed policy."
        returns "True when the session's current managed policy requires review."
        experimental(rpc) pub async fn managed_review_required(&self, params: SessionPermissionsManagedReviewRequiredParams) -> Result<SessionPermissionsManagedReviewRequiredResult, Error> => "session.permissions.managedReviewRequired";

        /// Re-checks a permission request against the session's current managed rules after an approval, so an approval can clear a managed ask gate but never a managed deny.
        params "Approved permission request to re-check against the session's current managed rules."
        returns "Managed-rule verdict for an approved permission request."
        experimental(rpc) pub(crate) async fn evaluate_managed_denial(&self, params: SessionPermissionsEvaluateManagedDenialParams) -> Result<PermissionsEvaluateManagedDenialResult, Error> => "session.permissions.evaluateManagedDenial";

        /// Records `permission_prompt` telemetry for a decision that a host-side handler settled outside the session's permission service, so the request still counts in the decision rates.
        params "Permission decision that a host-side handler settled before the session's permission service ran."
        experimental(rpc) pub(crate) async fn record_pre_service_decision(&self, params: SessionPermissionsRecordPreServiceDecisionParams) -> Result<(), Error> => "session.permissions.recordPreServiceDecision", discard serde::de::IgnoredAny;

        /// Declares whether the runtime settles the session's custom-tool permission requests in unattended Assisted Autopilot instead of the terminal host's permission handler. A headless terminal host whose handler does not answer custom-tool requests sets it. Only the session's non-extension connections may set it.
        params "Whether the runtime, not the terminal host's permission handler, settles the session's custom-tool permission requests in unattended Assisted Autopilot."
        experimental(rpc) pub(crate) async fn set_runtime_owned_custom_tools(&self, params: PermissionsSetRuntimeOwnedCustomToolsRequest) -> Result<(), Error> => "session.permissions.setRuntimeOwnedCustomTools", discard serde::de::IgnoredAny;

        /// Reads whether permission prompts must produce session events after pending original-host permission updates settle. Hosts use this authoritative state before a temporary permission provider takes ownership.
        returns "Whether permission prompts must produce session events."
        experimental(rpc) pub async fn get_required(&self) -> Result<SessionPermissionsGetRequiredResult, Error> => "session.permissions.getRequired";

        /// Sets a direct host requirement for permission events, or registers and releases a connection-scoped provider without overriding later host controls.
        params "Toggles whether permission prompts should be bridged into session events for this client."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn set_required(&self, params: PermissionsSetRequiredRequest) -> Result<PermissionsSetRequiredResult, Error> => "session.permissions.setRequired";

        /// Clears session-scoped tool approvals and, for full resets, exact session-approved paths.
        params "Clears session-scoped tool approvals and optionally clears location-scoped approvals and exact session-approved paths."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn reset_session_approvals(&self, params: PermissionsResetSessionApprovalsRequest) -> Result<PermissionsResetSessionApprovalsResult, Error> => "session.permissions.resetSessionApprovals";

        /// Clears, in memory only, the allow-all and assisted-approval posture that resuming the session restored from its history. No permission event is recorded, so a later resume restores the user's choice again. A headless caller, which has no one to approve requests, calls it before configuring permissions from its own flags.
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn clear_resume_escalation(&self) -> Result<PermissionsClearResumeEscalationResult, Error> => "session.permissions.clearResumeEscalation";

        /// Notifies the runtime that a permission prompt UI has been shown to the user.
        params "Notification payload describing the permission prompt that the client just rendered."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn notify_prompt_shown(&self, params: PermissionPromptShownNotification) -> Result<PermissionsNotifyPromptShownResult, Error> => "session.permissions.notifyPromptShown";

        /// Reports that a client rendered a pending permission prompt. Fires the notification hook with the runtime-captured message and original owner. Returns false if the request no longer exists.
        params "A rendered prompt for one runtime-owned permission request."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn notify_pending_prompt_shown(&self, params: SessionPermissionsNotifyPendingPromptShownParams) -> Result<PermissionsNotifyPromptShownResult, Error> => "session.permissions.notifyPendingPromptShown";

        /// Reads advisory repository-owned resource disables using the bound session's configuration and matching workspace trust.
        params "Reads repository resource disables using the bound session's configuration and trust authority."
        returns "The advisory repository disable list. A read failure returns no names and a diagnostic, rather than blocking a listing or mutation."
        experimental(rpc) pub(crate) async fn repository_disabled_names(&self, params: SessionRepositoryDisabledNamesRequest) -> Result<RepositoryDisabledNamesResult, Error> => "session.permissions.repositoryDisabledNames";

    }
}

impl<'a> SessionRpcPermissionsAdditionalDirectories<'a> {
    rpc_methods! { call_session(session);
        /// Returns the session's model-facing additional directory ledger, separate from its tool-access grants.
        returns "The session's model-facing additional directory ledger, separate from its tool-access grants."
        experimental(rpc) pub async fn list(&self) -> Result<PermissionsAdditionalDirectoriesListResult, Error> => "session.permissions.additionalDirectories.list";

    }
}

impl<'a> SessionRpcPermissionsFolderTrust<'a> {
    rpc_methods! { call_session(session);
        /// Reports whether a folder is trusted according to the user's folder trust state.
        params "Folder path to check for trust."
        returns "Folder trust check result."
        experimental(rpc) pub async fn is_trusted(&self, params: FolderTrustCheckParams) -> Result<FolderTrustCheckResult, Error> => "session.permissions.folderTrust.isTrusted";

        /// Trusts the session's current working directory without changing the saved trusted-folders list. The path must match the current directory, so a stale confirmation cannot trust a different workspace. Retained host policy still applies.
        params "Folder path to add to trusted folders."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn add_session_trusted(&self, params: FolderTrustAddParams) -> Result<PermissionsFolderTrustAddTrustedResult, Error> => "session.permissions.folderTrust.addSessionTrusted";

        /// Adds a folder to the user's trusted folders list.
        params "Folder path to add to trusted folders."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn add_trusted(&self, params: FolderTrustAddParams) -> Result<PermissionsFolderTrustAddTrustedResult, Error> => "session.permissions.folderTrust.addTrusted";

    }
}

impl<'a> SessionRpcPermissionsLocations<'a> {
    rpc_methods! { call_session(session);
        /// Resolves the permission location key and type for a working directory. Sessions sharing another session's permission service use that owner's working directory.
        params "Working directory to resolve into a location-permissions key."
        returns "Resolved location-permissions key and type."
        experimental(rpc) pub async fn resolve(&self, params: PermissionLocationResolveParams) -> Result<PermissionLocationResolveResult, Error> => "session.permissions.locations.resolve";

        /// Applies persisted location-scoped tool approvals and allowed directories for a working directory to this session's permission service. Sessions sharing another session's permission service use that owner's working directory.
        params "Working directory to load persisted location permissions for."
        returns "Summary of persisted location permissions applied to the session."
        experimental(rpc) pub async fn apply(&self, params: PermissionLocationApplyParams) -> Result<PermissionLocationApplyResult, Error> => "session.permissions.locations.apply";

        /// Reports whether an approval saved for the session's location approves MCP sampling requests from a server. Each saved approval is matched on its own kind, so an approval for the tools of a server that happens to be named like a rule kind is not read as a sampling approval, which the rules `apply` reports cannot tell apart. Reading installs the location's saved approvals only when they have not been loaded yet and never restores approvals removed from the session. Blanket approval and launch rules are not considered. Marked internal because it carries one CLI decision; it can become public once an SDK consumer needs it.
        params "MCP server whose sampling requests to check against the approvals saved for the session's location."
        returns "True when an approval saved for the session's location approves sampling from the server."
        experimental(rpc) pub(crate) async fn check_sampling_approval(&self, params: PermissionLocationCheckSamplingApprovalParams) -> Result<SessionPermissionsLocationsCheckSamplingApprovalResult, Error> => "session.permissions.locations.checkSamplingApproval";

        /// Persists a tool approval for a permission location and applies its rules to this session's live permission service.
        params "Location-scoped tool approval to persist."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn add_tool_approval(&self, params: PermissionLocationAddToolApprovalParams) -> Result<PermissionsLocationsAddToolApprovalResult, Error> => "session.permissions.locations.addToolApproval";

    }
}

impl<'a> SessionRpcPermissionsPaths<'a> {
    rpc_methods! { call_session(session);
        /// Returns the session's recursive directory grants, exact session-approved paths, and primary working directory.
        returns "Snapshot of the session's recursive directory grants, exact session-approved paths, and primary working directory."
        experimental(rpc) pub async fn list(&self) -> Result<PermissionPathsList, Error> => "session.permissions.paths.list";

        /// Adds a directory to the session's allow-list and activates conventional skill and agent definitions under it.
        params "Directory path to add to the session's allowed directories."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn add(&self, params: PermissionPathsAddParams) -> Result<PermissionsPathsAddResult, Error> => "session.permissions.paths.add";

        /// Updates the session's primary working directory used by the permission policy.
        params "Directory path to set as the session's new primary working directory."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn update_primary(&self, params: PermissionPathsUpdatePrimaryParams) -> Result<PermissionsPathsUpdatePrimaryResult, Error> => "session.permissions.paths.updatePrimary";

        /// Reports whether a path falls within any of the session's allowed directories.
        params "Path to evaluate against the session's allowed directories."
        returns "Indicates whether the supplied path is within the session's allowed directories."
        experimental(rpc) pub async fn is_path_within_allowed_directories(&self, params: PermissionPathsAllowedCheckParams) -> Result<PermissionPathsAllowedCheckResult, Error> => "session.permissions.paths.isPathWithinAllowedDirectories";

        /// Reports whether a path falls within the session's workspace (primary) directory.
        params "Path to evaluate against the session's workspace (primary) directory."
        returns "Indicates whether the supplied path is within the session's workspace directory."
        experimental(rpc) pub async fn is_path_within_workspace(&self, params: PermissionPathsWorkspaceCheckParams) -> Result<PermissionPathsWorkspaceCheckResult, Error> => "session.permissions.paths.isPathWithinWorkspace";

    }
}

impl<'a> SessionRpcPermissionsUrls<'a> {
    rpc_methods! { call_session(session);
        /// Toggles the runtime's URL-permission policy between unrestricted and restricted modes.
        params "Whether the URL-permission policy should run in unrestricted mode."
        returns "Indicates whether the operation succeeded."
        experimental(rpc) pub async fn set_unrestricted_mode(&self, params: PermissionUrlsSetUnrestrictedModeParams) -> Result<PermissionsUrlsSetUnrestrictedModeResult, Error> => "session.permissions.urls.setUnrestrictedMode";

    }
}

impl<'a> SessionRpcPersistence<'a> {
    rpc_methods! { call_session(session);
        /// Flushes durable state through the original session writer, metadata, callback, and tracking owners.
        params "Flushes durable session state through its original runtime and client owners."
        experimental(rpc) pub(crate) async fn flush(&self, params: SessionPersistenceFlushParams) -> Result<(), Error> => "session.persistence.flush", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcPlan<'a> {
    rpc_methods! { call_session(session);
        /// Reads the session plan file from the workspace.
        returns "Existence, contents, and resolved path of the session plan file."
        experimental(rpc) pub async fn read(&self) -> Result<PlanReadResult, Error> => "session.plan.read";

        /// Writes new content to the session plan file.
        params "Replacement contents to write to the session plan file."
        experimental(rpc) pub async fn update(&self, params: PlanUpdateRequest) -> Result<(), Error> => "session.plan.update", discard serde::de::IgnoredAny;

        /// Deletes the session plan file from the workspace.
        experimental(rpc) pub async fn delete(&self) -> Result<(), Error> => "session.plan.delete", discard serde::de::IgnoredAny;

        /// Reads todo rows from the session SQL database for plan rendering.
        returns "Todo rows read from the session SQL database. Empty when no session database is available."
        experimental(rpc) pub async fn read_sql_todos(&self) -> Result<PlanReadSqlTodosResult, Error> => "session.plan.readSqlTodos";

        /// Reads todo rows AND dependency edges from the session SQL database for structured progress UI. Same defensive behavior as readSqlTodos — returns empty arrays when the database, tables, or columns aren't available. Clients should call this on session start and after every `session.todos_changed` event to refresh structured-UI rendering.
        returns "Todo rows + dependency edges read from the session SQL database."
        experimental(rpc) pub async fn read_sql_todos_with_dependencies(&self) -> Result<PlanReadSqlTodosWithDependenciesResult, Error> => "session.plan.readSqlTodosWithDependencies";

    }
}

rpc_children! { SessionRpcPlugins<'a>, session: dyn SessionRpcTarget;
    pub fn marketplaces(&self) -> SessionRpcPluginsMarketplaces<'a> = "session.plugins.marketplaces.*";
}

impl<'a> SessionRpcPlugins<'a> {
    rpc_methods! { call_session(session);
        /// Inspects extension contributions for a changed plugin under the selected session's activation policy and installation root.
        params "Inspects extension directories contributed by a changed plugin under the selected session's activation and profile."
        returns "Whether a changed active plugin contributes extension directories, including empty directories."
        experimental(rpc) pub(crate) async fn inspect_extension_contributions(&self, params: SessionPluginInspectExtensionContributionsRequest) -> Result<SessionPluginInspectExtensionContributionsResult, Error> => "session.plugins.inspectExtensionContributions";

        /// Lists globally installed, live, built-in, and enterprise-managed desired plugins using the live session's authoritative account, working directory, and retained managed policy.
        returns "Plugins installed for the session, with their enabled state and version metadata."
        experimental(rpc) pub async fn list(&self) -> Result<PluginList, Error> => "session.plugins.list";

        /// Installs a plugin using the live session's authoritative account, working directory, and retained managed policy.
        params "Plugin source resolved relative to the session's authoritative working directory."
        returns "Result of installing a plugin."
        experimental(rpc) pub async fn install(&self, params: SessionPluginsInstallRequest) -> Result<PluginInstallResult, Error> => "session.plugins.install";

        /// Uninstalls a plugin when permitted by the live session's retained managed policy.
        params "Name (or spec) of the plugin to uninstall."
        experimental(rpc) pub async fn uninstall(&self, params: PluginsUninstallRequest) -> Result<(), Error> => "session.plugins.uninstall", discard serde::de::IgnoredAny;

        /// Updates an installed plugin using the live session's authoritative account, working directory, and retained managed policy.
        params "Name (or spec) of the plugin to update."
        returns "Result of updating a single plugin."
        experimental(rpc) pub async fn update(&self, params: PluginsUpdateRequest) -> Result<PluginUpdateResult, Error> => "session.plugins.update";

        /// Enables installed plugins when permitted by the live session's retained managed policy.
        params "Plugin names (or specs) to enable in the session's authoritative working directory."
        experimental(rpc) pub async fn enable(&self, params: SessionPluginsEnableRequest) -> Result<(), Error> => "session.plugins.enable", discard serde::de::IgnoredAny;

        /// Disables installed plugins when permitted by the live session's retained managed policy.
        params "Plugin names (or specs) to disable in the session's authoritative working directory."
        experimental(rpc) pub async fn disable(&self, params: SessionPluginsDisableRequest) -> Result<(), Error> => "session.plugins.disable", discard serde::de::IgnoredAny;

        /// Reads Team and managed soft plugin defaults for the live session. Does not install plugins or persist user preferences.
        returns "Soft plugin defaults for this session, without persistent user preferences or hard policy."
        experimental(rpc) pub async fn get_defaults(&self) -> Result<SessionPluginDefaults, Error> => "session.plugins.getDefaults";

        /// Compares an installed plugin version with its cached marketplace catalog. Never fetches or refreshes the checkout.
        params "Identifies a plugin and its configured marketplace without accepting configuration or policy overrides."
        returns "Update availability without installation or checkout mutation. An error means availability is unknown."
        experimental(rpc) pub async fn check_update(&self, params: PluginCheckUpdateRequest) -> Result<PluginUpdateCheckResult, Error> => "session.plugins.checkUpdate";

        /// Reloads the session's plugin set, refreshing MCP servers, custom agents, hooks, and skills cache so SDK-driven changes via `server.plugins.*` take effect immediately.
        experimental(rpc) pub async fn reload(&self) -> Result<(), Error> => "session.plugins.reload", discard serde::de::IgnoredAny;

        /// Reloads the session's plugin set, refreshing MCP servers, custom agents, hooks, and skills cache so SDK-driven changes via `server.plugins.*` take effect immediately.
        params "Optional flags controlling which side effects the reload performs."
        experimental(rpc) pub async fn reload_with_params(&self, params: PluginsReloadRequest) -> Result<(), Error> => "session.plugins.reload", discard serde::de::IgnoredAny;

        /// Reconciles canonical workspace consent and plugin policy for the original embedding host, then returns effective activation.
        returns "Canonical activation after workspace consent and plugin policy reconciliation."
        experimental(rpc) pub(crate) async fn resolve_activation(&self) -> Result<PluginsResolveActivationResult, Error> => "session.plugins.resolveActivation";

        /// Installs or updates the plugins the session's managed settings require now, without waiting for the next automatic attempt after a failure, then reloads plugins. Reports progress and failures with the same `session.info` and `session.warning` events as automatic preparation. Fails when the runtime does not prepare managed plugins for the session.
        returns "Per-plugin outcomes of retrying the plugins required by the session's managed settings."
        experimental(rpc) pub async fn retry_managed(&self) -> Result<SessionPluginsRetryManagedResult, Error> => "session.plugins.retryManaged";

        /// Installs or updates the plugins the session's managed settings require now, without waiting for the next automatic attempt after a failure, then reloads plugins. Reports progress and failures with the same `session.info` and `session.warning` events as automatic preparation. Fails when the runtime does not prepare managed plugins for the session.
        params "Plugins required by the session's managed settings to install or update again."
        returns "Per-plugin outcomes of retrying the plugins required by the session's managed settings."
        experimental(rpc) pub async fn retry_managed_with_params(&self, params: SessionPluginsRetryManagedRequest) -> Result<SessionPluginsRetryManagedResult, Error> => "session.plugins.retryManaged";

        /// Inspects available and inactive plugins with live, external, and trusted bundled provenance under the bound session's configuration and policy.
        returns "Available plugin inventory under the selected session's settings, policy, source roots, and trusted bundle registration."
        experimental(rpc) pub(crate) async fn inspect_inventory(&self) -> Result<SessionPluginInventoryResult, Error> => "session.plugins.inspectInventory";

    }
}

impl<'a> SessionRpcPluginsMarketplaces<'a> {
    rpc_methods! { call_session(session);
        /// Lists registered and enterprise-managed desired marketplaces using the live session's retained policy.
        returns "All registered marketplaces, including built-in defaults."
        experimental(rpc) pub async fn list(&self) -> Result<MarketplaceListResult, Error> => "session.plugins.marketplaces.list";

        /// Adds a marketplace when permitted by the live session's retained managed policy.
        params "Marketplace source and optional working directory for relative-path resolution."
        returns "Result of registering a new marketplace."
        experimental(rpc) pub async fn add(&self, params: PluginsMarketplacesAddRequest) -> Result<MarketplaceAddResult, Error> => "session.plugins.marketplaces.add";

        /// Removes a marketplace when permitted by the live session's retained managed policy.
        params "Name of the marketplace to remove and an optional force flag."
        returns "Outcome of the remove attempt, including dependent-plugin info when applicable."
        experimental(rpc) pub async fn remove(&self, params: PluginsMarketplacesRemoveRequest) -> Result<MarketplaceRemoveResult, Error> => "session.plugins.marketplaces.remove";

        /// Browses a marketplace resolved through the live session's working directory and retained managed policy.
        params "Name of the marketplace whose plugin catalog to fetch."
        returns "Plugins advertised by the marketplace."
        experimental(rpc) pub async fn browse(&self, params: PluginsMarketplacesBrowseRequest) -> Result<MarketplaceBrowseResult, Error> => "session.plugins.marketplaces.browse";

        /// Refreshes marketplaces resolved through the live session's working directory and retained managed policy.
        returns "Result of refreshing one or more marketplace catalogs."
        experimental(rpc) pub async fn refresh(&self) -> Result<MarketplaceRefreshResult, Error> => "session.plugins.marketplaces.refresh";

        /// Refreshes marketplaces resolved through the live session's working directory and retained managed policy.
        params "Optional marketplace name; omit to refresh all."
        returns "Result of refreshing one or more marketplace catalogs."
        experimental(rpc) pub async fn refresh_with_params(&self, params: PluginsMarketplacesRefreshRequest) -> Result<MarketplaceRefreshResult, Error> => "session.plugins.marketplaces.refresh";

        /// Searches all configured plugin marketplaces using the session's authoritative configuration, credentials, working directory, and managed policy. Returns installation state and partial errors. This is not Agent Finder search.
        params "Searches all configured plugin marketplaces, not the Agent Finder catalog."
        returns "Matching plugins across configured marketplaces, with partial failures."
        experimental(rpc) pub async fn search(&self, params: PluginMarketplaceSearchRequest) -> Result<PluginMarketplaceSearchResult, Error> => "session.plugins.marketplaces.search";

        /// Probes a configured marketplace's revision without refreshing or creating its cached checkout.
        params "Identifies a marketplace to probe without refreshing its checkout."
        returns "Update availability without installation or checkout mutation. An error means availability is unknown."
        experimental(rpc) pub async fn check_update(&self, params: PluginMarketplaceCheckUpdateRequest) -> Result<PluginUpdateCheckResult, Error> => "session.plugins.marketplaces.checkUpdate";

    }
}

impl<'a> SessionRpcPrAuto<'a> {
    rpc_methods! { call_session(session);
        /// Starts or replaces the runtime-owned pull request automation controller for the session.
        params "Start or replace the runtime-owned pull request automation controller for the session."
        returns "Current status of the session's runtime-owned pull request automation controller."
        experimental(rpc) pub(crate) async fn start(&self, params: PrAutoStartRequest) -> Result<PrAutoStatusResult, Error> => "session.prAuto.start";

        /// Returns the current status of the session's runtime-owned pull request automation controller.
        returns "Current status of the session's runtime-owned pull request automation controller."
        experimental(rpc) pub(crate) async fn status(&self) -> Result<PrAutoStatusResult, Error> => "session.prAuto.status";

        /// Stops the session's runtime-owned pull request automation controller.
        returns "Result of stopping the session's runtime-owned pull request automation controller."
        experimental(rpc) pub(crate) async fn stop(&self) -> Result<PrAutoStopResult, Error> => "session.prAuto.stop";

        /// Stops the session's runtime-owned pull request automation controller.
        params "Stop the session's runtime-owned pull request automation controller."
        returns "Result of stopping the session's runtime-owned pull request automation controller."
        experimental(rpc) pub(crate) async fn stop_with_params(&self, params: PrAutoStopRequest) -> Result<PrAutoStopResult, Error> => "session.prAuto.stop";

    }
}

impl<'a> SessionRpcProvider<'a> {
    rpc_methods! { call_session(session);
        /// Returns the provider endpoint and credentials the session is currently configured to talk to, so the caller can make inference calls directly against the same backend the session uses.
        returns "A snapshot of the provider endpoint the session is currently configured to talk to."
        experimental(rpc) pub async fn get_endpoint(&self) -> Result<ProviderEndpoint, Error> => "session.provider.getEndpoint";

        /// Returns the provider endpoint and credentials the session is currently configured to talk to, so the caller can make inference calls directly against the same backend the session uses.
        params "Optional model identifier to scope the endpoint snapshot to."
        returns "A snapshot of the provider endpoint the session is currently configured to talk to."
        experimental(rpc) pub async fn get_endpoint_with_params(&self, params: ProviderGetEndpointRequest) -> Result<ProviderEndpoint, Error> => "session.provider.getEndpoint";

        /// Adds BYOK providers and/or models to the session's registry at runtime, extending the additive registry built from the session's `providers`/`models` options. Both fields are optional, so a call may add providers only, models only, or both. Within a single call providers are registered before models, so a model may reference a provider added in the same call; across calls a model may reference any provider already registered (from session creation or a prior add). An existing provider can be included with new models when its connection settings match; conflicting settings and repeated models are rejected. A matching saved provider can supply current authentication, and omitted authentication is otherwise preserved from the live provider. A model whose referenced provider is not registered by the end of the call is rejected. Newly added models become selectable via `model.list` / `model.switchTo` and are inherited by sub-agents spawned afterwards.
        params "BYOK providers and/or models to add to the session's registry at runtime. Both fields are optional; provide providers, models, or both."
        returns "The selectable model entries synthesized for the models added by this call."
        experimental(rpc) pub async fn add(&self, params: ProviderAddRequest) -> Result<ProviderAddResult, Error> => "session.provider.add";

        /// Updates one provider's connection settings in this session's BYOK registry while preserving its saved credential and sibling models.
        params "Request to update one provider's connection settings in a single session."
        experimental(rpc) pub async fn update_provider(&self, params: SessionProviderUpdateProviderParams) -> Result<(), Error> => "session.provider.updateProvider", discard serde::de::IgnoredAny;

        /// Updates one model in this session's BYOK registry without replacing sibling models or unrelated provider registrations.
        params "Request to update one provider-local model in a single session."
        experimental(rpc) pub async fn update_model(&self, params: SessionProviderUpdateModelParams) -> Result<(), Error> => "session.provider.updateModel", discard serde::de::IgnoredAny;

        /// Atomically updates the session's BYOK provider and model registry by applying the supplied snapshot, replacing existing entries, updating models, or removing entries absent from the snapshot.
        params "Authoritative BYOK provider and model registry snapshot to apply atomically to the session."
        returns "The selectable model entries and selection ids synthesized for the synchronized BYOK models."
        experimental(rpc) pub async fn sync(&self, params: ProviderSyncRequest) -> Result<ProviderSyncResult, Error> => "session.provider.sync";

        /// Returns credential-free provider configuration status for the selected model. This does not validate provider credentials or contact the provider.
        returns "Credential-free provider configuration status for the selected model."
        experimental(rpc) pub async fn get_status(&self) -> Result<ProviderStatus, Error> => "session.provider.getStatus";

        /// Reports whether a custom provider serves the selected model for usage and quota displays. Before a model is selected, a configured custom provider counts.
        returns "Credential-free provider configuration status for the selected model."
        experimental(rpc) pub(crate) async fn get_selected_model_usage_status(&self) -> Result<ProviderStatus, Error> => "session.provider.getSelectedModelUsageStatus";

        /// Withdraws named host-managed models from the session's BYOK registry, leaving every other entry untouched. The scoped counterpart to `provider.sync`: a snapshot can only describe entries the caller knows about, so using it to remove one model silently withdraws rows registered by another source, such as a plugin calling `provider.add` at runtime. Naming what to remove leaves unrelated entries alone. Selection ids that are not registered are ignored, so withdrawal is idempotent. A provider is removed only when one of the withdrawn models was the last entry referencing it; a provider that simply has no models, which is the normal state while its rows are supplied by catalog discovery, is left in place.
        params "Host-managed model selection ids to withdraw from the session's BYOK registry."
        returns "What the withdrawal actually removed from the registry."
        experimental(rpc) pub async fn withdraw(&self, params: ProviderWithdrawRequest) -> Result<ProviderWithdrawResult, Error> => "session.provider.withdraw";

    }
}

rpc_children! { SessionRpcProviders<'a>, session: dyn SessionRpcTarget;
    pub fn models(&self) -> SessionRpcProvidersModels<'a> = "session.providers.models.*";
}

impl<'a> SessionRpcProviders<'a> {
    rpc_methods! { call_session(session);
        /// Returns adapter definitions and supported operations in this session's effective provider catalog, without running discovery. Does not list provider instances or select inference models.
        returns "Normalized model-provider adapter definitions available to the session, not discovered instances."
        experimental(rpc) pub async fn get_catalog(&self) -> Result<ModelProviderAdapterCatalog, Error> => "session.providers.getCatalog";

        /// Discovers reachable instances using an adapter from this session's effective provider catalog and provider-specific discovery input.
        params "Provider discovery parameters."
        returns "Provider instances found by a discovery operation."
        experimental(rpc) pub async fn discover(&self, params: ModelProviderDiscoverRequest) -> Result<ModelProviderDiscoverResult, Error> => "session.providers.discover";

        /// Gets current health and version information for a discovered model-provider instance.
        params "Provider status request parameters."
        returns "Current health information for a provider instance."
        experimental(rpc) pub async fn get_status(&self, params: ModelProviderGetStatusRequest) -> Result<ModelProviderStatus, Error> => "session.providers.getStatus";

    }
}

impl<'a> SessionRpcProvidersModels<'a> {
    rpc_methods! { call_session(session);
        /// Lists models installed or otherwise available from a discovered model-provider instance.
        params "Provider model inventory request parameters."
        returns "Models offered for agent conversations by one provider instance. Adapters exclude known-incompatible models, but retain candidates with unknown capabilities. Listing does not guarantee compatibility."
        experimental(rpc) pub async fn list(&self, params: ModelProviderModelsListRequest) -> Result<DiscoveredModelList, Error> => "session.providers.models.list";

        /// Lists provider selection IDs already registered by catalog discovery in this session, in registry insertion order. Excludes explicitly configured model rows. Does not fetch catalogs, run discovery, or change model selection.
        returns "Selection IDs from the session's completed provider catalog discovery."
        experimental(rpc) pub async fn list_discovered(&self) -> Result<ModelProviderDiscoveredModelsResult, Error> => "session.providers.models.listDiscovered";

        /// Translates a discovered model into the provider and model configuration needed to use it, and reports whether each is already registered in this session. Prepares only: it registers nothing, writes nothing, and performs no provider requests.
        params "A discovered instance and one of its models to translate into provider configuration. Pass back the instance and model as returned by `session.providers.discover` and `session.providers.models.list`."
        returns "Provider configuration prepared from a discovered model. Preparing a plan changes nothing: it neither registers the model with the session nor writes durable configuration. To apply it, pass `provider` and `model` to `session.provider.add`, omitting whichever the dispositions report as already configured."
        experimental(rpc) pub async fn prepare_configuration(&self, params: ModelProviderPrepareConfigurationRequest) -> Result<ModelProviderConfigurationPlan, Error> => "session.providers.models.prepareConfiguration";

        /// Reads current cached provider-model availability under the session's allowed-model policy. Does not fetch a catalog or change registration, selection, or configuration.
        params "Reads current cached availability without fetching a remote model catalog."
        returns "Action-boundary availability of a registered provider model."
        experimental(rpc) pub async fn diagnose(&self, params: SessionProvidersModelsDiagnoseParams) -> Result<ModelProviderAvailabilityResult, Error> => "session.providers.models.diagnose";

    }
}

impl<'a> SessionRpcQueue<'a> {
    rpc_methods! { call_session(session);
        /// Returns the local session's pending user-facing queued items and steering messages.
        returns "Snapshot of the session's pending queued items and immediate-steering messages."
        experimental(rpc) pub async fn pending_items(&self) -> Result<QueuePendingItemsResult, Error> => "session.queue.pendingItems";

        /// Returns the internal native queue snapshot for in-process session orchestration.
        returns "Internal snapshot of native queue state for local session orchestration."
        experimental(rpc) pub(crate) async fn snapshot(&self) -> Result<QueueSnapshotResult, Error> => "session.queue.snapshot";

        /// Moves an addressable queued item to a public visible position.
        params "Parameters for moving a queued item by stable id."
        returns "Result of moving a queued item."
        experimental(rpc) pub async fn move_item(&self, params: QueueMoveItemRequest) -> Result<QueueMoveItemResult, Error> => "session.queue.moveItem";

        /// Inserts a new queued message at a public visible position.
        params "Parameters for inserting a queued message at a public visible position."
        returns "Result of inserting a queued message."
        experimental(rpc) pub async fn insert_at(&self, params: QueueInsertAtRequest) -> Result<QueueInsertAtResult, Error> => "session.queue.insertAt";

        /// Removes an addressable queued item by its stable id.
        params "Parameters for removing a queued item by stable id."
        returns "Result of removing a queued item."
        experimental(rpc) pub async fn remove_at(&self, params: QueueRemoveAtRequest) -> Result<QueueRemoveAtResult, Error> => "session.queue.removeAt";

        /// Updates the text of an addressable single-message queue item.
        params "Parameters for editing a single queued message."
        returns "Result of editing a queued message."
        experimental(rpc) pub async fn update_text(&self, params: QueueUpdateTextRequest) -> Result<QueueUpdateTextResult, Error> => "session.queue.updateText";

        /// Atomically withdraws an unchanged user message of a local session: from the queued or steering lane while unconsumed, or from the running turn it started while the model has not answered it and nothing the user sent after it is pending. Withdrawing from the running turn interrupts that turn and removes its events from history. A client retaining the original draft may restore it only when removed is true.
        params "Conditional withdrawal of a single user message, from its queue or from the running turn it started."
        returns "Result of withdrawing a user message."
        experimental(rpc) pub async fn withdraw_message(&self, params: QueueWithdrawMessageRequest) -> Result<QueueWithdrawMessageResult, Error> => "session.queue.withdrawMessage";

        /// Atomically appends text and attachments to an unchanged, unconsumed local steering message. Returns updated=false if delivery or withdrawal already claimed the message.
        params "Append to one pending steering message without changing its identity or delivery position."
        returns "Result of editing a queued message."
        experimental(rpc) pub async fn append_steering(&self, params: QueueAppendSteeringRequest) -> Result<QueueUpdateTextResult, Error> => "session.queue.appendSteering";

        /// Duplicates an addressable queued item immediately after its source.
        params "Parameters for duplicating a queued item."
        returns "Result of duplicating a queued item."
        experimental(rpc) pub async fn duplicate_at(&self, params: QueueDuplicateAtRequest) -> Result<QueueDuplicateAtResult, Error> => "session.queue.duplicateAt";

        /// Acquires or releases the queued-lane drain pause.
        params "Parameters for acquiring or releasing the queued-lane drain pause. Acquisition is exclusive and non-idempotent: `paused: true` against an already-paused session fails with `queue_already_paused`. The pause is never released automatically — it is not tied to the caller's lifetime, so a client that exits without sending `paused: false` leaves the lane frozen. Release is unowned: `paused: false` clears the pause for any caller, including one that never acquired it."
        experimental(rpc) pub async fn set_drain_paused(&self, params: QueueSetDrainPausedRequest) -> Result<(), Error> => "session.queue.setDrainPaused", discard serde::de::IgnoredAny;

        /// Moves an addressable queued message into the live turn's steering lane.
        params "Parameters for steering a queued message into a live turn."
        returns "Result of trying to steer a queued message into a live turn."
        experimental(rpc) pub async fn send_now(&self, params: QueueSendNowRequest) -> Result<QueueSendNowResult, Error> => "session.queue.sendNow";

        /// Reports whether the local session has native queued work pending.
        returns "Whether the native queue has pending work."
        experimental(rpc) pub(crate) async fn has_pending(&self) -> Result<QueueHasPendingResult, Error> => "session.queue.hasPending";

        /// Begins a native deferred-idle drain when background work has quiesced.
        params "Inputs for starting a deferred-idle drain."
        returns "Whether a deferred-idle drain should run."
        experimental(rpc) pub(crate) async fn begin_deferred_idle_drain(&self, params: QueueBeginDeferredIdleDrainRequest) -> Result<QueueBeginDeferredIdleDrainResult, Error> => "session.queue.beginDeferredIdleDrain";

        /// Finishes a native deferred-idle drain and reports whether to drain queue work or emit idle.
        params "Inputs for completing a deferred-idle drain."
        returns "Action selected by the native deferred-idle drain."
        experimental(rpc) pub(crate) async fn finish_deferred_idle_drain(&self, params: QueueFinishDeferredIdleDrainRequest) -> Result<QueueFinishDeferredIdleDrainResult, Error> => "session.queue.finishDeferredIdleDrain";

        /// Marks session.idle as deferred by native background work state.
        params "Inputs for marking session.idle deferred in native state."
        experimental(rpc) pub(crate) async fn defer_session_idle(&self, params: QueueDeferSessionIdleRequest) -> Result<(), Error> => "session.queue.deferSessionIdle", discard serde::de::IgnoredAny;

        /// Removes the most recently queued user-facing item (LIFO).
        returns "Indicates whether a user-facing pending item was removed."
        experimental(rpc) pub async fn remove_most_recent(&self) -> Result<QueueRemoveMostRecentResult, Error> => "session.queue.removeMostRecent";

        /// Clears all pending queued items on the local session.
        experimental(rpc) pub async fn clear(&self) -> Result<(), Error> => "session.queue.clear", discard serde::de::IgnoredAny;

        /// Consumes queued native system notifications matching an internal filter.
        params "Internal filter for consuming queued system notifications."
        returns "Indicates whether a user-facing pending item was removed."
        experimental(rpc) pub(crate) async fn consume_system_notifications(&self, params: QueueConsumeSystemNotificationsRequest) -> Result<QueueRemoveMostRecentResult, Error> => "session.queue.consumeSystemNotifications";

        /// Enqueues the internal resume-pending wake item when orphan handling needs a follow-up turn.
        returns "Result of enqueueing the resume-pending wake item."
        experimental(rpc) pub(crate) async fn enqueue_resume_pending(&self) -> Result<QueueEnqueueResumePendingResult, Error> => "session.queue.enqueueResumePending";

        /// Drains the native local-session work queue for in-process session orchestration.
        experimental(rpc) pub(crate) async fn process(&self) -> Result<(), Error> => "session.queue.process", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcRemote<'a> {
    rpc_methods! { call_session(session);
        /// Replaces an owned session subscription in release and restore phases. Release returns a generation so the caller can check cancellation before restore. Restore requires the same lease and generation and waits for the authoritative snapshot to apply.
        params "Request for one phase of replacing an attached session's transport subscription."
        returns "Runtime generation that fences the two subscription replacement phases."
        experimental(rpc) pub(crate) async fn reattach(&self, params: SessionRemoteReattachParams) -> Result<AhpSessionLeaseResult, Error> => "session.remote.reattach";

        /// Reads this caller's read-only AHP collaboration and pending-request projection, waiting after an unchanged revision.
        params "Reads the host-owned collaboration and pending-request projection."
        returns "A read-only host projection for clients with synchronous render paths."
        experimental(rpc) pub(crate) async fn read_projection(&self, params: SessionRemoteReadProjectionParams) -> Result<AhpSessionProjectionResult, Error> => "session.remote.readProjection";

        /// Submits one message through its originating trusted CLI host's request-owned admission callback. The runtime owns preparation, routing, and the admitted write.
        params "One trusted CLI host's message and its invocation-local admission identity."
        returns "Result of sending a user message"
        experimental(rpc) pub(crate) async fn send_with_admission(&self, params: SessionRemoteSendWithAdmissionParams) -> Result<SendResult, Error> => "session.remote.sendWithAdmission";

        /// Publishes composer or view state through an owned AHP session. The runtime coalesces updates and owns retries.
        params "Publishes this client's collaboration state through the AHP host."
        experimental(rpc) pub(crate) async fn publish_state(&self, params: SessionRemotePublishStateParams) -> Result<(), Error> => "session.remote.publishState", discard serde::de::IgnoredAny;

        /// Attaches runtime-owned Mission Control polling and steering to a retained session facade. SDK hosts and ACP clients can follow a cloud task without receiving a bearer token.
        params "Attaches Mission Control polling and steering to this locally retained remote-session facade. Credentials remain with the runtime owner and resolve for each request."
        returns "Reports whether this call created the attachment. An existing attachment remains unchanged."
        experimental(rpc) pub(crate) async fn attach_mission_control(&self, params: RemoteAttachMissionControlRequest) -> Result<RemoteAttachMissionControlResult, Error> => "session.remote.attachMissionControl";

        /// Waits for an attached cloud task to publish session.start. SDK hosts and ACP clients can distinguish an attached poller from a ready remote host. The caller retains timeout cleanup ownership.
        params "Waits for the attached cloud task to publish session.start. Does not create a task or shut down the retained session."
        returns "Reports cloud host readiness and the existing startup error when the host did not start. The caller retains cleanup ownership."
        experimental(rpc) pub(crate) async fn wait_for_start(&self, params: RemoteWaitForStartRequest) -> Result<RemoteWaitForStartResult, Error> => "session.remote.waitForStart";

        /// Gets this session's runtime-registered Mission Control task URL, or null without an attachment. SDK clients can display task links without reconstructing service-specific URLs.
        returns "The runtime-registered task link for this session. The URL is null when no Mission Control attachment exists."
        experimental(rpc) pub async fn get_frontend_url(&self) -> Result<RemoteGetFrontendUrlResult, Error> => "session.remote.getFrontendUrl";

        /// Gets this session's runtime-registered Mission Control task URL, or null without an attachment. SDK clients can display task links without reconstructing service-specific URLs.
        params "Reads a registered task link. A trusted in-process CLI host can select its live local attachment."
        returns "The runtime-registered task link for this session. The URL is null when no Mission Control attachment exists."
        experimental(rpc) pub async fn get_frontend_url_with_params(&self, params: RemoteGetFrontendUrlRequest) -> Result<RemoteGetFrontendUrlResult, Error> => "session.remote.getFrontendUrl";

        /// Enables remote session export or steering.
        params "Optional remote session mode (\"off\", \"export\", or \"on\"); defaults to enabling both export and remote steering."
        returns "GitHub URL and remote export and steering state, with an optional warning when cloud session storage policy refuses export."
        experimental(rpc) pub async fn enable(&self, params: RemoteEnableRequest) -> Result<RemoteEnableResult, Error> => "session.remote.enable";

        /// Disables remote session export and steering.
        experimental(rpc) pub async fn disable(&self) -> Result<(), Error> => "session.remote.disable", discard serde::de::IgnoredAny;

        /// Persists a remote-steerability change emitted by the host as a session event.
        params "New remote-steerability state to persist as a `session.remote_steerable_changed` event."
        returns "Persist a steerability change as a `session.remote_steerable_changed` event. Used by the host (CLI / SDK consumer) when it has just finished enabling or disabling steering on a remote exporter that the runtime does not directly own."
        experimental(rpc) pub async fn notify_steerable_changed(&self, params: RemoteNotifySteerableChangedRequest) -> Result<RemoteNotifySteerableChangedResult, Error> => "session.remote.notifySteerableChanged";

    }
}

impl<'a> SessionRpcResearch<'a> {
    rpc_methods! { call_session(session);
        /// Lists stored Markdown research reports from the bound session's authoritative state path. Preserves missing-directory, file-stat, timestamp, and stable ordering behavior without accepting a caller path or configuration.
        returns "Stored Markdown reports, newest first, from the selected session."
        experimental(rpc) pub(crate) async fn list_reports(&self) -> Result<ResearchListReportsResult, Error> => "session.research.listReports";

    }
}

impl<'a> SessionRpcSandbox<'a> {
    rpc_methods! { call_session(session);
        /// Returns whether managed policy requires sandbox enforcement and whether an enforcement failure has permanently blocked the session.
        returns "Managed sandbox enforcement state for a session."
        experimental(rpc) pub async fn get_enforcement_status(&self) -> Result<SandboxEnforcementStatus, Error> => "session.sandbox.getEnforcementStatus";

        /// Reads this runtime's cached enforcement latch without contacting a remote owner or probing a sandbox backend. Hosts use this to answer owner-status callbacks without re-entering the remote status request.
        returns "Managed sandbox enforcement state for a session."
        experimental(rpc) pub(crate) async fn get_cached_enforcement_status(&self) -> Result<SandboxEnforcementStatus, Error> => "session.sandbox.getCachedEnforcementStatus";

        /// Reads authoritative effective sandbox policy, source attribution and temporary choices for one live session.
        returns "Effective session policy and runtime-owned session choices."
        experimental(rpc) pub async fn get_state(&self) -> Result<SandboxSessionState, Error> => "session.sandbox.getState";

        /// Reads authoritative effective sandbox policy, source attribution and temporary choices for one live session.
        returns "Effective session policy and runtime-owned session choices."
        notes {
            ///
            /// Retains additional response fields without changing [`Self::get_state`].
        }
        experimental(rpc) pub async fn get_state_details(&self) -> Result<SandboxSessionStateDetails, Error> => "session.sandbox.getState";

        /// Registers the live session's configured sandbox credentials with the runtime's process secret filter. Resolves credentials inside the runtime and returns no secret values. Local hosts call this after sandbox option updates so later logs redact the current proxy credentials.
        experimental(rpc) pub(crate) async fn register_proxy_secrets(&self) -> Result<(), Error> => "session.sandbox.registerProxySecrets", discard serde::de::IgnoredAny;

        /// Clears temporary sandbox choices for one session and adopts the supplied preference under the current managed policy.
        params "Saved preference to adopt after clearing this session's temporary choices."
        returns "Effective session policy and runtime-owned session choices."
        experimental(rpc) pub async fn reset_session_choices(&self, params: SessionSandboxResetSessionChoicesParams) -> Result<SandboxSessionState, Error> => "session.sandbox.resetSessionChoices";

        /// Clears temporary sandbox choices for one session and adopts the supplied preference under the current managed policy.
        params "Saved preference to adopt after clearing this session's temporary choices."
        returns "Effective session policy and runtime-owned session choices."
        notes {
            ///
            /// Retains additional response fields without changing [`Self::reset_session_choices`].
        }
        experimental(rpc) pub async fn reset_session_choices_details(&self, params: SessionSandboxResetSessionChoicesParams) -> Result<SandboxSessionStateDetails, Error> => "session.sandbox.resetSessionChoices";

        /// Clears temporary sandbox choices for one session and adopts the supplied preference under the current managed policy.
        params "Saved preference to adopt after clearing this session's temporary choices."
        returns "Effective session policy and runtime-owned session choices."
        notes {
            ///
            /// Accepts [`SessionSandboxResetSessionChoicesOptions`], including inputs added after [`SessionSandboxResetSessionChoicesParams`].
            /// Returns the expanded response, including fields added after the original result.
        }
        experimental(rpc) pub async fn reset_session_choices_with_options(&self, params: SessionSandboxResetSessionChoicesOptions) -> Result<SandboxSessionStateDetails, Error> => "session.sandbox.resetSessionChoices";

        /// Invokes a closed sandbox operation through the session's original authenticated attachment or AHP owner. Requires a trusted in-process host and a matching runtime-owned session binding. Never falls back to the local presentation session.
        params "Request for an admitted host to use its original remote sandbox owner."
        returns "Existing result of the sandbox operation on its original transport owner."
        experimental(rpc) pub(crate) async fn invoke_owned(&self, params: SessionSandboxInvokeOwnedParams) -> Result<SandboxInvokeOwnedResult, Error> => "session.sandbox.invokeOwned";

        /// Lists possible secret-bearing environment variables available to new sandboxed shells that are not already covered by credential masking. Uses local name rules and known-provider host suggestions, never returns secret values, and changes no settings or network permissions. Returns no suggestions while the session is not sandboxed.
        returns "Possible unconfigured secrets in the sandbox shell environment, sorted by variable name, with no secret values."
        experimental(rpc) pub async fn get_credential_suggestions(&self) -> Result<SandboxCredentialSuggestionsResult, Error> => "session.sandbox.getCredentialSuggestions";

        /// Disables sandboxing for the remainder of the current session and approves the referenced pending sandbox-bypass permission request. The request is rejected unless the exact request is still pending and the effective sandbox policy permits bypass.
        params "Request to disable sandboxing for the current session while resolving an active sandbox-bypass permission prompt."
        returns "Result of attempting to disable sandboxing for the current session."
        experimental(rpc) pub async fn disable_for_session(&self, params: SandboxDisableForSessionRequest) -> Result<SandboxDisableForSessionResult, Error> => "session.sandbox.disableForSession";

        /// Adds the path offered by a pending sandbox escalation permission request's sandboxPathGrant to the session's sandbox policy and approves the request, so the blocked operation re-runs inside the sandbox rather than outside it. The request is rejected unless the exact request is still pending, carries a sandboxPathGrant, and the grant still takes effect under the current managed policy. Does not persist the path; hosts that store sandbox settings save it themselves. To accept the grant without re-running a blocked shell command, use session.sandbox.grantPathWithoutRerunForRequest.
        params "Request to accept the sandbox path grant offered on an active sandbox escalation permission prompt."
        returns "Result of accepting a sandbox path grant."
        experimental(rpc) pub async fn grant_path_for_request(&self, params: SandboxGrantPathForRequestRequest) -> Result<SandboxGrantPathForRequestResult, Error> => "session.sandbox.grantPathForRequest";

        /// Like session.sandbox.grantPathForRequest, adds the path offered by a pending sandbox escalation permission request's sandboxPathGrant to the session's sandbox policy and approves the request, but does not re-run the blocked shell command: the tool returns the blocked run's result to the agent with a note saying what was granted, so steps that run already completed are not repeated. Offer it when the request's sandboxPathGrant has rerunMayRepeatSideEffects. Only shell command requests are accepted. Runtimes that predate this method reject it as method-not-found and leave the request pending, so a host never gets a re-run it did not ask for. The request is rejected unless the exact request is still pending, carries a sandboxPathGrant, and the grant still takes effect under the current managed policy. Does not persist the path; hosts that store sandbox settings save it themselves.
        params "Request to accept the sandbox path grant offered on an active sandbox escalation permission prompt."
        returns "Result of accepting a sandbox path grant."
        experimental(rpc) pub async fn grant_path_without_rerun_for_request(&self, params: SandboxGrantPathForRequestRequest) -> Result<SandboxGrantPathForRequestResult, Error> => "session.sandbox.grantPathWithoutRerunForRequest";

        /// Checks fresh sandbox admission against the session's existing enforcement owner.
        experimental(rpc) pub async fn ensure_enforcement_available(&self) -> Result<(), Error> => "session.sandbox.ensureEnforcementAvailable", discard serde::de::IgnoredAny;

        /// Resolves endpoint-specific egress under the session sandbox and retains the original proxy lease.
        params "Remote MCP endpoint and the host's existing proxy secret directory."
        returns "Session-owned remote MCP egress decision. A denial forbids connection."
        experimental(rpc) pub async fn get_remote_mcp_egress(&self, params: SessionSandboxGetRemoteMcpEgressParams) -> Result<SessionSandboxGetRemoteMcpEgressResult, Error> => "session.sandbox.getRemoteMcpEgress";

    }
}

impl<'a> SessionRpcSchedule<'a> {
    rpc_methods! { call_session(session);
        /// Lists the session's currently active scheduled prompts.
        returns "Snapshot of the currently active recurring prompts for this session."
        experimental(rpc) pub async fn list(&self) -> Result<ScheduleList, Error> => "session.schedule.list";

        /// Hydrates the native schedule registry from persisted session events.
        experimental(rpc) pub(crate) async fn hydrate(&self) -> Result<(), Error> => "session.schedule.hydrate", discard serde::de::IgnoredAny;

        /// Reports whether the session has an active self-paced scheduled prompt.
        returns "Whether the session currently has an active self-paced schedule."
        experimental(rpc) pub(crate) async fn has_self_paced(&self) -> Result<ScheduleHasSelfPacedResult, Error> => "session.schedule.hasSelfPaced";

        /// Registers a relative-interval scheduled prompt.
        params "Register a relative-interval scheduled prompt."
        returns "Result of registering or re-arming a scheduled prompt."
        experimental(rpc) pub(crate) async fn add(&self, params: ScheduleAddRequest) -> Result<ScheduleAddResult, Error> => "session.schedule.add";

        /// Registers a recurring cron scheduled prompt.
        params "Register a cron scheduled prompt."
        returns "Result of registering or re-arming a scheduled prompt."
        experimental(rpc) pub(crate) async fn add_cron(&self, params: ScheduleAddCronRequest) -> Result<ScheduleAddResult, Error> => "session.schedule.addCron";

        /// Registers an absolute-time scheduled prompt.
        params "Register an absolute-time scheduled prompt."
        returns "Result of registering or re-arming a scheduled prompt."
        experimental(rpc) pub(crate) async fn add_at(&self, params: ScheduleAddAtRequest) -> Result<ScheduleAddResult, Error> => "session.schedule.addAt";

        /// Registers a self-paced scheduled prompt.
        params "Register a self-paced scheduled prompt."
        returns "Result of registering or re-arming a scheduled prompt."
        experimental(rpc) pub(crate) async fn add_self_paced(&self, params: ScheduleAddSelfPacedRequest) -> Result<ScheduleAddResult, Error> => "session.schedule.addSelfPaced";

        /// Re-arms an active self-paced scheduled prompt.
        params "Re-arm a self-paced scheduled prompt."
        returns "Result of registering or re-arming a scheduled prompt."
        experimental(rpc) pub(crate) async fn rearm_self_paced(&self, params: ScheduleRearmSelfPacedRequest) -> Result<ScheduleAddResult, Error> => "session.schedule.rearmSelfPaced";

        /// Removes a scheduled prompt by id.
        params "Identifier of the scheduled prompt to remove."
        returns "Remove a scheduled prompt by id. The result entry is omitted if the id was unknown."
        experimental(rpc) pub async fn stop(&self, params: ScheduleStopRequest) -> Result<ScheduleStopResult, Error> => "session.schedule.stop";

    }
}

impl<'a> SessionRpcSettings<'a> {
    rpc_methods! { call_session(session);
        /// Returns a redacted snapshot of session runtime settings, with secrets and raw feature flags excluded. Internal: the runtime settings shape is a runtime-internal surface and is deliberately kept out of the public SDK, because consumers should not depend on the runtime's internal settings layout. It remains callable in-process and is expected to be reworked as the runtime internals are consolidated.
        returns "Redacted, serializable view of session runtime settings for SDK boundary consumers. Secrets and raw feature flags are intentionally excluded."
        experimental(rpc) pub(crate) async fn snapshot(&self) -> Result<SessionSettingsSnapshot, Error> => "session.settings.snapshot";

        /// Evaluates a named Rust-owned settings predicate without exposing raw feature flags. Internal: the raw feature-flag names and composition are runtime-internal, so this predicate-evaluation helper is kept out of the public SDK surface and is callable in-process only.
        params "Named Rust-owned settings predicate to evaluate for this session."
        returns "Result of evaluating a Rust-owned settings predicate."
        experimental(rpc) pub(crate) async fn evaluate_predicate(&self, params: SessionSettingsEvaluatePredicateRequest) -> Result<SessionSettingsEvaluatePredicateResult, Error> => "session.settings.evaluatePredicate";

    }
}

impl<'a> SessionRpcShell<'a> {
    rpc_methods! { call_session(session);
        /// Starts a shell command, returning an RPC error if it cannot be spawned. The command runs as the leader of its own process group (POSIX) or in a dedicated job object (Windows), so a forced termination — via "shell.kill", the request timeout, or session disposal — signals that whole group/job rather than only the direct child. Two gaps are worth planning for: a command that exits on its own does not trigger that teardown, and on POSIX a descendant that moves itself into a new session or process group (for example via "setsid") leaves the signalled group, so either can leave a background process running.
        params "Shell command to run, with optional working directory and timeout in milliseconds. Spawn failures return an RPC error."
        returns "Identifier of the spawned shell process, usable with shell.kill while the process is running."
        experimental(rpc) pub async fn exec(&self, params: ShellExecRequest) -> Result<ShellExecResult, Error> => "session.shell.exec";

        /// Sends a signal to a shell process previously started via "shell.exec". The signal targets the command's whole process group (POSIX) or job object (Windows), so descendants still in that group are signalled too, not just the direct child. On POSIX a descendant that moved itself into a new session or process group (for example via "setsid") is no longer in the signalled group and survives.
        params "Identifier of a process previously returned by \"shell.exec\" and the signal to send."
        returns "Indicates whether the signal was delivered; false if the process was unknown or already exited."
        experimental(rpc) pub async fn kill(&self, params: ShellKillRequest) -> Result<ShellKillResult, Error> => "session.shell.kill";

        /// Executes a user-requested shell command through the session runtime.
        params "User-requested shell command and cancellation handle."
        returns "Result of a user-requested shell command."
        experimental(rpc) pub async fn execute_user_requested(&self, params: ShellExecuteUserRequestedRequest) -> Result<UserRequestedShellCommandResult, Error> => "session.shell.executeUserRequested";

        /// Cancels a user-requested shell command by request ID.
        params "User-requested shell execution cancellation handle."
        returns "Cancellation result for a user-requested shell command."
        experimental(rpc) pub async fn cancel_user_requested(&self, params: ShellCancelUserRequestedRequest) -> Result<CancelUserRequestedShellCommandResult, Error> => "session.shell.cancelUserRequested";

    }
}

rpc_children! { SessionRpcSkills<'a>, session: dyn SessionRpcTarget;
    pub(crate) fn resources(&self) -> SessionRpcSkillsResources<'a> = "session.skills.resources.*";
}

impl<'a> SessionRpcSkills<'a> {
    rpc_methods! { call_session(session);
        /// Lists skills available to the session.
        returns "Skills available to the session, with their enabled state."
        experimental(rpc) pub async fn list(&self) -> Result<SkillList, Error> => "session.skills.list";

        /// Returns complete local skill definitions and load diagnostics from the session's canonical inventory. Ensures the inventory is loaded without a separate discovery or managed-policy ingestion. Provider-backed skills are not local definitions.
        returns "Local definitions and diagnostics from an admitted runtime session."
        experimental(rpc) pub async fn get_definitions(&self) -> Result<LocalSkillDefinitionList, Error> => "session.skills.getDefinitions";

        /// Returns the skills that have been invoked during this session.
        returns "Skills invoked during this session, ordered by invocation time (most recent last)."
        experimental(rpc) pub async fn get_invoked(&self) -> Result<SkillsGetInvokedResult, Error> => "session.skills.getInvoked";

        /// Enables a skill for the session.
        params "Name of the skill to enable for the session."
        experimental(rpc) pub async fn enable(&self, params: SkillsEnableRequest) -> Result<(), Error> => "session.skills.enable", discard serde::de::IgnoredAny;

        /// Disables a skill for the session.
        params "Name of the skill to disable for the session."
        experimental(rpc) pub async fn disable(&self, params: SkillsDisableRequest) -> Result<(), Error> => "session.skills.disable", discard serde::de::IgnoredAny;

        /// Reloads skill definitions for the session.
        returns "Diagnostics from reloading skill definitions, with warnings and errors as separate lists."
        experimental(rpc) pub async fn reload(&self) -> Result<SkillsLoadDiagnostics, Error> => "session.skills.reload";

        /// Returns diagnostics from the session's most recent skill load without reloading definitions or waiting for MCP discovery.
        returns "Diagnostics from reloading skill definitions, with warnings and errors as separate lists."
        experimental(rpc) pub async fn get_diagnostics(&self) -> Result<SkillsLoadDiagnostics, Error> => "session.skills.getDiagnostics";

        /// Ensures the session's skill definitions have been loaded from disk.
        experimental(rpc) pub async fn ensure_loaded(&self) -> Result<(), Error> => "session.skills.ensureLoaded", discard serde::de::IgnoredAny;

        /// Reads already published local and provider skill records without loading skills, reading settings, or publishing events. Returns an empty list before initialization publishes skills and preserves catalog order, visibility, and disabled entries.
        returns "Already published skill records without discovery or catalog refresh."
        experimental(rpc) pub(crate) async fn get_loaded_snapshot(&self) -> Result<SessionSkillsLoadedSnapshotResult, Error> => "session.skills.getLoadedSnapshot";

        /// Inspects full local and provider skill records under the selected session's discovery, activation, and managed policy. Preserves effective disabled identities and loader diagnostics without accepting caller paths or settings.
        returns "Full inventory under the selected session's discovery and activation policy."
        experimental(rpc) pub(crate) async fn inspect_inventory(&self) -> Result<SessionSkillsInspectInventoryResult, Error> => "session.skills.inspectInventory";

    }
}

impl<'a> SessionRpcSkillsResources<'a> {
    rpc_methods! { call_session(session);
        /// Installs a local or HTTPS skill definition or registers a skill directory under the selected session's profile and working directory. Reuses the canonical installer and refreshes the session-owned catalog.
        params "Install a skill with the selected session's profile and working directory."
        returns "The persisted result of a skill source installation."
        experimental(rpc) pub(crate) async fn install(&self, params: SessionSkillResourceInstallRequest) -> Result<SkillResourceInstallResult, Error> => "session.skills.resources.install";

        /// Removes a personal or project skill or unregisters a directory under the selected session's profile. Uses the full session-owned provider inventory for conservative disabled-identity cleanup.
        params "Remove a skill with the selected session's full inventory and profile."
        returns "The completed skill removal, with conservative disabled-state cleanup."
        experimental(rpc) pub(crate) async fn remove(&self, params: SessionSkillResourceRemoveRequest) -> Result<SkillResourceRemoveResult, Error> => "session.skills.resources.remove";

    }
}

impl<'a> SessionRpcTaskAnalytics<'a> {
    rpc_methods! { call_session(session);
        /// Judges an offline eval run's final task analytics unit before the host starts its process shutdown, and records how long that held the exit. A no-op unless the process opted in to offline eval capture. Requires the trusted in-process CLI host.
        experimental(rpc) pub(crate) async fn flush_before_exit(&self) -> Result<(), Error> => "session.taskAnalytics.flushBeforeExit", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcTasks<'a> {
    rpc_methods! { call_session(session);
        /// Starts a background agent task in the session.
        params "Agent type, prompt, name, and optional description and model override for the new task."
        returns "Identifier assigned to the newly started background agent task."
        experimental(rpc) pub async fn start_agent(&self, params: TasksStartAgentRequest) -> Result<TasksStartAgentResult, Error> => "session.tasks.startAgent";

        /// Lists background tasks tracked by the session.
        returns "Background tasks currently tracked by the session."
        experimental(rpc) pub async fn list(&self) -> Result<TaskList, Error> => "session.tasks.list";

        /// Registers a client-owned task, or reclaims an orphaned task belonging to the same extension principal.
        params "Registers or reclaims a client-owned task."
        returns "Result of registering or reclaiming a client-owned task."
        experimental(rpc) pub async fn register(&self, params: TasksRegisterRequest) -> Result<TasksRegisterResult, Error> => "session.tasks.register";

        /// Publishes generic progress or a terminal outcome for a client-owned task.
        params "Updates a client-owned task."
        returns "Result of publishing a client-owned task update."
        experimental(rpc) pub async fn update(&self, params: TasksUpdateRequest) -> Result<TasksUpdateResult, Error> => "session.tasks.update";

        /// Refreshes metadata for any detached background shells the runtime knows about.
        returns "Refresh metadata for any detached background shells the runtime knows about. Use after a long pause to pick up exit/output state for shells running outside the agent loop."
        experimental(rpc) pub async fn refresh(&self) -> Result<TasksRefreshResult, Error> => "session.tasks.refresh";

        /// Waits for all in-flight background tasks and any follow-up turns to settle.
        returns "Wait until all in-flight background tasks (agents + shells) and any follow-up turns scheduled by their completions have settled. Returns when the runtime is fully drained or after an internal timeout (default 10 minutes; configurable via COPILOT_TASK_WAIT_TIMEOUT_SECONDS)."
        experimental(rpc) pub async fn wait_for_pending(&self) -> Result<TasksWaitForPendingResult, Error> => "session.tasks.waitForPending";

        /// Returns progress information for a background task by ID.
        params "Identifier of the background task to fetch progress for."
        returns "Progress information for the task, or null when no task with that ID is tracked."
        experimental(rpc) pub async fn get_progress(&self, params: TasksGetProgressRequest) -> Result<TasksGetProgressResult, Error> => "session.tasks.getProgress";

        /// Reads a detached shell task's output after a cursor, optionally waiting for new output or for the shell to finish.
        params "Detached shell task to read output from, with an optional cursor and long-poll wait. waitMs defaults to zero (maximum 30000)."
        returns "Output a detached shell task wrote after the request cursor, with the cursor for the next read."
        experimental(rpc) pub async fn read_output(&self, params: TasksReadOutputRequest) -> Result<TasksReadOutputResult, Error> => "session.tasks.readOutput";

        /// Returns the first sync-waiting task that can currently be promoted to background mode.
        returns "The first sync-waiting task that can currently be promoted to background mode."
        experimental(rpc) pub async fn get_current_promotable(&self) -> Result<TasksGetCurrentPromotableResult, Error> => "session.tasks.getCurrentPromotable";

        /// Promotes an eligible synchronously-waited task so it continues running in the background.
        params "Identifier of the task to promote to background mode."
        returns "Indicates whether the task was successfully promoted to background mode."
        experimental(rpc) pub async fn promote_to_background(&self, params: TasksPromoteToBackgroundRequest) -> Result<TasksPromoteToBackgroundResult, Error> => "session.tasks.promoteToBackground";

        /// Atomically promotes the first promotable sync-waiting task to background mode and returns it.
        returns "The promoted task as it now exists in background mode, omitted if no promotable task was waiting."
        experimental(rpc) pub async fn promote_current_to_background(&self) -> Result<TasksPromoteCurrentToBackgroundResult, Error> => "session.tasks.promoteCurrentToBackground";

        /// Cancels a background task.
        params "Identifier of the background task to cancel."
        returns "Indicates whether the background task was successfully cancelled."
        experimental(rpc) pub async fn cancel(&self, params: TasksCancelRequest) -> Result<TasksCancelResult, Error> => "session.tasks.cancel";

        /// Removes a completed or cancelled background task from tracking.
        params "Identifier of the completed or cancelled task to remove from tracking."
        returns "Indicates whether the task was removed. False when the task does not exist or is still running/idle."
        experimental(rpc) pub async fn remove(&self, params: TasksRemoveRequest) -> Result<TasksRemoveResult, Error> => "session.tasks.remove";

        /// Sends a message to a background agent task.
        params "Identifier of the target agent task, message content, and optional sender agent ID."
        returns "Indicates whether the message was delivered, with an error message when delivery failed."
        experimental(rpc) pub async fn send_message(&self, params: TasksSendMessageRequest) -> Result<TasksSendMessageResult, Error> => "session.tasks.sendMessage";

    }
}

impl<'a> SessionRpcTelemetry<'a> {
    rpc_methods! { call_session(session);
        /// Gets the telemetry engagement ID currently associated with the session, when available.
        returns "Telemetry engagement ID for the session, when available."
        experimental(rpc) pub async fn get_engagement_id(&self) -> Result<SessionTelemetryEngagement, Error> => "session.telemetry.getEngagementId";

        /// Reloads local OpenTelemetry settings from this session's configuration directory. Retains runtime overrides, managed policy precedence, and the session's credential identity. Returns after the exporter update completes, or retains an outstanding managed-policy fence until its owner settles it.
        experimental(rpc) pub async fn reload(&self) -> Result<(), Error> => "session.telemetry.reload", discard serde::de::IgnoredAny;

        /// Sets feature override key/value pairs to attach to subsequent telemetry events for the session.
        params "Feature override key/value pairs to attach to subsequent telemetry events from this session."
        experimental(rpc) pub async fn set_feature_overrides(&self, params: TelemetrySetFeatureOverridesRequest) -> Result<(), Error> => "session.telemetry.setFeatureOverrides", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcTools<'a> {
    rpc_methods! { call_session(session);
        /// Executes one tool from the session's currently offered tool set through the native invocation pipeline.
        params "A tool name and arguments to execute through the session's native invocation pipeline."
        returns "Canonical result returned by a session tool."
        experimental(rpc) pub async fn execute(&self, params: ToolsExecuteRequest) -> Result<ToolResult, Error> => "session.tools.execute";

        /// Returns the Rust-owned built-in tool descriptors used to construct the session's offered tool set.
        params "Options controlling how Rust-owned built-in tool descriptors are materialized."
        returns "Rust-owned built-in tool descriptors for the session."
        experimental(rpc) pub async fn get_builtin_descriptors(&self, params: ToolsGetBuiltinDescriptorsRequest) -> Result<ToolsGetBuiltinDescriptorsResult, Error> => "session.tools.getBuiltinDescriptors";

        /// Projects a completed task_complete tool call into its label-safe session event payload.
        params "Task-completion tool arguments and final result used to build a label-safe session event payload."
        returns "Task completion notification with summary from the agent"
        experimental(rpc) pub async fn task_complete_event_data(&self, params: ToolsTaskCompleteEventDataRequest) -> Result<TaskCompleteData, Error> => "session.tools.taskCompleteEventData";

        /// Provides the result for a pending external tool call.
        params "Pending external tool call request ID, with the tool result or an error describing why it failed."
        returns "Indicates whether the external tool call result was handled successfully."
        experimental(rpc) pub async fn handle_pending_tool_call(&self, params: HandlePendingToolCallRequest) -> Result<HandlePendingToolCallResult, Error> => "session.tools.handlePendingToolCall";

        /// Reports progress for a pending external tool call as a tool.execution_progress event on its tool call. An empty message, or progress for an unknown or already completed request, is ignored.
        params "Pending external tool call request ID and a progress message for its running tool call."
        experimental(rpc) pub async fn report_progress(&self, params: ToolsReportProgressRequest) -> Result<(), Error> => "session.tools.reportProgress", discard serde::de::IgnoredAny;

        /// Lists the external tool calls of the session and its sub-agents that are still waiting for session.tools.handlePendingToolCall.
        returns "External tool calls still waiting for a result."
        experimental(rpc) pub async fn list_pending_requests(&self) -> Result<PendingExternalToolRequestList, Error> => "session.tools.listPendingRequests";

        /// Resolves, builds, and validates the runtime tool list for the session.
        returns "Resolve, build, and validate the runtime tool list for this session. Subagent sessions and consumer flows that need an initialized tool set before `send` invoke this. Default base-class implementation is a no-op for sessions that don't support tool validation."
        experimental(rpc) pub async fn initialize_and_validate(&self) -> Result<ToolsInitializeAndValidateResult, Error> => "session.tools.initializeAndValidate";

        /// Returns lightweight metadata for the session's currently initialized tools.
        returns "Current lightweight tool metadata snapshot for the session."
        experimental(rpc) pub async fn get_current_metadata(&self) -> Result<ToolsGetCurrentMetadataResult, Error> => "session.tools.getCurrentMetadata";

        /// Atomically replaces the complete externally implemented tool list supplied by the calling connection. Built-in, MCP/plugin, extension-discovered, subagent, and tools supplied by other connections remain unchanged.
        params "Complete externally implemented tool list for the calling connection. An empty list removes every tool previously supplied by that connection."
        returns "Empty result after replacing the calling connection's externally implemented tools."
        experimental(rpc) pub async fn set(&self, params: ToolsSetRequest) -> Result<ToolsSetResult, Error> => "session.tools.set";

        /// Returns the session's live subagent settings override, or the current persisted user settings when no override is active. Returns null in subagents when no settings block exists; defaults, model inheritance, and billing limits are not resolved. Persisted settings are loaded strictly, including before the first turn, and loading errors are reported. Reading does not change the session or persist settings. Read-modify-write with updateSubagentSettings is not atomic; writing back creates a live override that ignores later persisted changes until cleared.
        returns "Current configured subagent settings for the session, before resolving defaults or inheritance."
        experimental(rpc) pub async fn get_subagent_settings(&self) -> Result<ToolsGetSubagentSettingsResult, Error> => "session.tools.getSubagentSettings";

        /// Replaces the current session's complete live subagent settings override; nested fields are not merged. The override takes precedence over persisted user settings until cleared. Persisted user settings remain the source of truth for future sessions.
        params "Subagent settings to apply to the current session"
        returns "Empty result after applying subagent settings"
        experimental(rpc) pub async fn update_subagent_settings(&self, params: UpdateSubagentSettingsRequest) -> Result<ToolsUpdateSubagentSettingsResult, Error> => "session.tools.updateSubagentSettings";

    }
}

impl<'a> SessionRpcUi<'a> {
    rpc_methods! { call_session(session);
        /// Reads transient prompts and native service state for an attached conversation view.
        returns "Current transient prompts and native service state for an attached conversation view."
        experimental(rpc) pub async fn snapshot(&self) -> Result<UISnapshot, Error> => "session.ui.snapshot";

        /// Runs a transient no-tools model query against the current conversation context.
        params "Transient question to answer without adding it to conversation history."
        returns "Completed transient query. Ordered chunks and the terminal outcome are also delivered through `ui.ephemeral_query` session events while it runs."
        experimental(rpc) pub async fn ephemeral_query(&self, params: UIEphemeralQueryRequest) -> Result<UIEphemeralQueryResult, Error> => "session.ui.ephemeralQuery";

        /// Requests structured input from a UI-capable client.
        params "Prompt message and JSON schema describing the form fields to elicit from the user."
        returns "The elicitation response (accept with form values, decline, or cancel)"
        experimental(rpc) pub async fn elicitation(&self, params: UIElicitationRequest) -> Result<UIElicitationResponse, Error> => "session.ui.elicitation";

        /// Provides the user response for a pending elicitation request.
        params "Pending elicitation request ID and the user's response (accept/decline/cancel + form values)."
        returns "Indicates whether the elicitation response was accepted; false if it was already resolved by another client."
        experimental(rpc) pub async fn handle_pending_elicitation(&self, params: UIHandlePendingElicitationRequest) -> Result<UIElicitationResult, Error> => "session.ui.handlePendingElicitation";

        /// Records one positive or negative rating for a live Fusion feedback request in this session. Optional nonempty written detail is accepted only with a negative rating. Unknown, invalid, cross-session, and duplicate submissions return RPC errors. Returns null on success.
        params "Rate one live Fusion feedback request. Invalid, unknown, and duplicate submissions return RPC errors."
        experimental(rpc) pub async fn handle_pending_fusion_feedback(&self, params: SessionUiHandlePendingFusionFeedbackParams) -> Result<(), Error> => "session.ui.handlePendingFusionFeedback", discard serde::de::IgnoredAny;

        /// Adds nonempty written detail once to an already accepted negative Fusion rating in this session. Unknown, invalid, cross-session, premature, and duplicate submissions return RPC errors. Returns null on success.
        params "Add written detail once to an already accepted negative Fusion rating."
        experimental(rpc) pub async fn submit_fusion_feedback_detail(&self, params: SessionUiSubmitFusionFeedbackDetailParams) -> Result<(), Error> => "session.ui.submitFusionFeedbackDetail", discard serde::de::IgnoredAny;

        /// Resolves a pending elicitation request after direct interaction in the trusted in-process client or authenticated owning host. Only a response to the built-in ask_user tool becomes trusted human evidence; a decline or dismissal records the person's refusal, which grants nothing.
        params "Pending elicitation request ID and the user's response (accept/decline/cancel + form values)."
        returns "Indicates whether the elicitation response was accepted; false if it was already resolved by another client."
        experimental(rpc) pub(crate) async fn handle_human_ask_user(&self, params: UIHandlePendingElicitationRequest) -> Result<UIElicitationResult, Error> => "session.ui.handleHumanAskUser";

        /// Resolves a pending `user_input.requested` event with the user's response.
        params "Request ID of a pending `user_input.requested` event and the user's response."
        returns "Indicates whether the pending UI request was resolved by this call."
        experimental(rpc) pub async fn handle_pending_user_input(&self, params: UIHandlePendingUserInputRequest) -> Result<UIHandlePendingResult, Error> => "session.ui.handlePendingUserInput";

        /// Resolves a pending `user_input.requested` event with the user's response.
        params "Request ID of a pending `user_input.requested` event and the user's response."
        returns "Indicates whether the pending UI request was resolved by this call."
        notes {
            ///
            /// Accepts image-only or text-and-image answers without changing legacy response literals.
        }
        experimental(rpc) pub async fn handle_pending_user_input_with_images(&self, params: UIHandlePendingUserInputWithImagesRequest) -> Result<UIHandlePendingResult, Error> => "session.ui.handlePendingUserInput";

        /// Resolves a pending `user_input.requested` event after direct interaction in the trusted in-process client or authenticated owning host.
        params "Request ID of a pending `user_input.requested` event and the user's response."
        returns "Indicates whether the pending UI request was resolved by this call."
        experimental(rpc) pub(crate) async fn handle_human_user_input(&self, params: UIHandlePendingUserInputRequest) -> Result<UIHandlePendingResult, Error> => "session.ui.handleHumanUserInput";

        /// Resolves a pending `user_input.requested` event after direct interaction in the trusted in-process client or authenticated owning host.
        params "Request ID of a pending `user_input.requested` event and the user's response."
        returns "Indicates whether the pending UI request was resolved by this call."
        notes {
            ///
            /// Accepts image-only or text-and-image answers without changing legacy response literals.
        }
        experimental(rpc) pub(crate) async fn handle_human_user_input_with_images(&self, params: UIHandlePendingUserInputWithImagesRequest) -> Result<UIHandlePendingResult, Error> => "session.ui.handleHumanUserInput";

        /// Resolves a pending `sampling.requested` event with a sampling result, or rejects it.
        params "Request ID of a pending `sampling.requested` event and an optional sampling result payload (omit to reject)."
        returns "Indicates whether the pending UI request was resolved by this call."
        experimental(rpc) pub async fn handle_pending_sampling(&self, params: UIHandlePendingSamplingRequest) -> Result<UIHandlePendingResult, Error> => "session.ui.handlePendingSampling";

        /// Resolves a pending `auto_mode_switch.requested` event with the user's accept/decline decision.
        params "Request ID of a pending `auto_mode_switch.requested` event and the user's response."
        returns "Indicates whether the pending UI request was resolved by this call."
        experimental(rpc) pub async fn handle_pending_auto_mode_switch(&self, params: UIHandlePendingAutoModeSwitchRequest) -> Result<UIHandlePendingResult, Error> => "session.ui.handlePendingAutoModeSwitch";

        /// Resolves a pending `session_limits_exhausted.requested` event with the user's selected limit action.
        params "Request ID of a pending `session_limits_exhausted.requested` event and the user's selected limit action."
        returns "Indicates whether the pending UI request was resolved by this call."
        experimental(rpc) pub async fn handle_pending_session_limits_exhausted(&self, params: UIHandlePendingSessionLimitsExhaustedRequest) -> Result<UIHandlePendingResult, Error> => "session.ui.handlePendingSessionLimitsExhausted";

        /// Resolves a pending `exit_plan_mode.requested` event with the user's response.
        params "Request ID of a pending `exit_plan_mode.requested` event and the user's response."
        returns "Indicates whether the pending UI request was resolved by this call."
        experimental(rpc) pub async fn handle_pending_exit_plan_mode(&self, params: UIHandlePendingExitPlanModeRequest) -> Result<UIHandlePendingResult, Error> => "session.ui.handlePendingExitPlanMode";

        /// Resolves a pending `exit_plan_mode.requested` event after direct interaction in the trusted in-process client or authenticated owning host.
        params "Request ID of a pending `exit_plan_mode.requested` event and the user's response."
        returns "Indicates whether the pending UI request was resolved by this call."
        experimental(rpc) pub(crate) async fn handle_human_exit_plan_mode(&self, params: UIHandlePendingExitPlanModeRequest) -> Result<UIHandlePendingResult, Error> => "session.ui.handleHumanExitPlanMode";

        /// Registers an in-process handler for auto-mode-switch requests so the server bridge skips dispatch. Set `autoModeRecovery` to also handle Auto recovery consent offers.
        returns "Registers an in-process Auto-switch responder and suppresses server-bridge dispatch to avoid competing responders for the same requestId. When requested, also enrolls the responder for active-request Auto recovery and acknowledges support. Attach the actual listener separately through standard event subscriptions before starting a turn, and release the handle when the responder is removed."
        experimental(rpc) pub async fn register_direct_auto_mode_switch_handler(&self) -> Result<UIRegisterDirectAutoModeSwitchHandlerResult, Error> => "session.ui.registerDirectAutoModeSwitchHandler";

        /// Registers an in-process handler for auto-mode-switch requests so the server bridge skips dispatch. Set `autoModeRecovery` to also handle Auto recovery consent offers.
        params "Optional recovery-aware enrollment for an in-process Auto-switch handler."
        returns "Registers an in-process Auto-switch responder and suppresses server-bridge dispatch to avoid competing responders for the same requestId. When requested, also enrolls the responder for active-request Auto recovery and acknowledges support. Attach the actual listener separately through standard event subscriptions before starting a turn, and release the handle when the responder is removed."
        experimental(rpc) pub async fn register_direct_auto_mode_switch_handler_with_params(&self, params: UIRegisterDirectAutoModeSwitchHandlerRequest) -> Result<UIRegisterDirectAutoModeSwitchHandlerResult, Error> => "session.ui.registerDirectAutoModeSwitchHandler";

        /// Unregisters a previously-registered in-process auto-mode-switch handler by its opaque handle.
        params "Opaque handle previously returned by `registerDirectAutoModeSwitchHandler` to release."
        returns "Indicates whether the handle was active and the registration count was decremented."
        experimental(rpc) pub async fn unregister_direct_auto_mode_switch_handler(&self, params: UIUnregisterDirectAutoModeSwitchHandlerRequest) -> Result<UIUnregisterDirectAutoModeSwitchHandlerResult, Error> => "session.ui.unregisterDirectAutoModeSwitchHandler";

    }
}

impl<'a> SessionRpcUsage<'a> {
    rpc_methods! { call_session(session);
        /// Gets accumulated usage metrics for the session.
        returns "Accumulated session usage metrics, including premium request cost, token counts, model breakdown, and code-change totals."
        experimental(rpc) pub async fn get_metrics(&self) -> Result<UsageGetMetricsResult, Error> => "session.usage.getMetrics";

        /// Internal host-only replacement of absolute code-change totals reported by a relay host.
        params "Internal absolute code-change totals reported by the owning host."
        experimental(rpc) pub(crate) async fn set_code_changes(&self, params: SessionUsageSetCodeChangesParams) -> Result<(), Error> => "session.usage.setCodeChanges", discard serde::de::IgnoredAny;

    }
}

impl<'a> SessionRpcVisibility<'a> {
    rpc_methods! { call_session(session);
        /// Returns the session's current Mission Control sharing status and shareable GitHub URL. Reflects whether the synced session is visible to repository readers ("repo") or restricted to its creator and collaborators ("unshared").
        returns "Current sharing status and shareable GitHub URL for a session."
        experimental(rpc) pub async fn get(&self) -> Result<VisibilityGetResult, Error> => "session.visibility.get";

        /// Sets the session's Mission Control sharing status, controlling whether the synced session is visible to repository readers. Returns the effective status and shareable GitHub URL after the change.
        params "Desired sharing status for the session."
        returns "Effective sharing status and shareable GitHub URL after updating session visibility."
        experimental(rpc) pub async fn set(&self, params: VisibilitySetRequest) -> Result<VisibilitySetResult, Error> => "session.visibility.set";

    }
}

rpc_children! { SessionRpcWorkflow<'a>, session: dyn SessionRpcTarget;
    pub fn journal(&self) -> SessionRpcWorkflowJournal<'a> = "session.workflow.journal.*";
}

impl<'a> SessionRpcWorkflow<'a> {
    rpc_methods! { call_session(session);
        /// Runs a registered dynamic workflow by name at the top level.
        params "Parameters for invoking a registered workflow."
        returns "Complete current or terminal workflow run envelope."
        experimental(rpc) pub async fn run(&self, params: WorkflowRunRequest) -> Result<WorkflowRunResult, Error> => "session.workflow.run";

        /// Resumes a dynamic workflow run using its persisted name, arguments, journal, and accounting.
        params "Parameters for resuming a workflow run from its persisted identity."
        returns "Resolved persisted workflow identity and resumed run envelope."
        experimental(rpc) pub async fn resume(&self, params: WorkflowResumeRequest) -> Result<WorkflowResumeResult, Error> => "session.workflow.resume";

        /// Internal tool-originated dynamic workflow invocation.
        params "Internal parameters for invoking a registered workflow from a tool."
        returns "Complete current or terminal workflow run envelope."
        experimental(rpc) pub(crate) async fn run_from_tool(&self, params: WorkflowToolRunRequest) -> Result<WorkflowRunResult, Error> => "session.workflow.runFromTool";

        /// Internal tool-originated dynamic workflow resume.
        params "Internal parameters for resuming a workflow run from a tool."
        returns "Resolved persisted workflow identity and resumed run envelope."
        experimental(rpc) pub(crate) async fn resume_from_tool(&self, params: WorkflowToolResumeRequest) -> Result<WorkflowResumeResult, Error> => "session.workflow.resumeFromTool";

        /// Gets the current or settled envelope for a dynamic workflow run.
        params "Parameters for retrieving a workflow run."
        returns "Complete current or terminal workflow run envelope."
        experimental(rpc) pub async fn get_run(&self, params: WorkflowGetRunRequest) -> Result<WorkflowRunResult, Error> => "session.workflow.getRun";

        /// Lists durable dynamic workflow runs for this session in creation order.
        params "Parameters for paging workflow runs."
        returns "A page of workflow runs in durable creation order."
        experimental(rpc) pub async fn list_runs(&self, params: WorkflowListRunsRequest) -> Result<WorkflowListRunsResult, Error> => "session.workflow.listRuns";

        /// Gets durable and live observability detail for one dynamic workflow run.
        params "Parameters for retrieving a workflow run."
        returns "Full workflow run observability detail."
        experimental(rpc) pub async fn get_run_detail(&self, params: WorkflowGetRunRequest) -> Result<WorkflowRunDetail, Error> => "session.workflow.getRunDetail";

        /// Pages durable progress for one dynamic workflow run.
        params "Parameters for paging workflow progress."
        returns "A bidirectional page of workflow progress."
        experimental(rpc) pub async fn get_run_progress(&self, params: WorkflowGetRunProgressRequest) -> Result<WorkflowProgressPage, Error> => "session.workflow.getRunProgress";

        /// Requests cancellation of a dynamic workflow run and returns its run envelope.
        params "Parameters for cancelling a workflow run."
        returns "Complete current or terminal workflow run envelope."
        experimental(rpc) pub async fn cancel(&self, params: WorkflowCancelRequest) -> Result<WorkflowRunResult, Error> => "session.workflow.cancel";

        /// Pauses a running dynamic workflow and returns its settled run envelope.
        params "Parameters for pausing a running workflow."
        returns "Complete current or terminal workflow run envelope."
        experimental(rpc) pub async fn pause(&self, params: WorkflowPauseRequest) -> Result<WorkflowRunResult, Error> => "session.workflow.pause";

        /// Atomically pauses an owned dynamic workflow attempt at a durable checkpoint.
        params "Parameters for an owned durable pause checkpoint."
        experimental(rpc) pub(crate) async fn pause_at_checkpoint(&self, params: WorkflowPauseCheckpointRequest) -> Result<WorkflowPauseCheckpointResult, Error> => "session.workflow.pauseAtCheckpoint";

        /// Records a batch of ordered dynamic workflow progress lines.
        params "Parameters for recording workflow progress."
        returns "Acknowledgement that a workflow request was accepted."
        experimental(rpc) pub async fn log(&self, params: WorkflowLogRequest) -> Result<WorkflowAckResult, Error> => "session.workflow.log";

        /// Runs one dynamic-workflow-scoped subagent and returns its result.
        params "Parameters for one workflow-scoped subagent call."
        returns "Result of one workflow-scoped subagent call."
        experimental(rpc) pub async fn agent(&self, params: WorkflowAgentRequest) -> Result<WorkflowAgentResult, Error> => "session.workflow.agent";

    }
}

impl<'a> SessionRpcWorkflowJournal<'a> {
    rpc_methods! { call_session(session);
        /// Reads a memoized dynamic workflow journal entry.
        params "Parameters for reading a workflow journal entry."
        returns "Result of reading a workflow journal entry."
        experimental(rpc) pub async fn get(&self, params: WorkflowJournalGetRequest) -> Result<WorkflowJournalGetResult, Error> => "session.workflow.journal.get";

        /// Stores a memoized dynamic workflow journal entry.
        params "Parameters for storing a workflow journal entry."
        returns "Acknowledgement that a workflow request was accepted."
        experimental(rpc) pub async fn put(&self, params: WorkflowJournalPutRequest) -> Result<WorkflowAckResult, Error> => "session.workflow.journal.put";

    }
}

impl<'a> SessionRpcWorkspaces<'a> {
    rpc_methods! { call_session(session);
        /// Gets current workspace metadata for the session.
        returns "Current workspace metadata for the session, including its absolute filesystem path when available."
        experimental(rpc) pub async fn get_workspace(&self) -> Result<WorkspacesGetWorkspaceResult, Error> => "session.workspaces.getWorkspace";

        /// Updates workspace metadata for a local session and returns the refreshed workspace.
        params "Workspace metadata fields to update."
        returns "Current workspace metadata for the session, including its absolute filesystem path when available."
        experimental(rpc) pub async fn update_metadata(&self, params: WorkspacesUpdateMetadataRequest) -> Result<WorkspacesGetWorkspaceResult, Error> => "session.workspaces.updateMetadata";

        /// Ensures a local session workspace exists and returns it.
        params "Optional session context used when creating a local workspace."
        returns "Current workspace metadata for the session, including its absolute filesystem path when available."
        experimental(rpc) pub async fn ensure(&self, params: WorkspacesEnsureRequest) -> Result<WorkspacesGetWorkspaceResult, Error> => "session.workspaces.ensure";

        /// Lists files stored in the session workspace files directory.
        returns "Relative paths of files stored in the session workspace files directory."
        experimental(rpc) pub async fn list_files(&self) -> Result<WorkspacesListFilesResult, Error> => "session.workspaces.listFiles";

        /// Reads a file from the session workspace files directory.
        params "Relative path of the workspace file to read."
        returns "Contents of the requested workspace file as a UTF-8 string."
        experimental(rpc) pub async fn read_file(&self, params: WorkspacesReadFileRequest) -> Result<WorkspacesReadFileResult, Error> => "session.workspaces.readFile";

        /// Creates or overwrites a file in the session workspace files directory.
        params "Relative path and UTF-8 content for the workspace file to create or overwrite."
        experimental(rpc) pub async fn create_file(&self, params: WorkspacesCreateFileRequest) -> Result<(), Error> => "session.workspaces.createFile", discard serde::de::IgnoredAny;

        /// Returns metadata for a file or directory in the session workspace files directory.
        params "Relative path of the workspace file or directory to inspect."
        returns "Filesystem metadata for a path in the session workspace files directory."
        experimental(rpc) pub async fn stat_file(&self, params: WorkspacesStatFileRequest) -> Result<WorkspacesStatFileResult, Error> => "session.workspaces.statFile";

        /// Creates a directory in the session workspace files directory.
        params "Directory to create within the session workspace files directory."
        experimental(rpc) pub async fn create_directory(&self, params: WorkspacesCreateDirectoryRequest) -> Result<(), Error> => "session.workspaces.createDirectory", discard serde::de::IgnoredAny;

        /// Removes a file or directory from the session workspace files directory.
        params "File or directory to remove from the session workspace files directory."
        experimental(rpc) pub async fn remove_path(&self, params: WorkspacesRemovePathRequest) -> Result<(), Error> => "session.workspaces.removePath", discard serde::de::IgnoredAny;

        /// Renames a file or directory within the session workspace files directory.
        params "Source and destination paths for a rename within the session workspace files directory."
        experimental(rpc) pub async fn rename_path(&self, params: WorkspacesRenamePathRequest) -> Result<(), Error> => "session.workspaces.renamePath", discard serde::de::IgnoredAny;

        /// Lists workspace checkpoints in chronological order.
        returns "Workspace checkpoints in chronological order; empty when the workspace is not enabled."
        experimental(rpc) pub async fn list_checkpoints(&self) -> Result<WorkspacesListCheckpointsResult, Error> => "session.workspaces.listCheckpoints";

        /// Reads the content of a workspace checkpoint by number.
        params "Checkpoint number to read."
        returns "Checkpoint content as a UTF-8 string, or null when the checkpoint or workspace is missing."
        experimental(rpc) pub async fn read_checkpoint(&self, params: WorkspacesReadCheckpointRequest) -> Result<WorkspacesReadCheckpointResult, Error> => "session.workspaces.readCheckpoint";

        /// Adds a compaction summary checkpoint to the local session workspace.
        params "Compaction summary checkpoint to persist."
        returns "Persisted summary metadata and refreshed workspace metadata."
        experimental(rpc) pub async fn add_summary(&self, params: WorkspacesAddSummaryRequest) -> Result<WorkspacesAddSummaryResult, Error> => "session.workspaces.addSummary";

        /// Truncates local workspace compaction summaries after a rollback.
        params "Rollback point for local workspace summaries."
        returns "Current workspace metadata for the session, including its absolute filesystem path when available."
        experimental(rpc) pub async fn truncate_summaries(&self, params: WorkspacesTruncateSummariesRequest) -> Result<WorkspacesGetWorkspaceResult, Error> => "session.workspaces.truncateSummaries";

        /// Reads the autopilot objective state file from the local session workspace.
        returns "Autopilot objective file content, or null when missing."
        experimental(rpc) pub async fn read_autopilot_objective(&self) -> Result<WorkspacesReadAutopilotObjectiveResult, Error> => "session.workspaces.readAutopilotObjective";

        /// Writes the autopilot objective state file in the local session workspace.
        params "Autopilot objective file content to persist."
        returns "Result of writing the autopilot objective file."
        experimental(rpc) pub async fn write_autopilot_objective(&self, params: WorkspacesWriteAutopilotObjectiveRequest) -> Result<WorkspacesWriteAutopilotObjectiveResult, Error> => "session.workspaces.writeAutopilotObjective";

        /// Deletes the autopilot objective state file from the local session workspace.
        returns "Result of deleting the autopilot objective file."
        experimental(rpc) pub async fn delete_autopilot_objective(&self) -> Result<WorkspacesDeleteAutopilotObjectiveResult, Error> => "session.workspaces.deleteAutopilotObjective";

        /// Checks whether the local session workspace has an autopilot objective state file.
        returns "Whether the autopilot objective file exists."
        experimental(rpc) pub async fn autopilot_objective_exists(&self) -> Result<WorkspacesAutopilotObjectiveExistsResult, Error> => "session.workspaces.autopilotObjectiveExists";

        /// Saves pasted content as a UTF-8 file in the session workspace.
        params "Pasted content to save as a UTF-8 file in the session workspace."
        returns "Descriptor for the saved paste file, or null when the workspace is unavailable."
        experimental(rpc) pub async fn save_large_paste(&self, params: WorkspacesSaveLargePasteRequest) -> Result<WorkspacesSaveLargePasteResult, Error> => "session.workspaces.saveLargePaste";

        /// Computes a diff for the session workspace. Never rejects for a busy session: a `session`-mode diff that cannot read the session's file-change captures falls back to an unstaged git diff with `isFallback: true` and reports why in `unavailableReason`.
        params "Parameters for computing a workspace diff."
        returns "Workspace diff result for the requested mode."
        experimental(rpc) pub async fn diff(&self, params: WorkspacesDiffRequest) -> Result<WorkspaceDiffResult, Error> => "session.workspaces.diff";

    }
}
