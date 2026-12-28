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
import java.util.concurrent.CompletableFuture;

/**
 * Typed client for server-level RPC methods.
 * <p>
 * Provides strongly-typed access to all server-level API namespaces.
 * <p>
 * Obtain an instance by calling {@code new ServerRpc(caller)}.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerRpc {

    private final RpcCaller caller;

    /** API methods for the {@code host} namespace. */
    public final ServerHostApi host;
    /** API methods for the {@code remoteHosts} namespace. */
    final ServerRemoteHostsApi remoteHosts;
    /** API methods for the {@code plugins} namespace. */
    public final ServerPluginsApi plugins;
    /** API methods for the {@code skills} namespace. */
    public final ServerSkillsApi skills;
    /** API methods for the {@code account} namespace. */
    public final ServerAccountApi account;
    /** API methods for the {@code sessions} namespace. */
    public final ServerSessionsApi sessions;
    /** API methods for the {@code memories} namespace. */
    public final ServerMemoriesApi memories;
    /** API methods for the {@code secrets} namespace. */
    public final ServerSecretsApi secrets;
    /** API methods for the {@code debug} namespace. */
    final ServerDebugApi debug;
    /** API methods for the {@code git} namespace. */
    final ServerGitApi git;
    /** API methods for the {@code providers} namespace. */
    public final ServerProvidersApi providers;
    /** API methods for the {@code localModels} namespace. */
    public final ServerLocalModelsApi localModels;
    /** API methods for the {@code logging} namespace. */
    public final ServerLoggingApi logging;
    /** API methods for the {@code ahp} namespace. */
    final ServerAhpApi ahp;
    /** API methods for the {@code sandbox} namespace. */
    public final ServerSandboxApi sandbox;
    /** API methods for the {@code permissions} namespace. */
    public final ServerPermissionsApi permissions;
    /** API methods for the {@code feedback} namespace. */
    final ServerFeedbackApi feedback;
    /** API methods for the {@code persistence} namespace. */
    final ServerPersistenceApi persistence;
    /** API methods for the {@code user} namespace. */
    public final ServerUserApi user;
    /** API methods for the {@code repo} namespace. */
    final ServerRepoApi repo;
    /** API methods for the {@code featureFlags} namespace. */
    final ServerFeatureFlagsApi featureFlags;
    /** API methods for the {@code managedSettings} namespace. */
    public final ServerManagedSettingsApi managedSettings;
    /** API methods for the {@code environments} namespace. */
    public final ServerEnvironmentsApi environments;
    /** API methods for the {@code telemetry} namespace. */
    final ServerTelemetryApi telemetry;
    /** API methods for the {@code hooks} namespace. */
    public final ServerHooksApi hooks;
    /** API methods for the {@code models} namespace. */
    public final ServerModelsApi models;
    /** API methods for the {@code azureMl} namespace. */
    public final ServerAzureMlApi azureMl;
    /** API methods for the {@code decisions} namespace. */
    public final ServerDecisionsApi decisions;
    /** API methods for the {@code remote} namespace. */
    final ServerRemoteApi remote;
    /** API methods for the {@code contentExclusion} namespace. */
    public final ServerContentExclusionApi contentExclusion;
    /** API methods for the {@code tools} namespace. */
    public final ServerToolsApi tools;
    /** API methods for the {@code mcp} namespace. */
    public final ServerMcpApi mcp;
    /** API methods for the {@code extensions} namespace. */
    public final ServerExtensionsApi extensions;
    /** API methods for the {@code instructions} namespace. */
    public final ServerInstructionsApi instructions;
    /** API methods for the {@code catalog} namespace. */
    public final ServerCatalogApi catalog;
    /** API methods for the {@code agents} namespace. */
    public final ServerAgentsApi agents;
    /** API methods for the {@code globalState} namespace. */
    final ServerGlobalStateApi globalState;
    /** API methods for the {@code commands} namespace. */
    public final ServerCommandsApi commands;
    /** API methods for the {@code contextBoard} namespace. */
    public final ServerContextBoardApi contextBoard;
    /** API methods for the {@code settings} namespace. */
    final ServerSettingsApi settings;
    /** API methods for the {@code gitHubRepository} namespace. */
    final ServerGitHubRepositoryApi gitHubRepository;
    /** API methods for the {@code gitHubOwners} namespace. */
    final ServerGitHubOwnersApi gitHubOwners;
    /** API methods for the {@code runtime} namespace. */
    public final ServerRuntimeApi runtime;
    /** API methods for the {@code sessionFs} namespace. */
    public final ServerSessionFsApi sessionFs;
    /** API methods for the {@code llmInference} namespace. */
    public final ServerLlmInferenceApi llmInference;
    /** API methods for the {@code fetch} namespace. */
    public final ServerFetchApi fetch;
    /** API methods for the {@code network} namespace. */
    public final ServerNetworkApi network;
    /** API methods for the {@code shell} namespace. */
    public final ServerShellApi shell;
    /** API methods for the {@code agentRegistry} namespace. */
    public final ServerAgentRegistryApi agentRegistry;
    /** API methods for the {@code connectors} namespace. */
    public final ServerConnectorsApi connectors;
    /** API methods for the {@code lsp} namespace. */
    public final ServerLspApi lsp;
    /** API methods for the {@code taskAnalytics} namespace. */
    public final ServerTaskAnalyticsApi taskAnalytics;
    /** API methods for the {@code gitHubFetch} namespace. */
    final ServerGitHubFetchApi gitHubFetch;
    /** API methods for the {@code gitHubRelease} namespace. */
    final ServerGitHubReleaseApi gitHubRelease;
    /** API methods for the {@code cloudTasks} namespace. */
    final ServerCloudTasksApi cloudTasks;
    /** API methods for the {@code cafeMetrics} namespace. */
    final ServerCafeMetricsApi cafeMetrics;
    /** API methods for the {@code acp} namespace. */
    final ServerAcpApi acp;
    /** API methods for the {@code mcpSource} namespace. */
    final ServerMcpSourceApi mcpSource;

    /**
     * Creates a new server RPC client.
     *
     * @param caller the RPC transport function (e.g., {@code jsonRpcClient::invoke})
     */
    public ServerRpc(RpcCaller caller) {
        this.caller = caller;
        this.host = new ServerHostApi(caller);
        this.remoteHosts = new ServerRemoteHostsApi(caller);
        this.plugins = new ServerPluginsApi(caller);
        this.skills = new ServerSkillsApi(caller);
        this.account = new ServerAccountApi(caller);
        this.sessions = new ServerSessionsApi(caller);
        this.memories = new ServerMemoriesApi(caller);
        this.secrets = new ServerSecretsApi(caller);
        this.debug = new ServerDebugApi(caller);
        this.git = new ServerGitApi(caller);
        this.providers = new ServerProvidersApi(caller);
        this.localModels = new ServerLocalModelsApi(caller);
        this.logging = new ServerLoggingApi(caller);
        this.ahp = new ServerAhpApi(caller);
        this.sandbox = new ServerSandboxApi(caller);
        this.permissions = new ServerPermissionsApi(caller);
        this.feedback = new ServerFeedbackApi(caller);
        this.persistence = new ServerPersistenceApi(caller);
        this.user = new ServerUserApi(caller);
        this.repo = new ServerRepoApi(caller);
        this.featureFlags = new ServerFeatureFlagsApi(caller);
        this.managedSettings = new ServerManagedSettingsApi(caller);
        this.environments = new ServerEnvironmentsApi(caller);
        this.telemetry = new ServerTelemetryApi(caller);
        this.hooks = new ServerHooksApi(caller);
        this.models = new ServerModelsApi(caller);
        this.azureMl = new ServerAzureMlApi(caller);
        this.decisions = new ServerDecisionsApi(caller);
        this.remote = new ServerRemoteApi(caller);
        this.contentExclusion = new ServerContentExclusionApi(caller);
        this.tools = new ServerToolsApi(caller);
        this.mcp = new ServerMcpApi(caller);
        this.extensions = new ServerExtensionsApi(caller);
        this.instructions = new ServerInstructionsApi(caller);
        this.catalog = new ServerCatalogApi(caller);
        this.agents = new ServerAgentsApi(caller);
        this.globalState = new ServerGlobalStateApi(caller);
        this.commands = new ServerCommandsApi(caller);
        this.contextBoard = new ServerContextBoardApi(caller);
        this.settings = new ServerSettingsApi(caller);
        this.gitHubRepository = new ServerGitHubRepositoryApi(caller);
        this.gitHubOwners = new ServerGitHubOwnersApi(caller);
        this.runtime = new ServerRuntimeApi(caller);
        this.sessionFs = new ServerSessionFsApi(caller);
        this.llmInference = new ServerLlmInferenceApi(caller);
        this.fetch = new ServerFetchApi(caller);
        this.network = new ServerNetworkApi(caller);
        this.shell = new ServerShellApi(caller);
        this.agentRegistry = new ServerAgentRegistryApi(caller);
        this.connectors = new ServerConnectorsApi(caller);
        this.lsp = new ServerLspApi(caller);
        this.taskAnalytics = new ServerTaskAnalyticsApi(caller);
        this.gitHubFetch = new ServerGitHubFetchApi(caller);
        this.gitHubRelease = new ServerGitHubReleaseApi(caller);
        this.cloudTasks = new ServerCloudTasksApi(caller);
        this.cafeMetrics = new ServerCafeMetricsApi(caller);
        this.acp = new ServerAcpApi(caller);
        this.mcpSource = new ServerMcpSourceApi(caller);
    }

    /**
     * Checks server responsiveness and returns protocol information.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<PingResult> ping(PingParams params) {
        return caller.invoke("ping", params, PingResult.class);
    }

    /**
     * Performs the SDK server connection handshake and validates the optional connection token. Marked internal because this is JSON-RPC transport plumbing invoked automatically by an SDK client's own `connect()` wrapper, not a user-facing method. Stays internal as long as the SDK client owns the handshake; would only become public if the SDK ever exposed the raw schema surface to consumers without a connection wrapper.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ConnectResult> connect(ConnectParams params) {
        return caller.invoke("connect", params, ConnectResult.class);
    }

    /**
     * Registers the calling SDK client as the per-entrypoint extension launch provider. Call before creating any sessions. When omitted, the runtime uses its built-in extension launcher.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> registerExtensionLaunchProvider() {
        return caller.invoke("registerExtensionLaunchProvider", java.util.Map.of(), Void.class);
    }

}

/**
 * Identity of the integrating host, declared once on the `server.connect` handshake so telemetry from this connection is attributed to a single, consistent surface. All fields are optional; omit them to keep the default attribution.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ConnectClientInfo(
    /** Name of the host editor, e.g. `"vscode"`. */
    @JsonProperty("editorName") String editorName,
    /** Version of the host editor, e.g. `"1.124.2"`. Ignored unless it looks like a version string. */
    @JsonProperty("editorVersion") String editorVersion,
    /** Name of the Copilot extension within the host, e.g. `"copilot-chat"`. */
    @JsonProperty("extensionName") String extensionName,
    /** Version of the Copilot extension within the host, e.g. `"0.54.0"`. Ignored unless it looks like a version string. */
    @JsonProperty("extensionVersion") String extensionVersion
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
        private String editorName;
        private String editorVersion;
        private String extensionName;
        private String extensionVersion;

        /**
         * Sets the {@code editorName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder editorName(String value) {
            this.editorName = value;
            return this;
        }

        /**
         * Sets the {@code editorVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder editorVersion(String value) {
            this.editorVersion = value;
            return this;
        }

        /**
         * Sets the {@code extensionName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder extensionName(String value) {
            this.extensionName = value;
            return this;
        }

        /**
         * Sets the {@code extensionVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder extensionVersion(String value) {
            this.extensionVersion = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ConnectClientInfo build() {
            return new ConnectClientInfo(editorName, editorVersion, extensionName, extensionVersion);
        }
    }
}

/**
 * Connection-level opt-ins for the `server.connect` handshake. Transport authentication is consumed by the native protocol boundary before dispatch.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ConnectParams(
    /** GitHub.com OAuth application client ID for runtime-managed sign-in and Entra token exchange. */
    @JsonProperty("githubClientId") String gitHubClientId,
    /** Matching OAuth application secret for browser sign-in. Not required for Entra token exchange or device sign-in. Omit both fields to use the built-in CLI registration. */
    @JsonProperty("githubClientSecret") String gitHubClientSecret,
    /** Entra application used by this client's authentication flows. Required to enable built-in Microsoft Entra sign-in and token renewal; other authentication methods remain available. */
    @CopilotExperimental
    @JsonProperty("entra") EntraAuthConfig entra,
    /** Opt this connection in to host-owned Entra identity and token acquisition through entraToken.getToken. Requires entra.clientId and an explicit true acknowledgement in the response. SDKs set this internally when a callback is configured. */
    @CopilotExperimental
    @JsonProperty("entraTokenProvider") Boolean entraTokenProvider,
    /** Opt this connection in to GitHub telemetry forwarding for its lifetime. When set, the runtime forwards this host's telemetry across all its sessions, its sessionless events, and explicitly process-wide events over the `gitHubTelemetry.event` notification. Connections intentionally sharing one server receive that server's events; independently embedded runtime hosts do not receive each other's host-owned events. Regular events are also written to the runtime's normal GitHub/CTS path (dual-write); host-only compatibility events are forward-only and intentionally skip that path. Intended for first-party hosts that re-emit the events into their own telemetry stores. Both unrestricted and restricted events are forwarded, each tagged with a `restricted` discriminator; a backstop drops restricted events when restricted telemetry is disabled — using the process-global gate for ordinary events and an explicit session-scoped decision for host-only events. */
    @JsonProperty("enableGitHubTelemetryForwarding") Boolean enableGitHubTelemetryForwarding,
    /** Identity of the integrating host. Optional; omit it to keep the default attribution. */
    @JsonProperty("clientInfo") ConnectClientInfo clientInfo,
    /** Task kinds this connection can decode when observing session tasks. Omit to retain agent and shell compatibility. */
    @JsonProperty("supportedTaskKinds") List<TaskKind> supportedTaskKinds,
    /** Connection token; required when the server was started with COPILOT_CONNECTION_TOKEN */
    @JsonProperty("token") String token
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
        private String gitHubClientId;
        private String gitHubClientSecret;
        private EntraAuthConfig entra;
        private Boolean entraTokenProvider;
        private Boolean enableGitHubTelemetryForwarding;
        private ConnectClientInfo clientInfo;
        private List<TaskKind> supportedTaskKinds;
        private String token;

        /**
         * Sets the {@code githubClientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitHubClientId(String value) {
            this.gitHubClientId = value;
            return this;
        }

        /**
         * Sets the {@code githubClientSecret} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitHubClientSecret(String value) {
            this.gitHubClientSecret = value;
            return this;
        }

        /**
         * Sets the {@code entra} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder entra(EntraAuthConfig value) {
            this.entra = value;
            return this;
        }

        /**
         * Sets the {@code entraTokenProvider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder entraTokenProvider(Boolean value) {
            this.entraTokenProvider = value;
            return this;
        }

        /**
         * Sets the {@code enableGitHubTelemetryForwarding} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enableGitHubTelemetryForwarding(Boolean value) {
            this.enableGitHubTelemetryForwarding = value;
            return this;
        }

        /**
         * Sets the {@code clientInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientInfo(ConnectClientInfo value) {
            this.clientInfo = value;
            return this;
        }

        /**
         * Sets the {@code supportedTaskKinds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder supportedTaskKinds(List<TaskKind> value) {
            this.supportedTaskKinds = value;
            return this;
        }

        /**
         * Sets the {@code token} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder token(String value) {
            this.token = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ConnectParams build() {
            return new ConnectParams(gitHubClientId, gitHubClientSecret, entra, entraTokenProvider, enableGitHubTelemetryForwarding, clientInfo, supportedTaskKinds, token);
        }
    }

    @Override
    public String toString() {
        return "ConnectParams[gitHubClientId=" + gitHubClientId + ", gitHubClientSecret=" + (gitHubClientSecret == null ? null : "<redacted>") + ", entra=" + entra + ", entraTokenProvider=" + entraTokenProvider + ", enableGitHubTelemetryForwarding=" + enableGitHubTelemetryForwarding + ", clientInfo=" + clientInfo + ", supportedTaskKinds=" + supportedTaskKinds + ", token=" + token + "]";
    }
}

/**
 * Handshake result reporting the server's protocol version and package version on success.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ConnectResult(
    /** Always true on success */
    @JsonProperty("ok") Boolean ok,
    /** Server protocol version number */
    @JsonProperty("protocolVersion") Long protocolVersion,
    /** Server package version */
    @JsonProperty("version") String version,
    /** Reports support for typed SDK host configuration in the existing startup arguments.
SDKs that supply host configuration must reject an absent or false acknowledgement. */
    @JsonProperty("runtimeHostConfiguration") Boolean runtimeHostConfiguration,
    /** True when authenticated SDK peers can read session.model.getSelectionCatalog.
If absent, probe older owners before using the local cached catalog. */
    @JsonProperty("sessionModelSelectionCatalog") Boolean sessionModelSelectionCatalog,
    /** Acknowledges that this connection's host-owned Entra token provider is enabled. Clients requesting it must reject a missing or false acknowledgement. */
    @CopilotExperimental
    @JsonProperty("entraTokenProvider") Boolean entraTokenProvider,
    /** Task kinds the server may return to this connection. */
    @JsonProperty("taskKinds") List<TaskKind> taskKinds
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
        private Boolean ok;
        private Long protocolVersion;
        private String version;
        private Boolean runtimeHostConfiguration;
        private Boolean sessionModelSelectionCatalog;
        private Boolean entraTokenProvider;
        private List<TaskKind> taskKinds;

        /**
         * Sets the {@code ok} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ok(Boolean value) {
            this.ok = value;
            return this;
        }

        /**
         * Sets the {@code protocolVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder protocolVersion(Long value) {
            this.protocolVersion = value;
            return this;
        }

        /**
         * Sets the {@code version} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder version(String value) {
            this.version = value;
            return this;
        }

        /**
         * Sets the {@code runtimeHostConfiguration} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder runtimeHostConfiguration(Boolean value) {
            this.runtimeHostConfiguration = value;
            return this;
        }

        /**
         * Sets the {@code sessionModelSelectionCatalog} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionModelSelectionCatalog(Boolean value) {
            this.sessionModelSelectionCatalog = value;
            return this;
        }

        /**
         * Sets the {@code entraTokenProvider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder entraTokenProvider(Boolean value) {
            this.entraTokenProvider = value;
            return this;
        }

        /**
         * Sets the {@code taskKinds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder taskKinds(List<TaskKind> value) {
            this.taskKinds = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ConnectResult build() {
            return new ConnectResult(WireJson.required(ok, "ok"), WireJson.required(protocolVersion, "protocolVersion"), WireJson.required(version, "version"), runtimeHostConfiguration,
                    sessionModelSelectionCatalog, entraTokenProvider, taskKinds);
        }
    }
}

/**
 * Closed set of public task kinds a connection can negotiate.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum TaskKind {
    /** The {@code agent} variant. */
    AGENT("agent"),
    /** The {@code shell} variant. */
    SHELL("shell"),
    /** The {@code client} variant. */
    CLIENT("client");

    private final String value;
    TaskKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static TaskKind fromValue(String value) {
        return WireJson.enumValue(values(), TaskKind::getValue, value, "TaskKind");
    }
}
