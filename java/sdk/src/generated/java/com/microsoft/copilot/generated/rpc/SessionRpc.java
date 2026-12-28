/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;
import com.microsoft.copilot.generated.SessionEvent;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;

/**
 * Typed client for session-scoped RPC methods.
 * <p>
 * Provides strongly-typed access to all session-level API namespaces.
 * The {@code sessionId} is injected automatically into every call.
 * <p>
 * Obtain an instance by calling {@code new SessionRpc(caller, sessionId)}.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionRpc {

    private final RpcCaller caller;
    private final String sessionId;

    /** API methods for the {@code persistence} namespace. */
    final SessionPersistenceApi persistence;
    /** API methods for the {@code extensions} namespace. */
    public final SessionExtensionsApi extensions;
    /** API methods for the {@code plugins} namespace. */
    public final SessionPluginsApi plugins;
    /** API methods for the {@code name} namespace. */
    public final SessionNameApi name;
    /** API methods for the {@code model} namespace. */
    public final SessionModelApi model;
    /** API methods for the {@code mcp} namespace. */
    public final SessionMcpApi mcp;
    /** API methods for the {@code eventLog} namespace. */
    public final SessionEventLogApi eventLog;
    /** API methods for the {@code remote} namespace. */
    public final SessionRemoteApi remote;
    /** API methods for the {@code management} namespace. */
    public final SessionManagementApi management;
    /** API methods for the {@code providers} namespace. */
    public final SessionProvidersApi providers;
    /** API methods for the {@code sandbox} namespace. */
    public final SessionSandboxApi sandbox;
    /** API methods for the {@code gitHubAuth} namespace. */
    public final SessionGitHubAuthApi gitHubAuth;
    /** API methods for the {@code account} namespace. */
    public final SessionAccountApi account;
    /** API methods for the {@code debug} namespace. */
    public final SessionDebugApi debug;
    /** API methods for the {@code canvas} namespace. */
    public final SessionCanvasApi canvas;
    /** API methods for the {@code canvasSource} namespace. */
    final SessionCanvasSourceApi canvasSource;
    /** API methods for the {@code workflow} namespace. */
    public final SessionWorkflowApi workflow;
    /** API methods for the {@code featureFlags} namespace. */
    public final SessionFeatureFlagsApi featureFlags;
    /** API methods for the {@code dynamicContext} namespace. */
    public final SessionDynamicContextApi dynamicContext;
    /** API methods for the {@code mode} namespace. */
    public final SessionModeApi mode;
    /** API methods for the {@code plan} namespace. */
    public final SessionPlanApi plan;
    /** API methods for the {@code workspaces} namespace. */
    public final SessionWorkspacesApi workspaces;
    /** API methods for the {@code autopilotObjective} namespace. */
    public final SessionAutopilotObjectiveApi autopilotObjective;
    /** API methods for the {@code autopilot} namespace. */
    final SessionAutopilotApi autopilot;
    /** API methods for the {@code completions} namespace. */
    public final SessionCompletionsApi completions;
    /** API methods for the {@code instructions} namespace. */
    public final SessionInstructionsApi instructions;
    /** API methods for the {@code customizations} namespace. */
    public final SessionCustomizationsApi customizations;
    /** API methods for the {@code fleet} namespace. */
    public final SessionFleetApi fleet;
    /** API methods for the {@code agent} namespace. */
    public final SessionAgentApi agent;
    /** API methods for the {@code tasks} namespace. */
    public final SessionTasksApi tasks;
    /** API methods for the {@code skills} namespace. */
    public final SessionSkillsApi skills;
    /** API methods for the {@code diagnostics} namespace. */
    public final SessionDiagnosticsApi diagnostics;
    /** API methods for the {@code connectors} namespace. */
    public final SessionConnectorsApi connectors;
    /** API methods for the {@code managedSettings} namespace. */
    public final SessionManagedSettingsApi managedSettings;
    /** API methods for the {@code provider} namespace. */
    public final SessionProviderApi provider;
    /** API methods for the {@code options} namespace. */
    public final SessionOptionsApi options;
    /** API methods for the {@code host} namespace. */
    final SessionHostApi host;
    /** API methods for the {@code lsp} namespace. */
    public final SessionLspApi lsp;
    /** API methods for the {@code tools} namespace. */
    public final SessionToolsApi tools;
    /** API methods for the {@code memory} namespace. */
    public final SessionMemoryApi memory;
    /** API methods for the {@code index} namespace. */
    public final SessionIndexApi index;
    /** API methods for the {@code commands} namespace. */
    public final SessionCommandsApi commands;
    /** API methods for the {@code taskAnalytics} namespace. */
    final SessionTaskAnalyticsApi taskAnalytics;
    /** API methods for the {@code telemetry} namespace. */
    public final SessionTelemetryApi telemetry;
    /** API methods for the {@code capabilities} namespace. */
    final SessionCapabilitiesApi capabilities;
    /** API methods for the {@code ui} namespace. */
    public final SessionUiApi ui;
    /** API methods for the {@code permissions} namespace. */
    public final SessionPermissionsApi permissions;
    /** API methods for the {@code metadata} namespace. */
    public final SessionMetadataApi metadata;
    /** API methods for the {@code settings} namespace. */
    final SessionSettingsApi settings;
    /** API methods for the {@code contentExclusion} namespace. */
    public final SessionContentExclusionApi contentExclusion;
    /** API methods for the {@code shell} namespace. */
    public final SessionShellApi shell;
    /** API methods for the {@code history} namespace. */
    public final SessionHistoryApi history;
    /** API methods for the {@code queue} namespace. */
    public final SessionQueueApi queue;
    /** API methods for the {@code usage} namespace. */
    public final SessionUsageApi usage;
    /** API methods for the {@code limitPrediction} namespace. */
    public final SessionLimitPredictionApi limitPrediction;
    /** API methods for the {@code nextActionPrediction} namespace. */
    public final SessionNextActionPredictionApi nextActionPrediction;
    /** API methods for the {@code visibility} namespace. */
    public final SessionVisibilityApi visibility;
    /** API methods for the {@code schedule} namespace. */
    public final SessionScheduleApi schedule;
    /** API methods for the {@code prAuto} namespace. */
    final SessionPrAutoApi prAuto;
    /** API methods for the {@code cafeMetrics} namespace. */
    final SessionCafeMetricsApi cafeMetrics;
    /** API methods for the {@code mcpSource} namespace. */
    final SessionMcpSourceApi mcpSource;
    /** API methods for the {@code research} namespace. */
    final SessionResearchApi research;
    /** API methods for the {@code github} namespace. */
    final SessionGithubApi github;

    /**
     * Creates a new session RPC client.
     *
     * @param caller    the RPC transport function (e.g., {@code jsonRpcClient::invoke})
     * @param sessionId the session ID to inject into every request
     */
    public SessionRpc(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
        this.persistence = new SessionPersistenceApi(caller, sessionId);
        this.extensions = new SessionExtensionsApi(caller, sessionId);
        this.plugins = new SessionPluginsApi(caller, sessionId);
        this.name = new SessionNameApi(caller, sessionId);
        this.model = new SessionModelApi(caller, sessionId);
        this.mcp = new SessionMcpApi(caller, sessionId);
        this.eventLog = new SessionEventLogApi(caller, sessionId);
        this.remote = new SessionRemoteApi(caller, sessionId);
        this.management = new SessionManagementApi(caller, sessionId);
        this.providers = new SessionProvidersApi(caller, sessionId);
        this.sandbox = new SessionSandboxApi(caller, sessionId);
        this.gitHubAuth = new SessionGitHubAuthApi(caller, sessionId);
        this.account = new SessionAccountApi(caller, sessionId);
        this.debug = new SessionDebugApi(caller, sessionId);
        this.canvas = new SessionCanvasApi(caller, sessionId);
        this.canvasSource = new SessionCanvasSourceApi(caller, sessionId);
        this.workflow = new SessionWorkflowApi(caller, sessionId);
        this.featureFlags = new SessionFeatureFlagsApi(caller, sessionId);
        this.dynamicContext = new SessionDynamicContextApi(caller, sessionId);
        this.mode = new SessionModeApi(caller, sessionId);
        this.plan = new SessionPlanApi(caller, sessionId);
        this.workspaces = new SessionWorkspacesApi(caller, sessionId);
        this.autopilotObjective = new SessionAutopilotObjectiveApi(caller, sessionId);
        this.autopilot = new SessionAutopilotApi(caller, sessionId);
        this.completions = new SessionCompletionsApi(caller, sessionId);
        this.instructions = new SessionInstructionsApi(caller, sessionId);
        this.customizations = new SessionCustomizationsApi(caller, sessionId);
        this.fleet = new SessionFleetApi(caller, sessionId);
        this.agent = new SessionAgentApi(caller, sessionId);
        this.tasks = new SessionTasksApi(caller, sessionId);
        this.skills = new SessionSkillsApi(caller, sessionId);
        this.diagnostics = new SessionDiagnosticsApi(caller, sessionId);
        this.connectors = new SessionConnectorsApi(caller, sessionId);
        this.managedSettings = new SessionManagedSettingsApi(caller, sessionId);
        this.provider = new SessionProviderApi(caller, sessionId);
        this.options = new SessionOptionsApi(caller, sessionId);
        this.host = new SessionHostApi(caller, sessionId);
        this.lsp = new SessionLspApi(caller, sessionId);
        this.tools = new SessionToolsApi(caller, sessionId);
        this.memory = new SessionMemoryApi(caller, sessionId);
        this.index = new SessionIndexApi(caller, sessionId);
        this.commands = new SessionCommandsApi(caller, sessionId);
        this.taskAnalytics = new SessionTaskAnalyticsApi(caller, sessionId);
        this.telemetry = new SessionTelemetryApi(caller, sessionId);
        this.capabilities = new SessionCapabilitiesApi(caller, sessionId);
        this.ui = new SessionUiApi(caller, sessionId);
        this.permissions = new SessionPermissionsApi(caller, sessionId);
        this.metadata = new SessionMetadataApi(caller, sessionId);
        this.settings = new SessionSettingsApi(caller, sessionId);
        this.contentExclusion = new SessionContentExclusionApi(caller, sessionId);
        this.shell = new SessionShellApi(caller, sessionId);
        this.history = new SessionHistoryApi(caller, sessionId);
        this.queue = new SessionQueueApi(caller, sessionId);
        this.usage = new SessionUsageApi(caller, sessionId);
        this.limitPrediction = new SessionLimitPredictionApi(caller, sessionId);
        this.nextActionPrediction = new SessionNextActionPredictionApi(caller, sessionId);
        this.visibility = new SessionVisibilityApi(caller, sessionId);
        this.schedule = new SessionScheduleApi(caller, sessionId);
        this.prAuto = new SessionPrAutoApi(caller, sessionId);
        this.cafeMetrics = new SessionCafeMetricsApi(caller, sessionId);
        this.mcpSource = new SessionMcpSourceApi(caller, sessionId);
        this.research = new SessionResearchApi(caller, sessionId);
        this.github = new SessionGithubApi(caller, sessionId);
    }

    /**
     * Suspends the session while preserving persisted state for later resume.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> suspend() {
        return suspend(null);
    }

    /**
     * Suspends the session while preserving persisted state for later resume.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> suspend(SessionSuspendParams params) {
        return caller.invoke("session.suspend", RpcMapper.optionalSessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Retains the active session for a subscribed view without creating, resuming, or copying it. Editors and other SDK clients use this while a view outlives its original connection owner. The token belongs to this connection and session generation. Connection teardown releases it automatically.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionViewRetainResult> retainView() {
        return caller.invoke("session.retainView", java.util.Map.of("sessionId", this.sessionId), SessionViewRetainResult.class);
    }

    /**
     * Releases one view retention from the original connection and session generation. Unknown tokens, tokens owned by another connection, and tokens from an older generation return released false. Explicit session close and deletion keep their existing behavior.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionViewReleaseResult> releaseView(SessionReleaseViewParams params) {
        return caller.invoke("session.releaseView", RpcMapper.sessionParams(params, this.sessionId), SessionViewReleaseResult.class);
    }

    /**
     * Sends a user message to the session and returns its message ID.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSendResult> send(SessionSendParams params) {
        return caller.invoke("session.send", RpcMapper.sessionParams(params, this.sessionId), SessionSendResult.class);
    }

    /**
     * Submits one message through normal admission and waits for its request-owned completion. Returns the exact root assistant event, or an explicit aborted/no-response outcome. Cancelling or timing out the wait does not abort agent work. Unsupported execution hosts reject the method before admitting the message.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SendAndWaitResult> sendAndWait(SessionSendAndWaitParams params) {
        return caller.invoke("session.sendAndWait", RpcMapper.sessionParams(params, this.sessionId), SendAndWaitResult.class);
    }

    /**
     * Appends messages in order and runs one agent turn over the resulting history. An empty batch runs over existing history. The owning in-process SDK host may mix user prompts with system and developer instructions on supported BYOK routes: OpenAI Chat Completions and Responses, Anthropic Messages, and Gemini Interactions. Instructions are stored in history unless their `lifetime` is `turn`, which limits them to the turn the batch starts. Mixed batches require at least one user prompt and cannot steer an in-flight turn. Remote-backed (Mission Control) sessions do not support this method.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSendMessagesResult> sendMessages(SessionSendMessagesParams params) {
        return caller.invoke("session.sendMessages", RpcMapper.sessionParams(params, this.sessionId), SessionSendMessagesResult.class);
    }

    /**
     * Queues or sends an internal system notification to the session according to its passive policy.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> sendSystemNotification(SessionSendSystemNotificationParams params) {
        return caller.invoke("session.sendSystemNotification", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Aborts the current agent turn.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionAbortResult> abort(SessionAbortParams params) {
        return caller.invoke("session.abort", RpcMapper.sessionParams(params, this.sessionId), SessionAbortResult.class);
    }

    /**
     * Escalates the current or most recent Auto/Fusion turn to a stronger pre-minted model or plan, aborting it if running, and dispatches a continuation handoff turn.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionEscalateResult> escalate(SessionEscalateParams params) {
        return caller.invoke("session.escalate", RpcMapper.sessionParams(params, this.sessionId), SessionEscalateResult.class);
    }

    /**
     * Interrupts the current main agent turn while leaving running background work (subagents, sidekicks, and promoted attached shells) alive. No-op when the main loop is not processing.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionInterruptMainTurnResult> interruptMainTurn(SessionInterruptMainTurnParams params) {
        return caller.invoke("session.interruptMainTurn", RpcMapper.sessionParams(params, this.sessionId), SessionInterruptMainTurnResult.class);
    }

    /**
     * Cancels every running background agent (task-registry subagents plus sidekick agents) without interrupting the main agent loop. Stops attached background shells, including promoted shells, started by cancelled task-registry agents or their descendants. Detached shells and shells belonging to unrelated agents are left running.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Long> cancelAllBackgroundAgents() {
        return caller.invoke("session.cancelAllBackgroundAgents", java.util.Map.of("sessionId", this.sessionId), Long.class);
    }

    /**
     * Shuts down the session and persists its final state. Awaits any deferred sessionEnd hooks before resolving so user-supplied hook scripts complete before the runtime tears down.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> shutdown(SessionShutdownParams params) {
        return caller.invoke("session.shutdown", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Emits a user-visible session log event.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionLogResult> log(SessionLogParams params) {
        return caller.invoke("session.log", RpcMapper.sessionParams(params, this.sessionId), SessionLogResult.class);
    }

}

/**
 * Internal request-correlated completion of one submitted message.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SendAndWaitResult(
    /** Identifier assigned to the submitted user message. */
    @JsonProperty("messageId") String messageId,
    /** The exact existing root assistant event owned by this request. Absent when the request completed without an assistant response. */
    @JsonProperty("response") SessionEvent response,
    /** Whether the request was aborted or removed before completing normally. */
    @JsonProperty("aborted") Boolean aborted,
    /** Existing event at the completion boundary. SDK helpers drain its synchronous subscriber delivery before returning. Absent for quiet queue removal. */
    @JsonProperty("completionEventId") String completionEventId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
     * @return a new builder
     * @since 2.0.0
     */
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    public static final class Builder {
        private Builder() {}
        private String messageId;
        private SessionEvent response;
        private Boolean aborted;
        private String completionEventId;

        /**
         * Sets the {@code messageId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder messageId(String value) {
            this.messageId = value;
            return this;
        }

        /**
         * Sets the {@code response} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder response(SessionEvent value) {
            this.response = value;
            return this;
        }

        /**
         * Sets the {@code aborted} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder aborted(Boolean value) {
            this.aborted = value;
            return this;
        }

        /**
         * Sets the {@code completionEventId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder completionEventId(String value) {
            this.completionEventId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SendAndWaitResult build() {
            return new SendAndWaitResult(WireJson.required(messageId, "messageId"), response, WireJson.required(aborted, "aborted"), completionEventId);
        }
    }
}

/**
 * Releases one view retention acquired by this connection for this session generation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionReleaseViewParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The token returned by session.retainView on the original connection. */
    @JsonProperty("retentionId") Long retentionId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
     * @return a new builder
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static final class Builder {
        private Builder() {}
        private String sessionId;
        private Long retentionId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code retentionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder retentionId(Long value) {
            this.retentionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionReleaseViewParams build() {
            return new SessionReleaseViewParams(sessionId, WireJson.required(retentionId, "retentionId"));
        }
    }
}

/**
 * Parameters for sending a user message to the session
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSendAndWaitParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Overrides the maximum logical model turns for this request. Zero permits no model turns; needing another turn after the limit is an error. Not supported for immediate steering. */
    @JsonProperty("maxToolTurns") Long maxToolTurns,
    /** The user message text */
    @JsonProperty("prompt") String prompt,
    /** If provided, this is shown in the timeline instead of `prompt` */
    @JsonProperty("displayPrompt") String displayPrompt,
    /** Optional attachments (files, directories, selections, blobs, GitHub references) to include with the message */
    @JsonProperty("attachments") List<Object> attachments,
    /** How to deliver the message. `enqueue` (default) appends to the message queue. `immediate` interjects during an in-progress turn. */
    @JsonProperty("mode") SendMode mode,
    /** If true, adds the message to the front of the queue instead of the end */
    @JsonProperty("prepend") Boolean prepend,
    /** If false, this message will not trigger a Premium Request Unit charge. User messages default to billable. */
    @JsonProperty("billable") Boolean billable,
    /** If set, the request will fail if the named tool is not available when this message is among the user messages at the start of the current exchange */
    @JsonProperty("requiredTool") String requiredTool,
    /** Optional provenance tag copied to the resulting user.message event. Must be `user`, `system`, `command-&lt;command-id>` for command-originated messages, `schedule-&lt;numeric-id>` for scheduled prompts, `agent-&lt;agent-id>` for prompts sent by another agent, or `automation-&lt;automation-id>` for turns a host sends on behalf of an automation the user configured. An automation turn defines the session's task like a user message but carries no human authority. */
    @JsonProperty("source") String source,
    /** Set to true when an agent, not the user, wrote this message, such as the kickoff of a session another agent created. Automatic permission decisions then treat it as another agent's message, never as the user's own words or authorization. Compaction repeats a limited number of the original messages word for word next to its summary. The user's own messages and the conversation's first message take priority there, so any other marked message can be cut short or survive only in the summary. Otherwise, delivery and what the model sees do not change. Copied to the resulting user.message event. Remote sessions, hosted by Mission Control or over AHP, drop the mark. */
    @JsonProperty("agentAuthored") Boolean agentAuthored,
    /** The UI mode the agent was in when this message was sent. Defaults to the session's current mode. */
    @JsonProperty("agentMode") SendAgentMode agentMode,
    /** Custom HTTP headers to include in outbound model requests for this turn. Merged with session-level provider headers; per-turn headers augment and overwrite session-level headers with the same key. */
    @JsonProperty("requestHeaders") Map<String, String> requestHeaders,
    /** Provider-native output format for this turn, including all tool-call iterations. Not inherited by later turns or subagents. Ordinary steering inherits the active format; specifying responseFormat with mode: immediate is an error, even while idle. Returned assistant content remains text; the runtime does not parse or validate it. Unsupported models or schemas produce provider errors. */
    @JsonProperty("responseFormat") SessionSendAndWaitParamsResponseFormat responseFormat,
    /** W3C Trace Context traceparent header for distributed tracing of this agent turn */
    @JsonProperty("traceparent") String traceparent,
    /** W3C Trace Context tracestate header for distributed tracing */
    @JsonProperty("tracestate") String tracestate,
    /** Opaque caller-chosen ID for the turn this message starts. The runtime copies it unchanged into `params._meta["com.github.copilot/turnId"]` on every MCP `tools/call` the agent makes while serving that turn, including calls from sub-agents it spawns and from Autopilot continuations of it. Steering (`mode: "immediate"`) that a running turn consumes hands its value, whatever the steering's source, to a successor turn: the value replaces the running turn's from the next model call onward. Visible user steering without one clears it; other steering without one leaves it unchanged. A turn started without one, including one the runtime starts itself, carries no turn ID. The `user.message` event for each message the send delivers echoes it as `clientTurnId` when the message is consumed, and is persisted like other events; the value stamped on MCP calls is held in memory only and is not restored on resume. */
    @JsonProperty("clientTurnId") String clientTurnId,
    /** If true, await completion of the agentic loop for this message before returning. Defaults to false (fire-and-forget). When true, the result still contains the same `messageId`; the caller can rely on the agent having processed the message before the call resolves. Transport-dependent tail semantics: on a LOCAL (in-process) session the wait additionally blocks until the completed turn's event tail has been dispatched to this session's in-process subscribers, so a subsequent read of subscriber state already reflects the turn; on a REMOTE session the wait resolves once the loop completes and mirrored delivery follows over the wire. Callers that need the stronger local guarantee on remote sessions should await the event stream explicitly. */
    @JsonProperty("wait") Boolean wait_
) {

    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    public record SessionSendAndWaitParamsResponseFormat(
        /** JSON Schema and provider options for the turn's output. */
        @JsonProperty("jsonSchema") JsonSchemaResponseFormat jsonSchema,
        /** Output format discriminator. Currently only json_schema is supported. */
        @JsonProperty("type") String type
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public SessionSendAndWaitParamsResponseFormat {}

        /**
         * Returns a named builder.
         * @return a new builder
         * @since 2.0.0
         */
        public static Builder builder() { return new Builder(); }

        /**
         * Named construction for this record.
         * @since 2.0.0
         */
        public static final class Builder {
            private Builder() {}
            private JsonSchemaResponseFormat jsonSchema;
            private String type;

            /**
             * Sets the {@code jsonSchema} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder jsonSchema(JsonSchemaResponseFormat value) {
                this.jsonSchema = value;
                return this;
            }

            /**
             * Sets the {@code type} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder type(String value) {
                this.type = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public SessionSendAndWaitParamsResponseFormat build() {
                return new SessionSendAndWaitParamsResponseFormat(WireJson.required(jsonSchema, "jsonSchema"), WireJson.required(type, "type"));
            }
        }
    }

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
     * @return a new builder
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static final class Builder {
        private Builder() {}
        private String sessionId;
        private Long maxToolTurns;
        private String prompt;
        private String displayPrompt;
        private List<Object> attachments;
        private SendMode mode;
        private Boolean prepend;
        private Boolean billable;
        private String requiredTool;
        private String source;
        private Boolean agentAuthored;
        private SendAgentMode agentMode;
        private Map<String, String> requestHeaders;
        private SessionSendAndWaitParamsResponseFormat responseFormat;
        private String traceparent;
        private String tracestate;
        private String clientTurnId;
        private Boolean wait_;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code maxToolTurns} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder maxToolTurns(Long value) {
            this.maxToolTurns = value;
            return this;
        }

        /**
         * Sets the {@code prompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prompt(String value) {
            this.prompt = value;
            return this;
        }

        /**
         * Sets the {@code displayPrompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder displayPrompt(String value) {
            this.displayPrompt = value;
            return this;
        }

        /**
         * Sets the {@code attachments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder attachments(List<Object> value) {
            this.attachments = value;
            return this;
        }

        /**
         * Sets the {@code mode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mode(SendMode value) {
            this.mode = value;
            return this;
        }

        /**
         * Sets the {@code prepend} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prepend(Boolean value) {
            this.prepend = value;
            return this;
        }

        /**
         * Sets the {@code billable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder billable(Boolean value) {
            this.billable = value;
            return this;
        }

        /**
         * Sets the {@code requiredTool} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requiredTool(String value) {
            this.requiredTool = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder source(String value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code agentAuthored} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agentAuthored(Boolean value) {
            this.agentAuthored = value;
            return this;
        }

        /**
         * Sets the {@code agentMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agentMode(SendAgentMode value) {
            this.agentMode = value;
            return this;
        }

        /**
         * Sets the {@code requestHeaders} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestHeaders(Map<String, String> value) {
            this.requestHeaders = value;
            return this;
        }

        /**
         * Sets the {@code responseFormat} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder responseFormat(SessionSendAndWaitParamsResponseFormat value) {
            this.responseFormat = value;
            return this;
        }

        /**
         * Sets the {@code traceparent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder traceparent(String value) {
            this.traceparent = value;
            return this;
        }

        /**
         * Sets the {@code tracestate} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder tracestate(String value) {
            this.tracestate = value;
            return this;
        }

        /**
         * Sets the {@code clientTurnId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder clientTurnId(String value) {
            this.clientTurnId = value;
            return this;
        }

        /**
         * Sets the {@code wait} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder wait_(Boolean value) {
            this.wait_ = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSendAndWaitParams build() {
            return new SessionSendAndWaitParams(sessionId, maxToolTurns, WireJson.required(prompt, "prompt"), displayPrompt, attachments, mode, prepend, billable, requiredTool, source, agentAuthored,
                    agentMode, requestHeaders, responseFormat, traceparent, tracestate, clientTurnId, wait_);
        }
    }
}

/**
 * Internal request for sending a system notification.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionSendSystemNotificationParams.$NullableDeserializer.class)
record SessionSendSystemNotificationParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Notification text to deliver to the model. */
    @JsonProperty("message") String message,
    /** Optional structured notification kind. */
    @JsonProperty("kind") Object kind,
    /** Internal delivery options, including passive policy. */
    @JsonProperty("options") Object options,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionSendSystemNotificationParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
     * @return a new builder
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static final class Builder {
        private Builder() {}
        private String sessionId;
        private String message;
        private Object kind;
        private boolean $presence2;
        private Object options;
        private boolean $presence3;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder kind(Object value) {
            this.kind = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code options} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder options(Object value) {
            this.options = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSendSystemNotificationParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && kind == null) $explicitNulls.add("kind");
            if ($presence3 && options == null) $explicitNulls.add("options");
            return new SessionSendSystemNotificationParams(sessionId, WireJson.required(message, "message"), kind, options, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("kind") && kind == null) values.put("kind", null);
        if ($explicitNulls.contains("options") && options == null) values.put("options", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionSendSystemNotificationParams> {
        @Override
        public SessionSendSystemNotificationParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionSendSystemNotificationParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "kind", "options");
            return new SessionSendSystemNotificationParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "message", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "kind", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "options", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * Whether this request released its original view retention.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionViewReleaseResult(
    /** False for an unknown token, another owner, or a superseded session generation. */
    @JsonProperty("released") Boolean released
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
     * @return a new builder
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static final class Builder {
        private Builder() {}
        private Boolean released;

        /**
         * Sets the {@code released} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder released(Boolean value) {
            this.released = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionViewReleaseResult build() {
            return new SessionViewReleaseResult(WireJson.required(released, "released"));
        }
    }
}

/**
 * One connection-owned view retention for the current session generation.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionViewRetainResult(
    /** Opaque retention token owned by this connection and session generation. */
    @JsonProperty("retentionId") Long retentionId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
     * @return a new builder
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static final class Builder {
        private Builder() {}
        private Long retentionId;

        /**
         * Sets the {@code retentionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder retentionId(Long value) {
            this.retentionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionViewRetainResult build() {
            return new SessionViewRetainResult(WireJson.required(retentionId, "retentionId"));
        }
    }
}
