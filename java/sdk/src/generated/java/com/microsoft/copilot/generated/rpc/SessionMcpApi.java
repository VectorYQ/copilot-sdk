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
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code mcp} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionMcpApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** API methods for the {@code mcp.externalClient} sub-namespace. */
    final SessionMcpExternalClientApi externalClient;
    /** API methods for the {@code mcp.ide} sub-namespace. */
    public final SessionMcpIdeApi ide;
    /** API methods for the {@code mcp.oauth} sub-namespace. */
    public final SessionMcpOauthApi oauth;
    /** API methods for the {@code mcp.headers} sub-namespace. */
    public final SessionMcpHeadersApi headers;
    /** API methods for the {@code mcp.apps} sub-namespace. */
    public final SessionMcpAppsApi apps;
    /** API methods for the {@code mcp.resources} sub-namespace. */
    public final SessionMcpResourcesApi resources;
    /** API methods for the {@code mcp.prompts} sub-namespace. */
    public final SessionMcpPromptsApi prompts;

    /** @param caller the RPC transport function */
    SessionMcpApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
        this.externalClient = new SessionMcpExternalClientApi(caller, sessionId);
        this.ide = new SessionMcpIdeApi(caller, sessionId);
        this.oauth = new SessionMcpOauthApi(caller, sessionId);
        this.headers = new SessionMcpHeadersApi(caller, sessionId);
        this.apps = new SessionMcpAppsApi(caller, sessionId);
        this.resources = new SessionMcpResourcesApi(caller, sessionId);
        this.prompts = new SessionMcpPromptsApi(caller, sessionId);
    }

    /**
     * Calls a session MCP tool with the existing server admission and tool permission checks. IDE calls require local host authority, including programmatic tools not exposed to the model. Returns null only when the IDE is disconnected. IDE open_diff waits for user action; other IDE calls use a 60-second timeout.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @return a future that completes with the {@code Map<String, Object>} value,
     *     or {@code null} when the result is absent. Callers must handle the
     *     {@code null} completion value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Map<String, Object>> callTool(SessionMcpCallToolParams params) {
        return caller.invoke("session.mcp.callTool", RpcMapper.sessionParams(params, this.sessionId), RpcMapper.INSTANCE.getTypeFactory().constructMapType(Map.class, String.class, Object.class));
    }

    /**
     * Records the IDE the host is connected to, so the agent's system prompt can name it and its workspace folder. Null or an omitted `ide` clears the recorded value, which is how a host reports that it is disconnected; there is no separate clear method. Both `ideName` and `workspaceFolder` are required together, because half a state cannot be attributed to a project.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> setConnectedIdeInfo(SessionMcpSetConnectedIdeInfoParams params) {
        return caller.invoke("session.mcp.setConnectedIdeInfo", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Lists materialized MCP servers and their connection status. Cache misses may start and wait for MCP servers.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpListResult> list() {
        return caller.invoke("session.mcp.list", java.util.Map.of("sessionId", this.sessionId), SessionMcpListResult.class);
    }

    /**
     * Lists effective MCP configuration without starting, restarting, authenticating, or waiting for servers. An optional live observation is from an already materialized matching server; this is not a readiness guarantee.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpListConfiguredResult> listConfigured() {
        return caller.invoke("session.mcp.listConfigured", java.util.Map.of("sessionId", this.sessionId), SessionMcpListConfiguredResult.class);
    }

    /**
     * Lists the tools exposed by a connected MCP server on this session's host. This performs a live `tools/list` request. Tool UI metadata is returned independently of whether MCP Apps rendering is enabled for the session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpListToolsResult> listTools(SessionMcpListToolsParams params) {
        return caller.invoke("session.mcp.listTools", RpcMapper.sessionParams(params, this.sessionId), SessionMcpListToolsResult.class);
    }

    /**
     * Enables an MCP server for the session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> enable(SessionMcpEnableParams params) {
        return caller.invoke("session.mcp.enable", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Disables an MCP server for the session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> disable(SessionMcpDisableParams params) {
        return caller.invoke("session.mcp.disable", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Releases a session-only MCP disable after the host saves that choice in its settings. The live server stays disabled. Later reloads use the saved settings instead of the released override.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> releaseSessionDisable(SessionMcpReleaseSessionDisableParams params) {
        return caller.invoke("session.mcp.releaseSessionDisable", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Reloads MCP server connections for the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> reload() {
        return caller.invoke("session.mcp.reload", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Releases any turns waiting on an in-flight MCP load without cancelling the load, letting the agent proceed while MCP servers finish connecting in the background. No-op when no MCP load is in flight or waiting turns were already released.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpMoveLoadingToBackgroundResult> moveLoadingToBackground() {
        return caller.invoke("session.mcp.moveLoadingToBackground", java.util.Map.of("sessionId", this.sessionId), SessionMcpMoveLoadingToBackgroundResult.class);
    }

    /**
     * Reloads MCP server connections for the session with an explicit host-provided configuration.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpStartServersResult> reloadWithConfig(SessionMcpReloadWithConfigParams params) {
        return caller.invoke("session.mcp.reloadWithConfig", RpcMapper.sessionParams(params, this.sessionId), McpStartServersResult.class);
    }

    /**
     * Reads the original host's MCP server map, GitHub MCP preferences, load state, and reload revision without starting servers or publishing events.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigState> getConfigState(SessionMcpGetConfigStateParams params) {
        return caller.invoke("session.mcp.getConfigState", RpcMapper.sessionParams(params, this.sessionId), McpConfigState.class);
    }

    /**
     * Runs an MCP sampling inference on behalf of an MCP server.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpExecuteSamplingResult> executeSampling(SessionMcpExecuteSamplingParams params) {
        return caller.invoke("session.mcp.executeSampling", RpcMapper.sessionParams(params, this.sessionId), SessionMcpExecuteSamplingResult.class);
    }

    /**
     * Cancels an in-flight MCP sampling execution by request ID.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpCancelSamplingExecutionResult> cancelSamplingExecution(SessionMcpCancelSamplingExecutionParams params) {
        return caller.invoke("session.mcp.cancelSamplingExecution", RpcMapper.sessionParams(params, this.sessionId), SessionMcpCancelSamplingExecutionResult.class);
    }

    /**
     * Sets how environment-variable values supplied to MCP servers are resolved (direct or indirect).
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpSetEnvValueModeResult> setEnvValueMode(SessionMcpSetEnvValueModeParams params) {
        return caller.invoke("session.mcp.setEnvValueMode", RpcMapper.sessionParams(params, this.sessionId), SessionMcpSetEnvValueModeResult.class);
    }

    /**
     * Removes the auto-managed `github` MCP server when present.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpRemoveGitHubResult> removeGitHub() {
        return caller.invoke("session.mcp.removeGitHub", java.util.Map.of("sessionId", this.sessionId), SessionMcpRemoveGitHubResult.class);
    }

    /**
     * Configures the built-in GitHub MCP server for the session's current auth context.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigureGitHubResult> configureGitHub(SessionMcpConfigureGitHubParams params) {
        return caller.invoke("session.mcp.configureGitHub", RpcMapper.sessionParams(params, this.sessionId), McpConfigureGitHubResult.class);
    }

    /**
     * Starts an individual MCP server on the live session. Omit `config` for a config-free start-by-name of an already-configured server (reuses the server's already-registered configuration); supply `config` to start from a caller-supplied configuration. Session-scoped and ephemeral: the server is added to this session's running set only and is reaped when the session ends. Does NOT modify persistent user configuration (`mcp.config.*`), so it does not affect future sessions. The server surfaces through `session.mcp.list` and the `session.mcp_servers_loaded` / `session.mcp_server_status_changed` events like any other server. A local configuration connects the existing IDE endpoint under serverName `ide`. Runtime host admission controls the CLI policy exemption; request fields cannot grant it.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> startServer(SessionMcpStartServerParams params) {
        return caller.invoke("session.mcp.startServer", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Restarts an individual MCP server on the live session (stops then starts). Omit `config` for a config-free restart-by-name of an already-configured server; supply `config` to restart with a replacement configuration. Session-scoped and ephemeral: does NOT modify persistent user configuration (`mcp.config.*`).
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> restartServer(SessionMcpRestartServerParams params) {
        return caller.invoke("session.mcp.restartServer", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Stops one MCP server on the session's host. Omit transport for a generic stop by name. Set transport to local-http with serverName ide for endpoint-only cleanup. This cancels pending IDE initialization and removes the local IDE session, retained tools, identity, and selection. It preserves any ordinary server named ide.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> stopServer(SessionMcpStopServerParams params) {
        return caller.invoke("session.mcp.stopServer", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Stops the session's MCP servers owned by one plugin. Only the original embedding host may perform this control.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> stopPluginServers(SessionMcpStopPluginServersParams params) {
        return caller.invoke("session.mcp.stopPluginServers", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Registers a pre-connected external MCP client (e.g. IDE) on the session's host. The caller retains lifecycle ownership of the client and transport. Marked internal because the `client` and `transport` arguments are in-process MCP SDK instances that cannot be serialized across the JSON-RPC boundary; once the CLI moves on top of the SDK, external clients will be expressed as transport configs the runtime can construct itself.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> registerExternalClient(SessionMcpRegisterExternalClientParams params) {
        return caller.invoke("session.mcp.registerExternalClient", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Unregisters a previously registered external MCP client by server name. Marked internal as the paired companion of `registerExternalClient`: only in-process callers that registered a client this way can meaningfully unregister it. Disappears alongside `registerExternalClient`: once external clients are described to the runtime as config rather than handed in as instances, lifecycle (including deregistration) is owned entirely by the runtime.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> unregisterExternalClient(SessionMcpUnregisterExternalClientParams params) {
        return caller.invoke("session.mcp.unregisterExternalClient", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Checks whether a named MCP server is currently running on the session's host.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpIsServerRunningResult> isServerRunning(SessionMcpIsServerRunningParams params) {
        return caller.invoke("session.mcp.isServerRunning", RpcMapper.sessionParams(params, this.sessionId), SessionMcpIsServerRunningResult.class);
    }

    /**
     * Reports how many context tokens each MCP server's tool definitions cost, per server and per tool, for the session's current tool set. Costs are counted with the session's selected model, or with the runtime's default context model when no model has been selected.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpGetToolTokenBreakdownResult> getToolTokenBreakdown() {
        return caller.invoke("session.mcp.getToolTokenBreakdown", java.util.Map.of("sessionId", this.sessionId), SessionMcpGetToolTokenBreakdownResult.class);
    }

    /**
     * Inspects source configuration without starting servers or resolving credentials. Workspace trust comes from the bound session and only a matching activation snapshot can attest the requested directory.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpConfigMergeSourcesResult> inspectConfiguration(SessionMcpInspectConfigurationParams params) {
        return caller.invoke("session.mcp.inspectConfiguration", RpcMapper.sessionParams(params, this.sessionId), McpConfigMergeSourcesResult.class);
    }

    /**
     * Reads whether the session's current account policy permits third-party MCP servers without starting servers.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Boolean> getThirdPartyPolicy() {
        return caller.invoke("session.mcp.getThirdPartyPolicy", java.util.Map.of("sessionId", this.sessionId), Boolean.class);
    }

}

/**
 * The session's host-provided MCP configuration and its reload revision.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = McpConfigState.$NullableDeserializer.class)
record McpConfigState(
    /** Opaque reload revision. With `awaitReload`, the revision of the admitted configuration. Without it, a readiness token that also changes while managed MCP policy input is pending. */
    @JsonProperty("reloadRevision") String reloadRevision,
    /** Whether a host-driven MCP load has completed for this session. */
    @JsonProperty("ensured") Boolean ensured,
    /** Whether this session owns its MCP host rather than borrowing a parent host. */
    @JsonProperty("ownsHost") Boolean ownsHost,
    /** The host-provided MCP server map, when one is set. */
    @JsonProperty("mcpServers") Object mcpServers,
    /** Whether the user widened the built-in GitHub MCP tool surface. */
    @JsonProperty("githubMcpUserOverride") Boolean gitHubMcpUserOverride,
    /** The built-in GitHub MCP tool configuration, when one is set. */
    @JsonProperty("githubMcpToolConfig") Object gitHubMcpToolConfig,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpConfigState { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String reloadRevision;
        private Boolean ensured;
        private Boolean ownsHost;
        private Object mcpServers;
        private boolean $presence3;
        private Boolean gitHubMcpUserOverride;
        private Object gitHubMcpToolConfig;
        private boolean $presence5;

        /**
         * Sets the {@code reloadRevision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reloadRevision(String value) {
            this.reloadRevision = value;
            return this;
        }

        /**
         * Sets the {@code ensured} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ensured(Boolean value) {
            this.ensured = value;
            return this;
        }

        /**
         * Sets the {@code ownsHost} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownsHost(Boolean value) {
            this.ownsHost = value;
            return this;
        }

        /**
         * Sets the {@code mcpServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mcpServers(Object value) {
            this.mcpServers = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code githubMcpUserOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitHubMcpUserOverride(Boolean value) {
            this.gitHubMcpUserOverride = value;
            return this;
        }

        /**
         * Sets the {@code githubMcpToolConfig} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitHubMcpToolConfig(Object value) {
            this.gitHubMcpToolConfig = value;
            this.$presence5 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigState build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && mcpServers == null) $explicitNulls.add("mcpServers");
            if ($presence5 && gitHubMcpToolConfig == null) $explicitNulls.add("githubMcpToolConfig");
            return new McpConfigState(WireJson.required(reloadRevision, "reloadRevision"), WireJson.required(ensured, "ensured"), WireJson.required(ownsHost, "ownsHost"), mcpServers,
                    WireJson.required(gitHubMcpUserOverride, "githubMcpUserOverride"), gitHubMcpToolConfig, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("mcpServers") && mcpServers == null) values.put("mcpServers", null);
        if ($explicitNulls.contains("githubMcpToolConfig") && gitHubMcpToolConfig == null) values.put("githubMcpToolConfig", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<McpConfigState> {
        @Override
        public McpConfigState deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, McpConfigState.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "mcpServers", "githubMcpToolConfig");
            return new McpConfigState(WireJson.readProperty(context, tree, "reloadRevision", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "ensured", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "ownsHost", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "mcpServers", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "githubMcpUserOverride", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "githubMcpToolConfig", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * Result of configuring GitHub MCP.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigureGitHubResult(
    /** Whether GitHub MCP configuration changed. */
    @JsonProperty("changed") Boolean changed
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
        private Boolean changed;

        /**
         * Sets the {@code changed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder changed(Boolean value) {
            this.changed = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigureGitHubResult build() {
            return new McpConfigureGitHubResult(WireJson.required(changed, "changed"));
        }
    }
}

/**
 * MCP server whose connection attempt failed.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpFailedServer(
    /** The config key of the server that failed to connect. */
    @JsonProperty("name") String name,
    /** The captured connection failure detail. */
    @JsonProperty("error") String error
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
        private String name;
        private String error;

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(String value) {
            this.error = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpFailedServer build() {
            return new McpFailedServer(WireJson.required(name, "name"), error);
        }
    }
}

