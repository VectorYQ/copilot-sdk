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
import java.util.Objects;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code mcp} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerMcpApi {

    private final RpcCaller caller;

    /** API methods for the {@code mcp.config} sub-namespace. */
    public final ServerMcpConfigApi config;
    /** API methods for the {@code mcp.secrets} sub-namespace. */
    public final ServerMcpSecretsApi secrets;
    /** API methods for the {@code mcp.registry} sub-namespace. */
    final ServerMcpRegistryApi registry;
    /** API methods for the {@code mcp.oauth} sub-namespace. */
    final ServerMcpOauthApi oauth;
    /** API methods for the {@code mcp.installations} sub-namespace. */
    public final ServerMcpInstallationsApi installations;
    /** API methods for the {@code mcp.github} sub-namespace. */
    final ServerMcpGithubApi github;
    /** API methods for the {@code mcp.computerUse} sub-namespace. */
    final ServerMcpComputerUseApi computerUse;

    /** @param caller the RPC transport function */
    ServerMcpApi(RpcCaller caller) {
        this.caller = caller;
        this.config = new ServerMcpConfigApi(caller);
        this.secrets = new ServerMcpSecretsApi(caller);
        this.registry = new ServerMcpRegistryApi(caller);
        this.oauth = new ServerMcpOauthApi(caller);
        this.installations = new ServerMcpInstallationsApi(caller);
        this.github = new ServerMcpGithubApi(caller);
        this.computerUse = new ServerMcpComputerUseApi(caller);
    }

    /**
     * Discovers MCP servers from user, workspace, plugin, and builtin sources.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpDiscoverResult> discover(McpDiscoverParams params) {
        return caller.invoke("mcp.discover", params, McpDiscoverResult.class);
    }

    /**
     * Discovers MCP servers from user, workspace, plugin, and builtin sources.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpDiscoverResult> discoverWithOptions(McpDiscoverRequest request) {
        return caller.invoke("mcp.discover", Objects.requireNonNull(request, "request"), McpDiscoverResult.class);
    }

    /**
     * Lists the MCP servers the runtime supplies itself, so a host that disables the built-ins wholesale suppresses exactly the set the runtime would otherwise add. The names are fixed for a build and depend on no configuration, session or account.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpListBuiltinServerNamesResult> listBuiltinServerNames() {
        return caller.invoke("mcp.listBuiltinServerNames", java.util.Map.of(), McpListBuiltinServerNamesResult.class);
    }

    /**
     * Resolves built-in GitHub MCP exposure, source attribution, and workspace restrictions. Optionally builds a secretless descriptor through the calling connection's authentication owner. IDE and ACP hosts use this before session creation. Policy-only requests do not resolve credentials or probe the host.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpResolveGitHubConfigResult> resolveGitHubConfig(McpResolveGitHubConfigParams params) {
        return caller.invoke("mcp.resolveGitHubConfig", params, McpResolveGitHubConfigResult.class);
    }

    /**
     * Reports whether the gh-replaceable GitHub MCP tools may be clipped for a session, which a host feeds back as the `excludeGhReplaceableTools` build option. The tools are redundant only when the session can reach a shell *and* the host has the `gh` that would replace them, so both halves are decided here. The shell half runs the platform shell tool through the runtime's own tool-filter matcher, so entry forms like `builtin:bash` and `builtin:*` behave exactly as they do when a session builds its tool catalog. The host half probes for `gh`, and is skipped entirely when the filters already rule the shell out. Host presence alone is not enough: a session restricted to, say, `view` would otherwise lose the built-in issue-read fallback while having no shell to replace it with. The answer describes the host the runtime runs on, so it is never forwarded to a remote engine.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpShouldExcludeGitHubToolsResult> shouldExcludeGitHubTools(McpShouldExcludeGitHubToolsParams params) {
        return caller.invoke("mcp.shouldExcludeGitHubTools", params, McpShouldExcludeGitHubToolsResult.class);
    }

    /**
     * Requests a side-effect-free MCP install plan from a catalog candidate handle or a caller-supplied card. This host-implemented server method is available through SDK/TUI hosts; standalone and C-ABI runtimes whose host does not implement server-method dispatch return JSON-RPC MethodNotFound. A runtime with planning available returns a normalised plan and opaque single-use plan handle; a runtime without it returns the typed planning-unavailable result. A completed plan reports resource identity, provenance, eligible transport choices, the user-scope target, required typed values and secret placeholders, the policy result, the configuration changes installing would make, and whether a reload would be needed. Planning never writes configuration, stores a secret, or reloads MCP servers, so abandoning a plan needs no call and leaves nothing behind.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpPlanInstallResult> planInstall(McpPlanInstallParams params) {
        return caller.invoke("mcp.planInstall", params, McpPlanInstallResult.class);
    }

    /**
     * Consumes a bound catalogue plan and retains one exact fully resolved personal remote MCP operation requiring no supplied values or configured secrets. Returns its runtime operation ID and original expiry before any confirmation, activation, writer initialisation or installation effect. Register the original connection, operation and selected-session binding before calling applyInstall. Missing lower owned admission is unavailable, never a raw-config fallback.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpInstallationManagementResult> prepareInstall(McpPrepareInstallParams params) {
        return caller.invoke("mcp.prepareInstall", params, McpInstallationManagementResult.class);
    }

    /**
     * Consumes a retained prepared MCP operation once, revalidates its original authority, requests explicit human consent through installations.confirm on the original connection, then revalidates source and applies the sealed transaction. An uncertain result requires original-operation inspection or recovery, never replay.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpInstallationResult> applyInstall(McpApplyInstallParams params) {
        return caller.invoke("mcp.applyInstall", params, McpInstallationResult.class);
    }

    /**
     * Prepares a read-only removal plan for an exact owned receipt under the selected existing session. Returns the original operation ID before confirmation; neither planning nor abandonment changes configuration or shared OAuth credentials.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpInstallationManagementResult> planUninstall(McpPlanUninstallParams params) {
        return caller.invoke("mcp.planUninstall", params, McpInstallationManagementResult.class);
    }

    /**
     * Consumes the original owned-removal plan once and requests fresh exact human confirmation on its original connection. Drift is refused; unrelated manual configuration and shared OAuth credentials are preserved.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpInstallationResult> applyUninstall(McpApplyUninstallParams params) {
        return caller.invoke("mcp.applyUninstall", params, McpInstallationResult.class);
    }

    /**
     * Previews MCP servers from an explicit plugin set without merging ambient user or workspace configuration or starting servers. Builtin selection uses only the runtime's registered builtin roots.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpDiscoverPluginServersResult> discoverPluginServers(McpDiscoverPluginServersParams params) {
        return caller.invoke("mcp.discoverPluginServers", params, McpDiscoverPluginServersResult.class);
    }

}

/**
 * Options for the built-in GitHub MCP server.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubMcpOptions(
    /** Expose all supported tools. */
    @JsonProperty("enableAllTools") Boolean enableAllTools,
    /** Additional toolsets to expose. */
    @JsonProperty("additionalToolsets") List<String> additionalToolsets,
    /** Additional tools to expose. */
    @JsonProperty("additionalTools") List<String> additionalTools,
    /** Exclude tools that the host's gh CLI can replace. */
    @JsonProperty("excludeGhReplaceableTools") Boolean excludeGhReplaceableTools,
    /** Enable insiders mode. */
    @JsonProperty("enableInsidersMode") Boolean enableInsidersMode,
    /** Enable FIDES tools. */
    @JsonProperty("enableFidesIfc") Boolean enableFidesIfc,
    /** Enable MCP app responses. */
    @JsonProperty("enableMcpApps") Boolean enableMcpApps,
    /** Disable deferred form loading. */
    @JsonProperty("disableFormDeferral") Boolean disableFormDeferral,
    /** Integration attribution for requests. */
    @JsonProperty("copilotIntegrationId") String copilotIntegrationId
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
        private Boolean enableAllTools;
        private List<String> additionalToolsets;
        private List<String> additionalTools;
        private Boolean excludeGhReplaceableTools;
        private Boolean enableInsidersMode;
        private Boolean enableFidesIfc;
        private Boolean enableMcpApps;
        private Boolean disableFormDeferral;
        private String copilotIntegrationId;

        /**
         * Sets the {@code enableAllTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enableAllTools(Boolean value) {
            this.enableAllTools = value;
            return this;
        }

        /**
         * Sets the {@code additionalToolsets} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder additionalToolsets(List<String> value) {
            this.additionalToolsets = value;
            return this;
        }

        /**
         * Sets the {@code additionalTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder additionalTools(List<String> value) {
            this.additionalTools = value;
            return this;
        }

        /**
         * Sets the {@code excludeGhReplaceableTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder excludeGhReplaceableTools(Boolean value) {
            this.excludeGhReplaceableTools = value;
            return this;
        }

        /**
         * Sets the {@code enableInsidersMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enableInsidersMode(Boolean value) {
            this.enableInsidersMode = value;
            return this;
        }

        /**
         * Sets the {@code enableFidesIfc} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enableFidesIfc(Boolean value) {
            this.enableFidesIfc = value;
            return this;
        }

        /**
         * Sets the {@code enableMcpApps} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enableMcpApps(Boolean value) {
            this.enableMcpApps = value;
            return this;
        }

        /**
         * Sets the {@code disableFormDeferral} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder disableFormDeferral(Boolean value) {
            this.disableFormDeferral = value;
            return this;
        }

        /**
         * Sets the {@code copilotIntegrationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder copilotIntegrationId(String value) {
            this.copilotIntegrationId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubMcpOptions build() {
            return new GitHubMcpOptions(enableAllTools, additionalToolsets, additionalTools, excludeGhReplaceableTools, enableInsidersMode, enableFidesIfc, enableMcpApps, disableFormDeferral,
                    copilotIntegrationId);
        }
    }
}

/**
 * Repository and server state for GitHub MCP exposure.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpGitHubWorkspace(
    /** The repository has an Azure DevOps remote. */
    @JsonProperty("hasAzureDevOps") Boolean hasAzureDevOps,
    /** The repository has a GitHub remote. */
    @JsonProperty("hasGithub") Boolean hasGitHub,
    /** A user configured the GitHub MCP server. */
    @JsonProperty("userConfiguredGithubMcp") Boolean userConfiguredGitHubMcp,
    /** Server names already disabled by the host. */
    @JsonProperty("alreadyDisabled") List<String> alreadyDisabled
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
        private Boolean hasAzureDevOps;
        private Boolean hasGitHub;
        private Boolean userConfiguredGitHubMcp;
        private List<String> alreadyDisabled;

        /**
         * Sets the {@code hasAzureDevOps} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasAzureDevOps(Boolean value) {
            this.hasAzureDevOps = value;
            return this;
        }

        /**
         * Sets the {@code hasGithub} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasGitHub(Boolean value) {
            this.hasGitHub = value;
            return this;
        }

        /**
         * Sets the {@code userConfiguredGithubMcp} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userConfiguredGitHubMcp(Boolean value) {
            this.userConfiguredGitHubMcp = value;
            return this;
        }

        /**
         * Sets the {@code alreadyDisabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder alreadyDisabled(List<String> value) {
            this.alreadyDisabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpGitHubWorkspace build() {
            return new McpGitHubWorkspace(WireJson.required(hasAzureDevOps, "hasAzureDevOps"), WireJson.required(hasGitHub, "hasGithub"),
                    WireJson.required(userConfiguredGitHubMcp, "userConfiguredGithubMcp"), WireJson.required(alreadyDisabled, "alreadyDisabled"));
        }
    }
}

/**
 * Names of the MCP servers the runtime supplies itself.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpListBuiltinServerNamesResult(
    /** Every built-in server name. A host disabling the built-ins wholesale suppresses exactly this set. */
    @JsonProperty("names") List<String> names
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
        private List<String> names;

        /**
         * Sets the {@code names} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder names(List<String> value) {
            this.names = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpListBuiltinServerNamesResult build() {
            return new McpListBuiltinServerNamesResult(WireJson.required(names, "names"));
        }
    }
}

/**
 * Resolve GitHub MCP exposure and optionally build a secretless server descriptor.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = McpResolveGitHubConfigParams.$NullableDeserializer.class)
record McpResolveGitHubConfigParams(
    /** Invocation options, with precedence over settings. */
    @JsonProperty("flags") GitHubMcpOptions flags,
    /** Persisted user settings in their original shape. */
    @JsonProperty("settings") Object settings,
    /** Session override to validate and merge after invocation options. */
    @JsonProperty("session") Object session,
    /** Enable the FIDES capability. */
    @JsonProperty("fidesIfcEnabled") Boolean fidesIfcEnabled,
    /** The runtime's shell and gh availability decision. */
    @JsonProperty("excludeGhReplaceableTools") Boolean excludeGhReplaceableTools,
    /** Workspace state for automatic ADO restriction. */
    @JsonProperty("workspace") McpGitHubWorkspace workspace,
    /** Build a descriptor using the caller's current account. */
    @JsonProperty("buildConfig") Boolean buildConfig,
    /** Explicit descriptor options, when the host already resolved exposure. */
    @JsonProperty("options") GitHubMcpOptions options,
    /** Pinned identity metadata for a host-owned registration. */
    @JsonProperty("authInfo") Object authInfo,
    /** Existing host auth context for an explicit session credential. */
    @JsonProperty("authContextId") String authContextId,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpResolveGitHubConfigParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private GitHubMcpOptions flags;
        private boolean $presence0;
        private Object settings;
        private boolean $presence1;
        private Object session;
        private boolean $presence2;
        private Boolean fidesIfcEnabled;
        private Boolean excludeGhReplaceableTools;
        private McpGitHubWorkspace workspace;
        private boolean $presence5;
        private Boolean buildConfig;
        private GitHubMcpOptions options;
        private boolean $presence7;
        private Object authInfo;
        private boolean $presence8;
        private String authContextId;

        /**
         * Sets the {@code flags} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder flags(GitHubMcpOptions value) {
            this.flags = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Object value) {
            this.settings = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code session} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder session(Object value) {
            this.session = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code fidesIfcEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder fidesIfcEnabled(Boolean value) {
            this.fidesIfcEnabled = value;
            return this;
        }

        /**
         * Sets the {@code excludeGhReplaceableTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder excludeGhReplaceableTools(Boolean value) {
            this.excludeGhReplaceableTools = value;
            return this;
        }

        /**
         * Sets the {@code workspace} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workspace(McpGitHubWorkspace value) {
            this.workspace = value;
            this.$presence5 = true;
            return this;
        }

        /**
         * Sets the {@code buildConfig} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder buildConfig(Boolean value) {
            this.buildConfig = value;
            return this;
        }

        /**
         * Sets the {@code options} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder options(GitHubMcpOptions value) {
            this.options = value;
            this.$presence7 = true;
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
            this.$presence8 = true;
            return this;
        }

        /**
         * Sets the {@code authContextId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authContextId(String value) {
            this.authContextId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpResolveGitHubConfigParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && flags == null) $explicitNulls.add("flags");
            if ($presence1 && settings == null) $explicitNulls.add("settings");
            if ($presence2 && session == null) $explicitNulls.add("session");
            if ($presence5 && workspace == null) $explicitNulls.add("workspace");
            if ($presence7 && options == null) $explicitNulls.add("options");
            if ($presence8 && authInfo == null) $explicitNulls.add("authInfo");
            return new McpResolveGitHubConfigParams(flags, settings, session, fidesIfcEnabled, excludeGhReplaceableTools, workspace, buildConfig, options, authInfo, authContextId, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("flags") && flags == null) values.put("flags", null);
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        if ($explicitNulls.contains("session") && session == null) values.put("session", null);
        if ($explicitNulls.contains("workspace") && workspace == null) values.put("workspace", null);
        if ($explicitNulls.contains("options") && options == null) values.put("options", null);
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<McpResolveGitHubConfigParams> {
        @Override
        public McpResolveGitHubConfigParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, McpResolveGitHubConfigParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "flags", "settings", "session", "workspace", "options", "authInfo");
            return new McpResolveGitHubConfigParams(WireJson.readProperty(context, tree, "flags", new com.fasterxml.jackson.core.type.TypeReference<GitHubMcpOptions>() {}), WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "session", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "fidesIfcEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "excludeGhReplaceableTools", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "workspace", new com.fasterxml.jackson.core.type.TypeReference<McpGitHubWorkspace>() {}), WireJson.readProperty(context, tree, "buildConfig", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "options", new com.fasterxml.jackson.core.type.TypeReference<GitHubMcpOptions>() {}), WireJson.readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "authContextId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Effective GitHub MCP configuration and override attribution.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = McpResolveGitHubConfigResult.$NullableDeserializer.class)
record McpResolveGitHubConfigResult(
    /** Effective options after source precedence and capability policy. */
    @JsonProperty("options") GitHubMcpOptions options,
    /** True when a source explicitly widens exposure. */
    @JsonProperty("userOverrode") Boolean userOverrode,
    /** Override attribution: none, flag, settings, or both. */
    @JsonProperty("source") String source,
    /** True when the workspace requires web_search-only exposure. */
    @JsonProperty("restrictToAdoWebSearch") Boolean restrictToAdoWebSearch,
    /** Validated session options, if present. */
    @JsonProperty("session") Object session,
    /** Secretless descriptor. Omitted when not requested or not authenticated. */
    @JsonProperty("configJson") String configJson,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpResolveGitHubConfigResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private GitHubMcpOptions options;
        private Boolean userOverrode;
        private String source;
        private Boolean restrictToAdoWebSearch;
        private Object session;
        private boolean $presence4;
        private String configJson;

        /**
         * Sets the {@code options} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder options(GitHubMcpOptions value) {
            this.options = value;
            return this;
        }

        /**
         * Sets the {@code userOverrode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userOverrode(Boolean value) {
            this.userOverrode = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(String value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code restrictToAdoWebSearch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder restrictToAdoWebSearch(Boolean value) {
            this.restrictToAdoWebSearch = value;
            return this;
        }

        /**
         * Sets the {@code session} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder session(Object value) {
            this.session = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Sets the {@code configJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configJson(String value) {
            this.configJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpResolveGitHubConfigResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence4 && session == null) $explicitNulls.add("session");
            return new McpResolveGitHubConfigResult(WireJson.required(options, "options"), WireJson.required(userOverrode, "userOverrode"), WireJson.required(source, "source"),
                    WireJson.required(restrictToAdoWebSearch, "restrictToAdoWebSearch"), session, configJson, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("session") && session == null) values.put("session", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<McpResolveGitHubConfigResult> {
        @Override
        public McpResolveGitHubConfigResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, McpResolveGitHubConfigResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "session");
            return new McpResolveGitHubConfigResult(WireJson.readProperty(context, tree, "options", new com.fasterxml.jackson.core.type.TypeReference<GitHubMcpOptions>() {}), WireJson.readProperty(context, tree, "userOverrode", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "source", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "restrictToAdoWebSearch", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "session", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "configJson", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The session tool filters that decide whether the session still has a shell to run `gh` with.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = McpShouldExcludeGitHubToolsParams.$NullableDeserializer.class)
record McpShouldExcludeGitHubToolsParams(
    /** The session's tool allowlist, when it set one. Omitted means the session constrains nothing this way. */
    @JsonProperty("availableTools") List<String> availableTools,
    /** The session's tool denylist, when it set one. Omitted means the session constrains nothing this way. */
    @JsonProperty("excludedTools") List<String> excludedTools,
    /** How the allowlist and denylist combine when both are set. Omitted uses the default excluded precedence; supply the session's explicit Update selection when present. */
    @JsonProperty("toolFilterPrecedence") OptionsUpdateToolFilterPrecedence toolFilterPrecedence,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    McpShouldExcludeGitHubToolsParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private List<String> availableTools;
        private List<String> excludedTools;
        private OptionsUpdateToolFilterPrecedence toolFilterPrecedence;
        private boolean $presence2;

        /**
         * Sets the {@code availableTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder availableTools(List<String> value) {
            this.availableTools = value;
            return this;
        }

        /**
         * Sets the {@code excludedTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder excludedTools(List<String> value) {
            this.excludedTools = value;
            return this;
        }

        /**
         * Sets the {@code toolFilterPrecedence} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder toolFilterPrecedence(OptionsUpdateToolFilterPrecedence value) {
            this.toolFilterPrecedence = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpShouldExcludeGitHubToolsParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && toolFilterPrecedence == null) $explicitNulls.add("toolFilterPrecedence");
            return new McpShouldExcludeGitHubToolsParams(availableTools, excludedTools, toolFilterPrecedence, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("toolFilterPrecedence") && toolFilterPrecedence == null) values.put("toolFilterPrecedence", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<McpShouldExcludeGitHubToolsParams> {
        @Override
        public McpShouldExcludeGitHubToolsParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, McpShouldExcludeGitHubToolsParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "toolFilterPrecedence");
            return new McpShouldExcludeGitHubToolsParams(WireJson.readProperty(context, tree, "availableTools", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), WireJson.readProperty(context, tree, "excludedTools", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), WireJson.readProperty(context, tree, "toolFilterPrecedence", new com.fasterxml.jackson.core.type.TypeReference<OptionsUpdateToolFilterPrecedence>() {}), $explicitNulls);
        }
    }
}

/**
 * Whether the gh-replaceable GitHub MCP tools may be clipped for the session described by the request.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpShouldExcludeGitHubToolsResult(
    /** True only when both halves hold: the session's filters still reach the platform shell tool, and the host actually has the `gh` those tools would be replaced by. Feed it straight back as the `excludeGhReplaceableTools` build option. */
    @JsonProperty("excludeGhReplaceableTools") Boolean excludeGhReplaceableTools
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
        private Boolean excludeGhReplaceableTools;

        /**
         * Sets the {@code excludeGhReplaceableTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder excludeGhReplaceableTools(Boolean value) {
            this.excludeGhReplaceableTools = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpShouldExcludeGitHubToolsResult build() {
            return new McpShouldExcludeGitHubToolsResult(WireJson.required(excludeGhReplaceableTools, "excludeGhReplaceableTools"));
        }
    }
}