/**
 * MCP server startup filtering result.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpStartServersResult(
    /** Servers filtered out before startup */
    @JsonProperty("filteredServers") List<McpFilteredServer> filteredServers,
    /** Non-default servers allowed by policy */
    @JsonProperty("allowedServers") List<McpAllowedServer> allowedServers,
    /** Servers whose connection attempt failed. */
    @JsonProperty("failedServers") List<McpFailedServer> failedServers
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
        private List<McpFilteredServer> filteredServers;
        private List<McpAllowedServer> allowedServers;
        private List<McpFailedServer> failedServers;

        /**
         * Sets the {@code filteredServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder filteredServers(List<McpFilteredServer> value) {
            this.filteredServers = value;
            return this;
        }

        /**
         * Sets the {@code allowedServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowedServers(List<McpAllowedServer> value) {
            this.allowedServers = value;
            return this;
        }

        /**
         * Sets the {@code failedServers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder failedServers(List<McpFailedServer> value) {
            this.failedServers = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpStartServersResult build() {
            return new McpStartServersResult(WireJson.required(filteredServers, "filteredServers"), allowedServers, failedServers);
        }
    }
}

/**
 * The IDE a host is connected to, as reported to the session.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionConnectedIdeInfo(
    /** Display name of the connected IDE, for example `VS Code`. */
    @JsonProperty("ideName") String ideName,
    /** Absolute path of the workspace folder the IDE has open. */
    @JsonProperty("workspaceFolder") String workspaceFolder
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
        private String ideName;
        private String workspaceFolder;

        /**
         * Sets the {@code ideName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder ideName(String value) {
            this.ideName = value;
            return this;
        }

        /**
         * Sets the {@code workspaceFolder} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder workspaceFolder(String value) {
            this.workspaceFolder = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionConnectedIdeInfo build() {
            return new SessionConnectedIdeInfo(WireJson.required(ideName, "ideName"), WireJson.required(workspaceFolder, "workspaceFolder"));
        }
    }
}

/**
 * Credential-free authentication identity used to configure GitHub MCP.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpConfigureGitHubParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Credential-free authentication identity for GitHub MCP configuration. The field retains its legacy opaque schema for compatibility. */
    @JsonProperty("authInfo") Object authInfo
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
        private String sessionId;
        private Object authInfo;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authInfo(Object value) {
            this.authInfo = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpConfigureGitHubParams build() {
            return new SessionMcpConfigureGitHubParams(sessionId, WireJson.required(authInfo, "authInfo"));
        }
    }
}

/**
 * Selects whether the MCP configuration state read waits for an in-flight reload.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpGetConfigStateParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Wait until no reload holds the session's MCP reload lock, then read the admitted configuration and its reload revision. When omitted or false, read the current state without waiting. */
    @JsonProperty("awaitReload") Boolean awaitReload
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
        private String sessionId;
        private Boolean awaitReload;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code awaitReload} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder awaitReload(Boolean value) {
            this.awaitReload = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpGetConfigStateParams build() {
            return new SessionMcpGetConfigStateParams(sessionId, awaitReload);
        }
    }
}

/**
 * Inspects MCP source configuration without starting servers. The bound session owns workspace trust.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionMcpInspectConfigurationParams.$NullableDeserializer.class)
record SessionMcpInspectConfigurationParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Directory whose workspace sources to inspect. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Include the matching session activation snapshot and additional configuration. */
    @JsonProperty("includeSessionSources") Boolean includeSessionSources,
    /** Explicit host-mounted plugin records, without claiming folder trust or managed policy. */
    @JsonProperty("explicitPlugins") List<?> explicitPlugins,
    /** Additional host configuration, used only when includeSessionSources is true. */
    @JsonProperty("additionalConfig") Object additionalConfig,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionMcpInspectConfigurationParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sessionId;
        private String workingDirectory;
        private Boolean includeSessionSources;
        private List<?> explicitPlugins;
        private Object additionalConfig;
        private boolean $presence4;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workingDirectory(String value) {
            this.workingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code includeSessionSources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includeSessionSources(Boolean value) {
            this.includeSessionSources = value;
            return this;
        }

        /**
         * Sets the {@code explicitPlugins} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder explicitPlugins(List<?> value) {
            this.explicitPlugins = value;
            return this;
        }

        /**
         * Sets the {@code additionalConfig} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder additionalConfig(Object value) {
            this.additionalConfig = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpInspectConfigurationParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence4 && additionalConfig == null) $explicitNulls.add("additionalConfig");
            return new SessionMcpInspectConfigurationParams(sessionId, WireJson.required(workingDirectory, "workingDirectory"), includeSessionSources, explicitPlugins, additionalConfig,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("additionalConfig") && additionalConfig == null) values.put("additionalConfig", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionMcpInspectConfigurationParams> {
        @Override
        public SessionMcpInspectConfigurationParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionMcpInspectConfigurationParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "additionalConfig");
            return new SessionMcpInspectConfigurationParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "includeSessionSources", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "explicitPlugins", new com.fasterxml.jackson.core.type.TypeReference<List<?>>() {}), WireJson.readProperty(context, tree, "additionalConfig", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * Registration parameters for an external MCP client.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpRegisterExternalClientParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Logical server name for the external client */
    @JsonProperty("serverName") String serverName,
    /** In-process MCP Client instance. Marked internal: cannot be serialized across the JSON-RPC boundary. */
    @JsonProperty("client") Object client,
    /** In-process MCP Transport instance. Marked internal: cannot be serialized across the JSON-RPC boundary. */
    @JsonProperty("transport") Object transport,
    /** In-process server config (MCPServerConfig) paired with the in-process client/transport. Marked internal alongside its companions. */
    @JsonProperty("config") Object config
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
        private String sessionId;
        private String serverName;
        private Object client;
        private Object transport;
        private Object config;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code serverName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverName(String value) {
            this.serverName = value;
            return this;
        }

        /**
         * Sets the {@code client} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder client(Object value) {
            this.client = value;
            return this;
        }

        /**
         * Sets the {@code transport} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder transport(Object value) {
            this.transport = value;
            return this;
        }

        /**
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder config(Object value) {
            this.config = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpRegisterExternalClientParams build() {
            return new SessionMcpRegisterExternalClientParams(sessionId, WireJson.required(serverName, "serverName"), WireJson.required(client, "client"), WireJson.required(transport, "transport"),
                    WireJson.required(config, "config"));
        }
    }
}

/**
 * An MCP server whose saved disable replaces its session-only override.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpReleaseSessionDisableParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Name of the MCP server whose disable the host saved. */
    @JsonProperty("serverName") String serverName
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
        private String sessionId;
        private String serverName;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code serverName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverName(String value) {
            this.serverName = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpReleaseSessionDisableParams build() {
            return new SessionMcpReleaseSessionDisableParams(sessionId, WireJson.required(serverName, "serverName"));
        }
    }
}

/**
 * Opaque MCP reload configuration.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpReloadWithConfigParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Opaque runtime MCP reload configuration. Marked internal: an in-process runtime shape (reloadMcpServers throws over the wire). */
    @JsonProperty("config") Object config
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
        private String sessionId;
        private Object config;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder config(Object value) {
            this.config = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpReloadWithConfigParams build() {
            return new SessionMcpReloadWithConfigParams(sessionId, WireJson.required(config, "config"));
        }
    }
}

/**
 * Records which IDE the host is connected to, or clears it.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionMcpSetConnectedIdeInfoParams.$NullableDeserializer.class)
record SessionMcpSetConnectedIdeInfoParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The connected IDE. Null or omitted clears the recorded IDE, which is how a host reports that it is disconnected. */
    @JsonProperty("ide") SessionConnectedIdeInfo ide,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionMcpSetConnectedIdeInfoParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private SessionConnectedIdeInfo ide;
        private boolean $presence1;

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
         * Sets the {@code ide} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder ide(SessionConnectedIdeInfo value) {
            this.ide = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpSetConnectedIdeInfoParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && ide == null) $explicitNulls.add("ide");
            return new SessionMcpSetConnectedIdeInfoParams(sessionId, ide, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("ide") && ide == null) values.put("ide", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionMcpSetConnectedIdeInfoParams> {
        @Override
        public SessionMcpSetConnectedIdeInfoParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionMcpSetConnectedIdeInfoParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "ide");
            return new SessionMcpSetConnectedIdeInfoParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "ide", new com.fasterxml.jackson.core.type.TypeReference<SessionConnectedIdeInfo>() {}), $explicitNulls);
        }
    }
}

/**
 * Plugin identity for a scoped MCP server stop.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpStopPluginServersParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Name of the plugin whose owned MCP servers must stop. */
    @JsonProperty("pluginName") String pluginName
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
        private String pluginName;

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
         * Sets the {@code pluginName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pluginName(String value) {
            this.pluginName = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpStopPluginServersParams build() {
            return new SessionMcpStopPluginServersParams(sessionId, WireJson.required(pluginName, "pluginName"));
        }
    }
}

/**
 * Server name identifying the external client to remove.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpUnregisterExternalClientParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Server name of the external client to unregister */
    @JsonProperty("serverName") String serverName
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
        private String sessionId;
        private String serverName;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code serverName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverName(String value) {
            this.serverName = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpUnregisterExternalClientParams build() {
            return new SessionMcpUnregisterExternalClientParams(sessionId, WireJson.required(serverName, "serverName"));
        }
    }
}
